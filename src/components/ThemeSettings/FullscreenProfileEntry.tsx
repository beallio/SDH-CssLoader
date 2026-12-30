import { DialogButton, Focusable, PanelSectionRow, showModal } from "@decky/ui";
import { Flags, LocalThemeStatus, Theme } from "../../ThemeTypes";
import { useCssLoaderState } from "../../state";
import { AiOutlineDownload } from "react-icons/ai";
import { FaTrash } from "react-icons/fa";
import { DeleteConfirmationModalRoot } from "../Modals/DeleteConfirmationModal";

export function FullscreenProfileEntry({
  data: e,
  isInstalling,
  handleUpdate,
}: {
  data: Theme;
  handleUpdate: (e: Theme) => void;
  isInstalling: boolean;
}) {
  const { updateStatuses } = useCssLoaderState();
  let [updateStatus]: [LocalThemeStatus] = ["installed"];
  const themeArrPlace = updateStatuses.find((f) => f[0] === e.id);
  if (themeArrPlace) {
    updateStatus = themeArrPlace[1];
  }
  return (
    <PanelSectionRow>
      <div
        style={{
          display: "flex",
          padding: "0",
        }}
      >
        <span>{e.display_name}</span>
        <Focusable
          style={{
            display: "flex",
            marginLeft: "auto",
            position: "relative",
            minWidth: "60%",
            maxWidth: "60%",
          }}
        >
          {/* Update Button */}
          {updateStatus === "outdated" && (
            <DialogButton
              {...{ "aria-label": "Update Theme" }}
              onOKActionDescription="Update Theme"
              style={{
                marginRight: "8px",
                minWidth: "calc(50% - 8px)",
                maxWidth: "calc(50% - 8px)",
                filter: "invert(6%) sepia(90%) saturate(200%) hue-rotate(160deg) contrast(122%)",
              }}
              onClick={() => handleUpdate(e)}
              disabled={isInstalling}
            >
              <AiOutlineDownload />
            </DialogButton>
          )}
          {/* This shows when a theme is local, but not a preset */}
          {updateStatus === "local" && !e.flags.includes(Flags.isPreset) && (
            <span
              style={{
                position: "absolute",
                top: "50%",
                right: "50%",
                transform: "translate(0, -50%)",
              }}
            >
              <i>Local Theme</i>
            </span>
          )}
          <DialogButton
            {...{ "aria-label": "Delete Theme" }}
            onOKActionDescription="Delete Theme"
            style={{
              minWidth: "calc(50% - 8px)",
              maxWidth: "calc(50% - 8px)",
              marginLeft: "auto",
            }}
            onClick={() => showModal(<DeleteConfirmationModalRoot themesToBeDeleted={[e.name]} />)}
            disabled={isInstalling}
          >
            <FaTrash />
          </DialogButton>
        </Focusable>
      </div>
    </PanelSectionRow>
  );
}
