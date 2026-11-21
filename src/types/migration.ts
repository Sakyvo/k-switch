export type MigrationGateStatus =
  | "discoveryRequired"
  | "notRequired"
  | "decisionRequired"
  | "sourceSelectionRequired"
  | "completed"
  | "freshStart";

export type OfficialSourceFormat = "sqlite" | "legacyJson";
export type OfficialSourceSupport =
  | "supported"
  | "unsupportedFuture"
  | "unsupportedVersion";

export interface OfficialMigrationSource {
  id: string;
  format: OfficialSourceFormat;
  displayPath: string;
  schemaVersion: number | null;
  hasUserData: boolean;
  supportState?: OfficialSourceSupport;
}

export interface MigrationGate {
  status: MigrationGateStatus;
  sources: OfficialMigrationSource[];
}

export interface MigrationReport {
  providersImported: number;
  universalProvidersImported: number;
  currentSelectionMismatch: boolean;
  needsCredentialCount: number;
  oauthAccountsImported: number;
  oauthReloginRequired: boolean;
  omittedFieldPaths: string[];
  skippedMcpCount: number;
  skippedMcpNames: string[];
  skippedSkillCount: number;
  skippedSkillNames: string[];
}
