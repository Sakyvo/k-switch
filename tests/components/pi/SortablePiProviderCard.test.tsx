import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { DndContext } from "@dnd-kit/core";
import { SortableContext } from "@dnd-kit/sortable";

import { SortablePiProviderCard } from "@/components/pi/SortablePiProviderCard";
import type { PiProviderEntry } from "@/lib/api/pi";

const buildEntry = (
  overrides: Partial<PiProviderEntry> = {},
): PiProviderEntry => ({
  key: "胖猫商店",
  config: {
    api: "openai-completions",
    baseUrl: "https://a.example/v1",
    models: [{ id: "m1" }, { id: "m2" }],
  },
  builtinInheritance: false,
  modelsCount: 2,
  ...overrides,
});

interface Handlers {
  onEdit?: (e: PiProviderEntry) => void;
  onDelete?: (e: PiProviderEntry) => void;
  onDuplicate?: (e: PiProviderEntry) => void;
  onOpenWebsite?: (url: string) => void;
}

function renderCard(entry: PiProviderEntry, handlers: Handlers = {}) {
  return render(
    <DndContext>
      <SortableContext items={[entry.key]}>
        <SortablePiProviderCard
          entry={entry}
          onEdit={handlers.onEdit ?? vi.fn()}
          onDelete={handlers.onDelete ?? vi.fn()}
          onDuplicate={handlers.onDuplicate ?? vi.fn()}
          onOpenWebsite={handlers.onOpenWebsite ?? vi.fn()}
        />
      </SortableContext>
    </DndContext>,
  );
}

describe("SortablePiProviderCard", () => {
  it("root never animates transform via transition-all (drag must feel 1:1 with pointer)", () => {
    // 094: transition-all duration-300 会给每帧 transform 套阻尼,产生粘滞感;
    // 与 Codex SortableProviderCard 同构:transform 由 dnd-kit inline style 直写。
    const { container } = renderCard(buildEntry());
    const root = container.firstElementChild as HTMLElement;
    expect(root.className).not.toContain("transition-all");
    expect(root.className).not.toContain("duration-300");
  });

  it("follows the main-card visual syntax without shadow or backdrop blur", () => {
    const { container } = renderCard(buildEntry());
    const root = container.firstElementChild as HTMLElement;
    expect(root.className).toContain("rounded-xl");
    expect(root.className).toContain("border");
    expect(root.className).not.toContain("shadow-md");
    expect(root.className).not.toContain("backdrop-blur");
  });

  it("shows provider name, stripped-style baseUrl and no api field in the subtitle", () => {
    renderCard(buildEntry());
    expect(screen.getByText("胖猫商店")).toBeInTheDocument();
    expect(screen.queryByText(/openai-completions/)).not.toBeInTheDocument();
  });

  it("renders a rounded-square avatar (not a circle)", () => {
    const { container } = renderCard(buildEntry());
    expect(container.querySelector(".rounded-full")).toBeNull();
    expect(container.querySelector(".rounded-lg")).not.toBeNull();
  });

  it("follows upstream initials: per-word initials ≤2 chars; single word yields 1 char", () => {
    renderCard(buildEntry({ key: "Elysiver" }));
    expect(screen.getByText("E")).toBeInTheDocument();

    renderCard(buildEntry({ key: "Any Akane" }));
    expect(screen.getByText("AA")).toBeInTheDocument();

    renderCard(buildEntry({ key: "随时跑路" }));
    expect(screen.getByText("随")).toBeInTheDocument();
  });

  it("puts the model count next to the provider name (same row), none for builtin entries", () => {
    const { container } = renderCard(buildEntry());
    const heading = container.querySelector("h3");
    expect(heading?.parentElement?.textContent).toMatch(/modelsCount/);

    const { container: builtin } = renderCard(
      buildEntry({
        builtinInheritance: true,
        modelsCount: 0,
        config: { baseUrl: "https://anthropic.example" },
      }),
    );
    expect(builtin.textContent).not.toMatch(/modelsCount/);
  });

  it("has no terminal button", () => {
    renderCard(buildEntry());
    expect(screen.queryByTitle("provider.openTerminal")).toBeNull();
  });

  it("keeps action buttons hidden until hover", () => {
    const { container } = renderCard(buildEntry());
    const actions = container.querySelector(".group-hover\\:opacity-100");
    expect(actions).not.toBeNull();
    expect(actions?.className).toContain("opacity-0");
  });

  it("opens the derived website link without a trailing /v1", () => {
    const onOpenWebsite = vi.fn();
    renderCard(buildEntry(), { onOpenWebsite });
    // 104：展示层已去除尾部 /v1
    fireEvent.click(screen.getByText("https://a.example"));
    expect(onOpenWebsite).toHaveBeenCalledWith("https://a.example");
  });

  it("opens the website link untouched when it has no /v1 suffix", () => {
    const onOpenWebsite = vi.fn();
    renderCard(buildEntry({ config: { baseUrl: "https://b.example/api" } }), {
      onOpenWebsite,
    });
    fireEvent.click(screen.getByText("https://b.example/api"));
    expect(onOpenWebsite).toHaveBeenCalledWith("https://b.example/api");
  });

  it("invokes edit, duplicate and delete handlers", () => {
    const onEdit = vi.fn();
    const onDuplicate = vi.fn();
    const onDelete = vi.fn();
    const entry = buildEntry();
    renderCard(entry, { onEdit, onDuplicate, onDelete });

    fireEvent.click(screen.getByTitle("common.edit"));
    expect(onEdit).toHaveBeenCalledWith(entry);

    fireEvent.click(screen.getByTitle("common.duplicate"));
    expect(onDuplicate).toHaveBeenCalledWith(entry);

    fireEvent.click(screen.getByTitle("common.delete"));
    fireEvent.click(screen.getByRole("button", { name: "再次点击删除" }));
    expect(onDelete).toHaveBeenCalledWith(entry);
  });
});
