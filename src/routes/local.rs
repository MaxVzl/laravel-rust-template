use laravel::prelude::*;

use crate::http::handlers::mail_preview;

pub fn routes(route: &mut Router) {
    route.get("/mail-preview", mail_preview::index);
    route.get("/mail-preview/{mail}", mail_preview::show);
}
