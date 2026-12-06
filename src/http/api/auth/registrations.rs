use laravel::http::Created;
use laravel::prelude::*;

use super::requests::Registration;
use super::resources::IssuedToken;
use crate::domain::identity::actions;

pub async fn store(Valid(form): Valid<Registration>) -> laravel::Result<Created<IssuedToken>> {
    let (new_user, device_name) = form.into_new_user();

    let user = actions::register(&new_user).await?;
    let token = actions::issue_token(&user, &device_name).await?;

    Ok(Created(IssuedToken {
        user: user.into(),
        token,
    }))
}
