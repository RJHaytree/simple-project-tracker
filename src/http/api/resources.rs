//! Response wrappers shared across the API.

use serde::Serialize;

/// Laravel API Resource shape: every domain resource and list is wrapped as `{"data": …}`.
#[derive(Serialize)]
pub struct Data<T> {
    pub data: T,
}

impl<T> Data<T> {
    pub fn new(data: T) -> Self {
        Self { data }
    }
}
