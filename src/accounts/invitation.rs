use laravel::model::{BelongsTo, create, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::accounts::User;

/// A one-time link that lets a new user set their password; only its SHA-256 hash is stored...
#[model]
pub struct Invitation {
    pub id: u64,
    pub user_id: u64,
    pub token: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

/// Creates a link for the user, replacing any earlier one, and returns its URL...
pub async fn issue(user: &User, hours: i64) -> laravel::Result<String> {
    forget(user).await?;

    let token = laravel::str::random(40);

    create!(Invitation {
        user,
        token: digest(&token),
        expires_at: laravel::now() + hours.hours(),
    })
    .await?;

    Ok(format!(
        "{}/invitations/{token}",
        laravel::config().app.url.as_str().trim_end_matches('/')
    ))
}

/// The user a still-valid link belongs to, without using the link up...
pub async fn find_user(token: &str) -> laravel::Result<Option<User>> {
    let invitation = Invitation::query()
        .filter(Invitation::token.eq(digest(token)) & Invitation::expires_at.gt(laravel::now()))
        .first()
        .await?;

    match invitation {
        Some(invitation) => User::find(invitation.user_id).await,
        None => Ok(None),
    }
}

pub async fn forget(user: &User) -> laravel::Result<()> {
    Invitation::query()
        .filter(Invitation::user_id.eq(user.id))
        .delete()
        .await?;

    Ok(())
}

fn digest(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
