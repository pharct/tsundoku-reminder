use app::jobs::SendWeeklyDigest;
use app::mail::WeeklyDigest;
use app::models::{Bookmark, User};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_digest_goes_only_to_users_with_unread_bookmarks(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let behind = User::factory().create().await?;
    let caught_up = User::factory().create().await?;
    User::factory().create().await?;

    Bookmark::factory()
        .count(2)
        .for_(Bookmark::user, &behind)
        .create()
        .await?;
    Bookmark::factory()
        .read()
        .for_(Bookmark::user, &behind)
        .create()
        .await?;
    Bookmark::factory()
        .read()
        .for_(Bookmark::user, &caught_up)
        .create()
        .await?;

    app.job(SendWeeklyDigest).await.assert_succeeded();

    mail.assert_queued_times::<WeeklyDigest>(1);
    mail.assert_queued_where::<WeeklyDigest>(|queued| queued.has_to(&behind.email) && queued.mailable().count == 2);

    Ok(())
}
