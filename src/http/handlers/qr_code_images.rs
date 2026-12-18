use laravel::prelude::*;

use crate::models::{QrCode, QrCodePolicy, User};

pub async fn show(Authenticated(user): Authenticated<User>, qr_code: QrCode) -> laravel::Result<Response> {
    user.authorize(QrCodePolicy::view, &qr_code).await?;

    Ok(qr_code.png()?.into_response().with_headers([
        ("content-type", "image/png"),
        ("cache-control", "private, max-age=86400"),
    ]))
}
