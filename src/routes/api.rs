use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;
use crate::http::guards::ApiTokens;
use crate::http::handlers::{parcels, auth};

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({
            "laravel": laravel::VERSION
        }))
    });

    // Auth Routes
    route.post("register", auth::register);
    route.post("login", auth::login);

    route
        .middleware(Authenticate::via::<ApiTokens>())
        .group(|route| {
            route.get("me", auth::me);
        });


    // Parcels Routes
    route
        .middleware(Authenticate::via::<ApiTokens>())
        .group(|route| {
            route.get("/parcels", parcels::index);
            route.post("/parcels", parcels::store);
            route.get("/parcels/{parcel}", parcels::show);
            route.put("/parcels/{parcel}", parcels::update);
            route.delete("/parcels/{parcel}", parcels::delete);
        });

    route.fallback(async || laravel::abort(404));
}
