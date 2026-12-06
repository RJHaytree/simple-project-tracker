use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::domain::identity::User;
use crate::http::api::auth::resources::UserResource;

pub async fn show(Authenticated(user): Authenticated<User>) -> Json<UserResource> {
    Json(user.into())
}
