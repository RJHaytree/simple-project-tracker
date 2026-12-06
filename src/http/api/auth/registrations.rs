use laravel::http::Created;
use laravel::prelude::*;

use super::email_verifications;
use super::requests::Registration;
use super::resources::SignedIn;
use crate::domain::identity::actions;

pub async fn store(Valid(form): Valid<Registration>) -> laravel::Result<Created<SignedIn>> {
    let (new_user, device_name) = form.into_new_user();

    let user = actions::register(&new_user).await?;
    let pair = actions::issue_tokens(&user, &device_name).await?;
    actions::send_verification_email(&user, &email_verifications::signed_url(&user)?).await?;

    Ok(Created(SignedIn::new(user, pair)))
}
