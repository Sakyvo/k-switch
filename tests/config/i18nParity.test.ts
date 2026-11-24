import { readFile } from "node:fs/promises";
import path from "node:path";
import { describe, expect, it } from "vitest";

const root = path.resolve(__dirname, "../..");
const locales = ["zh", "en", "ja"] as const;

const loadLocale = async (locale: string) =>
  JSON.parse(
    await readFile(path.join(root, `src/i18n/locales/${locale}.json`), "utf8"),
  );

/** 把嵌套资源拍平成 "a.b.c" → 值,便于比较键集 */
const flatten = (
  value: Record<string, unknown>,
  prefix = "",
  out: Record<string, unknown> = {},
): Record<string, unknown> => {
  for (const [key, child] of Object.entries(value)) {
    const full = prefix ? `${prefix}.${key}` : key;
    if (child && typeof child === "object" && !Array.isArray(child)) {
      flatten(child as Record<string, unknown>, full, out);
    } else {
      out[full] = child;
    }
  }
  return out;
};

describe("i18n 三语键集一致(091)", () => {
  it("zh/en/ja 拥有完全相同的键集", async () => {
    const flattened = await Promise.all(
      locales.map(async (locale) => flatten(await loadLocale(locale))),
    );
    const [zh, en, ja] = flattened;

    const keys = (value: Record<string, unknown>) => Object.keys(value).sort();
    expect(keys(zh)).toEqual(keys(en));
    expect(keys(zh)).toEqual(keys(ja));
    expect(keys(zh).length).toBeGreaterThan(1000);
  });

  it("本批新增与改名的键在三语中都有值", async () => {
    const required = [
      "provider.editProviderNamed",
      "provider.addProviderNamed",
      "provider.confirmDuplicate",
      "settings.aboutLite.dataDir",
      "settings.aboutLite.dataDirFallback",
      "settings.aboutLite.projectRepository",
      "settings.aboutLite.copyright",
      "settings.aboutLite.copyrightNotice",
      "settings.aboutLite.originalCopyright",
      "settings.appConfigDir",
      "settings.appConfigDirDescription",
      "pi.prompt.missing",
      "pi.prompt.createHint",
      "pi.form.key",
      "pi.form.baseUrl",
      "providerForm.apiEndpoint",
      "provider.name",
      "common.selectModelTitle",
      "common.searchModels",
      "common.selectModelNoMatch",
      "common.clear",
    ];

    for (const locale of locales) {
      const flat = flatten(await loadLocale(locale));
      for (const key of required) {
        expect(
          typeof flat[key] === "string" && (flat[key] as string).length > 0,
          `${locale} 缺少 ${key}`,
        ).toBe(true);
      }
    }
  });

  it("本批移除的键在三语中都不存在", async () => {
    const removed = [
      "pi.orderDirty",
      "pi.saveOrder",
      "pi.orderSaved",
      "settings.aboutLite.distributionMode",
      "settings.aboutLite.portableMode",
      "settings.aboutLite.installedMode",
    ];

    for (const locale of locales) {
      const flat = flatten(await loadLocale(locale));
      for (const key of removed) {
        expect(flat[key], `${locale} 仍残留 ${key}`).toBeUndefined();
      }
    }
  });

  it("统一后的字段名在三语中取值一致(名称与 base url)", async () => {
    for (const locale of locales) {
      const flat = flatten(await loadLocale(locale));
      expect(flat["providerForm.apiEndpoint"]).toBe("base url");
      expect(flat["pi.form.baseUrl"]).toBe("base url");
    }
  });

  it("095: pi.prompt.missing 为简化后的短文案", async () => {
    const expected: Record<(typeof locales)[number], string> = {
      zh: "文件不存在",
      en: "File does not exist",
      ja: "ファイルが存在しません",
    };
    for (const locale of locales) {
      const flat = flatten(await loadLocale(locale));
      expect(flat["pi.prompt.missing"]).toBe(expected[locale]);
    }
  });
});
