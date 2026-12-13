//! The AYLO Launcher backend: every side effect of the app lives here (D3). The webview only calls the commands
//! registered below and listens to events.

pub mod catalog;
pub mod commands;
pub mod error;
pub mod fsx;
pub mod install;
pub mod launch;
pub mod logging;
pub mod projects;
pub mod settings;

pub use error::AppError;

/// Builds and runs the app: plugins, state and the list of commands.
///
/// # Panics
///
/// If Tauri cannot start: there is no window yet to show the error in.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[allow(clippy::expect_used)]
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::app::ping])
        .run(tauri::generate_context!())
        .expect("the AYLO Launcher failed to start");
}
