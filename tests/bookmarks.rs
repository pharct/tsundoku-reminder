use app::http::handlers::bookmarks;
use app::jobs::FetchBookmarkTitle;
use app::models::{Bookmark, Tag, User};
use app::workflows::RemindUnreadBookmark;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::workflow;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/bookmarks").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_list_shows_only_the_users_unread_bookmarks_by_default(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let unread = Bookmark::factory().for_(Bookmark::user, &user).create().await?;
    Bookmark::factory().read().for_(Bookmark::user, &user).create().await?;
    Bookmark::factory().create().await?;

    app.get("/bookmarks")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Bookmarks/Index")
        .equals("filters.status", "unread")
        .has_count("bookmarks", 1)
        .equals("bookmarks.0.id", unread.id)
        .has("bookmarks.0.tags");

    Ok(())
}

#[laravel::test]
async fn the_list_can_be_filtered_by_status_and_tag(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rust = Tag::factory().for_(Tag::user, &user).create().await?;
    let tagged = Bookmark::factory()
        .read()
        .for_(Bookmark::user, &user)
        .has(Bookmark::tags, &rust)
        .create()
        .await?;
    Bookmark::factory().for_(Bookmark::user, &user).create().await?;

    app.get("/bookmarks?status=all")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("bookmarks", 2)
        .has_count("tags", 1);

    app.get(format!("/bookmarks?status=all&tag={}", rust.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("bookmarks", 1)
        .equals("bookmarks.0.id", tagged.id);

    app.get("/bookmarks?status=bogus")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filters.status", "unread");

    Ok(())
}

#[laravel::test]
async fn users_can_save_a_bookmark_with_tags(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();
    let workflows = workflow::fake();

    app.post("/bookmarks")
        .acting_as(&user)
        .form([
            ("url", "https://laravel.com/rust"),
            ("note", "あとで読む"),
            ("tags", "rust, laravel、rust"),
        ])
        .await
        .assert_redirect_to_route(bookmarks::index, ());

    let bookmark = Bookmark::query()
        .with(Bookmark::tags)
        .filter(Bookmark::url.eq("https://laravel.com/rust"))
        .first_or_fail()
        .await?;

    assert_eq!(bookmark.user_id, user.id);
    assert_eq!(bookmark.note.as_deref(), Some("あとで読む"));
    assert!(bookmark.read_at.is_none());

    let mut names: Vec<&str> = bookmark.tags.iter().map(|tag| tag.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["laravel", "rust"]);

    queue.assert_pushed_where::<FetchBookmarkTitle>(|job| job.bookmark.id == bookmark.id);
    workflows.assert_started_where::<RemindUnreadBookmark>(|run| run.bookmark_id == bookmark.id);

    Ok(())
}

#[laravel::test]
async fn a_bookmark_needs_a_url_the_user_has_not_saved_yet(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let _workflows = workflow::fake();
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let saved = Bookmark::factory().for_(Bookmark::user, &user).create().await?;
    let others = Bookmark::factory().for_(Bookmark::user, &other).create().await?;

    app.post("/bookmarks")
        .acting_as(&user)
        .form([("url", "not-a-url")])
        .await
        .assert_invalid(&["url"]);

    app.post("/bookmarks")
        .acting_as(&user)
        .form([("url", saved.url.as_str())])
        .await
        .assert_invalid(&["url"]);

    app.post("/bookmarks")
        .acting_as(&user)
        .form([("url", others.url.as_str())])
        .await
        .assert_valid(&["url"]);

    Ok(())
}

#[laravel::test]
async fn users_can_view_their_bookmark(app: Application) -> laravel::Result<()> {
    let bookmark = Bookmark::factory().create().await?;
    let owner = User::find_or_fail(bookmark.user_id).await?;

    app.get(format!("/bookmarks/{}", bookmark.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Bookmarks/Show")
        .equals("bookmark.id", bookmark.id)
        .has("bookmark.tags");

    Ok(())
}

#[laravel::test]
async fn another_users_bookmark_is_not_found(app: Application) -> laravel::Result<()> {
    let bookmark = Bookmark::factory().create().await?;
    let stranger = User::factory().create().await?;
    let url = format!("/bookmarks/{}", bookmark.id);

    app.get(&url).acting_as(&stranger).await.assert_not_found();
    app.patch(&url)
        .acting_as(&stranger)
        .form([("note", "hijacked")])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&stranger).await.assert_not_found();

    app.assert_model_exists(&bookmark).await;

    Ok(())
}

#[laravel::test]
async fn updating_changes_only_the_fields_that_were_sent(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bookmark = Bookmark::factory()
        .for_(Bookmark::user, &user)
        .state(|bookmark, _| bookmark.title("Original title").note("Original note"))
        .has(Bookmark::tags, Tag::factory().for_(Tag::user, &user))
        .create()
        .await?;

    app.patch(format!("/bookmarks/{}", bookmark.id))
        .acting_as(&user)
        .json(json!({ "note": "Updated note" }))
        .await
        .assert_redirect_to_route(bookmarks::show, &bookmark);

    let updated = Bookmark::query().with(Bookmark::tags).find_or_fail(bookmark.id).await?;

    assert_eq!(updated.title.as_deref(), Some("Original title"));
    assert_eq!(updated.note.as_deref(), Some("Updated note"));
    assert_eq!(updated.tags.len(), 1);

    app.patch(format!("/bookmarks/{}", bookmark.id))
        .acting_as(&user)
        .json(json!({ "note": null, "tags": "" }))
        .await
        .assert_redirect();

    let cleared = Bookmark::query().with(Bookmark::tags).find_or_fail(bookmark.id).await?;

    assert_eq!(cleared.title.as_deref(), Some("Original title"));
    assert!(cleared.note.is_none());
    assert!(cleared.tags.is_empty());

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_bookmark(app: Application) -> laravel::Result<()> {
    let bookmark = Bookmark::factory().create().await?;
    let owner = User::find_or_fail(bookmark.user_id).await?;

    app.delete(format!("/bookmarks/{}", bookmark.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to_route(bookmarks::index, ());

    app.assert_model_missing(&bookmark).await;

    Ok(())
}
