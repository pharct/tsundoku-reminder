use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Sometimes};
use serde::{Deserialize, Serialize};

use crate::actions;
use crate::jobs::FetchBookmarkTitle;
use crate::models::{Bookmark, BookmarkPolicy, Tag, User};
use crate::workflows::{REMIND_ON_DAYS, RemindUnreadBookmark};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Unread,
    Read,
    All,
}

#[laravel::query]
#[derive(Serialize)]
pub struct BookmarkFilters {
    #[default]
    status: Status,
    tag: Option<u64>,
}

#[laravel::input(fills = Bookmark)]
#[validate(authenticated, rules = Self::rules)]
pub struct NewBookmark {
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[validate(max_length(1000))]
    pub note: Option<String>,
    #[fill(skip)]
    #[validate(max_length(255))]
    pub tags: Option<String>,
}

impl NewBookmark {
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user: User = request.user().await?.or_abort(401)?;

        Ok(rules.field(
            "url",
            [Rule::unique(Bookmark::url).filter(Bookmark::user_id.eq(user.id))],
        ))
    }
}

#[laravel::input(fills = Bookmark)]
#[validate(authorize(BookmarkPolicy::update, route))]
pub struct EditBookmark {
    #[validate(max_length(255))]
    pub title: Sometimes<Option<String>>,
    #[validate(max_length(1000))]
    pub note: Sometimes<Option<String>>,
    #[fill(skip)]
    #[validate(max_length(255))]
    pub tags: Sometimes<Option<String>>,
}

#[laravel::auth::page(home)]
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<BookmarkFilters>,
) -> laravel::Result<Page> {
    let bookmarks = user
        .bookmarks()
        .when(filters.status == Status::Unread, |query| {
            query.filter(Bookmark::is_unread())
        })
        .when(filters.status == Status::Read, |query| {
            query.filter(Bookmark::is_read())
        })
        .when_some(filters.tag, |query, tag| {
            query.has_where(Bookmark::tags, Tag::id.eq(tag))
        })
        .with(Bookmark::tags)
        .latest(Bookmark::created_at)
        .order_by(Bookmark::id.desc())
        .get()
        .await?;

    let tags = user.tags().has(Tag::bookmarks).order_by(Tag::name).get().await?;

    Ok(inertia::render("Bookmarks/Index", props! { bookmarks, tags, filters }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewBookmark>,
) -> laravel::Result<Redirect> {
    let bookmark = create!(Bookmark { user: &user, ..&input }).await?;

    actions::tags::sync(&user, &bookmark, input.tags.as_deref().unwrap_or_default()).await?;

    FetchBookmarkTitle {
        bookmark: bookmark.clone(),
    }
    .dispatch()
    .await?;
    RemindUnreadBookmark::start_for(&bookmark).await?;

    inertia::flash("toast", "保存しました。")?;

    Ok(redirect!(index))
}

pub async fn show(user: Authenticated<User>, mut bookmark: Bookmark) -> laravel::Result<Page> {
    user.authorize(BookmarkPolicy::view, &bookmark).await?;

    bookmark.load(Bookmark::tags).await?;

    let remind_on_days = REMIND_ON_DAYS;

    Ok(inertia::render("Bookmarks/Show", props! { bookmark, remind_on_days }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut bookmark: Bookmark,
    Valid(input): Valid<EditBookmark>,
) -> laravel::Result<Redirect> {
    update!(bookmark { ..&input }).await?;

    if let Some(tags) = input.tags.present() {
        actions::tags::sync(&user, &bookmark, tags.as_deref().unwrap_or_default()).await?;
    }

    inertia::flash("toast", "更新しました。")?;

    Ok(redirect!(show, &bookmark))
}

pub async fn destroy(user: Authenticated<User>, bookmark: Bookmark) -> laravel::Result<Redirect> {
    user.authorize(BookmarkPolicy::delete, &bookmark).await?;

    bookmark.delete().await?;

    inertia::flash("toast", "削除しました。")?;

    Ok(redirect!(index))
}
