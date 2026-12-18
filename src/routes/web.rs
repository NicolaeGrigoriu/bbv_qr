use laravel::prelude::*;

use crate::{accounts, qr_codes};

/// Where users land after logging in; domains redirect here instead of importing each other...
pub use crate::qr_codes::handlers::profile::show as home;

pub fn routes(route: &mut Router) {
    route.get("/", async || redirect!(home));

    accounts::routes(route);
    qr_codes::routes(route);

    route.fallback(async || laravel::abort(404));
}
