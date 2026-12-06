//! Users, registration, and credential checks.

mod actions;
mod data;
mod models;

pub use actions::{register, verify_credentials};
pub use data::NewUser;
pub use models::{User, UserFactory};
