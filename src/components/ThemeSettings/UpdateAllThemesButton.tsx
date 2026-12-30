import { DialogButton } from "@decky/ui";
import { useCssLoaderState } from "../../state";
import { Theme } from "../../ThemeTypes";
import { FaDownload } from "react-icons/fa";

export function UpdateAllThemesButton({
  disabled,
  handleUpdate,
}: {
  disabled: boolean;
  handleUpdate: (entry: Theme) => Promise<void>;
}) {
  const { updateStatuses, localThemeList } = useCssLoaderState();

  async function updateAll() {
    const themesToBeUpdated = updateStatuses.filter((e) => e[1] === "outdated");
    for (let i = 0; i < themesToBeUpdated.length; i++) {
      const entry = localThemeList.find((f) => f.id === themesToBeUpdated[i][0]);
      if (!entry) continue;
      await handleUpdate(entry);
    }
  }
  return (
    <>
      {updateStatuses.filter((e) => e[1] === "outdated").length > 0 && (
        <DialogButton
          className="CSSLoader_InstalledThemes_UpdateAllButton"
          disabled={disabled}
          onClick={updateAll}
        >
          <FaDownload />
          <span>Update All Themes</span>
        </DialogButton>
      )}
    </>
  );
}
