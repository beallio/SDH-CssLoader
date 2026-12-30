import { call, fetchNoCors, toaster } from "@decky/api";
import { CssLoaderState } from "./state";
import {
  CustomStore,
  Theme,
  ThemeError,
  ThemeSource,
  isCustomStoreIndex,
  isPreparedTheme,
  isTheme,
  isThemeError,
} from "./ThemeTypes";
import { bulkThemeUpdateCheck } from "./logic/bulkThemeUpdateCheck";
import { clearRemovedStoreUpdates } from "./logic/storeUpdates";

export var globalState: CssLoaderState | undefined = undefined;

export function setStateClass(s: CssLoaderState): void {
  globalState = s;
}

type BackendResult<T> = { success: true; result: T } | { success: false; result: string };

export async function callBackend(method: string, ...args: unknown[]): Promise<BackendResult<unknown>> {
  try {
    return { success: true, result: await call<unknown[], unknown>(method, ...args) };
  } catch (e) {
    return { success: false, result: String(e) };
  }
}

export async function callBackendAs<T>(
  isResult: (value: unknown) => value is T,
  method: string,
  ...args: unknown[]
): Promise<BackendResult<T>> {
  const res = await callBackend(method, ...args);
  if (!res.success) return res;
  const { result } = res;
  return isResult(result)
    ? { success: true, result }
    : { success: false, result: `${method} returned an unexpected result` };
}

export const isString = (value: unknown): value is string => typeof value === "string";
export const isBoolean = (value: unknown): value is boolean => typeof value === "boolean";
const isNumber = (value: unknown): value is number => typeof value === "number";
const isNull = (value: unknown): value is null => value === null;
const isThemeList = (value: unknown): value is Theme[] => Array.isArray(value) && value.every(isTheme);
const isLoadErrors = (value: unknown): value is { fails: ThemeError[] } =>
  typeof value === "object" &&
  value !== null &&
  "fails" in value &&
  Array.isArray(value.fails) &&
  value.fails.every(isThemeError);

export function getHomePath() {
  return callBackendAs(isString, "get_home_path");
}

export function importImage(path: string) {
  return callBackendAs(isString, "import_image", path);
}

export function prepareTheme(kind: ThemeSource["kind"], location: string, id = "") {
  return callBackendAs(isPreparedTheme, "prepare_theme", kind, location, id);
}

export function commitTheme(token: string) {
  return callBackendAs(isNull, "commit_theme", token);
}

export function discardTheme(token: string) {
  return callBackendAs(isNull, "discard_theme", token);
}

export function fetchStore(url: string) {
  return callBackendAs(isCustomStoreIndex, "fetch_store", url);
}

export function fetchThemePath() {
  return callBackendAs(isString, "fetch_theme_path");
}

export function resolve(promise: Promise<any>, setter: any) {
  (async function () {
    let data = await promise;
    if (data.success) {
      console.debug("Got resolved", data, "promise", promise);
      setter(data.result);
    } else {
      console.warn("Resolve failed:", data, "promise", promise);
    }
  })();
}

let updateCheckTimeout: ReturnType<typeof setTimeout> | undefined;

export function clearUpdateCheckTimeout() {
  clearTimeout(updateCheckTimeout);
  updateCheckTimeout = undefined;
}

export async function scheduleCheckForUpdates() {
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  function recursiveCheck() {
    const timeout = setTimeout(async () => {
      // Putting this in the function as im not sure the value would update otherwise
      const { nextUpdateCheckTime } = globalState!.getPublicState();
      if (!(new Date().valueOf() > nextUpdateCheckTime)) {
        recursiveCheck();
        return;
      }
      try {
        const data = await bulkThemeUpdateCheck();
        if (data) {
          // 24hrs from now
          setGlobalState("updateStatuses", data);
        }
        setGlobalState("nextUpdateCheckTime", new Date().valueOf() + 24 * 60 * 60 * 1000);
      } catch (err) {
        console.log("Error Checking For Theme Updates", err);
      }
      recursiveCheck();
    }, 5 * 60 * 1000);
    updateCheckTimeout = timeout;
  }
  // Initially setting it
  // 24hrs from now
  setGlobalState("nextUpdateCheckTime", new Date().valueOf() + 24 * 60 * 60 * 1000);
  recursiveCheck();
}

export async function changePreset(themeName: string, themeList: Theme[]) {
  return new Promise(async (resolve) => {
    const { selectedPreset } = globalState!.getPublicState();

    if (selectedPreset) {
      // If you already have a preset enabled, since all currently enabled themes are part of that preset, you only need to disable it, not every theme
      await setThemeState(selectedPreset!.name, false);
    } else {
      // On the contrary, if you have no preset, you still do have to disable the current themes and then enable the preset
      await Promise.all(
        themeList.filter((e) => e.enabled).map((e) => setThemeState(e.name, false))
      );
    }

    if (themeName !== "None") {
      await setThemeState(themeName, true);
    }
    resolve(true);
  });
}

export async function getInstalledThemes(): Promise<any> {
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  const errorRes = await callBackendAs(isLoadErrors, "get_last_load_errors");
  if (errorRes.success) {
    setGlobalState("themeErrors", errorRes.result.fails);
  }
  const themeRes = await callBackendAs(isThemeList, "get_themes");
  if (themeRes.success) {
    setGlobalState("localThemeList", themeRes.result);
    return themeRes.result;
  }
}

export async function reloadBackend(): Promise<void> {
  return callBackendAs(isLoadErrors, "reset").then((res) => {
    return getInstalledThemes();
  });
}

export function getThemes() {
  return callBackendAs(isThemeList, "get_themes");
}

export function setThemeState(
  name: string,
  state: boolean,
  set_deps?: boolean,
  set_deps_value?: boolean
): Promise<any> {
  return callBackend("set_theme_state", name, state, set_deps ?? true, set_deps_value ?? true);
}

export function setPatchOfTheme(themeName: string, patchName: string, value: string): Promise<any> {
  return callBackend("set_patch_of_theme", themeName, patchName, value);
}

export function setComponentOfThemePatch(
  themeName: string,
  patchName: string,
  componentName: string,
  value: string
): Promise<any> {
  return callBackend("set_component_of_theme_patch", themeName, patchName, componentName, value);
}

export function toast(title: string, message: string) {
  try {
    return toaster.toast({
      title: title,
      body: message,
      duration: 8000,
    });
  } catch (e) {
    console.log("CSSLoader Toaster Error", e);
    return undefined;
  }
}

export function downloadThemeFromUrl(themeId: string): Promise<any> {
  const { apiUrl } = globalState!.getPublicState();
  return callBackend("download_theme_from_url", themeId, apiUrl);
}

export function deleteTheme(themeName: string): Promise<any> {
  return callBackend("delete_theme", themeName);
}

export function storeRead(key: string) {
  return callBackendAs(isString, "store_read", key);
}

export function storeWrite(key: string, value: string) {
  return callBackend("store_write", key, value);
}

export async function readCustomStores(): Promise<CustomStore[]> {
  const res = await storeRead("customStores");
  let stores: CustomStore[] = [];
  if (res.success && res.result) {
    try {
      const parsed: unknown = JSON.parse(res.result);
      if (Array.isArray(parsed)) {
        stores = parsed.filter(
          (store) => typeof store?.url === "string" && typeof store.name === "string"
        );
      }
    } catch {
      // An unreadable list must not prevent other themes from checking for updates.
    }
  }
  globalState!.setGlobalState("customStores", stores);
  return stores;
}

export async function saveCustomStores(stores: CustomStore[]) {
  const res = await storeWrite("customStores", JSON.stringify(stores));
  if (res.success) {
    const { selectedStoreUrl, updateStatuses, localThemeList } = globalState!.getPublicState();
    const statuses = clearRemovedStoreUpdates(updateStatuses, localThemeList, stores);
    if (statuses !== updateStatuses) globalState!.setGlobalState("updateStatuses", statuses);
    if (selectedStoreUrl && !stores.some((store) => store.url === selectedStoreUrl)) {
      globalState!.setGlobalState("selectedStoreUrl", "");
    }
    globalState!.setGlobalState("customStores", stores);
  }
  return res;
}


export function getBackendVersion(): Promise<any> {
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  return callBackendAs(isNumber, "get_backend_version").then((data) => {
    if (data.success) {
      setGlobalState("backendVersion", data.result);
    }
    return;
  });
}

export function dummyFunction() {
  return callBackendAs(isBoolean, "dummy_function");
}

export function genericGET(fetchUrl: string, authToken?: string | undefined) {
  return fetchNoCors(fetchUrl, {
    method: "GET",
    headers: authToken
      ? {
          Authorization: `Bearer ${authToken}`,
        }
      : {},
  })
    .then((res) => {
      if (res.ok) {
        return res.json();
      }
      throw new Error(`Res not OK!, code ${res.status}`);
    })
    .then((json) => {
      if (json) {
        return json;
      }
      throw new Error(`No json returned!`);
    })
    .catch((err) => {
      console.error(`Error fetching ${fetchUrl}`, err);
    });
}

export function unpinTheme(id: string) {
  const { unpinnedThemes } = globalState!.getPublicState();
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  const newArr = [...unpinnedThemes, id];
  setGlobalState("unpinnedThemes", newArr);
  return storeWrite("unpinnedThemes", JSON.stringify(newArr));
}

export function pinTheme(id: string) {
  const { unpinnedThemes } = globalState!.getPublicState();
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  const newArr = unpinnedThemes.filter((e) => e !== id);
  setGlobalState("unpinnedThemes", newArr);
  return storeWrite("unpinnedThemes", JSON.stringify(newArr));
}

export function generatePreset(name: string) {
  return callBackend("generate_preset_theme", name);
}

export function generatePresetFromThemeNames(name: string, themeNames: string[]) {
  return callBackend("generate_preset_theme_from_theme_names", name, themeNames);
}
