import assert from "node:assert/strict";
import test from "node:test";
import type { ThemeSource } from "../ThemeTypes";
import type { MinimalCSSThemeInfo } from "../apiTypes";
import { clearRemovedStoreUpdates, compareThemeUpdates } from "./storeUpdates.ts";

const source: ThemeSource = {
  kind: "store",
  location: "https://example.org/themes.json",
  id: "entry",
  version: "v1",
  label: "Example",
};
const remote = { id: "shared", name: "Original", version: "2" } as MinimalCSSThemeInfo;

test("removing a store keeps its themes local without clearing other updates", () => {
  const other = { url: "https://example.org/other.json", name: "Other" };
  assert.deepEqual(
    clearRemovedStoreUpdates(
      [
        ["removed", "outdated", false],
        ["current", "installed", false],
        ["kept", "outdated", false],
        [remote.id, "outdated", remote],
      ],
      [
        { id: "removed", source },
        { id: "current", source },
        { id: "kept", source: { ...source, location: other.url } },
        { id: remote.id },
      ],
      [other]
    ),
    [
      ["removed", "local", false],
      ["current", "local", false],
      ["kept", "outdated", false],
      [remote.id, "outdated", remote],
    ]
  );
});

test("custom themes never match DeckThemes even with the same ID", () => {
  const local = { id: remote.id, version: "1" };
  for (const kind of ["link", "zip", "store"] as const) {
    assert.deepEqual(compareThemeUpdates([{ ...local, source: { ...source, kind } }], [remote], new Map()), [
      [local.id, "local", false],
    ]);
  }
  assert.deepEqual(compareThemeUpdates([local], [remote], new Map()), [[local.id, "outdated", remote]]);
});

test("updates use the original store, entry ID and index version even when DeckThemes is offline", () => {
  const other = "https://example.org/other.json";
  const stores = new Map([
    [source.location, [{ id: source.id, version: source.version }]],
    [other, [{ id: source.id, version: "v2" }]],
  ]);
  const statuses = compareThemeUpdates(
    [
      { id: "one", version: "1", source },
      { id: "two", version: "v2", source: { ...source, location: other } },
      { id: "three", version: "1", source: { ...source, id: "removed" } },
      { id: "four", version: "1", source: { ...source, location: "unavailable" } },
      { id: "deck", version: "1" },
    ],
    [],
    stores
  );
  assert.deepEqual(statuses, [
    ["one", "installed", false],
    ["two", "outdated", false],
    ["three", "local", false],
    ["four", "local", false],
  ]);
});

test("missing store data does not suppress DeckThemes name matches", () => {
  assert.deepEqual(
    compareThemeUpdates(
      [{ id: "custom", version: "1", source }, { id: remote.name, version: remote.version }],
      [remote],
      new Map()
    ),
    [["custom", "local", false], [remote.name, "installed", remote]]
  );
});
