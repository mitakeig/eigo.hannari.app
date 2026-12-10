use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("topics", |table| {
            table.id();
            table.string("name").unique();
            table.integer("sort_order").default(0);
        })
        .await
}
