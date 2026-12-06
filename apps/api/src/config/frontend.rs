use laravel::config::Section;

/// The app or site that API users interact with. Links in emails (such as password resets) open here.
#[derive(Debug, Clone, Section)]
pub struct Frontend {
    #[env("FRONTEND_URL", default = "http://localhost:3000")]
    pub url: String,
}
