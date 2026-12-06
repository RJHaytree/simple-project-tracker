use laravel::auth::{Authenticate, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::api::ApiTokens;
use crate::http::api::auth::{accounts, passwords, sessions, verification};
use crate::http::api::projects;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/v1").group(|route| {
        route.prefix("/auth").group(auth);
        route
            .prefix("/projects")
            .middleware(Authenticate::via::<ApiTokens>())
            .middleware(RequireVerifiedEmail)
            .group(projects);
    });

    route.fallback(async || laravel::abort(404));
}

/// `/api/v1/projects/…`: signed in with a verified email.
fn projects(route: &mut Router) {
    route.get("/", projects::index);
    route.post("/", projects::store);
    route.get("/{project}", projects::show);
}

/// `/api/v1/auth/…`: accounts, sign-in and tokens, devices, passwords, and email verification.
fn auth(route: &mut Router) {
    route.post("/register", accounts::registrations::store);
    route.post("/login", sessions::tokens::store);
    route.post("/refresh", sessions::token_refreshes::store);
    route.post("/forgot-password", passwords::reset_links::store);
    route.post("/reset-password", passwords::resets::store);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", accounts::current_user::show);
        route.post("/logout", sessions::tokens::destroy);
        route.put("/password", passwords::current::update);
        route.get("/devices", sessions::devices::index);
        route.delete("/devices/{device}", sessions::devices::destroy);

        route
            .post("/email/verification-notification", verification::emails::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verification::emails::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    });
}
