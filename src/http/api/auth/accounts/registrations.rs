use laravel::http::Created;
use laravel::prelude::*;

use super::requests::Registration;
use crate::domain::identity::{accounts, sessions, verification};
use crate::http::api::auth::sessions::resources::SignedIn;
use crate::http::api::auth::verification::emails;

/// Creates the account, signs it in on this device, and emails a verification link.
pub async fn store(Valid(form): Valid<Registration>) -> laravel::Result<Created<SignedIn>> {
    let (new_user, device_name) = form.into_new_user();

    let user = accounts::register(&new_user).await?;
    let pair = sessions::start(&user, &device_name).await?;
    verification::send_email(&user, &emails::signed_url(&user)?).await?;

    Ok(Created(SignedIn::new(user, pair)))
}
