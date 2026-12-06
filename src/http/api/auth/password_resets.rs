use laravel::auth::Passwords;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use super::requests::ResetPassword;
use super::resources::MessageResource;
use crate::domain::identity::{User, actions};

/// Sets a new password from an emailed reset token and signs the user out of every device.
pub async fn store(
    passwords: Passwords<User>,
    form: ValidRequest<ResetPassword>,
) -> laravel::Result<Json<MessageResource>> {
    let key = format!("password-reset:{}", form.request().ip());
    rate_limit::attempt(&key, Limit::per_minute(6)).await??;

    actions::reset_password(&passwords, &form.email, &form.token, &form.password).await?;

    Ok(Json(MessageResource {
        message: "Your password has been reset. Please sign in again.",
    }))
}
