use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::requests::UpdatePassword;
use crate::domain::identity::sessions::Device;
use crate::domain::identity::{User, passwords};

/// Changes the signed-in user's password. This device stays signed in; every other device is signed out.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    form: ValidRequest<UpdatePassword>,
) -> laravel::Result<NoContent> {
    let current = match form.request().bearer_token() {
        Some(access_token) => Device::for_access_token(access_token).await?,
        None => None,
    };

    passwords::change(user, &form.password, current.as_ref()).await?;

    Ok(NoContent)
}
