import type { AppId } from "@/lib/api/types";
import type { SkillVariant } from "@/lib/api/skills";
import type { McpVariant } from "@/lib/api/mcp";
import type {
  CommonConfigProfile,
  McpServer,
  Provider,
  SessionMessage,
  SessionMeta,
  Settings,
  NewProviderCommonConfigPolicy,
} from "@/types";

type ProvidersByApp = Record<AppId, Record<string, Provider>>;
type CurrentProviderState = Record<AppId, string>;
type McpConfigState = Record<AppId, Record<string, McpServer>>;
type LiveProviderIdsByApp = Record<
  "opencode" | "openclaw" | "hermes",
  string[]
>;
type CommonConfigProfilesByApp = Partial<Record<AppId, CommonConfigProfile[]>>;

interface PromptSnapshot {
  path: string;
  content: string;
  exists: boolean;
}

const createDefaultProviders = (): ProvidersByApp => ({
  claude: {
    "claude-1": {
      id: "claude-1",
      name: "Claude Default",
      settingsConfig: {},
      category: "official",
      sortIndex: 0,
      createdAt: Date.now(),
    },
    "claude-2": {
      id: "claude-2",
      name: "Claude Custom",
      settingsConfig: {},
      category: "custom",
      sortIndex: 1,
      createdAt: Date.now() + 1,
    },
  },
  "claude-desktop": {},
  codex: {
    "codex-1": {
      id: "codex-1",
      name: "Codex Default",
      settingsConfig: {},
      category: "official",
      sortIndex: 0,
      createdAt: Date.now(),
    },
    "codex-2": {
      id: "codex-2",
      name: "Codex Secondary",
      settingsConfig: {},
      category: "custom",
      sortIndex: 1,
      createdAt: Date.now() + 1,
    },
  },
  gemini: {
    "gemini-1": {
      id: "gemini-1",
      name: "Gemini Default",
      settingsConfig: {
        env: {
          GEMINI_API_KEY: "test-key",
          GOOGLE_GEMINI_BASE_URL: "https://generativelanguage.googleapis.com",
        },
      },
      category: "official",
      sortIndex: 0,
      createdAt: Date.now(),
    },
  },
  opencode: {},
  openclaw: {},
  hermes: {},
  pi: {},
});

const createDefaultCurrent = (): CurrentProviderState => ({
  claude: "claude-1",
  "claude-desktop": "",
  codex: "codex-1",
  gemini: "gemini-1",
  opencode: "",
  openclaw: "",
  hermes: "",
  pi: "",
});

const createDefaultCommonConfigProfiles = (): CommonConfigProfilesByApp => ({
  claude: [
    {
      id: "claude-default",
      appType: "claude",
      name: "default",
      content: '{"includeCoAuthoredBy":false}',
      isDefault: true,
      kind: "global",
      createdAt: 0,
      updatedAt: 0,
    },
  ],
  codex: [
    {
      id: "codex-default",
      appType: "codex",
      name: "default",
      content: "",
      isDefault: true,
      kind: "global",
      createdAt: 0,
      updatedAt: 0,
    },
    {
      id: "codex-provider-default",
      appType: "codex",
      name: "default",
      content: "",
      isDefault: true,
      kind: "provider",
      createdAt: 0,
      updatedAt: 0,
    },
  ],
  gemini: [
    {
      id: "gemini-default",
      appType: "gemini",
      name: "default",
      content: "{}",
      isDefault: true,
      kind: "global",
      createdAt: 0,
      updatedAt: 0,
    },
  ],
});

let providers = createDefaultProviders();
let current = createDefaultCurrent();
let commonConfigProfiles = createDefaultCommonConfigProfiles();
let commonConfigProfileSequence = 0;
let newProviderCommonConfigPolicy: NewProviderCommonConfigPolicy = {
  enabled: true,
  claudeProfileId: "claude-default",
  codexProfileId: "codex-default",
  geminiProfileId: "gemini-default",
};
let liveProviderIds: LiveProviderIdsByApp = {
  opencode: [],
  openclaw: [],
  hermes: [],
};
let settingsState: Settings = {
  showInTray: true,
  trayMenuOnLeftClick: true,
  minimizeToTrayOnClose: true,
  claudeConfigDir: "/default/claude",
  codexConfigDir: "/default/codex",
  language: "zh",
};
let codexDefaultModel = "gpt-6-astra";

const createDefaultStreamCheckConfig = () => ({
  timeoutSecs: 45,
  maxRetries: 2,
  degradedThresholdMs: 6000,
  claudeModel: "claude-haiku-4-5-20251001",
  codexModel: "gpt-6-astra@low",
  geminiModel: "gemini-3-flash-preview",
  testPrompt: "Who are you?",
});

let streamCheckConfig = createDefaultStreamCheckConfig();

const createDefaultSkillVariants = (): SkillVariant[] => [];

let skillVariants = createDefaultSkillVariants();

const createDefaultMcpVariants = (): McpVariant[] => [];

let mcpVariants = createDefaultMcpVariants();
let appConfigDirOverride: string | null = null;
let promptDirty = false;
let promptWatchId = 0;
let promptSnapshots: Record<AppId, PromptSnapshot> = {
  claude: {
    path: "/mock/.claude/CLAUDE.md",
    content: "disk prompt",
    exists: true,
  },
  "claude-desktop": { path: "", content: "", exists: false },
  codex: {
    path: "/mock/.codex/AGENTS.md",
    content: "disk prompt",
    exists: true,
  },
  gemini: {
    path: "/mock/.gemini/GEMINI.md",
    content: "disk prompt",
    exists: true,
  },
  opencode: {
    path: "/mock/.config/opencode/AGENTS.md",
    content: "disk prompt",
    exists: true,
  },
  openclaw: {
    path: "/mock/.openclaw/AGENTS.md",
    content: "disk prompt",
    exists: true,
  },
  hermes: {
    path: "/mock/.hermes/AGENTS.md",
    content: "disk prompt",
    exists: true,
  },
  pi: {
    path: "/mock/.pi/agent/AGENTS.md",
    content: "",
    exists: false,
  },
};
const sessionMessageKey = (providerId: string, sourcePath: string) =>
  `${providerId}:${sourcePath}`;

const createDefaultSessions = (): SessionMeta[] => {
  const now = Date.now();
  return [
    {
      providerId: "codex",
      sessionId: "codex-session-1",
      title: "Codex Session One",
      summary: "Codex summary",
      projectDir: "/mock/codex",
      createdAt: now - 2000,
      lastActiveAt: now - 1000,
      sourcePath: "/mock/codex/session-1.jsonl",
      resumeCommand: "codex resume codex-session-1",
    },
    {
      providerId: "claude",
      sessionId: "claude-session-1",
      title: "Claude Session One",
      summary: "Claude summary",
      projectDir: "/mock/claude",
      createdAt: now - 4000,
      lastActiveAt: now - 3000,
      sourcePath: "/mock/claude/session-1.jsonl",
      resumeCommand: "claude --resume claude-session-1",
    },
  ];
};

const createDefaultSessionMessages = (): Record<string, SessionMessage[]> => ({
  [sessionMessageKey("codex", "/mock/codex/session-1.jsonl")]: [
    {
      role: "user",
      content: "First codex message",
      ts: Date.now() - 1000,
    },
  ],
  [sessionMessageKey("claude", "/mock/claude/session-1.jsonl")]: [
    {
      role: "user",
      content: "First claude message",
      ts: Date.now() - 3000,
    },
  ],
});

let sessionsState = createDefaultSessions();
let sessionMessagesState = createDefaultSessionMessages();
let mcpConfigs: McpConfigState = {
  claude: {
    sample: {
      id: "sample",
      name: "Sample Claude Server",
      enabled: true,
      apps: {
        claude: true,
        codex: false,
        gemini: false,
        opencode: false,
        openclaw: false,
        hermes: false,
        pi: false,
      },
      server: {
        type: "stdio",
        command: "claude-server",
      },
    },
  },
  "claude-desktop": {},
  codex: {
    httpServer: {
      id: "httpServer",
      name: "HTTP Codex Server",
      enabled: false,
      apps: {
        claude: false,
        codex: true,
        gemini: false,
        opencode: false,
        openclaw: false,
        hermes: false,
        pi: false,
      },
      server: {
        type: "http",
        url: "http://localhost:3000",
      },
    },
  },
  gemini: {},
  opencode: {},
  openclaw: {},
  hermes: {},
  pi: {},
};

const cloneProviders = (value: ProvidersByApp) =>
  JSON.parse(JSON.stringify(value)) as ProvidersByApp;

export const resetProviderState = () => {
  providers = createDefaultProviders();
  current = createDefaultCurrent();
  commonConfigProfiles = createDefaultCommonConfigProfiles();
  commonConfigProfileSequence = 0;
  newProviderCommonConfigPolicy = {
    enabled: true,
    claudeProfileId: "claude-default",
    codexProfileId: "codex-default",
    geminiProfileId: "gemini-default",
  };
  liveProviderIds = {
    opencode: [],
    openclaw: [],
    hermes: [],
  };
  sessionsState = createDefaultSessions();
  sessionMessagesState = createDefaultSessionMessages();
  settingsState = {
    showInTray: true,
    trayMenuOnLeftClick: true,
    minimizeToTrayOnClose: true,
    claudeConfigDir: "/default/claude",
    codexConfigDir: "/default/codex",
    language: "zh",
  };
  codexDefaultModel = "gpt-6-astra";
  streamCheckConfig = createDefaultStreamCheckConfig();
  skillVariants = createDefaultSkillVariants();
  mcpVariants = createDefaultMcpVariants();
  appConfigDirOverride = null;
  promptDirty = false;
  promptWatchId = 0;
  Object.values(promptSnapshots).forEach((snapshot) => {
    snapshot.content = snapshot.path ? "disk prompt" : "";
    snapshot.exists = Boolean(snapshot.path);
  });
  mcpConfigs = {
    claude: {
      sample: {
        id: "sample",
        name: "Sample Claude Server",
        enabled: true,
        apps: {
          claude: true,
          codex: false,
          gemini: false,
          opencode: false,
          openclaw: false,
          hermes: false,
          pi: false,
        },
        server: {
          type: "stdio",
          command: "claude-server",
        },
      },
    },
    "claude-desktop": {},
    codex: {
      httpServer: {
        id: "httpServer",
        name: "HTTP Codex Server",
        enabled: false,
        apps: {
          claude: false,
          codex: true,
          gemini: false,
          opencode: false,
          openclaw: false,
          hermes: false,
          pi: false,
        },
        server: {
          type: "http",
          url: "http://localhost:3000",
        },
      },
    },
    gemini: {},
    opencode: {},
    openclaw: {},
    hermes: {},
    pi: {},
  };
};

export const getPromptSnapshot = (appType: AppId) => ({
  ...promptSnapshots[appType],
});

/** pi 三文件提示词快照(默认不存在,符合「无则显示无」契约) */
const piPromptSnapshots: Record<
  string,
  { path: string; content: string; exists: boolean }
> = {};

export const getPiPromptSnapshot = (name: string) => {
  const existing = piPromptSnapshots[name];
  if (existing) return { ...existing };
  return {
    path: `/home/mock/.pi/agent/${name}`,
    content: "",
    exists: false,
  };
};

export const savePiPromptSnapshot = (name: string, content: string) => {
  piPromptSnapshots[name] = {
    path: `/home/mock/.pi/agent/${name}`,
    content,
    exists: true,
  };
  return getPiPromptSnapshot(name);
};

export const savePromptSnapshot = (appType: AppId, content: string) => {
  promptSnapshots[appType] = {
    ...promptSnapshots[appType],
    content,
    exists: true,
  };
  return getPromptSnapshot(appType);
};

export const setPromptSnapshot = (appType: AppId, content: string) => {
  promptSnapshots[appType] = {
    ...promptSnapshots[appType],
    content,
    exists: true,
  };
};

export const nextPromptWatchId = () => {
  promptWatchId += 1;
  return promptWatchId;
};

export const setPromptDirty = (dirty: boolean) => {
  promptDirty = dirty;
};

export const isPromptDirty = () => promptDirty;

export const getProviders = (appType: AppId) =>
  cloneProviders(providers)[appType] ?? {};

export const getCommonConfigProfiles = (appType: AppId) =>
  JSON.parse(
    JSON.stringify(commonConfigProfiles[appType] ?? []),
  ) as CommonConfigProfile[];

export const getNewProviderCommonConfigPolicy = () => ({
  ...newProviderCommonConfigPolicy,
});

export const setNewProviderCommonConfigPolicy = (
  policy: NewProviderCommonConfigPolicy,
) => {
  newProviderCommonConfigPolicy = { ...policy };
  return getNewProviderCommonConfigPolicy();
};

export const createCommonConfigProfile = (appType: AppId) => {
  const profiles = commonConfigProfiles[appType] ?? [];
  const names = new Set(profiles.map((profile) => profile.name.toLowerCase()));
  let name = "new-config";
  let suffix = 2;
  while (names.has(name.toLowerCase())) {
    name = `new-config-${suffix}`;
    suffix += 1;
  }
  commonConfigProfileSequence += 1;
  const now = commonConfigProfileSequence;
  const profile: CommonConfigProfile = {
    id: `${appType}-profile-${commonConfigProfileSequence}`,
    appType,
    name,
    content: appType === "codex" ? "" : "{}",
    isDefault: false,
    kind: "global",
    createdAt: now,
    updatedAt: now,
  };
  commonConfigProfiles[appType] = [...profiles, profile];
  return { ...profile };
};

export const saveCommonConfigProfile = (
  appType: AppId,
  id: string,
  name: string,
  content: string,
) => {
  const profiles = commonConfigProfiles[appType] ?? [];
  const index = profiles.findIndex((profile) => profile.id === id);
  if (index < 0) throw new Error("Common-config profile not found");
  const updated = {
    ...profiles[index],
    name,
    content,
    updatedAt: profiles[index].updatedAt + 1,
  };
  commonConfigProfiles[appType] = profiles.map((profile) =>
    profile.id === id ? updated : profile,
  );
  return { ...updated };
};

export const deleteCommonConfigProfile = (appType: AppId, id: string) => {
  const profiles = commonConfigProfiles[appType] ?? [];
  const profile = profiles.find((candidate) => candidate.id === id);
  if (!profile || profile.isDefault) return false;
  const referenced = Object.values(providers[appType] ?? {}).some(
    (provider) => provider.meta?.commonConfigProfileId === id,
  );
  if (referenced) return false;
  commonConfigProfiles[appType] = profiles.filter(
    (candidate) => candidate.id !== id,
  );
  return true;
};

export const setProviderCommonConfigProfile = (
  appType: AppId,
  providerId: string,
  profileId: string | null,
) => {
  const provider = providers[appType]?.[providerId];
  if (!provider) throw new Error("Provider not found");
  if (
    profileId &&
    !(commonConfigProfiles[appType] ?? []).some(
      (profile) => profile.id === profileId,
    )
  ) {
    throw new Error("Common-config profile not found");
  }
  const meta = { ...(provider.meta ?? {}) };
  if (profileId) meta.commonConfigProfileId = profileId;
  else delete meta.commonConfigProfileId;
  providers[appType][providerId] = { ...provider, meta };
  return JSON.parse(JSON.stringify(providers[appType][providerId])) as Provider;
};

export const getCurrentProviderId = (appType: AppId) => current[appType] ?? "";

export const getLiveProviderIds = (
  appType: "opencode" | "openclaw" | "hermes",
) => [...liveProviderIds[appType]];

export const setLiveProviderIds = (
  appType: "opencode" | "openclaw" | "hermes",
  ids: string[],
) => {
  liveProviderIds[appType] = [...ids];
};

export const setCurrentProviderId = (appType: AppId, providerId: string) => {
  current[appType] = providerId;
};

export const updateProviders = (
  appType: AppId,
  data: Record<string, Provider>,
) => {
  providers[appType] = cloneProviders({ [appType]: data } as ProvidersByApp)[
    appType
  ];
};

export const setProviders = (
  appType: AppId,
  data: Record<string, Provider>,
) => {
  providers[appType] = JSON.parse(JSON.stringify(data)) as Record<
    string,
    Provider
  >;
};

export const addProvider = (appType: AppId, provider: Provider) => {
  providers[appType] = providers[appType] ?? {};
  providers[appType][provider.id] = provider;
};

export const updateProvider = (appType: AppId, provider: Provider) => {
  if (!providers[appType]) return;
  providers[appType][provider.id] = {
    ...providers[appType][provider.id],
    ...provider,
  };
};

export const deleteProvider = (appType: AppId, providerId: string) => {
  if (!providers[appType]) return;
  delete providers[appType][providerId];
  if (current[appType] === providerId) {
    const fallback = Object.keys(providers[appType])[0] ?? "";
    current[appType] = fallback;
  }
};

export const updateSortOrder = (
  appType: AppId,
  updates: { id: string; sortIndex: number }[],
) => {
  if (!providers[appType]) return;
  updates.forEach(({ id, sortIndex }) => {
    const provider = providers[appType][id];
    if (provider) {
      providers[appType][id] = { ...provider, sortIndex };
    }
  });
};

export const listProviders = (appType: AppId) =>
  JSON.parse(JSON.stringify(providers[appType] ?? {})) as Record<
    string,
    Provider
  >;

export const getSettings = () =>
  JSON.parse(JSON.stringify(settingsState)) as Settings;

export const setSettings = (data: Partial<Settings>) => {
  settingsState = { ...settingsState, ...data };
};

export const getCodexDefaultModel = () => codexDefaultModel;
export const setCodexDefaultModel = (model: string) => {
  codexDefaultModel = model.trim();
  return codexDefaultModel;
};

export const getMcpVariants = () => mcpVariants;
export const setMcpVariants = (variants: McpVariant[]) => {
  mcpVariants = variants;
  return mcpVariants;
};

export const getSkillVariants = () => skillVariants;
export const setSkillVariants = (variants: SkillVariant[]) => {
  skillVariants = variants;
  return skillVariants;
};

export const getStreamCheckConfigState = () => streamCheckConfig;
export const setStreamCheckConfigState = (
  config: ReturnType<typeof createDefaultStreamCheckConfig>,
) => {
  streamCheckConfig = { ...config };
  return streamCheckConfig;
};

export const getAppConfigDirOverride = () => appConfigDirOverride;
export const setAppConfigDirOverrideState = (value: string | null) => {
  appConfigDirOverride = value;
};

export const getMcpConfig = (appType: AppId) => {
  const servers = JSON.parse(
    JSON.stringify(mcpConfigs[appType] ?? {}),
  ) as Record<string, McpServer>;
  return {
    configPath: `/mock/${appType}.mcp.json`,
    servers,
  };
};

export const setMcpConfig = (
  appType: AppId,
  value: Record<string, McpServer>,
) => {
  mcpConfigs[appType] = JSON.parse(JSON.stringify(value)) as Record<
    string,
    McpServer
  >;
};

export const setMcpServerEnabled = (
  appType: AppId,
  id: string,
  enabled: boolean,
) => {
  if (!mcpConfigs[appType]?.[id]) return;
  mcpConfigs[appType][id] = {
    ...mcpConfigs[appType][id],
    enabled,
  };
};

export const upsertMcpServer = (
  appType: AppId,
  id: string,
  server: McpServer,
) => {
  if (!mcpConfigs[appType]) {
    mcpConfigs[appType] = {};
  }
  mcpConfigs[appType][id] = JSON.parse(JSON.stringify(server)) as McpServer;
};

export const deleteMcpServer = (appType: AppId, id: string) => {
  if (!mcpConfigs[appType]) return;
  delete mcpConfigs[appType][id];
};

export const listSessions = () =>
  JSON.parse(JSON.stringify(sessionsState)) as SessionMeta[];

export const getSessionMessages = (providerId: string, sourcePath: string) =>
  JSON.parse(
    JSON.stringify(
      sessionMessagesState[sessionMessageKey(providerId, sourcePath)] ?? [],
    ),
  ) as SessionMessage[];

export const deleteSession = (
  providerId: string,
  sessionId: string,
  sourcePath: string,
) => {
  sessionsState = sessionsState.filter(
    (session) =>
      !(
        session.providerId === providerId &&
        session.sessionId === sessionId &&
        session.sourcePath === sourcePath
      ),
  );
  delete sessionMessagesState[sessionMessageKey(providerId, sourcePath)];
  return true;
};

export const setSessionFixtures = (
  sessions: SessionMeta[],
  messages: Record<string, SessionMessage[]>,
) => {
  sessionsState = JSON.parse(JSON.stringify(sessions)) as SessionMeta[];
  sessionMessagesState = JSON.parse(JSON.stringify(messages)) as Record<
    string,
    SessionMessage[]
  >;
};

// --- 178: pi 请求头自定义模板库（模拟 K Switch 数据目录持久化） ---
export interface MockPiHeaderTemplate {
  name: string;
  headers: Record<string, string>;
}

let piHeaderTemplatesState: MockPiHeaderTemplate[] = [];
let piHeaderTemplatesBroken: string | null = null;
let piHeaderTemplatesDeleteFailure: string | null = null;

export const resetPiHeaderTemplates = () => {
  piHeaderTemplatesState = [];
  piHeaderTemplatesBroken = null;
  piHeaderTemplatesDeleteFailure = null;
};

/** 183：让删除失败以验证列表态错误可见性 */
export const setPiHeaderTemplatesDeleteFailure = (code: string | null) => {
  piHeaderTemplatesDeleteFailure = code;
};

export const setPiHeaderTemplatesBroken = (reason: string | null) => {
  piHeaderTemplatesBroken = reason;
};

export const listPiHeaderTemplates = () => ({
  templates: JSON.parse(
    JSON.stringify(piHeaderTemplatesState),
  ) as MockPiHeaderTemplate[],
  broken: piHeaderTemplatesBroken,
});

/** 与后端一致的错误码（只含行号，不回显值） */
export const validateMockTemplate = (
  name: string,
  headers: Record<string, string>,
  existing: string[],
): string | null => {
  const trimmed = name.trim();
  if (!trimmed) return "nameEmpty";
  if (
    existing.some(
      (other) => other.trim().toLowerCase() === trimmed.toLowerCase(),
    )
  )
    return "nameDuplicate";
  const forbidden = [
    "authorization",
    "proxy-authorization",
    "x-api-key",
    "api-key",
    "apikey",
    "cookie",
    "set-cookie",
    "x-auth-token",
    "host",
    "content-length",
    "connection",
    "transfer-encoding",
    "content-encoding",
    "accept-encoding",
  ];
  const seen: string[] = [];
  for (const [index, [header, value]] of Object.entries(headers).entries()) {
    const row = index + 1;
    if (!/^[!#$%&'*+.^_`|~0-9A-Za-z-]+$/.test(header))
      return `headerNameInvalid:${row}`;
    if (
      /[\r\n]/.test(value) ||
      value.trimStart().startsWith("!") ||
      value.includes("{{") ||
      value.includes("${")
    )
      return `headerValueInvalid:${row}`;
    if (forbidden.includes(header.toLowerCase()))
      return `headerForbidden:${row}`;
    if (seen.includes(header.toLowerCase())) return `headerDuplicate:${row}`;
    seen.push(header.toLowerCase());
  }
  return null;
};

export const upsertPiHeaderTemplate = (
  name: string,
  originalName: string | null,
  headers: Record<string, string>,
):
  | { ok: true; snapshot: ReturnType<typeof listPiHeaderTemplates> }
  | { ok: false; code: string } => {
  if (piHeaderTemplatesBroken) return { ok: false, code: "generic" };
  const others = piHeaderTemplatesState
    .filter((item) => item.name !== originalName)
    .map((item) => item.name);
  const issue = validateMockTemplate(name, headers, others);
  if (issue) return { ok: false, code: issue };
  const next: MockPiHeaderTemplate = { name: name.trim(), headers };
  const index = piHeaderTemplatesState.findIndex(
    (item) => item.name === originalName,
  );
  if (index >= 0) piHeaderTemplatesState[index] = next;
  else piHeaderTemplatesState = [...piHeaderTemplatesState, next];
  return { ok: true, snapshot: listPiHeaderTemplates() };
};

export const removePiHeaderTemplate = (
  name: string,
):
  | { ok: true; snapshot: ReturnType<typeof listPiHeaderTemplates> }
  | { ok: false; code: string } => {
  if (piHeaderTemplatesDeleteFailure)
    return { ok: false, code: piHeaderTemplatesDeleteFailure };
  piHeaderTemplatesState = piHeaderTemplatesState.filter(
    (item) => item.name !== name,
  );
  return { ok: true, snapshot: listPiHeaderTemplates() };
};

export const parseMockPastedHeaders = (
  text: string,
): { ok: true; rows: [string, string][] } | { ok: false; code: string } => {
  const rows: [string, string][] = [];
  for (const [index, raw] of text.split(/\r?\n/).entries()) {
    const line = raw.trim();
    if (!line || line.startsWith("#")) continue;
    const split = line.indexOf(":");
    if (split <= 0)
      return { ok: false, code: `headerNameInvalid:${index + 1}` };
    const name = line.slice(0, split).trim();
    const value = line.slice(split + 1).trim();
    if (!name) return { ok: false, code: `headerNameInvalid:${index + 1}` };
    rows.push([name, value]);
  }
  return { ok: true, rows };
};
