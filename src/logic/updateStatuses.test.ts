import assert from "node:assert/strict";
import test from "node:test";
import type { UpdateStatus } from "../ThemeTypes";
import { getOutdatedThemeIds, markInstalled } from "./updateStatuses.ts";

test("Update All keeps earlier successes and other entries", () => {
  const remote = { id: "x", name: "x", version: "2" } as unknown as UpdateStatus[2];
  let statuses: UpdateStatus[] = [
    ["a", "outdated", remote],
    ["b", "outdated", remote],
    ["c", "outdated", remote],
    ["local", "local", false],
  ];
  // Each install reads the statuses current at that moment; "b" fails and is not marked.
  for (const [id, installed] of [["a", true], ["b", false], ["c", true]] as const) {
    if (installed) statuses = markInstalled(statuses, id);
  }
  assert.deepEqual(statuses, [
    ["a", "installed", false],
    ["b", "outdated", remote],
    ["c", "installed", false],
    ["local", "local", false],
  ]);
});

test("getOutdatedThemeIds returns unique outdated IDs present in localThemes", () => {
  const remote = { id: "x", name: "x", version: "2" } as unknown as UpdateStatus[2];
  const statuses: UpdateStatus[] = [
    ["a", "outdated", remote],
    ["b", "installed", remote],
    ["a", "outdated", remote],
    ["missing", "outdated", remote],
    ["local", "local", false],
    ["c", "outdated", remote],
  ];
  const localThemes = [{ id: "a" }, { id: "b" }, { id: "c" }, { id: "local" }];
  assert.deepEqual(getOutdatedThemeIds(statuses, localThemes), ["a", "c"]);
});
