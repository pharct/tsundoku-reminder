use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Tag, User};

#[model]
pub struct Bookmark {
    pub id: u64,
    pub user_id: u64,
    pub url: String,
    pub title: Option<String>,
    pub note: Option<String>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
}

impl Bookmark {
    pub fn is_unread() -> Condition {
        Bookmark::read_at.is_null()
    }

    pub fn is_read() -> Condition {
        Bookmark::read_at.is_not_null()
    }

    pub fn label(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.url)
    }
}

pub struct BookmarkPolicy;

#[policy]
impl BookmarkPolicy {
    pub fn view(user: &User, bookmark: &Bookmark) -> Access {
        Self::owner_only(user, bookmark)
    }

    pub fn update(user: &User, bookmark: &Bookmark) -> Access {
        Self::owner_only(user, bookmark)
    }

    pub fn delete(user: &User, bookmark: &Bookmark) -> Access {
        Self::owner_only(user, bookmark)
    }
}

impl BookmarkPolicy {
    fn owner_only(user: &User, bookmark: &Bookmark) -> Access {
        if user.id == bookmark.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Bookmark)]
pub struct BookmarkFactory;

impl BookmarkFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Bookmark> {
        create!(Bookmark {
            user: User::factory(),
            url: format!("https://example.com/{}", fake.unique().slug()),
            title: fake.sentence(),
        })
    }

    pub fn read(self) -> Self {
        self.state(|bookmark, _| bookmark.read_at(laravel::now()))
    }
}
