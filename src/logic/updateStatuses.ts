import type { Theme, UpdateStatus } from "../ThemeTypes";

export function markInstalled(statuses: UpdateStatus[], themeId: string): UpdateStatus[] {
  return statuses.map((status) => (status[0] === themeId ? [themeId, "installed", false] : status));
}

export function getOutdatedThemeIds(
  statuses: UpdateStatus[],
  localThemes: Pick<Theme, "id">[]
): string[] {
  const localIds = new Set(localThemes.map((t) => t.id));
  const seen = new Set<string>();
  const outdated: string[] = [];
  for (const status of statuses) {
    const [id, state] = status;
    if (state === "outdated" && localIds.has(id) && !seen.has(id)) {
      seen.add(id);
      outdated.push(id);
    }
  }
  return outdated;
}
