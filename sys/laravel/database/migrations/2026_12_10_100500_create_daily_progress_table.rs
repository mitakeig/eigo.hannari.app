use laravel::db::Transaction;

/// One row per user and Asia/Tokyo calendar day. (`id` + UNIQUE instead of a composite
/// primary key, because models use a single key column.)
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("daily_progress", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.date("date");
            table.integer("rounds_done").default(0);
            table.integer("questions_done").default(0);
            table.integer("correct_count").default(0);

            table.unique(["user_id", "date"]);
        })
        .await
}
