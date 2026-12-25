import { readFile } from "node:fs/promises";
import path from "node:path";
import { describe, expect, it } from "vitest";

const root = path.resolve(import.meta.dirname, "../..");

describe("release version modes", () => {
  it("uses the explicit product version source for public builds", async () => {
    const source = JSON.parse(
      await readFile(path.join(root, "release-version.json"), "utf8"),
    );
    const builder = await readFile(
      path.join(root, "scripts/build-release.ps1"),
      "utf8",
    );

    expect(source).toEqual({ baseVersion: "1.0.1", deliveryRevision: 6 });
    expect(builder).toContain("ValidateSet('candidate', 'public-release')");
    expect(builder).toContain("-PublicBaseVersion");
    expect(builder).toContain("--config");
  });

  it("validates a public GitHub tag and builds every platform with the base-only override", async () => {
    const workflow = await readFile(
      path.join(root, ".github/workflows/release.yml"),
      "utf8",
    );

    expect(
      workflow.match(
        /--mode public-release --validate-public-tag \"\$GITHUB_REF_NAME\" --verify-candidate-sources/g,
      ),
    ).toHaveLength(2);
    expect(workflow.match(/tauri build --config/g)).toHaveLength(4);
    expect(workflow).toContain('VERSION="v${RELEASE_VERSION}"');
    expect(workflow).toContain("VERSION: v${{ env.RELEASE_VERSION }}");
    expect(workflow).toContain("K-Switch-v${{ env.RELEASE_VERSION }}");
    expect(workflow).toContain("name: K-Switch ${{ env.RELEASE_VERSION }}");
  });
});
