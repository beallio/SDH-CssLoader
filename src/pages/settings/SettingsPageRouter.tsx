import { gamepadDialogClasses, quickAccessControlsClasses, SidebarNavigation } from "@decky/ui";
import { BsFolderFill, BsGearFill } from "react-icons/bs";
import { RiPaintFill, RiSettings2Fill } from "react-icons/ri";
import { ThemeSettings } from "./ThemeSettings";
import { PresetSettings } from "./PresetSettings";
import { PluginSettings } from "./PluginSettings";
import { Credits } from "./Credits";
import { AiFillGithub, AiFillHeart } from "react-icons/ai";
import { DonatePage } from "./DonatePage";
import { FaFolder, FaGithub, FaHeart } from "react-icons/fa";

export function SettingsPageRouter() {
  return (
    <>
      <style>
        {`
          /* Remove side padding on the PanelSections */
          .CSSLoader_PanelSection_NoPadding_Parent .${quickAccessControlsClasses.PanelSection} {
            padding-left: 0;
            padding-right: 0;
          }
          .CSSLoader_FullTheme_ToggleContainer {
            flex-grow: 1;
            position: relative;
          }
          .CSSLoader_FullTheme_ToggleContainer .${gamepadDialogClasses.Field} {
            background: rgba(255,255,255,.15);
            border-radius: 2px;
            padding-left: 5px;
            padding-right: 5px;
            margin-left: 0;
            margin-right: 0;
            height: 1.25em !important;
          }
          /* Center the label and switch in the shorter field. */
          .CSSLoader_FullTheme_ToggleContainer .${gamepadDialogClasses.FieldLabel},
          .CSSLoader_FullTheme_ToggleContainer .${gamepadDialogClasses.FieldChildrenInner} {
            transform: translate(0, -1px);
          }
          .CSSLoader_FullTheme_EntryContainer {
            display: flex;
            gap: 0.25em;
            height: auto;
            align-items: center;
            position: relative;
            justify-content: space-between;
          }
          .CSSLoader_FullTheme_DialogButton {
            width: fit-content !important;
            min-width: fit-content !important;
            height: fit-content !important;
            padding: 10px 12px !important;
          }
          .CSSLoader_FullTheme_IconTranslate {
            transform: translate(0px, 2px);
          }
          .CSSLoader_FullTheme_ThemeLabel {
            white-space: nowrap;
            max-width: 300px;
            overflow: hidden;
            text-overflow: ellipsis;
          }
        `}
      </style>
      <SidebarNavigation
        pages={[
          {
            title: "Themes",
            icon: <RiPaintFill />,
            route: "/cssloader/settings/themes",
            content: <ThemeSettings />,
          },
          {
            title: "Profiles",
            icon: <FaFolder />,
            route: "/cssloader/settings/profiles",

            content: <PresetSettings />,
          },
          {
            title: "Settings",
            icon: <BsGearFill />,
            route: "/cssloader/settings/plugin",

            content: <PluginSettings />,
          },
          {
            title: "Donate",
            icon: <FaHeart />,
            route: "/cssloader/settings/donate",

            content: <DonatePage />,
          },
          {
            title: "Credits",
            icon: <FaGithub />,
            route: "/cssloader/settings/credits",

            content: <Credits />,
          },
        ]}
      ></SidebarNavigation>
    </>
  );
}
