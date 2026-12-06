use app::domain::identity::{User, actions};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn access_tokens_expired_past_the_retention_are_pruned(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    actions::issue_tokens(&user, "phone").await?;

    app.travel(26.hours());

    app.command("auth:prune-expired").await.assert_successful();

    app.assert_database_empty("access_tokens").await;
    app.assert_database_count("refresh_tokens", 1).await;

    Ok(())
}

#[laravel::test]
async fn recently_expired_access_tokens_are_kept(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    actions::issue_tokens(&user, "phone").await?;

    app.travel(1.hour());

    app.command("auth:prune-expired").await.assert_successful();

    app.assert_database_count("access_tokens", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_retention_can_be_changed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    actions::issue_tokens(&user, "phone").await?;

    app.travel(2.hours());

    app.command("auth:prune-expired --hours=1").await.assert_successful();

    app.assert_database_empty("access_tokens").await;

    Ok(())
}

#[laravel::test]
async fn signed_out_devices_are_pruned_after_the_retention(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pair = actions::issue_tokens(&user, "phone").await?;
    actions::sign_out(&pair.access_token).await?;

    app.travel(25.hours());

    app.command("auth:prune-expired").await.assert_successful();

    app.assert_database_empty("devices").await;

    Ok(())
}

#[laravel::test]
async fn signed_in_devices_are_kept(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    actions::issue_tokens(&user, "phone").await?;

    app.travel(25.hours());

    app.command("auth:prune-expired").await.assert_successful();

    app.assert_database_count("devices", 1).await;

    Ok(())
}

#[laravel::test]
async fn devices_whose_refresh_token_expired_are_pruned(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    actions::issue_tokens(&user, "phone").await?;

    app.travel(32.days());

    app.command("auth:prune-expired").await.assert_successful();

    app.assert_database_empty("refresh_tokens").await;
    app.assert_database_empty("devices").await;

    Ok(())
}

#[laravel::test]
async fn pruning_reports_what_it_removed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    actions::issue_tokens(&user, "phone").await?;

    app.travel(26.hours());

    app.command("auth:prune-expired")
        .await
        .assert_successful()
        .assert_error_output_contains("Pruned 1 access tokens, 0 refresh tokens and 0 devices.");

    Ok(())
}
