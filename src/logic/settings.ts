export function parseBooleanSetting(raw: string, defaultValue: boolean): boolean {
  const normalized = raw.trim().toLowerCase();
  if (normalized === "") return defaultValue;
  if (normalized === "0" || normalized === "false") return false;
  if (normalized === "1" || normalized === "true") return true;
  return defaultValue;
}
