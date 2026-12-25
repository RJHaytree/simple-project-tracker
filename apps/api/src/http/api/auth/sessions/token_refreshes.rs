use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use super::requests::TokenRefresh;
use super::resources::TokenResource;
use crate::domain::identity::sessions;

/// Swaps a refresh token for a new access/refresh pair.
pub async fn store(refresh: ValidRequest<TokenRefresh>) -> laravel::Result<Json<TokenResource>> {
    let key = format!("token-refresh:{}", refresh.request().ip_network());
    rate_limit::attempt(&key, Limit::per_minute(30)).await??;

    let pair = sessions::refresh(&refresh.refresh_token).await?;

    Ok(Json(pair.into()))
}
