import { describe, it, expect, vi } from "vitest";
import { readFileSync } from "node:fs";
import { render, screen } from "@testing-library/react";
import { EndpointField } from "@/components/providers/forms/shared/EndpointField";

const read = (p: string) => readFileSync(p, "utf8");
const endpoint = read(
  "src/components/providers/forms/shared/EndpointField.tsx",
);
const claude = read("src/components/providers/forms/ClaudeFormFields.tsx");
const codex = read("src/components/providers/forms/CodexFormFields.tsx");

describe("141 base url 提示：管理与测速左侧灯泡 tooltip", () => {
  it("EndpointField 提供 hintInTooltip，并在管理与测速之前渲染灯泡", () => {
    expect(endpoint).toContain("hintInTooltip?: boolean");
    expect(endpoint).toContain("<Lightbulb");
    expect(endpoint).toContain("<TooltipContent");
    // 旧的字段内黑色提示条已移除
    expect(endpoint).not.toContain("hintNode");
    expect(endpoint).not.toContain("bg-gray-950");
  });

  it("Claude/Codex 不再传 hintNode，改为 hover 灯泡提示", () => {
    expect(claude).not.toContain("hintNode=");
    expect(codex).not.toContain("hintNode=");
    expect(claude).toContain("hintInTooltip");
    expect(codex).toContain("hintInTooltip");
  });

  it("灯泡以提示文案作为 aria-label，且位于管理与测速左侧", () => {
    render(
      <EndpointField
        id="baseUrl"
        label="Base URL"
        value=""
        onChange={vi.fn()}
        placeholder="https://api.example.com"
        hintInTooltip
        hint="填写兼容 Claude API 的服务端点地址，不要以斜杠结尾"
        onManageClick={vi.fn()}
      />,
    );

    const bulb = screen.getByRole("button", {
      name: "填写兼容 Claude API 的服务端点地址，不要以斜杠结尾",
    });
    const manage = screen.getByRole("button", { name: "管理和测速" });
    expect(
      bulb.compareDocumentPosition(manage) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    // 提示不再以可见文案条的形式渲染
    expect(
      screen.queryByText("填写兼容 Claude API 的服务端点地址，不要以斜杠结尾"),
    ).not.toBeInTheDocument();
  });
});
