//! HTTP application layers. Each groups its code by feature and delegates business logic to `crate::domain`.

pub mod api;
pub mod middleware;
pub mod web;
