use laravel::time::Timestamp;
use serde::Serialize;

use crate::domain::projects::Project;

#[derive(Serialize)]
pub struct ProjectResource {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub owner_id: u64,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl From<Project> for ProjectResource {
    fn from(project: Project) -> Self {
        Self {
            id: project.id,
            name: project.name,
            description: project.description,
            owner_id: project.owner_id,
            archived_at: project.archived_at,
            created_at: project.created_at,
        }
    }
}
