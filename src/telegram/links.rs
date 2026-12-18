use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;
use laravel::prelude::*;

use crate::accounts::User;
use crate::config::services::TelegramBot;
use crate::telegram::link_token;

pub async fn store(Authenticated(user): Authenticated<User>, inertia: Inertia) -> laravel::Result<HttpResponse> {
    let config = laravel::config();
    let Some(username) = config.section::<TelegramBot>().username() else {
        return Ok(inertia.flash("toast", "The Telegram bot isn't configured.").back());
    };

    let token = link_token::issue(&user).await?;

    Ok(inertia.location(format!("https://t.me/{username}?start={token}")))
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>, inertia: Inertia) -> laravel::Result<HttpResponse> {
    update!(user {
        telegram_chat_id: None::<i64>
    })
    .await?;

    Ok(inertia.flash("toast", "Telegram disconnected.").back())
}
