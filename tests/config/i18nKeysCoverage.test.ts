import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

import { describe, expect, it } from "vitest";

const root = resolve(import.meta.dirname, "../..");

const walk = (o: Record<string, unknown>, p = ""): string[] =>
  Object.entries(o).flatMap(([k, v]) =>
    v && typeof v === "object" && !Array.isArray(v)
      ? walk(v as Record<string, unknown>, p ? `${p}.${k}` : k)
      : [p ? `${p}.${k}` : k],
  );

const sourceFiles = (dir: string): string[] => {
  const out: string[] = [];
  for (const name of readdirSync(dir)) {
    const f = join(dir, name);
    if (statSync(f).isDirectory()) {
      if (!/node_modules|\.target/.test(f)) out.push(...sourceFiles(f));
    } else if (/\.tsx?$/.test(name)) out.push(f);
  }
  return out;
};

const get = (o: Record<string, unknown>, key: string): unknown =>
  key.split(".").reduce<unknown>((acc, part) => {
    if (acc && typeof acc === "object") {
      return (acc as Record<string, unknown>)[part];
    }
    return undefined;
  }, o);

describe("i18n 键覆盖（115）", () => {
  const locales = Object.fromEntries(
    ["zh", "en", "ja"].map((l) => [
      l,
      JSON.parse(
        readFileSync(join(root, `src/i18n/locales/${l}.json`), "utf8"),
      ) as Record<string, unknown>,
    ]),
  ) as Record<"zh" | "en" | "ja", Record<string, unknown>>;

  it("三语键集完全一致", () => {
    const zh = walk(locales.zh).sort();
    for (const l of ["en", "ja"] as const) {
      const other = walk(locales[l]).sort();
      expect(other, l).toEqual(zh);
    }
  });

  it("源码中无 defaultValue 兜底的字面 t() 键三语齐备", () => {
    const missing = new Set<string>();
    const rx = /\bt\(\s*(["'])([a-zA-Z][a-zA-Z0-9_.]*)\1([\s\S]{0,200}?)\)/g;
    for (const file of sourceFiles(join(root, "src"))) {
      const src = readFileSync(file, "utf8");
      let m: RegExpExecArray | null;
      while ((m = rx.exec(src))) {
        const key = m[2];
        if (/defaultValue\s*:/.test(m[3])) continue;
        for (const l of ["zh", "en", "ja"] as const) {
          if (get(locales[l], key) === undefined) missing.add(`${l}:${key}`);
        }
      }
    }
    expect([...missing].sort()).toEqual([]);
  });
});
