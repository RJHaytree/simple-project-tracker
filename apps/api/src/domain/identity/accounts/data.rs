use laravel::hash::Password;

/// The details needed to create a user account.
pub struct NewUser {
    pub name: String,
    pub email: String,
    pub password: Password,
}
