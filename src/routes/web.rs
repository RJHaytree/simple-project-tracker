use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::web::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
