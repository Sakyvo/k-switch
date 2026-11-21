/**
 * 格式化 JSON 字符串
 * @param value - 原始 JSON 字符串
 * @returns 格式化后的 JSON 字符串（2 空格缩进）
 * @throws 如果 JSON 格式无效
 */
export function formatJSON(value: string): string {
  const trimmed = value.trim();
  if (!trimmed) {
    return "";
  }
  const parsed = JSON.parse(trimmed);
  return JSON.stringify(parsed, null, 2);
}

/**
 * 拆分整行命令字符串为 command + args（尊重双引号包裹的片段）。
 * 用于官方示例常见的 Cursor 风格 `"command": "npx -y mcp-remote https://…"`。
 */
export function splitCommandLine(input: string): {
  command: string;
  args: string[];
} {
  const tokens: string[] = [];
  const re = /"([^"]*)"|(\S+)/g;
  let m: RegExpExecArray | null;
  while ((m = re.exec(input)) !== null) {
    tokens.push(m[1] !== undefined ? m[1] : m[2]);
  }
  const [command = "", ...args] = tokens;
  return { command, args };
}

/**
 * 规范化单个 MCP 服务器定义（095）：
 * - command 为整行字符串且未携带 args 时，拆分为 command + args；
 * - 仅含 url 而无 command/type 时，推断为 http 远程服务器。
 * 其余字段原样保留。
 */
export function normalizeMcpSpec(spec: unknown): unknown {
  if (!spec || typeof spec !== "object" || Array.isArray(spec)) return spec;
  const out: Record<string, unknown> = { ...(spec as Record<string, unknown>) };

  const argsIsEmpty = !Array.isArray(out.args) || out.args.length === 0;
  if (
    typeof out.command === "string" &&
    /\s/.test(out.command.trim()) &&
    argsIsEmpty
  ) {
    const { command, args } = splitCommandLine(out.command);
    out.command = command;
    out.args = args;
  }

  const hasCommand =
    typeof out.command === "string" && out.command.trim().length > 0;
  if (
    !out.type &&
    !hasCommand &&
    typeof out.url === "string" &&
    out.url.trim()
  ) {
    return { type: "http", ...out };
  }
  return out;
}

export interface SmartMcpParseResult {
  /** 单服务器形态：从包装键推出的服务器 id */
  id?: string;
  /** 单服务器形态：规范化后的服务器配置 */
  config?: any;
  /** mcpServers 包装形态：逐条规范化后的服务器清单（可能为空） */
  multi?: Array<{ id: string; config: any }>;
  formattedConfig: string;
}

/**
 * 智能解析 MCP JSON 配置
 * 支持形态：
 * 1. 官方整份：`{ "mcpServers": { "名称": {...}, ... } }`——单个解包，多个进 multi 清单
 * 2. 键名包装：`"server-name": {...}` 或 `{ "server-name": {...} }`
 * 3. 裸配置对象：`{ "command": "npx", "args": [...], ... }`
 * 所有形态的服务器定义都经过 normalizeMcpSpec 规范化。
 */
export function parseSmartMcpJson(jsonText: string): SmartMcpParseResult {
  let trimmed = jsonText.trim();
  if (!trimmed) {
    return { config: {}, formattedConfig: "" };
  }

  // 如果是键值对片段（"key": {...}），包装成完整对象
  if (trimmed.startsWith('"') && !trimmed.startsWith("{")) {
    trimmed = `{${trimmed}}`;
  }

  const parsed = JSON.parse(trimmed);

  // 官方 mcpServers 整份配置
  if (
    parsed &&
    typeof parsed === "object" &&
    !Array.isArray(parsed) &&
    Object.prototype.hasOwnProperty.call(parsed, "mcpServers")
  ) {
    const inner = (parsed as Record<string, unknown>).mcpServers;
    if (!inner || typeof inner !== "object" || Array.isArray(inner)) {
      // 形状不合法：原样交给既有 JSON 校验报错
      return { config: parsed, formattedConfig: JSON.stringify(parsed) };
    }
    const entries = Object.entries(inner as Record<string, unknown>).filter(
      ([, v]) => v && typeof v === "object" && !Array.isArray(v),
    );
    if (entries.length === 0) {
      return { multi: [], formattedConfig: "" };
    }
    const normalized = entries.map(([id, v]) => ({
      id,
      config: normalizeMcpSpec(v),
    }));
    if (normalized.length === 1) {
      const only = normalized[0];
      return {
        id: only.id,
        config: only.config,
        formattedConfig: JSON.stringify(only.config, null, 2),
      };
    }
    return {
      multi: normalized,
      formattedConfig: JSON.stringify(parsed, null, 2),
    };
  }

  // 单键对象包装：提取键名和配置
  const keys = Object.keys(parsed);
  if (
    keys.length === 1 &&
    parsed[keys[0]] &&
    typeof parsed[keys[0]] === "object" &&
    !Array.isArray(parsed[keys[0]])
  ) {
    const id = keys[0];
    const config = normalizeMcpSpec(parsed[id]);
    return {
      id,
      config,
      formattedConfig: JSON.stringify(config, null, 2),
    };
  }

  // 裸配置对象
  const config = normalizeMcpSpec(parsed);
  return {
    config,
    formattedConfig: JSON.stringify(config, null, 2),
  };
}

/**
 * TOML 格式化功能已禁用
 *
 * 原因：smol-toml 的 parse/stringify 会丢失所有注释和原有排版。
 * 由于 TOML 常用于配置文件，注释是重要的文档说明，丢失注释会造成严重的用户体验问题。
 *
 * 未来可选方案：
 * - 使用 @ltd/j-toml（支持注释保留，但需额外依赖和复杂的 API）
 * - 实现仅格式化缩进/空白的轻量级方案
 * - 使用 toml-eslint-parser + 自定义生成器
 *
 * 暂时建议：依赖现有的 TOML 语法校验（useCodexTomlValidation），不提供格式化功能。
 */
