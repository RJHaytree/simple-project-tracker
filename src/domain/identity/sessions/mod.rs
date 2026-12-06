//! Signed-in devices. Each device holds a short-lived access token and a single-use, rotating
//! refresh token. Token storage (hashing, the token models) is private to this module.

mod actions;
mod data;
mod errors;
mod models;
mod secret;

pub use actions::{authenticate, prune_expired, refresh, revoke_device, revoke_other_devices, sign_out, start};
pub use data::{PruneReport, TokenPair};
pub use errors::InvalidRefreshToken;
pub use models::{Device, DevicePolicy};
