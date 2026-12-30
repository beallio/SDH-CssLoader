import { Focusable, gamepadDialogClasses } from "@decky/ui";
import { FaEyeSlash } from "react-icons/fa";
import { useCssLoaderState } from "../../state";
import { Flags } from "../../ThemeTypes";
import { ThemeToggle } from "../ThemeToggle";

export function QAMThemeToggleList() {
  const { localThemeList, unpinnedThemes } = useCssLoaderState();

  if (localThemeList.length === 0) {
    return (
      <>
        <span>You have no themes installed. Get started by selecting the download icon above!</span>
      </>
    );
  }

  return (
    <>
      {/* This styles the collapse buttons, putting it here just means it only needs to be rendered once instead of like 20 times */}
      <style>
        {`
        .CSSLoader_ThemeListContainer {
          display: flex;
          flex-direction: column;
          align-items: stretch;
          width: 100%;
        }
        .CSSLoader_QAM_CollapseButton_Container .${gamepadDialogClasses.Field} {
          padding-top: 0 !important;
          padding-bottom: 0 !important;
        }
        .CSSLoader_QAM_CollapseButton_Container button {
          height: 40px !important;
          min-height: 40px !important;
          padding: 0 !important;
          display: flex !important;
          align-items: center;
          justify-content: center;
        }
        .CSSLoader_QAM_CollapseButton_Container button svg {
          transform: none !important;
        }
        `}
      </style>
      <Focusable className="CSSLoader_ThemeListContainer">
        <>
          {localThemeList
            .filter((e) => !unpinnedThemes.includes(e.id) && !e.flags.includes(Flags.isPreset))
            .map((x) => (
              <ThemeToggle key={x.id} data={x} collapsible showModalButtonPrompt />
            ))}
        </>
      </Focusable>
      {unpinnedThemes.length > 0 && (
        <div
          style={{
            display: "flex",
            alignItems: "center",
            gap: ".5em",
            fontSize: "0.8rem",
            padding: "8px 0",
          }}
        >
          <FaEyeSlash />
          <div>
            {unpinnedThemes.length} theme{unpinnedThemes.length > 1 ? "s are" : " is"} hidden.
          </div>
        </div>
      )}
    </>
  );
}
