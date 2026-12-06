use laravel::model::create;
use laravel::str;

use crate::domain::identity::models::hash_token;
use crate::domain::identity::{PersonalAccessToken, User};

/// Issues a new token for `user` and returns its plain-text value, which can't be recovered later.
pub async fn issue_token(user: &User, device_name: &str) -> laravel::Result<String> {
    let plain = str::random(40);

    create!(PersonalAccessToken {
        user_id: user.id,
        name: device_name,
        token: hash_token(&plain),
    })
    .await?;

    Ok(plain)
}
