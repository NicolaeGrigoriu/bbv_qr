use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{profile, qr_code_downloads, qr_code_images, qr_codes, sessions};

pub fn routes(route: &mut Router) {
    route.get("/", async || redirect!(profile::show));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/profile", profile::show);
        route.get("/qr-codes/create", qr_codes::create);
        route.post("/qr-codes", qr_codes::store);
        route.delete("/qr-codes/{qr_code}", qr_codes::destroy);
        route.get("/qr-codes/{qr_code}/image", qr_code_images::show);
        route.get("/qr-codes/{qr_code}/download", qr_code_downloads::show);
    });

    route.fallback(async || laravel::abort(404));
}
