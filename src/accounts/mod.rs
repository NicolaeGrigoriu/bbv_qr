mod create_user;
pub mod sessions;
mod user;

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

pub use user::{User, UserFactory};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
    });
}
