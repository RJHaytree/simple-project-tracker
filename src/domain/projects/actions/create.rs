use laravel::db;
use laravel::model::create;

use crate::domain::identity::User;
use crate::domain::projects::NewProject;
use crate::domain::projects::models::{Project, ProjectMember, Role};

/// Creates a project owned by `owner`, who becomes its first member.
pub async fn create(owner: &User, new_project: &NewProject) -> laravel::Result<Project> {
    db::transaction(async |_| {
        let project = create!(Project {
            owner_id: owner.id,
            name: &new_project.name,
            description: new_project.description.as_deref(),
        })
        .await?;

        create!(ProjectMember {
            project_id: project.id,
            user_id: owner.id,
            role: Role::OWNER,
        })
        .await?;

        Ok(project)
    })
    .await
}
