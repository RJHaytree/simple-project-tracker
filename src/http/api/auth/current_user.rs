use laravel::auth::Authenticated;
use laravel::prelude::*;

use super::resources::UserResource;
use crate::domain::identity::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Json<UserResource> {
    Json(user.into())
}
