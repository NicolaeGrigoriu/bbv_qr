use laravel::model::{BelongsTo, create, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::accounts::User;

/// A one-time code that connects a Telegram chat to a user; only its SHA-256 hash is stored...
#[model]
pub struct TelegramLinkToken {
    pub id: u64,
    pub user_id: u64,
    pub token: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub async fn issue(user: &User) -> laravel::Result<String> {
    TelegramLinkToken::query()
        .filter(TelegramLinkToken::user_id.eq(user.id))
        .delete()
        .await?;

    let token = laravel::str::random(32);

    create!(TelegramLinkToken {
        user,
        token: digest(&token),
        expires_at: laravel::now() + 15.minutes(),
    })
    .await?;

    Ok(token)
}

pub async fn redeem(token: &str) -> laravel::Result<Option<User>> {
    let link = TelegramLinkToken::query()
        .filter(TelegramLinkToken::token.eq(digest(token)) & TelegramLinkToken::expires_at.gt(laravel::now()))
        .first()
        .await?;

    let Some(link) = link else {
        return Ok(None);
    };

    let user = User::find_or_fail(link.user_id).await?;
    link.delete().await?;

    Ok(Some(user))
}

fn digest(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
