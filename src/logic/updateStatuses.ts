import type { UpdateStatus } from "../ThemeTypes";

export function markInstalled(statuses: UpdateStatus[], themeId: string): UpdateStatus[] {
  return statuses.map((status) => (status[0] === themeId ? [themeId, "installed", false] : status));
}
