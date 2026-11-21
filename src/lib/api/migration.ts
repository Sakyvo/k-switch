import { invoke } from "@tauri-apps/api/core";
import type { MigrationGate, MigrationReport } from "@/types/migration";

export const migrationApi = {
  getPreflight: () => invoke<MigrationGate>("get_official_migration_preflight"),
  getGate: () => invoke<MigrationGate>("get_official_migration_gate"),
  migrate: (sourceId: string) =>
    invoke<MigrationReport>("migrate_official_source", { sourceId }),
  chooseFreshStart: () =>
    invoke<boolean>("choose_official_migration_fresh_start"),
};
