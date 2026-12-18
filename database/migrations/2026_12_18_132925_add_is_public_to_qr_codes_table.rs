use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("qr_codes", |table| {
            table.boolean("is_public").default(false);
        })
        .await
}
