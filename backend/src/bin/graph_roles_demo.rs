//! Dev-only: applies the saved Microsoft Graph group -> role mappings, the
//! step a real Graph sync runs after a complete groups sync. Lets you see
//! roles change on the seeded demo data without an Entra connection.
//!
//! Run `make seed-demo` first, then `make graph-roles-demo`. Run it again
//! after editing the mappings or the group members.

use std::process::ExitCode;

use backend::db;
use backend::repository::workspace_graph_role_mappings;
use backend::schema::{users, workspace_members};
use backend::services::directory_roles::{apply_role_mappings, DirectorySource};
use backend::sync::actor::{ActorContext, BOOTSTRAP_WORKSPACE_ID};
use backend::sync::session::with_actor_context;
use diesel::prelude::*;

fn main() -> ExitCode {
    let pool = db::establish_connection_pool();
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("graph_roles_demo: database connection error: {e}");
            return ExitCode::FAILURE;
        }
    };

    let actor = ActorContext::bootstrap("cli:graph_roles_demo");
    let result = with_actor_context(&mut conn, &actor, |conn| -> QueryResult<()> {
        let rules = workspace_graph_role_mappings::get_role_mappings(conn)?;
        let stats = apply_role_mappings(
            conn,
            DirectorySource::Microsoft,
            &rules,
            BOOTSTRAP_WORKSPACE_ID,
        )?;
        println!(
            "evaluated {} people, changed {} roles, skipped {} owners, {} errors",
            stats.evaluated, stats.changed, stats.skipped_owner, stats.errors
        );
        let roles: Vec<(String, String)> = workspace_members::table
            .inner_join(users::table.on(users::uuid.eq(workspace_members::user_uuid)))
            .filter(workspace_members::workspace_id.eq(BOOTSTRAP_WORKSPACE_ID))
            .select((users::name, workspace_members::role))
            .order(users::name.asc())
            .load(conn)?;
        for (name, role) in roles {
            println!("  {name}: {role}");
        }
        Ok(())
    });

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("graph_roles_demo: {e}");
            ExitCode::FAILURE
        }
    }
}
