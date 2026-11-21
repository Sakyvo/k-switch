import { describe, expect, it } from "vitest";

import { deriveWebsiteUrl } from "@/lib/websiteUrl";

describe("deriveWebsiteUrl（076）", () => {
  it("从 baseUrl 剥掉末尾的 /v1", () => {
    expect(deriveWebsiteUrl("https://api.example.com/v1")).toBe(
      "https://api.example.com",
    );
  });

  it("尾部斜线与大小写不敏感", () => {
    expect(deriveWebsiteUrl("https://api.example.com/V1/")).toBe(
      "https://api.example.com",
    );
    expect(deriveWebsiteUrl("https://api.example.com/v1/")).toBe(
      "https://api.example.com",
    );
  });

  it("没有 v1 的地址原样返回", () => {
    expect(deriveWebsiteUrl("https://api.example.com")).toBe(
      "https://api.example.com",
    );
    expect(deriveWebsiteUrl("https://api.example.com/api")).toBe(
      "https://api.example.com/api",
    );
  });

  it("Claude 应用一律不剥（Anthropic 地址本来就无 /v1）", () => {
    expect(deriveWebsiteUrl("https://api.anthropic.com/v1", "claude")).toBe(
      "https://api.anthropic.com/v1",
    );
    expect(deriveWebsiteUrl("https://api.anthropic.com", "claude")).toBe(
      "https://api.anthropic.com",
    );
  });

  it("非 http(s) 的输入不做处理", () => {
    expect(deriveWebsiteUrl("")).toBe("");
    expect(deriveWebsiteUrl("not a url")).toBe("not a url");
    expect(deriveWebsiteUrl("not a url/v1")).toBe("not a url");
  });
});
