//! Identity operations, one per file, shared by every application layer (API, web, console).

mod authenticate_token;
mod issue_token;
mod register;
mod revoke_token;
mod verify_credentials;

pub use authenticate_token::authenticate_token;
pub use issue_token::issue_token;
pub use register::register;
pub use revoke_token::revoke_token;
pub use verify_credentials::verify_credentials;
