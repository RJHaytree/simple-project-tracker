//! Identity operations, one per file, shared by every application layer (API, web, console).

mod authenticate_access_token;
mod change_password;
mod issue_tokens;
mod prune_expired_tokens;
mod refresh_tokens;
mod register;
mod reset_password;
mod revoke_device;
mod revoke_other_devices;
mod send_password_reset_link;
mod sign_out;
mod verify_credentials;

pub use authenticate_access_token::authenticate_access_token;
pub use change_password::change_password;
pub use issue_tokens::issue_tokens;
pub use prune_expired_tokens::prune_expired_tokens;
pub use refresh_tokens::refresh_tokens;
pub use register::register;
pub use reset_password::reset_password;
pub use revoke_device::revoke_device;
pub use revoke_other_devices::revoke_other_devices;
pub use send_password_reset_link::send_password_reset_link;
pub use sign_out::sign_out;
pub use verify_credentials::verify_credentials;
