import { describe, expect, it } from "vitest";

import {
  normalizeMcpSpec,
  parseSmartMcpJson,
  splitCommandLine,
} from "@/utils/formatters";

describe("parseSmartMcpJson（095）", () => {
  it("mcpServers 单服务器包装：解包并取键名为 id", () => {
    const pasted = JSON.stringify(
      {
        mcpServers: {
          "tavily-remote-mcp": {
            command:
              "npx -y mcp-remote https://mcp.tavily.com/mcp/?tavilyApiKey=KEY",
            env: {},
          },
        },
      },
      null,
      2,
    );

    const result = parseSmartMcpJson(pasted);

    expect(result.multi).toBeUndefined();
    expect(result.id).toBe("tavily-remote-mcp");
    expect(result.config).toEqual({
      command: "npx",
      args: [
        "-y",
        "mcp-remote",
        "https://mcp.tavily.com/mcp/?tavilyApiKey=KEY",
      ],
      env: {},
    });
  });

  it("mcpServers 多服务器包装：给出 multi 清单且各自规范化", () => {
    const result = parseSmartMcpJson(
      JSON.stringify({
        mcpServers: {
          tavily: { command: "npx -y tavily-mcp" },
          context7: { command: "npx", args: ["-y", "@upstash/context7-mcp"] },
        },
      }),
    );

    expect(result.config).toBeUndefined();
    expect(result.multi).toHaveLength(2);
    expect(result.multi![0]).toEqual({
      id: "tavily",
      config: { command: "npx", args: ["-y", "tavily-mcp"] },
    });
    expect(result.multi![1]).toEqual({
      id: "context7",
      config: { command: "npx", args: ["-y", "@upstash/context7-mcp"] },
    });
  });

  it("mcpServers 为空对象：multi 为空清单（由表单侧提示）", () => {
    const result = parseSmartMcpJson('{"mcpServers": {}}');
    expect(result.multi).toEqual([]);
  });

  it("单键包装维持原语义：取键名并规范化配置", () => {
    const result = parseSmartMcpJson(
      '"my-server": { "command": "uvx mcp-server-fetch" }',
    );
    expect(result.id).toBe("my-server");
    expect(result.config).toEqual({
      command: "uvx",
      args: ["mcp-server-fetch"],
    });
  });

  it("裸 spec 同样做 command 拆分与 url 推断", () => {
    const result = parseSmartMcpJson(
      '{"command": "node server.js --port 8080"}',
    );
    expect(result.id).toBeUndefined();
    expect(result.config).toEqual({
      command: "node",
      args: ["server.js", "--port", "8080"],
    });
  });

  it("仅有 url 而无 command：推断为 http 远程服务器", () => {
    const result = parseSmartMcpJson(
      '{"url": "https://mcp.tavily.com/mcp/?tavilyApiKey=KEY"}',
    );
    expect(result.config).toEqual({
      type: "http",
      url: "https://mcp.tavily.com/mcp/?tavilyApiKey=KEY",
    });
  });

  it("url 与显式 sse type 共存时保留 sse", () => {
    const result = parseSmartMcpJson(
      '{"type": "sse", "url": "https://example.com/sse"}',
    );
    expect(result.config).toEqual({
      type: "sse",
      url: "https://example.com/sse",
    });
  });

  it("无效 JSON 抛错", () => {
    expect(() => parseSmartMcpJson("{ not json")).toThrow();
  });
});

describe("splitCommandLine", () => {
  it("按空白拆分并剥离双引号", () => {
    expect(splitCommandLine('npx -y mcp-remote "https://x?a=b c"')).toEqual({
      command: "npx",
      args: ["-y", "mcp-remote", "https://x?a=b c"],
    });
  });

  it("带引号的 Windows 路径作为 command 整体", () => {
    expect(
      splitCommandLine('"C:\\Program Files\\srv\\srv.exe" --flag'),
    ).toEqual({
      command: "C:\\Program Files\\srv\\srv.exe",
      args: ["--flag"],
    });
  });

  it("无参数时 args 为空数组", () => {
    expect(splitCommandLine("uvx")).toEqual({ command: "uvx", args: [] });
  });
});

describe("normalizeMcpSpec", () => {
  it("command 含空白且无 args 时拆分", () => {
    expect(normalizeMcpSpec({ command: "npx -y pkg" })).toEqual({
      command: "npx",
      args: ["-y", "pkg"],
    });
  });

  it("command 为单词或已有 args 数组时不拆分", () => {
    expect(normalizeMcpSpec({ command: "uvx" })).toEqual({ command: "uvx" });
    expect(
      normalizeMcpSpec({ command: "weird spaced", args: ["keep"] }),
    ).toEqual({ command: "weird spaced", args: ["keep"] });
  });

  it("非对象原样返回", () => {
    expect(normalizeMcpSpec(null)).toBeNull();
  });
});
