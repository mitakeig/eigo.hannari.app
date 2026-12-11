use laravel::db::Transaction;

/// Step 12: the Saturday boss round and the student's own school-test questions.
///
/// - `rounds.mode` and `round_questions.slot` accept `boss`.
/// - `questions.source` tells the shared bank (`bank`) from a question the student typed in from a
///   school test (`school`). A school question belongs to exactly one student (`owner_user_id`) and
///   is shown to nobody else. The CHECK ties the two columns together.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE rounds DROP CONSTRAINT rounds_mode_check, \
         ADD CONSTRAINT rounds_mode_check CHECK (mode IN ('round', 'diagnostic', 'boss'))",
    )
    .statement()
    .await?;
    tx.query(
        "ALTER TABLE round_questions DROP CONSTRAINT round_questions_slot_check, \
         ADD CONSTRAINT round_questions_slot_check CHECK (slot IN ('weak', 'review', 'strong', 'filler', 'boss'))",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("questions", |table| {
            table.string("source").length(10).default("bank");
            table
                .foreign_id("owner_user_id")
                .nullable()
                .references("users")
                .cascade_on_delete();
        })
        .await?;
    tx.query(
        "ALTER TABLE questions \
         ADD CONSTRAINT questions_source_check CHECK (source IN ('bank', 'school')), \
         ADD CONSTRAINT questions_owner_check CHECK ((source = 'school') = (owner_user_id IS NOT NULL))",
    )
    .statement()
    .await?;
    tx.query("CREATE INDEX questions_owner_idx ON questions (owner_user_id, status) WHERE owner_user_id IS NOT NULL")
        .statement()
        .await?;
    Ok(())
}
