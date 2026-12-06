/// A freshly issued access/refresh pair. The plain-text tokens are only ever available here.
pub struct TokenPair {
    pub access_token: String,
    pub access_token_expires_in_secs: u64,
    pub refresh_token: String,
    pub refresh_token_expires_in_secs: u64,
}

/// How many rows a prune removed.
pub struct PruneReport {
    pub access_tokens: u64,
    pub refresh_tokens: u64,
    pub devices: u64,
}
