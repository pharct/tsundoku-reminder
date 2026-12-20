use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{bookmarks, read_bookmarks, registration, session, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registration::create);
        route.post("/register", registration::store);
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", session::destroy);

        resource!(bookmarks).except([Action::Create, Action::Edit]);
        route.post("/bookmarks/{bookmark}/read", read_bookmarks::store);
        route.delete("/bookmarks/{bookmark}/read", read_bookmarks::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
