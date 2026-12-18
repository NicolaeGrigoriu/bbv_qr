use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::accounts::User;
use crate::qr_codes::QrCode;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let qr_codes = QrCode::query()
        .filter(QrCode::user_id.eq(user.id))
        .latest(QrCode::created_at)
        .order_by(QrCode::id.desc())
        .get()
        .await?;

    Ok(inertia::render("QrCodes/Profile", props! { "qrCodes" => qr_codes }))
}
