use app::models::{Bookmark, User};
use app::workflows::RemindUnreadBookmark;
use laravel::testing::prelude::*;
use laravel::workflow;

#[laravel::test]
async fn users_can_mark_a_bookmark_as_read_and_unread(app: Application) -> laravel::Result<()> {
    let bookmark = Bookmark::factory().create().await?;
    let owner = User::find_or_fail(bookmark.user_id).await?;
    let url = format!("/bookmarks/{}/read", bookmark.id);
    let workflows = workflow::fake();

    app.post(&url)
        .acting_as(&owner)
        .from("/bookmarks")
        .await
        .assert_redirect_back();
    assert!(Bookmark::find_or_fail(bookmark.id).await?.read_at.is_some());

    app.delete(&url)
        .acting_as(&owner)
        .from("/bookmarks")
        .await
        .assert_redirect_back();
    assert!(Bookmark::find_or_fail(bookmark.id).await?.read_at.is_none());
    workflows.assert_started_where::<RemindUnreadBookmark>(|run| run.bookmark_id == bookmark.id);

    Ok(())
}

#[laravel::test]
async fn another_users_bookmark_cannot_be_marked_as_read(app: Application) -> laravel::Result<()> {
    let bookmark = Bookmark::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.post(format!("/bookmarks/{}/read", bookmark.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert!(Bookmark::find_or_fail(bookmark.id).await?.read_at.is_none());

    Ok(())
}
