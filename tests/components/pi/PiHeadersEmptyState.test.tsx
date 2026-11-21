import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import { PiHeadersEditor } from "@/components/pi/PiHeadersEditor";

describe("请求头为空时隐藏列标题", () => {
  it("无请求头行时只保留区块标题与模板操作，不显示头名称/值", () => {
    render(<PiHeadersEditor rows={[]} onChange={vi.fn()} />);

    expect(screen.getByText("pi.form.headers")).toBeInTheDocument();
    expect(
      screen.queryByText("pi.headerTemplates.name"),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByText("pi.headerTemplates.value"),
    ).not.toBeInTheDocument();
  });

  it("已有请求头行时恢复列标题", () => {
    render(
      <PiHeadersEditor
        rows={[{ id: "row-1", name: "X-Test", value: "1" }]}
        onChange={vi.fn()}
      />,
    );

    expect(screen.getByText("pi.headerTemplates.name")).toBeInTheDocument();
    expect(screen.getByText("pi.headerTemplates.value")).toBeInTheDocument();
  });
});
