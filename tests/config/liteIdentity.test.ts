import { readFile } from "node:fs/promises";
import path from "node:path";
import { describe, expect, it } from "vitest";
import {
  ENV_BANNER_DISMISSED_SESSION_KEY,
  CLAUDE_COMMON_CONFIG_STORAGE_KEY,
  CODEX_COMMON_CONFIG_STORAGE_KEY,
  GEMINI_COMMON_CONFIG_STORAGE_KEY,
  LANGUAGE_STORAGE_KEY,
  LAST_APP_STORAGE_KEY,
  LAST_VIEW_STORAGE_KEY,
  DEFAULT_PROXY_PORT,
  DEFAULT_WEBDAV_ROOT,
  PRODUCT_NAME,
  THEME_STORAGE_KEY,
  UPDATE_DISMISSED_VERSION_STORAGE_KEY,
} from "@/config/liteIdentity";

const root = path.resolve(import.meta.dirname, "../..");

const readJson = async (relativePath: string) =>
  JSON.parse(await readFile(path.join(root, relativePath), "utf8"));

const findUnqualifiedProductNames = (
  value: unknown,
  pathParts: string[] = [],
): string[] => {
  const messagePath = pathParts.join(".");
  if (
    messagePath === "settings.aboutLite.summary" ||
    messagePath === "settings.aboutLite.attributionHint" ||
    messagePath === "settings.aboutLite.copyrightNotice"
  ) {
    return [];
  }
  // 115：迁移向导直呼来源产品（官方 CC Switch）才能分辨数据归属
  if (messagePath.startsWith("migration.official.")) {
    return [];
  }
  if (typeof value === "string") {
    return /CC Switch(?! Lite)/.test(value) ? [messagePath] : [];
  }
  if (!value || typeof value !== "object") return [];
  return Object.entries(value).flatMap(([key, child]) =>
    findUnqualifiedProductNames(child, [...pathParts, key]),
  );
};

describe("K Switch identity", () => {
  it("exposes Lite-owned frontend defaults", () => {
    expect(PRODUCT_NAME).toBe("K Switch");
    expect(DEFAULT_PROXY_PORT).toBe(15731);
    expect(DEFAULT_WEBDAV_ROOT).toBe("k-switch-sync");
    expect(THEME_STORAGE_KEY).toBe("k-switch-theme");
  });

  it("keeps renderer preferences in the K Switch storage namespace", () => {
    expect(LAST_APP_STORAGE_KEY).toBe("k-switch-last-app");
    expect(LAST_VIEW_STORAGE_KEY).toBe("k-switch-last-view");
    expect(LANGUAGE_STORAGE_KEY).toBe("k-switch-language");
    expect(ENV_BANNER_DISMISSED_SESSION_KEY).toBe(
      "k-switch-env-banner-dismissed",
    );
    expect(UPDATE_DISMISSED_VERSION_STORAGE_KEY).toBe(
      "k-switch:update:dismissed-version",
    );
    expect(CLAUDE_COMMON_CONFIG_STORAGE_KEY).toBe(
      "k-switch:common-config-snippet",
    );
    expect(CODEX_COMMON_CONFIG_STORAGE_KEY).toBe(
      "k-switch:codex-common-config-snippet",
    );
    expect(GEMINI_COMMON_CONFIG_STORAGE_KEY).toBe(
      "k-switch:gemini-common-config-snippet",
    );
  });

  it("binds renderer preference consumers to Lite-owned keys", async () => {
    const consumers = new Map<string, string[]>([
      [
        "src/App.tsx",
        [
          "LAST_APP_STORAGE_KEY",
          "LAST_VIEW_STORAGE_KEY",
          "ENV_BANNER_DISMISSED_SESSION_KEY",
        ],
      ],
      ["src/components/AppSwitcher.tsx", ["LAST_APP_STORAGE_KEY"]],
      ["src/i18n/index.ts", ["LANGUAGE_STORAGE_KEY"]],
      ["src/hooks/useSettings.ts", ["LANGUAGE_STORAGE_KEY"]],
      ["src/hooks/useSettingsForm.ts", ["LANGUAGE_STORAGE_KEY"]],
      [
        "src/contexts/UpdateContext.tsx",
        ["UPDATE_DISMISSED_VERSION_STORAGE_KEY"],
      ],
      [
        "src/components/providers/forms/hooks/useCommonConfigSnippet.ts",
        ["CLAUDE_COMMON_CONFIG_STORAGE_KEY"],
      ],
      [
        "src/components/providers/forms/hooks/useCodexCommonConfig.ts",
        ["CODEX_COMMON_CONFIG_STORAGE_KEY"],
      ],
      [
        "src/components/providers/forms/hooks/useGeminiCommonConfig.ts",
        ["GEMINI_COMMON_CONFIG_STORAGE_KEY"],
      ],
    ]);

    for (const [relativePath, identityKeys] of consumers) {
      const source = await readFile(path.join(root, relativePath), "utf8");
      for (const identityKey of identityKeys) {
        expect(source, relativePath).toContain(identityKey);
      }
    }
  });

  it("publishes K Switch product metadata independently from upstream", async () => {
    const packageJson = await readJson("package.json");
    const tauriConfig = await readJson("src-tauri/tauri.conf.json");
    const windowsConfig = await readJson("src-tauri/tauri.windows.conf.json");
    const cargoToml = await readFile(
      path.join(root, "src-tauri/Cargo.toml"),
      "utf8",
    );

    expect(packageJson).toMatchObject({
      name: "k-switch",
      version: "1.0.1+6",
    });
    expect(tauriConfig).toMatchObject({
      productName: "K Switch",
      version: "1.0.1+6",
      identifier: "com.kswitch.app",
    });
    expect(windowsConfig.app.windows[0].title).toBe("K Switch");
    expect(cargoToml).toContain('name = "k-switch"');
    expect(cargoToml).toContain('version = "1.0.1+6"');
  });

  it("binds the renderer to the Lite-owned theme key", async () => {
    const mainSource = await readFile(path.join(root, "src/main.tsx"), "utf8");
    const providerSource = await readFile(
      path.join(root, "src/components/theme-provider.tsx"),
      "utf8",
    );

    expect(mainSource).toContain("storageKey={THEME_STORAGE_KEY}");
    expect(mainSource).not.toContain('storageKey="cc-switch-theme"');
    expect(providerSource).toContain("storageKey = THEME_STORAGE_KEY");
    expect(providerSource).not.toContain('storageKey = "cc-switch-theme"');
  });

  it("binds native integration names to the K Switch identity", async () => {
    const autoLaunch = await readFile(
      path.join(root, "src-tauri/src/auto_launch.rs"),
      "utf8",
    );
    const claudeDesktop = await readFile(
      path.join(root, "src-tauri/src/claude_desktop_config.rs"),
      "utf8",
    );
    const runtime = await readFile(
      path.join(root, "src-tauri/src/lib.rs"),
      "utf8",
    );

    expect(autoLaunch).toContain("crate::identity::PRODUCT_NAME");
    expect(claudeDesktop).toContain(
      "crate::identity::CLAUDE_DESKTOP_PROFILE_ID",
    );
    expect(runtime).toContain(".tooltip(crate::identity::PRODUCT_NAME)");
    expect(runtime).toContain("crate::identity::LOG_FILE_STEM");
  });

  it("registers K Switch deep links without consulting the upstream Linux handler", async () => {
    const runtime = await readFile(
      path.join(root, "src-tauri/src/lib.rs"),
      "utf8",
    );

    expect(runtime).toContain("app.deep_link().register_all()");
    expect(runtime).not.toContain("cc-switch-handler.desktop");
  });

  it("ships without an automatic updater or upstream release endpoint", async () => {
    const tauriConfig = await readJson("src-tauri/tauri.conf.json");
    const runtime = await readFile(
      path.join(root, "src-tauri/src/lib.rs"),
      "utf8",
    );
    const rendererEntry = await readFile(
      path.join(root, "src/main.tsx"),
      "utf8",
    );
    const app = await readFile(path.join(root, "src/App.tsx"), "utf8");
    const tray = await readFile(
      path.join(root, "src-tauri/src/tray.rs"),
      "utf8",
    );

    expect(tauriConfig.bundle.createUpdaterArtifacts).toBe(false);
    expect(tauriConfig.plugins.updater).toBeUndefined();
    expect(JSON.stringify(tauriConfig)).not.toContain(
      "farion1231/cc-switch/releases",
    );
    expect(runtime).not.toContain("tauri_plugin_updater");
    expect(rendererEntry).not.toContain("UpdateProvider");
    expect(app).not.toContain("UpdateBadge");
    expect(tray).not.toContain("https://ccswitch.io");
    expect(tray).not.toContain('"open_website"');
  });

  it("uses the K Switch product name in every supported locale", async () => {
    for (const locale of ["en", "zh", "ja"]) {
      const messages = await readJson(`src/i18n/locales/${locale}.json`);
      expect(messages.app.title).toBe("K Switch");
      expect(messages.settings.webdavSync.remoteRootDefault).toContain(
        "k-switch-sync",
      );
      expect(messages.settings.skillStorage.ccSwitch).toBe("K Switch");
      expect(messages.settings.skillStorage.ccSwitchHint).toContain(
        "~/.k-switch/skills/",
      );
      expect(messages.settings.browsePlaceholderApp).toContain(".k-switch");
      expect(findUnqualifiedProductNames(messages), locale).toEqual([]);
    }
  });

  it("main window brand area keeps only the settings icon (125)", async () => {
    const appSource = await readFile(path.join(root, "src/App.tsx"), "utf8");

    // 125: 左上角蓝色品牌文字已移除,只留设置图标按钮(接管态变绿)
    expect(appSource).not.toContain("{PRODUCT_NAME}");
    expect(appSource).not.toMatch(/>\s*CC Switch\s*</);
    expect(appSource).toContain('title={t("common.settings")}');
    expect(appSource).toContain("isCurrentAppTakeoverActive");
  });

  it("uses K Switch identifiers in macOS and Linux package metadata", async () => {
    const infoPlist = await readFile(
      path.join(root, "src-tauri/Info.plist"),
      "utf8",
    );
    const desktopEntry = await readFile(
      path.join(root, "flatpak/com.kswitch.app.desktop"),
      "utf8",
    );
    const metainfo = await readFile(
      path.join(root, "flatpak/com.kswitch.app.metainfo.xml"),
      "utf8",
    );
    const manifest = await readFile(
      path.join(root, "flatpak/com.kswitch.app.yml"),
      "utf8",
    );

    expect(infoPlist).toContain("K Switch Deep Link");
    expect(infoPlist).toContain("<string>k-switch</string>");
    expect(desktopEntry).toContain("Name=K Switch");
    expect(desktopEntry).toContain("Exec=k-switch");
    expect(desktopEntry).toContain("Icon=com.kswitch.app");
    expect(metainfo).toContain("<id>com.kswitch.app</id>");
    expect(metainfo).toContain("<binary>k-switch</binary>");
    expect(manifest).toContain("id: com.kswitch.app");
    expect(manifest).toContain("command: k-switch");
  });

  it("keeps crash logs, settings, and environment backups in K Switch storage", async () => {
    for (const relativePath of [
      "src-tauri/src/panic_hook.rs",
      "src-tauri/src/settings.rs",
      "src-tauri/src/services/env_manager.rs",
    ]) {
      const source = await readFile(path.join(root, relativePath), "utf8");
      // ADR 0011:均通过数据目录解析得到落点,不再自行拼接主目录
      expect(source).toMatch(
        /(get_app_config_dir\(\)|resolve_data_dir\(\)|APP_CONFIG_DIR_NAME)/,
      );
      expect(source).not.toMatch(
        /get_home_dir\(\)\s*\.join\(crate::identity::APP_CONFIG_DIR_NAME\)/,
      );
      expect(source).not.toContain('.join(".cc-switch")');
    }
  });
});
