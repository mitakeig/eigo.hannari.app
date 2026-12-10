use laravel::db::Transaction;

/// Rounds keep their question list on the server, so a reload returns to the same questions and
/// an answer is accepted only for a question that is in the student's own round.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rounds", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("mode").length(20);
            table.timestamp("started_at").use_current();
            table.timestamp("completed_at").nullable();

            table.index(["user_id", "completed_at"]);
        })
        .await?;
    tx.query("ALTER TABLE rounds ADD CONSTRAINT rounds_mode_check CHECK (mode IN ('round', 'diagnostic'))")
        .statement()
        .await?;

    // At most one unfinished round per student and kind: starting again resumes it.
    tx.query("CREATE UNIQUE INDEX rounds_open_unique ON rounds (user_id, mode) WHERE completed_at IS NULL")
        .statement()
        .await?;

    tx.schema()
        .create("round_questions", |table| {
            table.id();
            table.foreign_id("round_id").constrained().cascade_on_delete();
            table.foreign_id("question_id").constrained().restrict_on_delete();
            table.small_integer("position");
            table.string("slot").length(10);

            table.unique(["round_id", "question_id"]);
        })
        .await?;
    tx.query(
        "ALTER TABLE round_questions ADD CONSTRAINT round_questions_slot_check \
         CHECK (slot IN ('weak', 'review', 'strong', 'filler'))",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("attempts", |table| {
            table.foreign_id("round_id").nullable().constrained().cascade_on_delete();
        })
        .await?;
    // One answer per question in a round: a double submit cannot be recorded twice.
    tx.query("CREATE UNIQUE INDEX attempts_round_question_unique ON attempts (round_id, question_id)")
        .statement()
        .await?;

    Ok(())
}
