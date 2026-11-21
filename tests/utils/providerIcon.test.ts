import { describe, expect, it } from "vitest";

import {
  deriveProviderIcon,
  officialIconForBaseUrl,
} from "@/utils/providerIcon";

describe("officialIconForBaseUrl（098）", () => {
  it("官方主机精确命中", () => {
    expect(officialIconForBaseUrl("https://api.anthropic.com")).toBe(
      "anthropic",
    );
    expect(officialIconForBaseUrl("https://api.openai.com/v1")).toBe("openai");
  });

  it("带端口/路径仍命中；前缀拼接的近似域不命中", () => {
    expect(officialIconForBaseUrl("https://api.openai.com:443/x")).toBe(
      "openai",
    );
    expect(
      officialIconForBaseUrl("https://api.anthropic.com.evil.cn"),
    ).toBeUndefined();
    expect(
      officialIconForBaseUrl("https://fake-api.openai.com"),
    ).toBeUndefined();
  });

  it("非官方与非法 URL 返回 undefined", () => {
    expect(
      officialIconForBaseUrl("https://open.bigmodel.cn/api/paas/v4"),
    ).toBeUndefined();
    expect(officialIconForBaseUrl("not a url")).toBeUndefined();
    expect(officialIconForBaseUrl("")).toBeUndefined();
    expect(officialIconForBaseUrl(undefined)).toBeUndefined();
  });
});

describe("deriveProviderIcon（098）", () => {
  it("claude：env.ANTHROPIC_BASE_URL 命中官方域 → anthropic", () => {
    expect(
      deriveProviderIcon(
        {
          settingsConfig: {
            env: { ANTHROPIC_BASE_URL: "https://api.anthropic.com" },
          },
        },
        "claude",
      ),
    ).toBe("anthropic");
  });

  it("claude：未填写 base url 即走官方默认端点 → anthropic", () => {
    expect(deriveProviderIcon({ settingsConfig: {} }, "claude")).toBe(
      "anthropic",
    );
  });

  it("claude：第三方中转 base url → 无官方图标", () => {
    expect(
      deriveProviderIcon(
        {
          settingsConfig: {
            env: { ANTHROPIC_BASE_URL: "https://api.deepseek.com" },
          },
        },
        "claude",
      ),
    ).toBeUndefined();
  });

  it("codex：config.toml 中 base_url 官方命中 → openai", () => {
    expect(
      deriveProviderIcon(
        {
          settingsConfig: {
            config: 'base_url = "https://api.openai.com/v1"\n',
          },
        },
        "codex",
      ),
    ).toBe("openai");
  });

  it("codex：第三方 base_url 或无配置 → 按官方默认/无官方图标语义处理", () => {
    expect(
      deriveProviderIcon(
        {
          settingsConfig: { config: 'base_url = "https://api.deepseek.com"\n' },
        },
        "codex",
      ),
    ).toBeUndefined();
    expect(deriveProviderIcon({ settingsConfig: {} }, "codex")).toBe("openai");
  });

  it("其他应用（pi/gemini 等）不参与官方图标推断", () => {
    expect(
      deriveProviderIcon(
        {
          settingsConfig: {
            env: { ANTHROPIC_BASE_URL: "https://api.anthropic.com" },
          },
        },
        "gemini",
      ),
    ).toBeUndefined();
  });
});
