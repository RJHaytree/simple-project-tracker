use laravel::str;
use sha2::{Digest, Sha256};

/// A random token in plain text alongside the SHA-256 hash that gets stored.
pub struct Secret {
    pub plain: String,
    pub hash: String,
}

impl Secret {
    pub fn generate() -> Self {
        let plain = str::random(40);
        let hash = hash(&plain);

        Self { plain, hash }
    }
}

pub fn hash(plain: &str) -> String {
    hex::encode(Sha256::digest(plain))
}
