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
pub mod updater;

pub use error::AppError;

use tauri::Manager;

use crate::catalog::CatalogService;
use crate::install::InstallManager;
use crate::launch::RunningEngines;
use crate::projects::{PROJECTS_FILE, ProjectStore};
use crate::settings::paths::AppPaths;
use crate::settings::{Loaded, SettingsStore};
use crate::updater::UpdateService;

/// Builds and runs the app: plugins, state and the list of commands.
///
/// # Panics
///
/// If Tauri cannot start: there is no window yet to show the error in.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    commands::app::mark_start();
    #[allow(clippy::expect_used)]
    tauri::Builder::default()
        // Restores the window's size, position and maximised state, and saves them on close.
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        // Driven from Rust only (src/updater): the webview gets no updater permission (D3).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let paths = AppPaths::resolve(app.handle())?;
            app.manage(logging::init(&paths.logs_dir())?);
            tracing::info!(version = env!("CARGO_PKG_VERSION"), "the launcher starts");

            let loaded = settings::load(&paths.settings_file())?;
            if let Loaded::Recovered { moved_to, reason, .. } = &loaded {
                tracing::warn!(
                    ?moved_to,
                    reason,
                    "the settings were unreadable and were reset to the defaults"
                );
            }
            app.manage(SettingsStore::new(paths.settings_file(), loaded.settings().clone()));
            app.manage(CatalogService::new(&paths.cache_dir())?);
            let engines = paths.effective(loaded.settings()).engines_dir;
            install::clean_leftovers(&engines, &paths.cache_dir().join("downloads"));
            app.manage(InstallManager::default());
            app.manage(RunningEngines::default());
            let projects_file = paths.data_dir.join(PROJECTS_FILE);
            let (projects, problem) = projects::load(&projects_file)?;
            if let Some(problem) = problem {
                tracing::warn!("{problem}");
            }
            app.manage(ProjectStore::new(projects_file, projects));
            app.manage(paths);
            app.manage(UpdateService::default());
            updater::start(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::ping,
            commands::app::app_ready,
            commands::settings::get_settings,
            commands::settings::update_settings,
            commands::settings::get_app_paths,
            commands::settings::reset_launcher,
            commands::catalog::get_catalog,
            commands::install::install_engine,
            commands::install::cancel_install,
            commands::install::running_installs,
            commands::install::list_installed,
            commands::install::is_older_engine,
            commands::install::uninstall_engine,
            commands::install::set_default_engine,
            commands::install::set_engines_dir,
            commands::projects::list_projects,
            commands::projects::add_project,
            commands::projects::remove_project,
            commands::projects::relocate_project,
            commands::projects::set_project_engine,
            commands::projects::touch_project,
            commands::projects::set_project_pinned,
            commands::projects::list_templates,
            commands::projects::create_project,
            commands::projects::check_project_name,
            commands::launch::open_in_editor,
            commands::launch::run_game,
            commands::launch::play_game,
            commands::launch::stop_game,
            commands::launch::running_processes,
            commands::launch::reveal_in_folder,
            commands::launch::open_manual,
            commands::app::pick_folder,
            commands::app::open_url,
            commands::app::open_logs,
            commands::updater::update_status,
            commands::updater::check_for_update,
            commands::updater::install_update,
        ])
        .build(tauri::generate_context!())
        .expect("the AYLO Launcher failed to start")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                updater::install_on_quit(app);
            }
        });
}
