use laravel::auth::Auth;
use laravel::prelude::*;

use crate::accounts::User;
use crate::qr_codes::{QrCode, QrCodePolicy};

pub async fn show(auth: Auth<User>, qr_code: QrCode) -> laravel::Result<Response> {
    auth.authorize(QrCodePolicy::view, &qr_code).await?;

    // Short lifetimes, so making a code private again takes effect quickly even in shared caches...
    let cache_control = if qr_code.is_public {
        "public, max-age=300"
    } else {
        "private, max-age=60"
    };

    Ok(qr_code
        .png()?
        .into_response()
        .with_headers([("content-type", "image/png"), ("cache-control", cache_control)]))
}
