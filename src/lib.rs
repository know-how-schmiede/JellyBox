pub mod app;
pub mod catalog;
pub mod input;
pub mod playback;
pub mod text_demo;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn version_label() -> String {
    format!("JellyBox – Version {VERSION}")
}
