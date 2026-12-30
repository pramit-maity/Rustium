//! Rustium browser engine. Use Engine and WebView, or integrate the lower-level page and navigation APIs.
#![forbid(unsafe_code)]
pub mod checks;
pub mod demo;
pub mod nav;
pub mod net;
pub mod page;
pub type Result<T> = std::result::Result<T, String>;
pub mod bridge;
pub mod live;
#[path = "rustium.rs"]
mod engine;
pub use engine::*;
pub use url::Url;
pub use waypoint_storage as storage;
