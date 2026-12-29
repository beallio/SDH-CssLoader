import { callBackend, callBackendAs, isBoolean, isString, storeRead, toast } from "../../python";
import { globalState } from "../pythonRoot";
import { booleanStoreRead, stringStoreRead } from "./storeUtils";

export function enableServer() {
  return callBackend("enable_server");
}

export function disableServer() {
  return callBackend("disable_server");
}

export async function getServerState() {
  const deckyRes = await callBackendAs(isBoolean, "get_server_state");
  if (!deckyRes.success) {
    toast("Error fetching server state", deckyRes.result);
    return false;
  }
  return deckyRes.result;
}

export async function getWatchState() {
  const deckyRes = await callBackendAs(isBoolean, "get_watch_state");
  if (!deckyRes.success) {
    toast("Error fetching watch state", deckyRes.result);
    return false;
  }
  return deckyRes.result;
}

export async function getBetaTranslationsState() {
  return stringStoreRead("beta_translations");
}

export async function getMappingsFormat() {
  return (await stringStoreRead("mappings_format")) === "2.2" ? "2.2" : "2.1";
}

export function toggleWatchState(bool: boolean, onlyThisSession: boolean = false) {
  return callBackend("toggle_watch_state", bool, onlyThisSession);
}

// Todo: when i rewrite store interop, move this
export function setHiddenMotd(id: string) {
  return callBackend("store_write", "hiddenMotd", id);
}
export function getHiddenMotd() {
  return callBackendAs(isString, "store_read", "hiddenMotd");
}

export type MappingStatus = {
  format: "2.1" | "2.2" | null;
  version: string | null;
  fallback: boolean;
  cached: boolean;
  last_fetch: number | null;
};

function isMappingStatus(value: unknown): value is MappingStatus {
  return (
    typeof value === "object" &&
    value !== null &&
    "format" in value &&
    (value.format === null || value.format === "2.1" || value.format === "2.2") &&
    "version" in value &&
    (value.version === null || isString(value.version)) &&
    "fallback" in value &&
    isBoolean(value.fallback) &&
    "cached" in value &&
    isBoolean(value.cached) &&
    "last_fetch" in value &&
    (value.last_fetch === null || typeof value.last_fetch === "number")
  );
}

export async function getMappingStatus() {
  const res = await callBackendAs(isMappingStatus, "get_mapping_status");
  if (res.success) return res.result;
  toast("Could not read mapping status", res.result);
  return null;
}

export async function fetchClassMappings() {
  const res = await callBackendAs(
    (value): value is { success: boolean; message: string } =>
      typeof value === "object" &&
      value !== null &&
      "success" in value &&
      isBoolean(value.success) &&
      "message" in value &&
      isString(value.message),
    "fetch_class_mappings"
  );
  return res.success ? res.result : { success: false, message: res.result };
}
