pub mod handlers;
mod qr_code;
mod render;

use laravel::auth::Authenticate;
use laravel::prelude::*;

pub use qr_code::{QrCode, QrCodeFactory, QrCodePolicy};

use handlers::{downloads, images, profile, qr_codes};

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/profile", profile::show);
        route.get("/qr-codes/create", qr_codes::create);
        route.post("/qr-codes", qr_codes::store);
        route.delete("/qr-codes/{qr_code}", qr_codes::destroy);
        route.get("/qr-codes/{qr_code}/image", images::show);
        route.get("/qr-codes/{qr_code}/download", downloads::show);
    });
}
