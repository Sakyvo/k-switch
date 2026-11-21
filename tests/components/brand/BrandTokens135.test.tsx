import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

const button = readFileSync("src/components/ui/button.tsx", "utf8");
const tabs = readFileSync("src/components/ui/tabs.tsx", "utf8");
const switchTs = readFileSync("src/components/ui/switch.tsx", "utf8");
const app = readFileSync("src/App.tsx", "utf8");

describe("135 黑白红令牌收口", () => {
  it("主按钮 default variant 走 primary(亮黑/暗白),不再有蓝", () => {
    const defaultVariant = button.slice(
      button.indexOf("default:"),
      button.indexOf("destructive:"),
    );
    expect(defaultVariant).toContain("bg-primary");
    expect(defaultVariant).toContain("text-primary-foreground");
    expect(defaultVariant).not.toContain("bg-blue-500");
  });

  it("设置 Tab 激活态为 primary,不再蓝", () => {
    expect(tabs).toContain("data-[state=active]:bg-primary");
    expect(tabs).not.toContain("data-[state=active]:bg-blue-500");
  });

  it("开关选中态为 primary,不再祖母绿", () => {
    expect(switchTs).toContain("data-[state=checked]:bg-primary");
    expect(switchTs).not.toContain("data-[state=checked]:bg-emerald-500");
  });

  it("MCP 按钮变体(控件状态绿)一并收口为 primary", () => {
    const mcpVariant = button.slice(
      button.indexOf("mcp:"),
      button.indexOf("link:"),
    );
    expect(mcpVariant).toContain("bg-primary");
    expect(mcpVariant).not.toContain("emerald");
  });

  it("语义边界保留: destructive 红与链接蓝不动", () => {
    const destructive = button.slice(
      button.indexOf("destructive:"),
      button.indexOf("outline:"),
    );
    expect(destructive).toContain("bg-red-500");
    const link = button.slice(button.indexOf("link:"));
    expect(link).toContain("text-blue-500");
  });

  it("136: App 浮动 + 按钮为 Kaiser 红,不再橙", () => {
    expect(app).not.toContain("bg-orange-500");
    expect(app).toContain("kaiser-500");
  });
});
