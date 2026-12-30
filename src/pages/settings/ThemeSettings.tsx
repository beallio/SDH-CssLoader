import { DialogButton, DialogCheckbox, Focusable, PanelSection, showModal } from "@decky/ui";
import { AddThemeModal } from "../../components/Modals/AddThemeModal";
import { useCssLoaderState } from "../../state";
import { useEffect, useMemo, useState } from "react";
import { Flags, Theme } from "../../ThemeTypes";
import { FullscreenSingleThemeEntry } from "../../components/ThemeSettings/FullscreenSingleThemeEntry";
import { ThemeErrorCard } from "../../components/ThemeErrorCard";
import { updateTheme } from "../../api";
import * as python from "../../python";
import { DeleteMenu } from "../../components/ThemeSettings/DeleteMenu";
import { UpdateAllThemesButton } from "../../components/ThemeSettings/UpdateAllThemesButton";

export function ThemeSettings() {
  const { localThemeList, unpinnedThemes, themeErrors, isInstalling: globalInstall } = useCssLoaderState();

  const [localInstall, setInstalling] = useState(false);
  const isInstalling = globalInstall || localInstall;
  const [mode, setMode] = useState<"view" | "delete">("view");

  // The list is otherwise filled only when the Quick Access panel or theme browser mounts.
  useEffect(() => {
    python.getInstalledThemes();
  }, []);

  const sortedList = useMemo(() => {
    return localThemeList
      .filter((e) => !e.flags.includes(Flags.isPreset))
      .sort((a, b) => {
        const aPinned = !unpinnedThemes.includes(a.id);
        const bPinned = !unpinnedThemes.includes(b.id);
        // This sorts the pinned themes alphabetically, then the non-pinned alphabetically
        if (aPinned === bPinned) {
          return a.name.localeCompare(b.name);
        }
        return Number(bPinned) - Number(aPinned);
      });
  }, [localThemeList, unpinnedThemes]);

  async function handleUpdate(e: Theme) {
    setInstalling(true);
    const unpinned = unpinnedThemes.includes(e.id);
    // Remove duplicate theme from unpinned list.
    if ((await updateTheme(e.id)) && unpinned) python.pinTheme(e.id);
    setInstalling(false);
  }

  async function handleUninstall(listEntry: Theme) {
    setInstalling(true);
    await python.deleteTheme(listEntry.name);
    if (unpinnedThemes.includes(listEntry.id)) {
      // This isn't really pinning it, it's just removing its name from the unpinned list.
      python.pinTheme(listEntry.id);
    }
    await python.reloadBackend();
    setInstalling(false);
  }

  return (
    <div className="CSSLoader_PanelSection_NoPadding_Parent">
      <style>
        {`
          .CSSLoader_InstalledThemes_Container {
            display: flex;
            flex-direction: column;
          }
          .CSSLoader_InstalledThemes_ModeButton {
          }
          .CSSLoader_DeleteThemes_DeleteButton {
          }
          .CSSLoader_InstalledThemes_UpdateAllButton {
            display: flex !important;
            align-items: center;
            justify-content: center;
            gap: 0.5em;
          }
          .CSSLoader_InstalledThemes_ButtonsContainer {
            margin-bottom: 1em;
            display: flex;
            gap: 1em;
          }
        `}
      </style>
      <PanelSection title="Installed Themes">
        <Focusable className="CSSLoader_InstalledThemes_Container">
          <Focusable className="CSSLoader_InstalledThemes_ButtonsContainer">
            <DialogButton disabled={isInstalling} onClick={() => showModal(<AddThemeModal />)}>
              Add Theme
            </DialogButton>
            <DialogButton
              className="CSSLoader_InstalledThemes_ModeButton"
              disabled={isInstalling}
              onClick={() => (mode === "delete" ? setMode("view") : setMode("delete"))}
            >
              {mode === "delete" ? "Go Back" : "Delete Themes"}
            </DialogButton>
            <UpdateAllThemesButton disabled={isInstalling} handleUpdate={handleUpdate} />
          </Focusable>
          {mode === "view" && (
            <>
              <Focusable style={{ display: "grid", gridTemplateColumns: "1fr", gridGap: "0.25em" }}>
                {sortedList.map((e) => (
                  <FullscreenSingleThemeEntry
                    key={e.id}
                    data={e}
                    showModalButtonPrompt
                    {...{ handleUpdate, handleUninstall, isInstalling }}
                  />
                ))}
              </Focusable>
            </>
          )}
          {mode === "delete" && (
            <DeleteMenu leaveDeleteMode={() => setMode("view")} themeList={sortedList} />
          )}
        </Focusable>
      </PanelSection>
      {themeErrors.length > 0 && (
        <PanelSection title="Errors">
          <Focusable
            style={{ display: "grid", gridTemplateColumns: "repeat(2, 1fr)", gridGap: "1em" }}
          >
            {themeErrors.map((e) => {
              return <ThemeErrorCard key={`${e[0]}-${e[1]}`} errorData={e} />;
            })}
          </Focusable>
        </PanelSection>
      )}
    </div>
  );
}
