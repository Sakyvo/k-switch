import type {
  InstalledSkill,
  SkillApps,
  SkillLocationId,
  SkillVariant,
} from "@/lib/api/skills";

/**
 * 合并本次导入结果到已安装缓存，按 id 去重。
 *
 * 同一技能重复出现时以新记录为准，避免 mutation 被重复触发时
 * 在 installed 列表中看到重复条目。imported 为空时返回原引用，
 * 让 React Query 跳过无谓的订阅者通知。
 */
export function mergeImportedSkills(
  existing: InstalledSkill[] | undefined,
  imported: InstalledSkill[],
): InstalledSkill[] {
  if (!existing) return imported;
  if (imported.length === 0) return existing;
  const importedIds = new Set(imported.map((s) => s.id));
  const preserved = existing.filter((s) => !importedIds.has(s.id));
  return [...preserved, ...imported];
}

/** 磁盘行：由变体派生，数据库只补充辅助元数据 */
export interface DiskSkillRow extends InstalledSkill {
  contentHash: string;
  locations: SkillLocationId[];
  paths: string[];
  /** 与位置一一对应的实例，供分发与逐实例移除使用 */
  instances: Array<{
    location: SkillLocationId;
    path: string;
    directory: string;
  }>;
  hasDirectoryDifference: boolean;
  /** 没有对应数据库记录 */
  isDiskOnly: boolean;
}

const EMPTY_APPS = (): SkillApps => ({
  claude: false,
  codex: false,
  gemini: false,
  opencode: false,
  openclaw: false,
  hermes: false,
});

/**
 * 由磁盘变体派生列表行。
 *
 * 磁盘是唯一的内容真相来源：没有磁盘实例的数据库记录不会出现在列表中；
 * 有匹配记录时只借用来源、仓库等辅助元数据与其操作 id。
 */
export function mergeDiscoveredSkills(
  variants: SkillVariant[],
  installed: InstalledSkill[] | undefined,
): DiskSkillRow[] {
  const byDirectory = new Map<string, InstalledSkill>();
  for (const record of installed ?? []) {
    if (!byDirectory.has(record.directory)) {
      byDirectory.set(record.directory, record);
    }
  }
  const claimed = new Set<string>();

  return variants.map((variant) => {
    const apps = EMPTY_APPS();
    const locations: SkillLocationId[] = [];
    const paths: string[] = [];
    const instances: DiskSkillRow["instances"] = [];

    for (const instance of variant.instances) {
      instances.push({
        location: instance.location,
        path: instance.path,
        directory: instance.directory,
      });
      if (!locations.includes(instance.location)) {
        locations.push(instance.location);
      }
      paths.push(instance.path);
      if (instance.location !== "shared") {
        apps[instance.location] = true;
      }
    }

    const candidate = variant.directories
      .map((directory) => byDirectory.get(directory))
      .find((record) => record && !claimed.has(record.id));
    if (candidate) claimed.add(candidate.id);

    return {
      id: candidate?.id ?? `disk:${variant.contentHash}`,
      name: variant.name,
      description: variant.description,
      directory: variant.directories[0] ?? "",
      repoOwner: candidate?.repoOwner,
      repoName: candidate?.repoName,
      repoBranch: candidate?.repoBranch,
      readmeUrl: candidate?.readmeUrl,
      apps,
      installedAt: candidate?.installedAt ?? 0,
      updatedAt: candidate?.updatedAt ?? 0,
      contentHash: variant.contentHash,
      locations,
      paths,
      instances,
      hasDirectoryDifference: variant.hasDirectoryDifference,
      isDiskOnly: !candidate,
    };
  });
}
