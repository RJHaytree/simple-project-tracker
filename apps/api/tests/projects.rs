use app::domain::identity::{User, sessions};
use app::domain::projects::{self, NewProject};
use laravel::testing::prelude::*;

fn new_project(name: &str) -> NewProject {
    NewProject {
        name: name.into(),
        description: None,
    }
}

#[laravel::test]
async fn creating_a_project_makes_the_user_its_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;

    app.post("/api/v1/projects")
        .token(&phone.access_token)
        .json(json!({ "name": "Launch", "description": "Q1 launch" }))
        .await
        .assert_created()
        .assert_json(json!({ "data": { "name": "Launch", "description": "Q1 launch", "owner_id": user.id } }));

    app.assert_database_has("project_members", json!({ "user_id": user.id, "role": "owner" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_project_needs_a_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;

    app.post("/api/v1/projects")
        .token(&phone.access_token)
        .json(json!({ "name": "" }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn listing_shows_only_the_users_projects(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;
    projects::create(&user, &new_project("Mine")).await?;
    projects::create(&stranger, &new_project("Theirs")).await?;

    app.get("/api/v1/projects")
        .token(&phone.access_token)
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.name", "Mine");

    Ok(())
}

#[laravel::test]
async fn a_member_can_view_a_project(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;
    let project = projects::create(&user, &new_project("Mine")).await?;

    app.get(format!("/api/v1/projects/{}", project.id))
        .token(&phone.access_token)
        .await
        .assert_ok()
        .assert_json_path("data.name", "Mine");

    Ok(())
}

#[laravel::test]
async fn a_non_member_gets_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let phone = sessions::start(&user, "phone").await?;
    let theirs = projects::create(&stranger, &new_project("Theirs")).await?;

    app.get(format!("/api/v1/projects/{}", theirs.id))
        .token(&phone.access_token)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn projects_require_a_verified_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let phone = sessions::start(&user, "phone").await?;

    app.get("/api/v1/projects")
        .token(&phone.access_token)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn projects_require_a_token(app: Application) {
    app.get("/api/v1/projects").await.assert_unauthorized();
}
