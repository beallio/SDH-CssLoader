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
        `}
      </style>
      <div style={{ marginRight: "auto" }}>CSS Loader</div>
      <DialogButton
        {...{ "aria-label": "Open Store" }}
        onOKActionDescription="Open Store"
        style={{
          height: "40px",
          width: "40px",
          minWidth: 0,
          padding: "0",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
          animation: localThemeList.length === 0 ? "onboarding 1s infinite ease-in-out" : "",
        }}
        onClick={onStoreClick}
      >
        <FaDownload style={{ display: "block" }} />
      </DialogButton>
      <DialogButton
        {...{ "aria-label": "Settings" }}
        onOKActionDescription="Settings"
        style={{
          height: "40px",
          width: "40px",
          minWidth: 0,
          padding: "0",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
        }}
        onClick={onSettingsClick}
      >
        <BsGearFill style={{ display: "block" }} />
      </DialogButton>
    </Focusable>
  );
}
