import { Field, Focusable, PanelSectionRow, ToggleField, showModal } from "@decky/ui";
import { VFC, useState, useMemo } from "react";
import { Flags, LocalThemeStatus, Theme } from "../ThemeTypes";

import { ThemePatch } from "./ThemePatch";
import { FaChevronRight, FaSlidersH } from "react-icons/fa";
import { useCssLoaderState } from "../state";
// This has to be a direct import to avoid the circular dependency
import { ThemeSettingsModalRoot } from "./Modals/ThemeSettingsModal";
import { installTheme } from "../api";
import { toggleTheme } from "../backend/backendHelpers/toggleTheme";

export const ThemeToggle: VFC<{
  data: Theme;
  collapsible?: boolean;
  showModalButtonPrompt?: boolean;
  isFullscreen?: boolean;
}> = ({ data, collapsible = false, showModalButtonPrompt = false, isFullscreen = false }) => {
  const { updateStatuses, isInstalling } = useCssLoaderState();
  const [collapsed, setCollapsed] = useState<boolean>(true);
  // ToggleField keeps its own checked state; remount it when the optional-deps prompt leaves the theme off.
  const [toggleKey, setToggleKey] = useState(0);

  const isPreset = useMemo(() => {
    if (data.flags.includes(Flags.isPreset)) {
      return true;
    }
    return false;
    // This might not actually memoize it as data.flags is an array, so idk if it deep checks the values here
  }, [data.flags]);

  let [updateStatus]: [LocalThemeStatus] = ["installed"];
  const themeArrPlace = updateStatuses.find((f) => f[0] === data.id);
  if (themeArrPlace) {
    updateStatus = themeArrPlace[1];
  }

  // I extracted these here as doing conditional props inline sucks
  const modalButtonProps = showModalButtonPrompt
    ? {
        onOptionsActionDescription: "Expand Settings",
        onOptionsButton: () => {
          showModal(
            // @ts-ignore
            <ThemeSettingsModalRoot selectedTheme={data.id} />
          );
        },
      }
    : {};

  const updateButtonProps =
    updateStatus === "outdated"
      ? {
          onSecondaryButton: () => installTheme(data.id),
          onSecondaryActionDescription: "Update Theme",
        }
      : {};

  return (
    <>
      <PanelSectionRow>
        <Focusable
          style={{ width: "100%", padding: 0, margin: 0, position: "relative" }}
          onOKActionDescription="Toggle Theme"
          {...modalButtonProps}
          {...updateButtonProps}
        >
          <ToggleField
            key={toggleKey}
            disabled={isInstalling}
            bottomSeparator={data.enabled && data?.patches?.length > 0 ? "none" : "standard"}
            checked={data.enabled}
            label={data.display_name}
            description={
              isPreset ? (
                "Preset"
              ) : updateStatus === "outdated" ? (
                <span className="CSSLoader_QAM_UpdateDesc">
                  <span className="CSSLoader_QAM_UpdateDot" aria-hidden="true" />
                  <span>Update available</span>
                  <span aria-hidden="true">·</span>
                  <span>{data.author}</span>
                </span>
              ) : (
                `${data.version} · ${data.author}`
              )
            }
            onChange={async (switchValue: boolean) => {
              toggleTheme(data, switchValue, () => setToggleKey((k) => k + 1), setCollapsed);
            }}
          />
        </Focusable>
      </PanelSectionRow>
      {data.enabled && data.patches.length > 0 && (
        <>
          {collapsible && (
            <PanelSectionRow>
              <Field
                className={`CSSLoader_QAM_DisclosureField${collapsed ? "" : " CSSLoader_QAM_DisclosureExpanded"}`}
                focusable
                highlightOnFocus
                bottomSeparator={collapsed ? "standard" : "none"}
                onClick={() => setCollapsed((c) => !c)}
                onOKActionDescription={collapsed ? "Show Options" : "Hide Options"}
                {...modalButtonProps}
                label={
                  <span className="CSSLoader_QAM_DisclosureLabel">
                    <FaSlidersH aria-hidden="true" />
                    <span>Options</span>
                  </span>
                }
              >
                <span className="CSSLoader_QAM_DisclosureRight">
                  <span className="CSSLoader_QAM_DisclosureCount">{data.patches.length}</span>
                  <FaChevronRight className="CSSLoader_QAM_DisclosureChevron" aria-hidden="true" />
                </span>
              </Field>
            </PanelSectionRow>
          )}
          {!collapsible || !collapsed ? (
            <div className="CSSLoader_QAM_PatchGroupWrap">
              <div className="CSSLoader_QAM_PatchGroup">
                {data.patches.map((x, i, arr) => (
                  <ThemePatch
                    key={x.name}
                    data={x}
                    index={i}
                    fullArr={arr}
                    themeName={data.name}
                    inGroup={collapsible}
                  />
                ))}
              </div>
            </div>
          ) : null}
        </>
      )}
    </>
  );
};
