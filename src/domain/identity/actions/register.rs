use laravel::model::create;

use crate::domain::identity::{NewUser, User};

pub async fn register(new_user: &NewUser) -> laravel::Result<User> {
    create!(User {
        name: &new_user.name,
        email: &new_user.email,
        password: &new_user.password,
    })
    .await
}
