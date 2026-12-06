//! Projects shared between an owner and invited members. Design: `docs/plans/projects-domain.md`.
//!
//! Phase 1 scaffold: create, list and view. Update, archive/restore, delete, members and
//! invitations follow the plan.

mod actions;
mod data;
mod models;

pub use actions::create;
pub use data::NewProject;
pub use models::{Project, ProjectMember, ProjectPolicy};
