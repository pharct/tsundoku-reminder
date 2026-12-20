use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bookmarks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("url").length(2048);
            table.string("title").nullable();
            table.text("note").nullable();
            table.timestamp("read_at").nullable();
            table.timestamps();

            table.unique(["user_id", "url"]);
            table.index(["user_id", "read_at"]);
        })
        .await
}
