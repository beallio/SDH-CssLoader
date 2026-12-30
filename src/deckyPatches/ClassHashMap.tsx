import { classMap } from "@decky/ui";
import { callBackendAs, toast } from "../python";

export var classHashMap = new Map<string, string>();

function isNameMap(value: unknown): value is Record<string, string> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Fills the map from Decky's class modules at once, then from CSS Loader's class mappings, which name almost every class. */
export async function initializeClassHashMap() {
  const map = new Map<string, string>();
  // Skip localization tables; they are not class modules.
  for (const module of classMap.filter((m) => Object.keys(m).length < 1000)) {
    for (const [name, hash] of Object.entries(module)) {
      // Skip non-class values such as breakpoints ("800px"); class hashes never start with a digit.
      if (typeof hash !== "string" || !isNaN(Number(hash.charAt(0)))) continue;
      if (!map.has(hash)) map.set(hash, name);
    }
  }
  classHashMap = map;

  const res = await callBackendAs(isNameMap, "get_class_names");
  if (!res.success) {
    toast("Unminify Mode", `Using Decky class names only: ${res.result}`);
    return;
  }
  for (const [hash, name] of Object.entries(res.result)) map.set(hash, name);
}
