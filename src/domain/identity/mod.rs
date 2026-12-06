//! Who users are and how they prove it, as four sub-domains:
//!
//! - [`accounts`]: users, registration, and credential checks
//! - [`sessions`]: signed-in devices and their access/refresh tokens
//! - [`passwords`]: password resets and changes
//! - [`verification`]: email verification
//!
//! Each sub-domain exposes only what other code may use from its `mod.rs`.

pub mod accounts;
mod app_links;
pub mod passwords;
pub mod sessions;
pub mod verification;

pub use accounts::User;
