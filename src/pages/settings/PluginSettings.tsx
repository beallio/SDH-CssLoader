import { DialogButton, DropdownItem, Field, Focusable, ToggleField } from "@decky/ui";
import { useMemo, useState, useEffect } from "react";
import { useCssLoaderState } from "../../state";
import { toast } from "../../python";
import { CustomStoresSettings } from "../../components/CustomStoresSettings";
import { setNavPatch } from "../../deckyPatches/NavPatch";
import {
  getWatchState,
  getServerState,
  enableServer,
  disableServer,
  toggleWatchState,
  getBetaTranslationsState,
  getMappingsFormat,
  getMappingStatus,
  type MappingStatus,
  fetchClassMappings,
} from "../../backend/pythonMethods/pluginSettingsMethods";
import { booleanStoreWrite, stringStoreWrite } from "../../backend/pythonMethods/storeUtils";
import { disableUnminifyMode, enableUnminifyMode } from "../../deckyPatches/UnminifyMode";

export function PluginSettings() {
  const { navPatchInstance, unminifyModeOn, showQamUpdateRow, setGlobalState } =
    useCssLoaderState();
  const [serverOn, setServerOn] = useState<boolean>(false);
  const [watchOn, setWatchOn] = useState<boolean>(false);
  const [betaTranslationsOn, setBetaTranslationsOn] = useState<string>("-1");
  const [mappingsFormat, setMappingsFormat] = useState("2.1");
  const [mappingStatus, setMappingStatus] = useState<MappingStatus | null>();
  const [refreshing, setRefreshing] = useState(false);
  // ToggleField keeps its own checked state; remounting is the only way to undo a failed switch.
  const [failedToggles, setFailedToggles] = useState(0);

  const navPatchEnabled = useMemo(() => !!navPatchInstance, [navPatchInstance]);

  async function fetchServerState() {
    const value = await getServerState();
    setServerOn(value);
  }
  async function fetchWatchState() {
    const value = await getWatchState();
    setWatchOn(value);
  }
  async function fetchBetaTranslationsState() {
    const value = await getBetaTranslationsState();
    if (!["0", "1", "-1"].includes(value)) {
      setBetaTranslationsOn("-1");
      return;
    }
    setBetaTranslationsOn(value);
  }

  useEffect(() => {
    void fetchServerState();
    void fetchWatchState();
    void fetchBetaTranslationsState();
    void getMappingsFormat().then(setMappingsFormat);
    void getMappingStatus().then(setMappingStatus);
  }, []);

  function setUnminify(enabled: boolean) {
    if (!enabled) disableUnminifyMode();
    const on = enabled && enableUnminifyMode();
    setGlobalState("unminifyModeOn", on);
    if (on !== enabled) setFailedToggles((n) => n + 1);
  }

  function setNav(enabled: boolean) {
    if (!setNavPatch(enabled, true)) setFailedToggles((n) => n + 1);
  }

  async function setWatch(enabled: boolean) {
    await toggleWatchState(enabled, false);
    await fetchWatchState();
  }

  async function setShowQamUpdateRow(enabled: boolean) {
    setGlobalState("showQamUpdateRow", enabled);
    await booleanStoreWrite("showQamUpdateRow", enabled);
  }

  async function setServer(enabled: boolean) {
    // Match the toggle's own state first; setting the same value again would not reset it on failure.
    setServerOn(enabled);
    const res = await (enabled ? enableServer() : disableServer());
    // Save what actually happened, so a failed start (e.g. port in use) is not retried at startup.
    const running = await getServerState();
    await booleanStoreWrite("server", running);
    setServerOn(running);
    if (running !== enabled) {
      const { result } = res;
      const detail =
        typeof result === "object" && result !== null && "message" in result
          ? String(result.message)
          : String(result);
      toast(`Could not ${enabled ? "start" : "stop"} the standalone backend`, detail);
    }
  }

  async function refreshMappings(manual = false) {
    setRefreshing(true);
    try {
      const { success, message } = await fetchClassMappings();
      if (manual || !success) {
        toast(success ? "Mappings refreshed" : "Mapping refresh failed", message);
      }
      setMappingStatus(await getMappingStatus());
    } finally {
      setRefreshing(false);
    }
  }

  async function setBetaTranslations(value: string) {
    await stringStoreWrite("beta_translations", value);
    await fetchBetaTranslationsState();
    await refreshMappings();
  }

  async function changeMappingsFormat(value: string) {
    await stringStoreWrite("mappings_format", value);
    setMappingsFormat(await getMappingsFormat());
    await refreshMappings();
  }

  return (
    <div>
      <Focusable>
        <DropdownItem
          rgOptions={[
            { data: "-1", label: "Auto-Detect" },
            { data: "0", label: "Force Stable" },
            { data: "1", label: "Force Beta" },
          ]}
          selectedOption={betaTranslationsOn}
          disabled={refreshing}
          label="Steam client branch"
          description="Choose the Steam client branch used to match class mappings."
          onChange={(data) => setBetaTranslations(data.data)}
        />
      </Focusable>
      <Focusable>
        <DropdownItem
          rgOptions={[
            { data: "2.1", label: "2.1 lists (default)" },
            { data: "2.2", label: "2.2 versioned" },
          ]}
          selectedOption={mappingsFormat}
          disabled={refreshing}
          label="Mapping format"
          description="Versioned mappings match your Steam client build and fall back to the 2.1 lists if unavailable."
          onChange={(data) => changeMappingsFormat(data.data)}
        />
      </Focusable>
      <Field
        label="Active mappings"
        description={
          mappingStatus === undefined ? "Loading…" : !mappingStatus ? "Status unavailable" : (
            <>
              {mappingStatus.format ?? "None"}
              {mappingStatus.version && ` · Steam build ${mappingStatus.version}`}
              {mappingStatus.fallback && " · Fallback"}
              {mappingStatus.cached && " · Cached"}
              <br />
              Last successful fetch: {mappingStatus.last_fetch === null
                ? "Not yet this session"
                : new Date(mappingStatus.last_fetch * 1000).toLocaleString()}
            </>
          )
        }
      >
        <DialogButton disabled={refreshing} onClick={() => refreshMappings(true)}>
          {refreshing ? "Refreshing…" : "Refresh mappings"}
        </DialogButton>
      </Field>
      <Focusable>
        <ToggleField
          checked={serverOn}
          label="Enable Standalone Backend"
          description="Enables support for CSS Loader Desktop on Linux"
          onChange={(value) => {
            setServer(value);
          }}
        />
      </Focusable>
      <Focusable>
        <ToggleField
          key={`nav-${failedToggles}`}
          checked={navPatchEnabled}
          label="Enable Nav Patch"
          description="Fixes issues with themes that attempt to hide elements of the UI"
          onChange={setNav}
        />
      </Focusable>
      <Focusable>
        <ToggleField
          checked={showQamUpdateRow}
          label="Show Update Row in Quick Access"
          description="Displays a quick Update All button in the Quick Access Menu when theme updates are available"
          onChange={setShowQamUpdateRow}
        />
      </Focusable>
      <Focusable>
        <ToggleField
          checked={watchOn}
          label="Live CSS Editing"
          description="Watches ~/homebrew/themes for any changes and automatically re-injects CSS"
          onChange={setWatch}
        />
      </Focusable>
      <Focusable>
        <ToggleField
          key={`unminify-${failedToggles}`}
          checked={unminifyModeOn}
          label="Unminify Mode"
          description="Adds unminified classnames to devtools view, resets on steam client restart"
          onChange={setUnminify}
        />
      </Focusable>
      <CustomStoresSettings />
    </div>
  );
}
