use laravel::config::Section;
use laravel::time::ExactDuration;

/// How long API tokens stay valid. Access tokens are short-lived; refresh tokens rotate on every use.
#[derive(Debug, Clone, Section)]
pub struct TokenLifetimes {
    #[env("ACCESS_TOKEN_TTL", minutes, default = 15)]
    pub access: ExactDuration,

    #[env("REFRESH_TOKEN_TTL", minutes, default = 43_200)]
    pub refresh: ExactDuration,
}
