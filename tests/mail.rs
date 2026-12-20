use app::mail::{BookmarkReminder, WeeklyDigest};
use app::models::{Bookmark, User};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_reminder_names_the_bookmark_and_links_to_it(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bookmark = Bookmark::factory()
        .for_(Bookmark::user, &user)
        .state(|bookmark, _| bookmark.title("Laravel for Rust").note("週末に読む"))
        .create()
        .await?;

    let email = mail::render(BookmarkReminder::new(user.clone(), bookmark.clone())?)?;
    let html = email.html().unwrap();
    let text = email.text().unwrap();

    assert_eq!(email.subject(), "まだ読んでいません: Laravel for Rust");
    assert!(html.contains(&bookmark.url));
    assert!(html.contains("週末に読む"));
    assert!(text.contains(&format!("/bookmarks/{}", bookmark.id)));
    assert!(text.contains(&user.name));

    Ok(())
}

#[laravel::test]
async fn the_reminder_is_addressed_to_the_user(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bookmark = Bookmark::factory().for_(Bookmark::user, &user).create().await?;
    let mail = mail::fake();

    mail::queue(BookmarkReminder::new(user.clone(), bookmark)?).await?;

    mail.assert_queued_to::<BookmarkReminder>(&user);

    Ok(())
}

#[laravel::test]
async fn the_digest_lists_every_unread_bookmark(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bookmarks = Bookmark::factory()
        .count(2)
        .for_(Bookmark::user, &user)
        .create()
        .await?;

    let email = mail::render(WeeklyDigest::new(user, bookmarks.clone())?)?;
    let html = email.html().unwrap();

    assert_eq!(email.subject(), "今週の積読ダイジェスト（未読2件）");

    for bookmark in &bookmarks {
        assert!(html.contains(&bookmark.url));
    }

    Ok(())
}
