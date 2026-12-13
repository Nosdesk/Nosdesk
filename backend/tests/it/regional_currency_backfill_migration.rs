//! The regional settings migration gives a workspace without a currency the
//! one currency its stored money uses (`2026-12-13-164012_regional_settings`):
//! those amounts were written under the old en-US fallback, so that currency
//! is the one the workspace has been using, given to it whether or not it
//! has a settings row yet. Mixed currencies, no stored money and a currency
//! already set are left alone, and nothing is confirmed.

use diesel::connection::SimpleConnection;
use diesel::sql_types::{Integer, Nullable, Text};
use diesel::{OptionalExtension, QueryableByName, RunQueryDsl};

use backend::sync::actor::ActorContext;
use backend::sync::session::with_actor_context;

use crate::common;

const UP: &str = include_str!("../../migrations/2026-12-13-164012_regional_settings/up.sql");

/// The backfill alone: the columns it reads already exist in the test schema.
fn backfill() -> &'static str {
    let start = UP
        .find("ALTER TABLE public.site_settings DISABLE TRIGGER")
        .expect("the backfill");
    &UP[start..]
}

#[derive(QueryableByName)]
struct Regional {
    #[diesel(sql_type = Nullable<Text>)]
    currency_code: Option<String>,
    #[diesel(sql_type = Nullable<Text>)]
    confirmed: Option<String>,
}

/// The workspace's currency and confirmation; a workspace with no settings
/// row reads as neither.
fn regional(conn: &mut common::TestPooledConn, workspace: i32) -> Regional {
    diesel::sql_query(
        "SELECT currency_code::text AS currency_code, regional_confirmed_at::text AS confirmed \
         FROM site_settings WHERE workspace_id = $1",
    )
    .bind::<Integer, _>(workspace)
    .get_result(conn)
    .optional()
    .expect("read site settings")
    .unwrap_or(Regional {
        currency_code: None,
        confirmed: None,
    })
}

/// Run `sql` as `seed`'s admin, in its workspace.
fn as_admin(conn: &mut common::TestPooledConn, seed: &common::WorkspaceSeed, sql: &str) {
    let actor = ActorContext::user(seed.admin_uuid, None).with_workspace(seed.workspace_id);
    with_actor_context::<_, diesel::result::Error>(conn, &actor, |c| {
        diesel::sql_query(sql).execute(c).map(|_| ())
    })
    .unwrap_or_else(|e| panic!("{sql}: {e}"));
}

#[test]
fn a_workspace_with_one_stored_currency_takes_it_and_nothing_else_moves() {
    let db = common::TestDb::new();
    let mut conn = db.conn();
    let single = common::seed_one_workspace(&mut conn, "single");
    let mixed = common::seed_one_workspace(&mut conn, "mixed");
    let empty = common::seed_one_workspace(&mut conn, "empty");
    let chosen = common::seed_one_workspace(&mut conn, "chosen");

    // One currency, written two ways: a purchase cost and a money field.
    as_admin(
        &mut conn,
        &single,
        "INSERT INTO assets (name, purchase_cost_minor, purchase_cost_currency) \
         VALUES ('Laptop', 125000, 'NZD')",
    );
    as_admin(
        &mut conn,
        &single,
        r#"INSERT INTO assets (name, attributes) VALUES ('Printer', '{"warranty_cost": {"amount": "90.00", "currency": "NZD"}, "colour": "grey"}')"#,
    );
    // Two currencies: a purchase cost and a person's money field.
    as_admin(
        &mut conn,
        &mixed,
        "INSERT INTO assets (name, purchase_cost_minor, purchase_cost_currency) \
         VALUES ('Laptop', 125000, 'AUD')",
    );
    as_admin(
        &mut conn,
        &mixed,
        &format!(
            r#"INSERT INTO user_profiles (user_uuid, custom_fields) VALUES ('{}', '{{"allowance": {{"amount": "50.00", "currency": "EUR"}}}}') ON CONFLICT (workspace_id, user_uuid) DO UPDATE SET custom_fields = EXCLUDED.custom_fields"#,
            mixed.admin_uuid
        ),
    );
    // A workspace that chose its currency keeps it.
    as_admin(
        &mut conn,
        &chosen,
        "INSERT INTO assets (name, purchase_cost_minor, purchase_cost_currency) \
         VALUES ('Laptop', 125000, 'USD')",
    );
    as_admin(
        &mut conn,
        &chosen,
        "INSERT INTO site_settings (currency_code) VALUES ('GBP') \
         ON CONFLICT (workspace_id) DO UPDATE SET currency_code = 'GBP'",
    );

    conn.batch_execute(backfill()).expect("run the backfill");

    let s = regional(&mut conn, single.workspace_id);
    assert_eq!(s.currency_code.as_deref(), Some("NZD"));
    assert_eq!(s.confirmed, None, "the region itself stays unconfirmed");
    assert_eq!(regional(&mut conn, mixed.workspace_id).currency_code, None);
    assert_eq!(regional(&mut conn, empty.workspace_id).currency_code, None);
    assert_eq!(
        regional(&mut conn, chosen.workspace_id)
            .currency_code
            .as_deref(),
        Some("GBP")
    );

    // An amount written without a currency now takes the one the workspace
    // has been using; the mixed one still has none to give.
    let pool = db.pool_with_size(1);
    let bare_amounts_take = |ws: i32| {
        backend::sync::session::run_in_workspace(
            &pool,
            "test:regional_currency_backfill",
            ws,
            backend::repository::site_settings::workspace_currency,
        )
        .expect("read the workspace currency")
    };
    assert_eq!(
        bare_amounts_take(single.workspace_id).as_deref(),
        Some("NZD")
    );
    assert_eq!(bare_amounts_take(mixed.workspace_id), None);

    // Run again: nothing moves.
    conn.batch_execute(backfill())
        .expect("run the backfill again");
    assert_eq!(
        regional(&mut conn, single.workspace_id)
            .currency_code
            .as_deref(),
        Some("NZD")
    );
    assert_eq!(regional(&mut conn, mixed.workspace_id).currency_code, None);
}
