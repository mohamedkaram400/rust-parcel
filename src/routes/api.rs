// use laravel::auth::Authenticate;
// use laravel_rust_api_tokens::ApiTokenGuard;
// use crate::models::User;
use laravel::prelude::*;
use crate::http::handlers::parcels;

use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({
            "laravel": laravel::VERSION
        }))
    });

    route
        // .middleware(Authenticate::via::<ApiTokenGuard<User>>())
        .group(|route| {
            route.get("/parcels", parcels::index);
            route.post("/parcels", parcels::store);
            route.get("/parcels/{parcel}", parcels::show);
            route.put("/parcels/{parcel}", parcels::update);
            route.delete("/parcels/{parcel}", parcels::delete);
        });
}
