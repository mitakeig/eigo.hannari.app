use laravel::db::Transaction;

/// Step 16: email sign-in codes (2FA).
///
/// - `users.two_factor_enabled`: set only from the server CLI (`user:two-factor`).
/// - `users.email` was created UNIQUE by the framework's first migration. The student may use a
///   parent's address, so the constraint is dropped (the CLI still warns about a duplicate).
/// - `login_challenges`: one row per code sent. Only an HMAC of the code is stored.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("two_factor_enabled").default(false);
        })
        .await?;

    tx.query("ALTER TABLE users DROP CONSTRAINT IF EXISTS users_email_unique")
        .statement()
        .await?;

    tx.schema()
        .create("login_challenges", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("code_hash").length(64);
            table.timestamp("expires_at");
            table.small_integer("attempts").default(0);
            table.timestamp("consumed_at").nullable();
            table.timestamps();

            table.index(["user_id", "created_at"]);
        })
        .await
}
