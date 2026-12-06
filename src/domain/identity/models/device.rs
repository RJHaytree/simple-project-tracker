use laravel::model::model;
use laravel::time::Timestamp;

/// A signed-in client, such as a phone or a CLI. Revoking it ends all of its tokens at once.
#[model]
pub struct Device {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Device {
    pub fn is_revoked(&self) -> bool {
        self.revoked_at.is_some()
    }
}
