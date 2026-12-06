//! `/api/v1/projects`: the projects domain over HTTP. Sub-features (members, invitations, tasks) become sibling modules.

mod requests;
mod resources;

use laravel::http::Created;
use laravel::prelude::*;

use self::requests::StoreProject;
use self::resources::ProjectResource;
use crate::domain::identity::User;
use crate::domain::projects::{self, Project, ProjectPolicy};
use crate::http::api::resources::Data;

/// The user's active projects. Pagination (`links`/`meta`) arrives with the rest of Phase 1.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Data<Vec<ProjectResource>>>> {
    let projects = Project::active_for(&user).await?;

    Ok(Json(Data::new(projects.into_iter().map(Into::into).collect())))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreProject>,
) -> laravel::Result<Created<Data<ProjectResource>>> {
    let project = projects::create(&user, &form.into()).await?;

    Ok(Created(Data::new(project.into())))
}

pub async fn show(user: Authenticated<User>, project: Project) -> laravel::Result<Json<Data<ProjectResource>>> {
    user.authorize(ProjectPolicy::view, &project).await?;

    Ok(Json(Data::new(project.into())))
}
