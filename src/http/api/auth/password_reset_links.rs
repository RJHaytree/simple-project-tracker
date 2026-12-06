use laravel::auth::Passwords;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use super::requests::ForgotPassword;
use super::resources::MessageResource;
use crate::domain::identity::{User, actions};

/// Emails a reset link. Always answers the same way, so it can't reveal which emails have accounts.
pub async fn store(
    passwords: Passwords<User>,
    form: ValidRequest<ForgotPassword>,
) -> laravel::Result<Json<MessageResource>> {
    let key = format!("password-reset-link:{}", form.request().ip());
    rate_limit::attempt(&key, Limit::per_minute(6)).await??;

    actions::send_password_reset_link(&passwords, &form.email).await?;

    Ok(Json(MessageResource {
        message: "If that email has an account, we've sent it a reset link.",
    }))
}
