use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("devices", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.timestamp("last_used_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("access_tokens", |table| {
            table.id();
            table.foreign_id("device_id").constrained().cascade_on_delete();
            table.string("token").length(64).unique();
            table.timestamp("expires_at");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("refresh_tokens", |table| {
            table.id();
            table.foreign_id("device_id").constrained().cascade_on_delete();
            table.string("token").length(64).unique();
            table.timestamp("expires_at");
            table.timestamp("used_at").nullable();
            table.timestamps();
        })
        .await
}
