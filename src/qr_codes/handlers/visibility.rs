use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::qr_codes::handlers::profile;
use crate::qr_codes::{QrCode, QrCodePolicy};

#[laravel::input(fills = QrCode)]
#[validate(authorize(QrCodePolicy::update, route))]
pub struct Visibility {
    pub is_public: bool,
}

pub async fn update(mut qr_code: QrCode, Valid(input): Valid<Visibility>) -> laravel::Result<Redirect> {
    update!(qr_code { ..input }).await?;

    let visibility = if qr_code.is_public { "public" } else { "private" };
    inertia::flash("toast", format!("QR code is now {visibility}."))?;

    Ok(redirect!(profile::show))
}
