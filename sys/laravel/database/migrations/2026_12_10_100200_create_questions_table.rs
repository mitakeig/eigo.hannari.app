use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("questions", |table| {
            table.id();
            table.foreign_id("topic_id").constrained().restrict_on_delete();
            table.string("level");
            table.string("theme").nullable();
            table.text("stem");
            table.jsonb("options");
            table.small_integer("answer_index");
            table.text("explanation");
            table.text("source_url").nullable();
            table.string("status").length(20).default("draft");
            table.string("batch").nullable();
            table.string("external_id").nullable();
            table.timestamp("created_at").use_current();

            table.index(["topic_id", "status"]);
            // The same JSON file imported twice must not create duplicates.
            table.unique(["batch", "external_id"]);
        })
        .await?;

    // Exactly 4 options; the answer index points inside them; status is one of three values.
    tx.query(
        "ALTER TABLE questions \
         ADD CONSTRAINT questions_options_check CHECK (jsonb_typeof(options) = 'array' AND jsonb_array_length(options) = 4), \
         ADD CONSTRAINT questions_answer_index_check CHECK (answer_index >= 0 AND answer_index < 4), \
         ADD CONSTRAINT questions_status_check CHECK (status IN ('draft', 'approved', 'retired'))",
    )
    .statement()
    .await?;

    Ok(())
}
