use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::api::ApiTokens;
use crate::http::api::auth::{
    current_user, devices, password_reset_links, password_resets, passwords, registrations, token_refreshes, tokens,
};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/register", registrations::store);
    route.post("/tokens", tokens::store);
    route.post("/tokens/refresh", token_refreshes::store);
    route.post("/password-reset-links", password_reset_links::store);
    route.post("/password-resets", password_resets::store);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/user", current_user::show);
        route.put("/user/password", passwords::update);
        route.delete("/tokens/current", tokens::destroy);
        route.get("/devices", devices::index);
        route.delete("/devices/{device}", devices::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
