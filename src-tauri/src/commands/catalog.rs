//! Commands about the engine versions.

use tauri::State;

use crate::AppError;
use crate::catalog::{Catalog, CatalogService};
use crate::settings::SettingsStore;

/// The engine versions of the enabled channels, newest first. Uses the saved list if it is under 10 minutes old,
/// unless `force`; offline, the saved list with `stale: true`.
///
/// # Errors
///
/// `offline`, `rate_limited` or `http` when GitHub cannot be asked and there is no saved list.
#[tauri::command]
pub async fn get_catalog(
    force: bool,
    catalog: State<'_, CatalogService>,
    settings: State<'_, SettingsStore>,
) -> Result<Catalog, AppError> {
    let channels = settings.get()?.channels;
    catalog.get(force, channels).await
}
