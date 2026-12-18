pub mod handlers;
mod qr_code;
mod render;

use laravel::auth::Authenticate;
use laravel::prelude::*;

pub use qr_code::{QrCode, QrCodeFactory, QrCodePolicy};

use handlers::{downloads, images, profile, qr_codes, visibility};

pub fn routes(route: &mut Router) {
    route.get("/qr-codes/{qr_code}/image", images::show);

    route.middleware(Authenticate).group(|route| {
        route.get("/profile", profile::show);
        route.get("/qr-codes/create", qr_codes::create);
        route.post("/qr-codes", qr_codes::store);
        route.delete("/qr-codes/{qr_code}", qr_codes::destroy);
        route.put("/qr-codes/{qr_code}/visibility", visibility::update);
        route.get("/qr-codes/{qr_code}/download", downloads::show);
    });
}
