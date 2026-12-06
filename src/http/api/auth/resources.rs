use laravel::time::Timestamp;
use serde::Serialize;

use crate::domain::identity::{Device, TokenPair, User};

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

/// A signed-in device, as shown in the user's device list.
#[derive(Serialize)]
pub struct DeviceResource {
    pub id: u64,
    pub name: String,
    pub last_used_at: Option<Timestamp>,
    pub signed_in_at: Timestamp,
    pub is_current: bool,
}

impl DeviceResource {
    pub fn new(device: Device, current_id: Option<u64>) -> Self {
        Self {
            is_current: current_id == Some(device.id),
            id: device.id,
            name: device.name,
            last_used_at: device.last_used_at,
            signed_in_at: device.created_at,
        }
    }
}

/// An OAuth 2.0-style token response, the shape mobile auth libraries expect.
#[derive(Serialize)]
pub struct TokenResource {
    pub token_type: &'static str,
    pub access_token: String,
    pub expires_in: u64,
    pub refresh_token: String,
    pub refresh_token_expires_in: u64,
}

impl From<TokenPair> for TokenResource {
    fn from(pair: TokenPair) -> Self {
        Self {
            token_type: "Bearer",
            access_token: pair.access_token,
            expires_in: pair.access_token_expires_in_secs,
            refresh_token: pair.refresh_token,
            refresh_token_expires_in: pair.refresh_token_expires_in_secs,
        }
    }
}

/// A signed-in user with their first token pair.
#[derive(Serialize)]
pub struct SignedIn {
    pub user: UserResource,
    #[serde(flatten)]
    pub tokens: TokenResource,
}

impl SignedIn {
    pub fn new(user: User, pair: TokenPair) -> Self {
        Self {
            user: user.into(),
            tokens: pair.into(),
        }
    }
}
