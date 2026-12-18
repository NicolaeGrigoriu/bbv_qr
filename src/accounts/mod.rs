mod commands;
pub mod invitation;
pub mod invitations;
pub mod passwords;
pub mod sessions;
mod user;

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

pub use invitation::Invitation;
pub use user::{User, UserFactory};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/invitations/{token}", invitations::show);
        route.put("/invitations/{token}", invitations::update);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/account/password", passwords::edit);
        route.put("/account/password", passwords::update);
    });
}
