import { ConfirmModal, TextField } from "@decky/ui";
import { useState } from "react";
import * as python from "../../python";
import { CssLoaderContextProvider, useCssLoaderState } from "../../state";
import { Flags } from "../../ThemeTypes";

export function CreatePresetModalRoot({ closeModal }: { closeModal: any }) {
  return (
    <>
      {/* @ts-ignore */}
      <CssLoaderContextProvider cssLoaderStateClass={python.globalState}>
        <CreatePresetModal closeModal={closeModal} />
      </CssLoaderContextProvider>
    </>
  );
}

function CreatePresetModal({ closeModal }: { closeModal: () => void }) {
  const { localThemeList, selectedPreset } = useCssLoaderState();
  const [presetName, setPresetName] = useState<string>("");
  const enabledNumber = localThemeList.filter((e) => e.enabled).length;
  const baseName = presetName.replace(/\.profile$/, "");
  // Same lookup as the backend's generate_preset, which overwrites a matching profile.
  const existingProfile = localThemeList.find(
    (e) => e.flags.includes(Flags.isPreset) && (e.name === `${baseName}.profile` || e.name === baseName)
  );
  const profileName = existingProfile?.name ?? `${baseName}.profile`;

  return (
    <ConfirmModal
      strTitle="Create Profile"
      strDescription={
        existingProfile
          ? `A profile named "${existingProfile.display_name}" already exists. Replacing it saves your ${enabledNumber} enabled themes in it instead.`
          : `This profile will combine all ${enabledNumber} themes you currently have enabled. Enabling/disabling it will toggle them all at once.`
      }
      strOKButtonText={existingProfile ? "Replace" : "Create"}
      onCancel={closeModal}
      onOK={async () => {
        if (presetName.length === 0) {
          python.toast("No Name!", "Please add a name to your profile.");
          return;
        }
        // TODO: Potentially dont need 2 reloads here, not entirely sure
        await python.generatePreset(presetName);
        await python.reloadBackend();
        if (selectedPreset) {
          await python.setThemeState(selectedPreset?.name, false);
        }
        await python.setThemeState(profileName, true);
        await python.getInstalledThemes();
        closeModal();
      }}
    >
      <div style={{ marginBottom: "20px" }} />
      <TextField
        label="Profile Name"
        value={presetName}
        onChange={(e) => {
          setPresetName(e.target.value);
        }}
      />
    </ConfirmModal>
  );
}
