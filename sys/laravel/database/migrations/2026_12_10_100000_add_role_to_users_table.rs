use laravel::db::Transaction;

/// `users.role` = `student | admin`. Only two accounts exist (created by the CLI).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").length(20).default("student");
        })
        .await?;

    tx.query("ALTER TABLE users ADD CONSTRAINT users_role_check CHECK (role IN ('student', 'admin'))")
        .statement()
        .await?;

    Ok(())
}
