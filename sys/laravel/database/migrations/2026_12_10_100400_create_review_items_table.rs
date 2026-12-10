use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("review_items", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("question_id").constrained().restrict_on_delete();
            table.small_integer("step");
            table.timestamp("due_at");
            table.timestamp("graduated_at").nullable();

            table.index(["user_id", "due_at"]);
        })
        .await?;

    tx.query("ALTER TABLE review_items ADD CONSTRAINT review_items_step_check CHECK (step BETWEEN 1 AND 4)")
        .statement()
        .await?;
    // One open (not graduated) review item per user and question.
    tx.query(
        "CREATE UNIQUE INDEX review_items_open_unique ON review_items (user_id, question_id) \
         WHERE graduated_at IS NULL",
    )
    .statement()
    .await?;

    Ok(())
}
