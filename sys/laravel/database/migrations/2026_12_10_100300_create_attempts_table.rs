use laravel::db::Transaction;

/// Every answer ever given. Mastery, streak and tower are computed from this table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("attempts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("question_id").constrained().restrict_on_delete();
            table.small_integer("chosen_index");
            table.boolean("is_correct");
            table.string("mode").length(20);
            table.timestamp("answered_at").use_current();
            table.integer("ms_taken").nullable();

            table.index(["user_id", "answered_at"]);
            table.index(["user_id", "question_id"]);
        })
        .await?;

    tx.query(
        "ALTER TABLE attempts \
         ADD CONSTRAINT attempts_chosen_index_check CHECK (chosen_index >= 0 AND chosen_index < 4), \
         ADD CONSTRAINT attempts_mode_check CHECK (mode IN ('diagnostic', 'round', 'review', 'boss'))",
    )
    .statement()
    .await?;

    Ok(())
}
