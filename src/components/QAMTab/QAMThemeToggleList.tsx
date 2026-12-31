import { Field, Focusable, gamepadDialogClasses, Navigation, PanelSectionRow } from "@decky/ui";
import { FaChevronRight, FaEyeSlash } from "react-icons/fa";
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
      <style>
        {`
        .CSSLoader_ThemeListContainer {
          display: flex;
          flex-direction: column;
          align-items: stretch;
          width: 100%;
        }
        .CSSLoader_QAM_UpdateDesc {
          display: inline-flex;
          align-items: center;
          gap: 5px;
          color: #fca904;
          font-weight: 500;
        }
        .gpfocus .CSSLoader_QAM_UpdateDesc {
          color: #9e5c00;
        }
        .CSSLoader_QAM_UpdateDot {
          width: 6px;
          height: 6px;
          border-radius: 50%;
          background: #fca904;
          flex-shrink: 0;
        }
        .CSSLoader_QAM_DisclosureLabel {
          display: inline-flex;
          align-items: center;
          gap: 7px;
          font-size: 0.85em;
          opacity: 0.85;
        }
        .CSSLoader_QAM_DisclosureExpanded .CSSLoader_QAM_DisclosureLabel {
          opacity: 1;
        }
        .CSSLoader_QAM_DisclosureRight {
          display: inline-flex;
          align-items: center;
          gap: 6px;
        }
        .CSSLoader_QAM_DisclosureCount {
          font-size: 0.75em;
          font-weight: 600;
          padding: 1px 6px;
          border-radius: 999px;
          background: rgba(255, 255, 255, 0.1);
        }
        .gpfocus .CSSLoader_QAM_DisclosureCount {
          background: rgba(14, 20, 27, 0.14);
          color: #0e141b;
        }
        .CSSLoader_QAM_DisclosureChevron {
          font-size: 0.8em;
          transition: transform 140ms ease;
        }
        .CSSLoader_QAM_DisclosureExpanded .CSSLoader_QAM_DisclosureChevron {
          transform: rotate(90deg);
        }
        .CSSLoader_QAM_PatchGroupWrap {
          border-bottom: 1px solid rgba(255, 255, 255, 0.09);
          margin-bottom: 2px;
        }
        .CSSLoader_QAM_DisclosureField {
          padding-top: 6px !important;
          padding-bottom: 6px !important;
          padding-left: 26px !important;
          padding-right: 16px !important;
        }
        .CSSLoader_QAM_HiddenThemesField {
          padding-top: 6px !important;
          padding-bottom: 6px !important;
          padding-left: 16px !important;
          padding-right: 16px !important;
        }
        .CSSLoader_QAM_PatchGroup {
          margin: 2px 0 6px 2px;
          padding-left: 8px;
          border-left: 2px solid rgba(255, 255, 255, 0.14);
        }
        .CSSLoader_QAM_PatchGroup .${gamepadDialogClasses.Field} {
          margin-left: -8px !important;
          margin-right: -16px !important;
          padding-left: 12px !important;
          padding-right: 16px !important;
        }
        /* Steam gives QAM sliders a 270px minimum and each notch 24px; both are too wide for the indented group. */
        .CSSLoader_QAM_PatchGroup .${gamepadDialogClasses.FieldChildrenWithIcon} {
          min-width: 0 !important;
        }
        /* 12px is half the slider handle, so the ticks stay under the handle. */
        .CSSLoader_QAM_PatchGroup .SliderControl ~ .Panel {
          padding: 0 12px !important;
        }
        .CSSLoader_QAM_PatchGroup .SliderControl ~ .Panel > * {
          min-width: 0 !important;
        }
        .CSSLoader_QAM_PatchGroup .SliderControl ~ .Panel:has(> :nth-child(11)) > * > * {
          font-size: 9px !important;
          letter-spacing: 0 !important;
        }
        .CSSLoader_QAM_HiddenThemesLabel {
          display: inline-flex;
          align-items: center;
          gap: 7px;
          font-size: 0.85em;
          opacity: 0.8;
        }
        .CSSLoader_QAM_HiddenChevron {
          font-size: 0.8em;
          opacity: 0.75;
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
        <PanelSectionRow>
          <Field
            className="CSSLoader_QAM_HiddenThemesField"
            focusable
            highlightOnFocus
            bottomSeparator="none"
            onClick={() => {
              Navigation.CloseSideMenus();
              Navigation.Navigate("/cssloader/settings");
            }}
            onOKActionDescription="Manage Hidden Themes"
            label={
              <span className="CSSLoader_QAM_HiddenThemesLabel">
                <FaEyeSlash aria-hidden="true" />
                <span>
                  {unpinnedThemes.length} theme{unpinnedThemes.length > 1 ? "s" : ""} hidden
                </span>
              </span>
            }
          >
            <FaChevronRight className="CSSLoader_QAM_HiddenChevron" aria-hidden="true" />
          </Field>
        </PanelSectionRow>
      )}
    </>
  );
}
