import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { renderInlineMarkdown } from "@/components/sessions/SessionInlineMarkdown";

const text = (input: string, query?: string) => {
  const { container } = render(<div>{renderInlineMarkdown(input, query)}</div>);
  return container;
};

describe("renderInlineMarkdown", () => {
  it("清洗标题符并保留正文", () => {
    const c = text("## 研究 FPS 优化方案");
    expect(c.textContent).toBe("研究 FPS 优化方案");
    expect(c.textContent).not.toContain("#");
  });

  it("清洗引用符", () => {
    expect(text("> 这是一段引用").textContent).toBe("这是一段引用");
  });

  it("清洗列表符", () => {
    expect(text("- 第一点\n- 第二点").textContent).toBe("第一点 第二点");
    expect(text("1. 第一步").textContent).toBe("第一步");
  });

  it("清洗围栏并保留代码内容", () => {
    const c = text("```ts\nconst a = 1;\n```");
    expect(c.textContent).toBe("const a = 1;");
    expect(c.textContent).not.toContain("```");
  });

  it("清洗分隔线", () => {
    expect(text("----").textContent).toBe("");
  });

  it("渲染粗体与行内码，不露出标记", () => {
    const c = text("**FPS优化方案** 与 `useEffect`");
    expect(c.textContent).toBe("FPS优化方案 与 useEffect");
    expect(c.textContent).not.toContain("**");
    expect(c.querySelector("strong")).not.toBeNull();
    expect(c.querySelector("code")).not.toBeNull();
  });

  it("渲染斜体", () => {
    const c = text("*强调*");
    expect(c.textContent).toBe("强调");
    expect(c.querySelector("em")).not.toBeNull();
  });

  it("链接只取文字，不产生可点击元素", () => {
    const c = text("[点我](https://example.com)");
    expect(c.textContent).toBe("点我");
    expect(c.querySelector("a")).toBeNull();
  });

  it("搜索高亮与行内样式共存", () => {
    const c = text("**FPS优化方案**", "FPS");
    expect(c.querySelector("mark")).not.toBeNull();
    expect(c.querySelector("mark")?.textContent).toBe("FPS");
    expect(c.querySelector("strong")).not.toBeNull();
    expect(c.textContent).not.toContain("**");
  });

  it("链接文字同样参与高亮", () => {
    const c = text("[FPS 文档](https://example.com)", "FPS");
    expect(c.querySelector("mark")?.textContent).toBe("FPS");
    expect(c.querySelector("a")).toBeNull();
  });
});
