pub mod api;
pub mod bot;
pub mod link_token;
pub mod links;
mod poll;

use laravel::auth::Authenticate;
use laravel::prelude::*;

pub use link_token::TelegramLinkToken;

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.post("/telegram/link", links::store);
        route.delete("/telegram/link", links::destroy);
    });
}
