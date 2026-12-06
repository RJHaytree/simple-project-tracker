use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use super::requests::TokenRefresh;
use super::resources::TokenResource;
use crate::domain::identity::actions;

pub async fn store(refresh: ValidRequest<TokenRefresh>) -> laravel::Result<Json<TokenResource>> {
    let limit = Limit::per_minute(30);
    let key = format!("token-refresh:{}", refresh.request().ip());

    rate_limit::attempt(&key, limit).await??;

    let pair = actions::refresh_tokens(&refresh.refresh_token).await?;

    Ok(Json(pair.into()))
}
