//! The `#[tauri::command]` functions. They stay thin: they check their arguments and call the modules of the crate.
//! Each one returns `Result<T, AppError>` and is registered in `lib.rs`.

pub mod app;
pub mod catalog;
pub mod install;
pub mod launch;
pub mod projects;
pub mod settings;
pub mod updater;
