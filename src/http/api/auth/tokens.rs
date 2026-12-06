use laravel::http::{Created, NoContent};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use super::requests::Login;
use super::resources::IssuedToken;
use crate::domain::identity::actions;

pub async fn store(login: ValidRequest<Login>) -> laravel::Result<Created<IssuedToken>> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    rate_limit::check(&key, limit).await??;

    let Some(user) = actions::verify_credentials(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "These credentials do not match our records.");
    };

    rate_limit::clear(&key).await?;

    let token = actions::issue_token(&user, &login.device_name).await?;

    Ok(Created(IssuedToken {
        user: user.into(),
        token,
    }))
}

pub async fn destroy(request: Request) -> laravel::Result<NoContent> {
    if let Some(plain) = request.bearer_token() {
        actions::revoke_token(plain).await?;
    }

    Ok(NoContent)
}
