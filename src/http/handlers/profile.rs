use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{QrCode, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let qr_codes = user
        .qr_codes()
        .latest(QrCode::created_at)
        .order_by(QrCode::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Profile", props! { "qrCodes" => qr_codes }))
}
