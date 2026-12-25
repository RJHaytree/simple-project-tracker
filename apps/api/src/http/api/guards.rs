use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::domain::identity::{User, sessions};

/// Authenticates API requests by their `Authorization: Bearer` access token.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(access_token) = request.bearer_token() else {
            return Ok(None);
        };

        sessions::authenticate(access_token).await
    }
}
