use laravel::http::{Created, NoContent};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use super::requests::Login;
use super::resources::SignedIn;
use crate::domain::identity::{accounts, sessions};

/// Signs in with email and password on a new device. Five failed attempts a minute per email and IP.
pub async fn store(login: ValidRequest<Login>) -> laravel::Result<Created<SignedIn>> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip_network());

    rate_limit::check(&key, limit).await??;

    let Some(user) = accounts::verify_credentials(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };

    rate_limit::clear(&key).await?;

    let pair = sessions::start(&user, &login.device_name).await?;

    Ok(Created(SignedIn::new(user, pair)))
}

/// Signs out the device making the request.
pub async fn destroy(request: Request) -> laravel::Result<NoContent> {
    if let Some(access_token) = request.bearer_token() {
        sessions::sign_out(access_token).await?;
    }

    Ok(NoContent)
}
