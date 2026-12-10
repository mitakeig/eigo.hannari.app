use laravel::db::Transaction;

/// The student and the admin sign in with a short login name, not an email address, so no real
/// email address has to be stored. `users.email` stays (the framework's table has it) but becomes
/// optional. `login_name` is NOT NULL: this runs before any account exists (accounts are created
/// afterwards with `user:create`).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("login_name").length(50).unique();
            table.string("email").nullable().change();
        })
        .await
}
