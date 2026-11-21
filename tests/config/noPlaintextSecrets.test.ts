import { readFile } from "node:fs/promises";
import path from "node:path";
import { expect, it } from "vitest";

const root = path.resolve(import.meta.dirname, "../..");

it("keeps only explicit API-key placeholders in the deep-link fixture", async () => {
  const source = await readFile(path.join(root, "deplink.html"), "utf8");
  const keyLikeValues = source.match(/(?:ctx7)?sk-[A-Za-z0-9_-]{20,}/g) ?? [];

  expect(keyLikeValues.filter((value) => !value.endsWith("-here"))).toEqual([]);
});
