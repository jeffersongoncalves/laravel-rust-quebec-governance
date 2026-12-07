use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("quebec_processing_activities", |table| {
            table.id();
            table.string("name");
            table.text("purpose");
            table.json("persons").nullable();
            table.json("data_categories").nullable();
            // Privacy models processed by this activity: their declared columns join the export.
            table.json("models").nullable();
            table.json("recipients").nullable();
            table.json("outside_quebec").nullable();
            table.string("retention").nullable();
            table.text("security_measures").nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await
}
