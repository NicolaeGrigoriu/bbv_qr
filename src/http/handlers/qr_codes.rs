use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::profile;
use crate::models::{QrCode, QrCodePolicy, User};

#[laravel::input(fills = QrCode)]
#[validate(authenticated)]
pub struct NewQrCode {
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[validate(max_length(100))]
    pub label: Option<String>,
}

pub async fn create() -> Page {
    inertia::render("QrCodes/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewQrCode>,
) -> laravel::Result<Redirect> {
    create!(QrCode { user: &user, ..input }).await?;

    inertia::flash("toast", "QR code created.")?;

    Ok(redirect!(profile::show))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, qr_code: QrCode) -> laravel::Result<Redirect> {
    user.authorize(QrCodePolicy::delete, &qr_code).await?;

    qr_code.delete().await?;

    inertia::flash("toast", "QR code deleted.")?;

    Ok(redirect!(profile::show))
}
