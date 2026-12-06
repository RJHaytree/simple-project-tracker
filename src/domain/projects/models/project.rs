use laravel::auth::{Access, policy};
use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use super::ProjectMember;
use crate::domain::identity::User;

/// A project, owned by one user and shared with its members.
#[model]
pub struct Project {
    pub id: u64,
    pub owner_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub members: HasMany<ProjectMember>,
}

impl Project {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }

    /// Active (not archived) projects `user` belongs to, newest first.
    pub async fn active_for(user: &User) -> laravel::Result<Vec<Self>> {
        Self::query()
            .has_where(Self::members, ProjectMember::user_id.eq(user.id))
            .filter(Self::archived_at.is_null())
            .latest(Self::created_at)
            .get()
            .await
    }

    pub async fn has_member(&self, user: &User) -> laravel::Result<bool> {
        ProjectMember::query()
            .filter(ProjectMember::project_id.eq(self.id))
            .filter(ProjectMember::user_id.eq(user.id))
            .exists()
            .await
    }
}

pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    /// Members may view a project. Everyone else is told it doesn't exist.
    pub async fn view(user: &User, project: &Project) -> laravel::Result<Access> {
        if project.has_member(user).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }

    /// Only the owner may edit, archive or delete. Members get 403, non-members 404.
    pub async fn manage(user: &User, project: &Project) -> laravel::Result<Access> {
        if project.owner_id == user.id {
            Ok(Access::allow())
        } else if project.has_member(user).await? {
            Ok(Access::deny("Only the project owner can do that."))
        } else {
            Ok(Access::deny_as_not_found())
        }
    }
}
