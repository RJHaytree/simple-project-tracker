use laravel::hash::Password;

/// The details needed to create a user account.
pub struct NewUser {
    pub name: String,
    pub email: String,
    pub password: Password,
}

/// A freshly issued access/refresh pair. The plain-text tokens are only ever available here.
pub struct TokenPair {
    pub access_token: String,
    pub access_token_expires_in_secs: u64,
    pub refresh_token: String,
    pub refresh_token_expires_in_secs: u64,
}
