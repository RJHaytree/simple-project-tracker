//! Password resets (by emailed link into the app) and password changes. Both sign the user out
//! of other devices through `sessions`.

mod actions;

pub use actions::{change, reset, send_reset_link};
