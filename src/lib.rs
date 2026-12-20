pub mod app;
pub mod catalog;
pub mod gui_model;
pub mod input;
pub mod playback;
pub mod text_demo;

#[cfg(all(feature = "gui", target_os = "linux"))]
pub mod gui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn version_label() -> String {
    format!("JellyBox – Version {VERSION}")
}
