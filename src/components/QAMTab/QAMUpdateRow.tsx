import { Field, PanelSectionRow } from "@decky/ui";
import { useState } from "react";
import { FaChevronRight, FaDownload } from "react-icons/fa";
import { installTheme } from "../../api";
import { getOutdatedThemeIds } from "../../logic";
import { useCssLoaderState } from "../../state";

export function QAMUpdateRow() {
  const { updateStatuses, localThemeList, isInstalling, showQamUpdateRow } = useCssLoaderState();
  const [progress, setProgress] = useState<{ current: number; total: number } | null>(null);

  const outdatedIds = getOutdatedThemeIds(updateStatuses, localThemeList);

  if (!showQamUpdateRow || (outdatedIds.length === 0 && progress === null)) {
    return null;
  }

  async function updateAll() {
    if (isInstalling || progress !== null || outdatedIds.length === 0) return;
    const targets = [...outdatedIds];
    try {
      for (let i = 0; i < targets.length; i++) {
        setProgress({ current: i + 1, total: targets.length });
        await installTheme(targets[i]);
      }
    } finally {
      setProgress(null);
    }
  }

  return (
    <>
      <style>
        {`
        .CSSLoader_QAM_UpdateAllField {
          background: rgba(252, 169, 4, 0.14);
          border: 1px solid rgba(252, 169, 4, 0.35);
          border-radius: 4px;
          margin: 8px 0 4px 0 !important;
          padding: 8px 10px !important;
          color: #ffd37a;
          box-sizing: border-box;
        }
        .CSSLoader_QAM_UpdateAllLabel {
          display: inline-flex;
          align-items: center;
          gap: 7px;
          font-size: 0.85em;
          font-weight: 600;
        }
        .CSSLoader_QAM_UpdateAllChevron {
          font-size: 0.8em;
          opacity: 0.85;
        }
        .CSSLoader_QAM_UpdateAllField.gpfocus .CSSLoader_QAM_UpdateAllLabel,
        .CSSLoader_QAM_UpdateAllField.gpfocus .CSSLoader_QAM_UpdateAllChevron {
          color: #0e141b;
        }
        `}
      </style>
      <PanelSectionRow>
        <Field
          className="CSSLoader_QAM_UpdateAllField"
          focusable
          highlightOnFocus
          bottomSeparator="none"
          disabled={isInstalling || progress !== null}
          onClick={updateAll}
          onOKActionDescription="Update All Themes"
          label={
            <span className="CSSLoader_QAM_UpdateAllLabel">
              <FaDownload aria-hidden="true" />
              <span>
                {progress
                  ? `Updating ${progress.current} of ${progress.total}…`
                  : `Update ${outdatedIds.length} Theme${outdatedIds.length === 1 ? "" : "s"}`}
              </span>
            </span>
          }
        >
          <FaChevronRight className="CSSLoader_QAM_UpdateAllChevron" aria-hidden="true" />
        </Field>
      </PanelSectionRow>
    </>
  );
}
