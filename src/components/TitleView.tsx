import { DialogButton, Navigation, staticClasses, Focusable } from "@decky/ui";
import { BsGearFill } from "react-icons/bs";
import { FaDownload } from "react-icons/fa";
import { useCssLoaderState } from "../state";

export function TitleView({ onDocsClick }: { onDocsClick?: () => {} }) {
  const { localThemeList } = useCssLoaderState();

  const onSettingsClick = () => {
    Navigation.CloseSideMenus();
    Navigation.Navigate("/cssloader/settings");
  };

  const onStoreClick = () => {
    Navigation.CloseSideMenus();
    Navigation.Navigate("/cssloader/theme-manager");
  };

  return (
    <Focusable
      style={{
        display: "flex",
        padding: "0",
        width: "100%",
        boxShadow: "none",
        alignItems: "center",
        justifyContent: "space-between",
        gap: "6px",
      }}
      className={staticClasses.Title}
    >
      <style>
        {`
        @keyframes onboarding {
          0% {
            transform: scale(1);
          }
          50% {
            transform: scale(1.1);
          }
          100% {
            transform: scale(1);
          }
        }
        .CSSLoader_TitleView_IconButton {
          height: 36px !important;
          width: 36px !important;
          min-width: 36px !important;
          padding: 0 !important;
          border-radius: 4px !important;
          display: flex !important;
          align-items: center;
          justify-content: center;
          background: rgba(255, 255, 255, 0.08);
        }
        `}
      </style>
      <div style={{ marginRight: "auto" }}>CSS Loader</div>
      <DialogButton
        {...{ "aria-label": "Open Store" }}
        onOKActionDescription="Open Store"
        className="CSSLoader_TitleView_IconButton"
        style={{
          animation: localThemeList.length === 0 ? "onboarding 1s infinite ease-in-out" : "",
        }}
        onClick={onStoreClick}
      >
        <FaDownload style={{ display: "block" }} />
      </DialogButton>
      <DialogButton
        {...{ "aria-label": "Settings" }}
        onOKActionDescription="Settings"
        className="CSSLoader_TitleView_IconButton"
        onClick={onSettingsClick}
      >
        <BsGearFill style={{ display: "block" }} />
      </DialogButton>
    </Focusable>
  );
}
