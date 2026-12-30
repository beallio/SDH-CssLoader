import type { CustomStore, CustomStoreTheme, Theme, UpdateStatus } from "../ThemeTypes";
import type { MinimalCSSThemeInfo } from "../apiTypes";

export function clearRemovedStoreUpdates(
  statuses: UpdateStatus[],
  installed: Pick<Theme, "id" | "source">[],
  stores: CustomStore[]
): UpdateStatus[] {
  const removed = new Set<string>();
  for (const { id, source } of installed) {
    if (source?.kind === "store" && !stores.some((store) => store.url === source.location)) {
      removed.add(id);
    }
  }
  if (!removed.size) return statuses;
  return statuses.map((status) => (removed.has(status[0]) ? [status[0], "local", false] : status));
}

export function compareThemeUpdates(
  installed: Pick<Theme, "id" | "version" | "source">[],
  deckThemes: MinimalCSSThemeInfo[],
  stores: ReadonlyMap<string, Pick<CustomStoreTheme, "id" | "version">[]>
): UpdateStatus[] {
  const statuses: UpdateStatus[] = [];
  for (const { id, version, source } of installed) {
    if (source) {
      const entry = source.kind === "store" &&
        stores.get(source.location)?.find((theme) => theme.id === source.id);
      if (!entry) statuses.push([id, "local", false]);
      else statuses.push([id, entry.version === source.version ? "installed" : "outdated", false]);
    } else if (deckThemes.length) {
      const remote = deckThemes.find((theme) => theme.id === id || theme.name === id);
      if (!remote) statuses.push([id, "local", false]);
      else statuses.push([id, remote.version === version ? "installed" : "outdated", remote]);
    }
  }
  return statuses;
}
