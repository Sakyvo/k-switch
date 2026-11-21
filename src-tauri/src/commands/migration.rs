use crate::error::AppError;
use crate::official_migration::{MigrationGate, MigrationReport, OfficialMigrationService};
use crate::store::AppState;
use tauri::State;

#[derive(Debug, Clone, Copy)]
enum MigrationCommandFailure {
    Discovery,
    Probe,
    Import,
    FreshStart,
}

impl MigrationCommandFailure {
    fn code(self) -> &'static str {
        match self {
            Self::Discovery => "official-migration-discovery-failed",
            Self::Probe => "official-migration-probe-failed",
            Self::Import => "official-migration-import-failed",
            Self::FreshStart => "official-migration-fresh-start-failed",
        }
    }
}

fn safe_command_error(failure: MigrationCommandFailure, _error: AppError) -> String {
    failure.code().to_string()
}

#[tauri::command]
pub async fn get_official_migration_preflight(
    state: State<'_, AppState>,
) -> Result<MigrationGate, String> {
    OfficialMigrationService::preflight(&state.db)
        .map_err(|error| safe_command_error(MigrationCommandFailure::Probe, error))
}

#[tauri::command]
pub async fn get_official_migration_gate(
    state: State<'_, AppState>,
) -> Result<MigrationGate, String> {
    let preflight = OfficialMigrationService::preflight(&state.db)
        .map_err(|error| safe_command_error(MigrationCommandFailure::Probe, error))?;
    if preflight.status != crate::official_migration::MigrationGateStatus::DiscoveryRequired {
        return Ok(preflight);
    }
    let sources = OfficialMigrationService::discover_official_sources()
        .map_err(|error| safe_command_error(MigrationCommandFailure::Discovery, error))?;
    OfficialMigrationService::probe(&state.db, sources)
        .map_err(|error| safe_command_error(MigrationCommandFailure::Probe, error))
}

#[tauri::command]
pub async fn migrate_official_source(
    state: State<'_, AppState>,
    source_id: String,
) -> Result<MigrationReport, String> {
    let sources = OfficialMigrationService::discover_official_sources()
        .map_err(|error| safe_command_error(MigrationCommandFailure::Discovery, error))?;
    let source = sources
        .into_iter()
        .find(|source| source.id == source_id)
        .ok_or_else(|| "official-migration-source-unavailable".to_string())?;
    OfficialMigrationService::migrate(&state.db, &source)
        .map_err(|error| safe_command_error(MigrationCommandFailure::Import, error))
}

#[tauri::command]
pub async fn choose_official_migration_fresh_start(
    state: State<'_, AppState>,
) -> Result<bool, String> {
    OfficialMigrationService::choose_fresh_start(&state.db)
        .map_err(|error| safe_command_error(MigrationCommandFailure::FreshStart, error))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::AppError;

    #[test]
    fn command_errors_expose_only_stable_codes() {
        let secret = "SENTINEL_MIGRATION_COMMAND_SECRET";
        let cases = [
            (
                MigrationCommandFailure::Discovery,
                "official-migration-discovery-failed",
            ),
            (
                MigrationCommandFailure::Probe,
                "official-migration-probe-failed",
            ),
            (
                MigrationCommandFailure::Import,
                "official-migration-import-failed",
            ),
            (
                MigrationCommandFailure::FreshStart,
                "official-migration-fresh-start-failed",
            ),
        ];

        for (failure, expected) in cases {
            let response = safe_command_error(failure, AppError::Config(secret.to_string()));
            assert_eq!(response, expected);
            assert!(!response.contains(secret));
        }
    }
}
