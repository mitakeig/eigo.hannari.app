use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            table.small_integer("daily_goal_rounds").default(3);
            table.time("reminder_time").nullable();
            table.date("exam_date").nullable();
            table.string("target_level").default("Eiken Pre-2");
        })
        .await?;

    tx.query("ALTER TABLE settings ADD CONSTRAINT settings_daily_goal_check CHECK (daily_goal_rounds IN (3, 5, 10))")
        .statement()
        .await?;

    Ok(())
}
