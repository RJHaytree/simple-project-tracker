use laravel::hash::{self, Password};

use crate::domain::identity::accounts::User;

/// Returns the user only when the email exists and the password matches its hash.
pub async fn verify_credentials(email: &str, password: &Password) -> laravel::Result<Option<User>> {
    let Some(user) = User::first_where(User::email.eq(email)).await? else {
        return Ok(None);
    };

    Ok(hash::check(password, &user.password).await.then_some(user))
}
