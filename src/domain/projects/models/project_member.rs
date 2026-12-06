use laravel::model::model;
use laravel::time::Timestamp;

/// A user's place in a project. Exactly one member per project is the owner.
#[model]
pub struct ProjectMember {
    pub id: u64,
    pub project_id: u64,
    pub user_id: u64,
    pub role: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The roles a member can have, as stored in `project_members.role`.
pub struct Role;

impl Role {
    pub const OWNER: &'static str = "owner";
}
