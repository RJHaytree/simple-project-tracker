//! Links in identity emails open the app at `FRONTEND_URL`, which finishes the flow by calling the API.

use url::Url;

use crate::config::frontend::Frontend;

/// `{FRONTEND_URL}/password-reset/{token}?email=…`. The app posts the token to `/api/v1/auth/reset-password`.
pub fn password_reset(token: &str, email: &str) -> laravel::Result<String> {
    let mut url = frontend_url(&["password-reset", token])?;
    url.query_pairs_mut().append_pair("email", email);

    Ok(url.into())
}

/// Turns the API's signed `/api/v1/auth/verify-email/{id}/{hash}?expires=…&signature=…` link into
/// `{FRONTEND_URL}/verify-email/{id}/{hash}?expires=…&signature=…`. The app calls the API with the
/// same path and query (under `/api/v1/auth`), so the signature still matches. Whatever prefix the
/// API route has is dropped, so the app link doesn't change when API versions do.
pub fn email_verification(signed_api_url: &str) -> laravel::Result<String> {
    let signed = Url::parse(signed_api_url)?;
    let segments: Vec<&str> = signed
        .path_segments()
        .into_iter()
        .flatten()
        .skip_while(|segment| *segment != "verify-email")
        .collect();

    let mut url = frontend_url(&segments)?;
    url.set_query(signed.query());

    Ok(url.into())
}

fn frontend_url(segments: &[&str]) -> laravel::Result<Url> {
    let frontend = laravel::config().section::<Frontend>().clone();
    let mut url = Url::parse(&frontend.url)?;

    url.path_segments_mut()
        .map_err(|()| laravel::Error::msg("FRONTEND_URL must be an http(s) URL"))?
        .pop_if_empty()
        .extend(segments);

    Ok(url)
}
