import { describe, expect, it } from "vitest";
import {
  APP_ORDER,
  getFirstVisibleApp,
  moveApp,
  resolveAppOrder,
} from "@/lib/appOrder";
import type { VisibleApps } from "@/types";

const allVisible: VisibleApps = {
  claude: true,
  "claude-desktop": true,
  codex: true,
  gemini: true,
  opencode: true,
  openclaw: true,
  hermes: true,
  pi: true,
};

const allHidden: VisibleApps = {
  claude: false,
  "claude-desktop": false,
  codex: false,
  gemini: false,
  opencode: false,
  openclaw: false,
  hermes: false,
  pi: false,
};

describe("APP_ORDER", () => {
  it("lists apps in the canonical order", () => {
    expect(APP_ORDER).toEqual([
      "claude",
      "codex",
      "pi",
      "opencode",
      "hermes",
      "openclaw",
      "gemini",
      "claude-desktop",
    ]);
  });

  it("contains each app exactly once", () => {
    expect(new Set(APP_ORDER).size).toBe(8);
  });
});

describe("getFirstVisibleApp", () => {
  it("returns the first visible app in canonical order", () => {
    expect(getFirstVisibleApp(allVisible)).toBe("claude");
    expect(getFirstVisibleApp({ ...allVisible, claude: false })).toBe("codex");
    expect(
      getFirstVisibleApp({
        ...allVisible,
        claude: false,
        codex: false,
        pi: false,
      }),
    ).toBe("opencode");
    expect(
      getFirstVisibleApp({
        ...allVisible,
        claude: false,
        codex: false,
        pi: false,
        opencode: false,
        hermes: false,
        openclaw: false,
        gemini: false,
      }),
    ).toBe("claude-desktop");
  });

  it("falls back to claude when nothing is visible", () => {
    expect(getFirstVisibleApp(allHidden)).toBe("claude");
  });

  it("honours a custom order and backfills missing apps canonically", () => {
    expect(
      getFirstVisibleApp({ ...allVisible, claude: false }, ["pi", "codex"]),
    ).toBe("pi");
  });
});

describe("resolveAppOrder", () => {
  it("returns the canonical order when no custom order is stored", () => {
    expect(resolveAppOrder(null)).toEqual(APP_ORDER);
    expect(resolveAppOrder([])).toEqual(APP_ORDER);
  });

  it("keeps the custom order and backfills apps that are missing", () => {
    expect(resolveAppOrder(["pi", "claude"])).toEqual([
      "pi",
      "claude",
      "codex",
      "opencode",
      "hermes",
      "openclaw",
      "gemini",
      "claude-desktop",
    ]);
  });

  it("drops unknown ids from a stored order", () => {
    expect(resolveAppOrder(["pi", "nope" as never])).toEqual([
      "pi",
      ...APP_ORDER.filter((id) => id !== "pi"),
    ]);
  });
});

describe("moveApp", () => {
  it("moves an app and leaves the rest in order", () => {
    expect(moveApp(["a", "b", "c"] as never, 0, 2)).toEqual(["b", "c", "a"]);
  });

  it("ignores out-of-range or no-op moves", () => {
    const order = ["a", "b"] as never[];
    expect(moveApp(order, -1, 1)).toEqual(order);
    expect(moveApp(order, 0, 5)).toEqual(order);
    expect(moveApp(order, 1, 1)).toEqual(order);
  });
});
