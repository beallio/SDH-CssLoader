import { Dispatch, SetStateAction } from "react";
import { Flags, Theme } from "../../ThemeTypes";
import * as python from "../../python";
import { OptionalDepsModalRoot } from "../../components";
import { showModal } from "@decky/ui";
import { NavPatchInfoModalRoot } from "../../deckyPatches/NavPatchInfoModal";

// rerender and setCollapsed only apply to the QAM list version of the ThemeToggle, not the one in the fullscreen 'Your Themes' modal
export async function toggleTheme(
  data: Theme,
  enabled: boolean,
  rerender: () => void = () => {},
  setCollapsed: Dispatch<SetStateAction<boolean>> = () => {}
) {
  const { selectedPreset, navPatchInstance } = python.globalState!.getPublicState();

  if (enabled && data.flags.includes(Flags.optionalDeps)) {
    showModal(<OptionalDepsModalRoot themeData={data} onConfirm={finishToggle} />);
    rerender();
    return;
  }

  await python.setThemeState(data.name, enabled);
  await python.getInstalledThemes();
  await finishToggle(true);

  async function finishToggle(includeDeps: boolean) {
    setCollapsed(true);

    const count = data.dependencies.length;
    if (includeDeps && count > 0) {
      if (enabled) {
        python.toast(
          `${data.display_name} enabled other themes`,
          `${count} other ${count === 1 ? "theme is" : "themes are"} required by ${data.display_name}`
        );
      } else if (!data.flags.includes(Flags.dontDisableDeps)) {
        python.toast(
          `${data.display_name} disabled other themes`,
          `${count} ${count === 1 ? "theme was" : "themes were"} originally enabled by ${data.display_name}`
        );
      }
    }

    if (enabled && data.flags.includes(Flags.navPatch) && !navPatchInstance) {
      showModal(<NavPatchInfoModalRoot themeData={data} />);
    }

    if (!selectedPreset) return;
    // Fetch the list after the toggle so the preset includes the user's dependency choice.
    const { localThemeList } = python.globalState!.getPublicState();
    await python.generatePresetFromThemeNames(
      selectedPreset.name,
      localThemeList.filter((e) => e.enabled && !e.flags.includes(Flags.isPreset)).map((e) => e.name)
    );
    await python.getInstalledThemes();
  }
}
