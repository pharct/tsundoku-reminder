use app::jobs::FetchBookmarkTitle;
use app::models::Bookmark;
use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_page_title_becomes_the_bookmark_title(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "example.com/*",
        "<html><head><title> Laravel for Rust &amp; friends </title></head></html>",
    );
    let bookmark = Bookmark::factory()
        .state(|bookmark, _| bookmark.title(None::<String>))
        .create()
        .await?;

    app.job(FetchBookmarkTitle {
        bookmark: bookmark.clone(),
    })
    .await
    .assert_succeeded();

    http.assert_sent_count(1);
    assert_eq!(
        Bookmark::find_or_fail(bookmark.id).await?.title.as_deref(),
        Some("Laravel for Rust & friends"),
    );

    Ok(())
}

#[laravel::test]
async fn a_title_the_user_already_set_is_kept(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("*", "<title>From the page</title>");
    let bookmark = Bookmark::factory()
        .state(|bookmark, _| bookmark.title("Mine"))
        .create()
        .await?;

    app.job(FetchBookmarkTitle {
        bookmark: bookmark.clone(),
    })
    .await
    .assert_succeeded();

    http.assert_nothing_sent();
    assert_eq!(
        Bookmark::find_or_fail(bookmark.id).await?.title.as_deref(),
        Some("Mine")
    );

    Ok(())
}

#[laravel::test]
async fn urls_inside_our_own_network_are_never_requested(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("*", "<title>Internal admin</title>");
    let bookmark = Bookmark::factory()
        .state(|bookmark, _| {
            bookmark
                .url("http://169.254.169.254/latest/meta-data/")
                .title(None::<String>)
        })
        .create()
        .await?;

    app.job(FetchBookmarkTitle {
        bookmark: bookmark.clone(),
    })
    .await
    .assert_succeeded();

    http.assert_nothing_sent();
    assert_eq!(Bookmark::find_or_fail(bookmark.id).await?.title, None);

    Ok(())
}

#[laravel::test]
async fn a_failing_page_fails_the_attempt_so_the_worker_retries(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 503);
    let bookmark = Bookmark::factory()
        .state(|bookmark, _| bookmark.title(None::<String>))
        .create()
        .await?;

    app.job(FetchBookmarkTitle { bookmark }).await.assert_failed();

    Ok(())
}
