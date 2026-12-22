pub mod app;
pub mod catalog;
pub mod cec_input;
pub mod cec_recovery;
pub mod gui_model;
pub mod input;
#[cfg(feature = "jellyfin")]
pub mod jellyfin;
pub mod playback;
pub mod player_controls;
pub mod session_state;
pub mod shutdown_menu;
pub mod test_media;
pub mod text_demo;

#[cfg(all(feature = "gui", target_os = "linux"))]
pub mod gui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn version_label() -> String {
    format!("JellyBox – Version {VERSION}")
}
