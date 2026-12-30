import { DialogButton, Focusable, showModal } from "@decky/ui";
import { LocalThemeStatus, Theme } from "../../../ThemeTypes";
import { FaDownload, FaEye, FaEyeSlash, FaRegStar, FaStar, FaTrashAlt } from "react-icons/fa";
import { DeleteConfirmationModalRoot } from "../DeleteConfirmationModal";
import { useCssLoaderState } from "../../../state";
import * as python from "../../../python";
import {
  genericGET,
  logInWithShortToken,
  refreshToken,
  toggleStar as apiToggleStar,
  updateTheme,
} from "../../../api";
import { useState, useEffect } from "react";

export function ThemeSettingsModalButtons({
  themeData,
  closeModal,
}: {
  themeData: Theme;
  closeModal: () => void;
}) {
  const { unpinnedThemes, apiShortToken, apiFullToken, updateStatuses } = useCssLoaderState();
  const isPinned = !unpinnedThemes.includes(themeData.id);
  const [starFetchLoaded, setStarFetchLoaded] = useState<boolean>(false);
  const [isStarred, setStarred] = useState<boolean>(false);
  const [blurButtons, setBlurButtons] = useState<boolean>(false);

  const [updateStatus, setUpdateStatus] = useState<LocalThemeStatus>("installed");
  useEffect(() => {
    if (!themeData) return;
    const themeArrPlace = updateStatuses.find((f) => f[0] === themeData.id);
    if (themeArrPlace) {
      setUpdateStatus(themeArrPlace[1]);
    }
  }, [themeData, updateStatuses]);

  async function toggleStar() {
    if (apiFullToken) {
      setBlurButtons(true);
      try {
        const newToken = await refreshToken();
        if (!newToken || !(await apiToggleStar(themeData.id, isStarred, newToken))) {
          python.toast("Star Failed", "Can't reach DeckThemes. Try again later.");
          return;
        }
        setStarred((cur) => !cur);
      } finally {
        setBlurButtons(false);
      }
    } else {
      python.toast("Not Logged In!", "You can only star themes if logged in.");
    }
  }

  async function getStarredStatus() {
    if (!themeData.source && apiShortToken) {
      if (!apiFullToken) {
        await logInWithShortToken();
      }
      const data = (await genericGET(`/users/me/stars/${themeData.id}`, true, undefined)) as {
        starred: boolean;
      };
      if (data) {
        setStarFetchLoaded(true);
        setStarred(data.starred);
      }
    }
  }
  useEffect(() => {
    getStarredStatus();
  }, []);

  const pinLabel = isPinned ? "Unpin Theme" : "Pin Theme";
  const starLabel = isStarred ? "Unstar Theme" : "Star Theme";

  return (
    <>
      {themeData.source && (
        <span
          className="CSSLoader_ThemeSettingsModal_Subtitle"
          style={{ alignSelf: "center", overflowWrap: "anywhere", margin: "0 0.5em" }}
        >
          Source: {themeData.source.label}
        </span>
      )}
      <Focusable className="CSSLoader_ThemeSettingsModal_ButtonsContainer">
        {updateStatus === "outdated" && (
          <DialogButton
            disabled={blurButtons}
            className="CSSLoader_ThemeSettingsModalHeader_DialogButton CSSLoader_ThemeSettingsModal_UpdateButton"
            onClick={() => updateTheme(themeData.id)}
          >
            <FaDownload className="CSSLoader_ThemeSettingsModal_IconTranslate" />
            <span className="CSSLoader_ThemeSettingsModal_UpdateText">Update</span>
          </DialogButton>
        )}
        <DialogButton
          {...{ "aria-label": pinLabel }}
          onOKActionDescription={pinLabel}
          disabled={blurButtons}
          className="CSSLoader_ThemeSettingsModalHeader_DialogButton"
          onClick={() => {
            if (isPinned) {
              python.unpinTheme(themeData.id);
            } else {
              python.pinTheme(themeData.id);
            }
          }}
        >
          {isPinned ? (
            <FaEye className="CSSLoader_ThemeSettingsModal_IconTranslate" />
          ) : (
            <FaEyeSlash className="CSSLoader_ThemeSettingsModal_IconTranslate" />
          )}
        </DialogButton>
        {!themeData.source && starFetchLoaded && (
          <DialogButton
            {...{ "aria-label": starLabel }}
            onOKActionDescription={starLabel}
            disabled={blurButtons}
            className="CSSLoader_ThemeSettingsModalHeader_DialogButton"
            onClick={toggleStar}
          >
            {isStarred ? <FaStar /> : <FaRegStar />}
          </DialogButton>
        )}
        <DialogButton
          {...{ "aria-label": "Delete Theme" }}
          onOKActionDescription="Delete Theme"
          disabled={blurButtons}
          className="CSSLoader_ThemeSettingsModalHeader_DialogButton"
          onClick={() => {
            showModal(
              <DeleteConfirmationModalRoot
                leaveDeleteMode={closeModal}
                themesToBeDeleted={[themeData.name]}
              />
            );
          }}
        >
          <FaTrashAlt className="CSSLoader_ThemeSettingsModal_IconTranslate" />
        </DialogButton>
      </Focusable>
    </>
  );
}
