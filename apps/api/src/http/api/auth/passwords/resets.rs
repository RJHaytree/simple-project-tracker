use laravel::auth::Passwords;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use super::requests::ResetPassword;
use crate::domain::identity::{User, passwords};
use crate::http::api::auth::resources::MessageResource;

/// Sets a new password from an emailed reset token and signs the user out of every device.
pub async fn store(
    reset_tokens: Passwords<User>,
    form: ValidRequest<ResetPassword>,
) -> laravel::Result<Json<MessageResource>> {
    let key = format!("password-reset:{}", form.request().ip_network());
    rate_limit::attempt(&key, Limit::per_minute(6)).await??;

    passwords::reset(&reset_tokens, &form.email, &form.token, &form.password).await?;

    Ok(Json(MessageResource {
        message: "Your password has been reset. Please sign in again.",
    }))
}
