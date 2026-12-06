use crate::domain::identity::PersonalAccessToken;

pub async fn revoke_token(plain: &str) -> laravel::Result<()> {
    if let Some(token) = PersonalAccessToken::find_by_plain(plain).await? {
        token.delete().await?;
    }

    Ok(())
}
