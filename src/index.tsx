import { ButtonItem, PanelSection, PanelSectionRow, SteamSpinner } from "@decky/ui";
import { definePlugin, routerHook } from "@decky/api";
import { useEffect, useState } from "react";
import * as python from "./python";
import * as api from "./api";
import { FaSyncAlt } from "react-icons/fa";
import { RiPaintFill } from "react-icons/ri";

import { ThemeManagerRouter } from "./pages/theme-manager";
import { CssLoaderContextProvider, CssLoaderState, useCssLoaderState } from "./state";
import {
  MOTDDisplay,
  PresetSelectionDropdown,
  QAMThemeToggleList,
  QAMUpdateRow,
  TitleView,
} from "./components";
import { ExpandedViewPage } from "./pages/theme-manager/ExpandedView";
import { Flags, Theme } from "./ThemeTypes";
import { dummyFunction, getInstalledThemes, reloadBackend } from "./python";
import { parseBooleanSetting } from "./logic";
import { bulkThemeUpdateCheck } from "./logic/bulkThemeUpdateCheck";
import { disableNavPatch, enableNavPatch } from "./deckyPatches/NavPatch";
import { SettingsPageRouter } from "./pages/settings/SettingsPageRouter";
import { disableUnminifyMode } from "./deckyPatches/UnminifyMode";

function Content() {
  const { localThemeList, setGlobalState } = useCssLoaderState();

  const [backendStatus, setBackendStatus] = useState<"loading" | "ok" | "error">("loading");

  async function checkBackend() {
    const res = await dummyFunction();
    setBackendStatus(res.success && res.result ? "ok" : "error");
  }

  async function reload() {
    checkBackend();
    await reloadBackend();
    setGlobalState("updateStatuses", await bulkThemeUpdateCheck());
  }

  useEffect(() => {
    setGlobalState(
      "selectedPreset",
      localThemeList.find((e) => e.flags.includes(Flags.isPreset) && e.enabled)
    );
  }, [localThemeList]);

  useEffect(() => {
    checkBackend();
    getInstalledThemes();
  }, []);

  return (
    <>
      <MOTDDisplay />
      <PanelSection title="Themes">
        {backendStatus === "loading" ? (
          <PanelSectionRow>
            <div style={{ display: "flex", justifyContent: "center", padding: "12px 0" }}>
              <SteamSpinner style={{ width: "24px", height: "24px" }} />
            </div>
          </PanelSectionRow>
        ) : backendStatus === "ok" ? (
          <>
            {localThemeList.length > 0 && <PresetSelectionDropdown />}
            <QAMUpdateRow />
            <QAMThemeToggleList />
          </>
        ) : (
          <PanelSectionRow>
            <span>
              CssLoader failed to initialize, try reloading, and if that doesn't work, try
              restarting your deck.
            </span>
          </PanelSectionRow>
        )}
      </PanelSection>
      <PanelSection>
        <PanelSectionRow>
          <ButtonItem layout="below" onClick={() => reload()}>
            <div
              style={{
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                gap: "8px",
              }}
            >
              <FaSyncAlt aria-hidden="true" />
              <span>Refresh</span>
            </div>
          </ButtonItem>
        </PanelSectionRow>
      </PanelSection>
    </>
  );
}

export default definePlugin(() => {
  const state: CssLoaderState = new CssLoaderState();
  python.setStateClass(state);
  api.setStateClass(state);

  const stores = python.readCustomStores();
  python.resolve(python.storeRead("warnUnreviewed"), (value: string) => {
    state.setGlobalState("warnUnreviewed", parseBooleanSetting(value, true));
  });

  python.resolve(python.getThemes(), async (allThemes: Theme[]) => {
    // Set selectedPreset
    state.setGlobalState(
      "selectedPreset",
      allThemes.find((e) => e.flags.includes(Flags.isPreset) && e.enabled)
    );

    // Check for updates, and schedule a check 24 hours from now
    bulkThemeUpdateCheck(allThemes, await stores).then((data) => {
      state.setGlobalState("updateStatuses", data);
    });
    python.scheduleCheckForUpdates();

    // If a user has magically deleted a theme in the unpinnedList and the store wasn't updated, this fixes that
    python.resolve(python.storeRead("unpinnedThemes"), (unpinnedJsonStr: string) => {
      const unpinnedThemes: string[] = unpinnedJsonStr ? JSON.parse(unpinnedJsonStr) : [];
      const allIds = allThemes.map((e) => e.id);

      // If a theme is in the unpinned store but no longer exists, remove it from the unpinned store
      let unpinnedClone = [...unpinnedThemes];
      unpinnedThemes.forEach((e) => {
        if (!allIds.includes(e)) {
          unpinnedClone = unpinnedClone.filter((id) => id !== e);
        }
      });

      state.setGlobalState("unpinnedThemes", unpinnedClone);
      if (JSON.stringify(unpinnedClone) !== unpinnedJsonStr) {
        python.storeWrite("unpinnedThemes", JSON.stringify(unpinnedClone));
      }
    });
  });

  // Api Token
  python.resolve(python.storeRead("shortToken"), (token: string) => {
    if (token) {
      state.setGlobalState("apiShortToken", token);
    }
  });

  // Hidden MOTD
  python.resolve(python.storeRead("hiddenMotd"), (id: string) => {
    if (id) {
      state.setGlobalState("hiddenMotd", id);
    }
  });

  // QAM Update Row visibility (defaults to true when unset)
  python.resolve(python.storeRead("showQamUpdateRow"), (value: string) => {
    state.setGlobalState("showQamUpdateRow", parseBooleanSetting(value, true));
  });

  // Nav Patch
  python.resolve(python.storeRead("enableNavPatch"), (value: string) => {
    if (value === "true") {
      enableNavPatch();
    }
  });

  routerHook.addRoute("/cssloader/theme-manager", () => (
    <CssLoaderContextProvider cssLoaderStateClass={state}>
      <ThemeManagerRouter />
    </CssLoaderContextProvider>
  ));

  routerHook.addRoute("/cssloader/settings", () => (
    <CssLoaderContextProvider cssLoaderStateClass={state}>
      <SettingsPageRouter />
    </CssLoaderContextProvider>
  ));

  routerHook.addRoute("/cssloader/expanded-view", () => (
    <CssLoaderContextProvider cssLoaderStateClass={state}>
      <ExpandedViewPage />
    </CssLoaderContextProvider>
  ));

  return {
    titleView: (
      <CssLoaderContextProvider cssLoaderStateClass={state}>
        <TitleView />
      </CssLoaderContextProvider>
    ),
    name: "CSS Loader",
    alwaysRender: true,
    content: (
      <CssLoaderContextProvider cssLoaderStateClass={state}>
        <Content />
      </CssLoaderContextProvider>
    ),
    icon: <RiPaintFill />,
    onDismount: () => {
      python.clearUpdateCheckTimeout();
      disableUnminifyMode();
      disableNavPatch();
      // Without this, a reinstalled plugin keeps rendering these pages from the old build.
      routerHook.removeRoute("/cssloader/theme-manager");
      routerHook.removeRoute("/cssloader/settings");
      routerHook.removeRoute("/cssloader/expanded-view");
    },
  };
});
