import { Focusable, PanelSection } from "@decky/ui";
import { useCssLoaderState } from "../../state";
import { Flags, Theme } from "../../ThemeTypes";
import { useState } from "react";
import { PresetSelectionDropdown } from "../../components";
import { FullscreenProfileEntry } from "../../components/ThemeSettings/FullscreenProfileEntry";
import { installTheme } from "../../api";

export function PresetSettings() {
  const { localThemeList } = useCssLoaderState();

  const [isInstalling, setInstalling] = useState(false);

  async function handleUpdate(e: Theme) {
    setInstalling(true);
    await installTheme(e.id);
    setInstalling(false);
  }

  return (
    <div className="CSSLoader_PanelSection_NoPadding_Parent">
      <PanelSection title="Profiles">
        <PresetSelectionDropdown />
        <Focusable
          style={{ display: "flex", flexDirection: "column", gap: "0.5em", padding: "0.5em 0" }}
        >
          {localThemeList
            .filter((e) => e.flags.includes(Flags.isPreset))
            .map((e) => (
              <FullscreenProfileEntry
                data={e}
                {...{ isInstalling, handleUpdate }}
              />
            ))}
        </Focusable>
      </PanelSection>
    </div>
  );
}
