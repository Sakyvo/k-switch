import fs from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";

const root = process.cwd();
const tauriConfig = JSON.parse(
  fs.readFileSync(path.join(root, "src-tauri", "tauri.conf.json"), "utf8"),
);
const templatePath = path.join(
  root,
  "src-tauri",
  tauriConfig.bundle.windows.nsis.template,
);
const template = fs.readFileSync(templatePath, "utf8");

describe("NSIS installer completion flow", () => {
  it("uses only NSIS includes supplied by the bundled toolchain", () => {
    expect(template).not.toContain("RestartManager.nsh");
    expect(template).toContain('!include "utils.nsh"');
  });

  it("continues directly to the finish page after installation", () => {
    expect(template).toContain("!insertmacro MUI_PAGE_INSTFILES");
    expect(template).toContain("!insertmacro MUI_PAGE_FINISH");
    expect(template).not.toContain("MUI_FINISHPAGE_NOAUTOCLOSE");
  });

  it("unchecks desktop shortcut creation when the shortcut already exists", () => {
    expect(template).toContain(
      "!define MUI_PAGE_CUSTOMFUNCTION_SHOW ConfigureFinishPage",
    );
    expect(template).toContain("Var DesktopShortcutExisted");
    expect(template).toContain(
      'IfFileExists "$DESKTOP\\${PRODUCTNAME}.lnk" 0 +2',
    );
    expect(template).toContain("StrCpy $DesktopShortcutExisted 1");
    expect(template).toContain("${If} $DesktopShortcutExisted = 1");
    expect(template).toContain(
      "SendMessage $mui.FinishPage.ShowReadme ${BM_SETCHECK} ${BST_UNCHECKED} 0",
    );
  });
});
