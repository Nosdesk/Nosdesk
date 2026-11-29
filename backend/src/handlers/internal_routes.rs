//! One declaration for each `/api/internal/v1` route table: the same list
//! registers the routes and is the registry the tests walk, so a route
//! can't be added without the tests seeing it.

/// `internal_routes! { get "/path" => handler, post "/other" => handler2 }`
/// defines `pub const ROUTES: &[(&str, &str)]` (method, scope-relative path)
/// and `pub fn routes(cfg)`, which registers them in the order given (actix
/// matches in registration order).
macro_rules! internal_routes {
    ($( $method:ident $path:literal => $handler:path ),* $(,)?) => {
        /// Every route this module registers, as (method, path).
        pub const ROUTES: &[(&str, &str)] = &[
            $( ($crate::handlers::internal_routes::internal_routes!(@method $method), $path) ),*
        ];

        /// Register [`ROUTES`].
        pub fn routes(cfg: &mut actix_web::web::ServiceConfig) {
            $( cfg.route($path, actix_web::web::$method().to($handler)); )*
        }
    };
    (@method get) => { "GET" };
    (@method post) => { "POST" };
    (@method patch) => { "PATCH" };
    (@method put) => { "PUT" };
    (@method delete) => { "DELETE" };
}

pub(crate) use internal_routes;
