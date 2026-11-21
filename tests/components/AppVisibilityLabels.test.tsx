import { readFileSync } from "node:fs";

import { describe, expect, it } from "vitest";

import { APP_META } from "@/components/settings/AppVisibilitySettings";

const LOCALES = ["zh", "en", "ja"] as const;

const readLocale = (lang: string): Record<string, unknown> =>
  JSON.parse(readFileSync(`src/i18n/locales/${lang}.json`, "utf8"));

const resolveKey = (dict: Record<string, unknown>, key: string): unknown =>
  key.split(".").reduce<unknown>((node, part) => {
    if (node && typeof node === "object") {
      return (node as Record<string, unknown>)[part];
    }
    return undefined;
  }, dict);

describe("设置页应用标签不泄漏原始 i18n key", () => {
  it.each(LOCALES)("%s：每个 APP_META nameKey 都能解析为可读文案", (lang) => {
    const dict = readLocale(lang);
    for (const meta of Object.values(APP_META)) {
      const value = resolveKey(dict, meta.nameKey);
      expect(value, `${lang} 缺少 ${meta.nameKey}`).toEqual(expect.any(String));
      expect(value as string).not.toMatch(/^apps\./);
    }
  });

  it("pi 的标签就是产品名 pi", () => {
    for (const lang of LOCALES) {
      expect(resolveKey(readLocale(lang), "apps.pi")).toBe("pi");
    }
  });
});
