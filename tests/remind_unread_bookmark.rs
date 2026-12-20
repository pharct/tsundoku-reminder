use app::mail::BookmarkReminder;
use app::models::{Bookmark, User};
use app::workflows::RemindUnreadBookmark;
use laravel::mail;
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unread_bookmarks_are_brought_up_after_three_and_seven_days(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let bookmark = Bookmark::factory().create().await?;
    let owner = User::find_or_fail(bookmark.user_id).await?;

    let run = app
        .workflow(RemindUnreadBookmark {
            bookmark_id: bookmark.id,
        })
        .await;

    run.assert_sleeping();
    mail.assert_nothing_sent();

    app.travel(3.days());
    run.advance().await;

    mail.assert_sent_to::<BookmarkReminder>(&owner);
    mail.assert_sent_times::<BookmarkReminder>(1);
    run.assert_sleeping();

    app.travel(4.days());
    run.advance().await;

    mail.assert_sent_times::<BookmarkReminder>(2);
    run.assert_completed();

    Ok(())
}

#[laravel::test]
async fn reminders_stop_once_the_bookmark_is_read(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let mut bookmark = Bookmark::factory().create().await?;

    let run = app
        .workflow(RemindUnreadBookmark {
            bookmark_id: bookmark.id,
        })
        .await;

    update!(bookmark {
        read_at: laravel::now()
    })
    .await?;

    app.travel(3.days());
    run.advance().await;

    mail.assert_nothing_sent();
    run.assert_completed();
    run.assert_step_not_ran("remind on day 7");

    Ok(())
}

#[laravel::test]
async fn a_deleted_bookmark_ends_the_run_quietly(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let bookmark = Bookmark::factory().create().await?;

    let run = app
        .workflow(RemindUnreadBookmark {
            bookmark_id: bookmark.id,
        })
        .await;

    bookmark.delete().await?;

    app.travel(3.days());
    run.advance().await;

    mail.assert_nothing_sent();
    run.assert_completed();

    Ok(())
}
