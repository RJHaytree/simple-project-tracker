use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::api::ApiTokens;
use crate::http::api::auth::{accounts, passwords, sessions, verification};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/register", accounts::registrations::store);
    route.post("/tokens", sessions::tokens::store);
    route.post("/tokens/refresh", sessions::token_refreshes::store);
    route.post("/password-reset-links", passwords::reset_links::store);
    route.post("/password-resets", passwords::resets::store);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/user", accounts::current_user::show);
        route.put("/user/password", passwords::current::update);
        route.delete("/tokens/current", sessions::tokens::destroy);
        route.get("/devices", sessions::devices::index);
        route.delete("/devices/{device}", sessions::devices::destroy);

        route
            .post("/email/verification-notification", verification::emails::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verification::emails::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    });

    route.fallback(async || laravel::abort(404));
}
