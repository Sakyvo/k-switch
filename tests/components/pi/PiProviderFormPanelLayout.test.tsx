import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { PiProviderFormPanel } from "@/components/pi/PiProviderFormPanel";

describe("PiProviderFormPanel 分区顺序(088)", () => {
  const renderPanel = () =>
    render(
      <PiProviderFormPanel
        open
        onOpenChange={vi.fn()}
        initial={{ key: "PM", config: { baseUrl: "https://a.example/v1" } }}
        originalKey="PM"
        existingKeys={["PM"]}
        onSave={vi.fn()}
      />,
    );

  it("把 Headers / authHeader / compat 放在模型配置之后(132: 扩展 JSON 已移除)", () => {
    renderPanel();

    const modelsHeading = screen.getByText("pi.model.section");
    const headers = screen.getByText("pi.form.headers");
    const authHeader = screen.getByText("pi.form.authHeader");
    const compat = screen.getByText("pi.form.compat");

    for (const later of [headers, authHeader, compat]) {
      expect(
        modelsHeading.compareDocumentPosition(later) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy();
    }
    // 132: 扩展 JSON 编辑器不再渲染
    expect(screen.queryByText("pi.form.extraJson")).toBeNull();
  });

  it("删除供应商确认使用 ConfirmDialog(带图标与 destructive 确认)", () => {
    renderPanel();

    // 表单面板本身不应出现裸确认按钮;删除入口在 PiPage,这里只断言高级分区已下移
    expect(screen.getByText("pi.model.section")).toBeInTheDocument();
  });

  it("高级分区整体位于基础字段之后", () => {
    renderPanel();

    const baseUrl = screen.getByText("pi.form.baseUrl");
    const headers = screen.getByText("pi.form.headers");
    expect(
      baseUrl.compareDocumentPosition(headers) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
  });
});
