use laravel::model::update;

use crate::domain::identity::{PersonalAccessToken, User};

/// Resolves the user a plain-text token belongs to, recording when the token was used.
pub async fn authenticate_token(plain: &str) -> laravel::Result<Option<User>> {
    let Some(mut token) = PersonalAccessToken::find_by_plain(plain).await? else {
        return Ok(None);
    };

    update!(token {
        last_used_at: laravel::now()
    })
    .await?;

    User::find(token.user_id).await
}
