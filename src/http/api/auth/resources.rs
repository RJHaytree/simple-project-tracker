//! Response shapes shared by the auth features.

use laravel::time::Timestamp;
use serde::Serialize;

use crate::domain::identity::User;

/// The public JSON shape of a user. Add fields here deliberately; the model is never serialized directly.
#[derive(Serialize)]
pub struct UserResource {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
}

impl From<User> for UserResource {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            email_verified_at: user.email_verified_at,
        }
    }
}

/// A plain confirmation, in the same `{ "message": … }` shape as the framework's error responses.
#[derive(Serialize)]
pub struct MessageResource {
    pub message: &'static str,
}
