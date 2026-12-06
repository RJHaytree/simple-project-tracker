//! Email verification by emailed link into the app, using the framework's `EmailVerification`.

mod actions;

pub use actions::{send_email, verify};
