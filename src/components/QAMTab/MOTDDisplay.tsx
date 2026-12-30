import { DialogButton, Focusable, PanelSection } from "@decky/ui";
import { useEffect, useState, useMemo } from "react";
import { Motd } from "../../apiTypes/Motd";
import { genericGET } from "../../api";
import { FaTimes } from "react-icons/fa";
import { useCssLoaderState } from "../../state";
import { getHiddenMotd, setHiddenMotd } from "../../backend/pythonMethods/pluginSettingsMethods";

export function MOTDDisplay() {
  const [motd, setMotd] = useState<Motd | undefined>();
  const { hiddenMotd, setGlobalState } = useCssLoaderState();
  useEffect(() => {
    async function getMotd() {
      const res = await genericGET("/motd", false, undefined, () => {}, true);
      setMotd(res);
    }
    getMotd();
  }, []);
  async function dismiss() {
    if (motd) {
      await setHiddenMotd(motd.id);
      const res = await getHiddenMotd();
      if (res.success) {
        setGlobalState("hiddenMotd", res.result);
      }
    }
  }

  const SEVERITIES = {
    High: {
      color: "#bb1414",
      text: "#fff",
    },
    Medium: {
      color: "#bbbb14",
      text: "#fff",
    },
    Low: {
      color: "#1488bb",
      text: "#fff",
    },
  };

  const hidden = useMemo(() => {
    return hiddenMotd === motd?.id;
  }, [hiddenMotd, motd]);

  const severity = SEVERITIES[motd?.severity || "Low"];

  if (motd && motd?.name && !hidden) {
    return (
      <PanelSection>
        <style>
          {`
          .CSSLoader_MOTD_DismissButton {
            width: 32px !important;
            min-width: 32px !important;
            height: 32px !important;
            padding: 0 !important;
            border-radius: 4px !important;
            position: absolute !important;
            top: 4px;
            right: 4px;
            display: flex !important;
            align-items: center;
            justify-content: center;
            background: transparent;
          }
          `}
        </style>
        <Focusable
          style={{
            backgroundColor: `${severity.color}22`,
            color: severity.text,
            borderLeft: `3px solid ${severity.color}`,
            borderRadius: "4px",
            padding: "8px 36px 8px 11px",
            display: "flex",
            flexDirection: "column",
            gap: "2px",
            position: "relative",
          }}
        >
          <span style={{ fontWeight: "bold" }}>{motd?.name}</span>
          <DialogButton
            {...{ "aria-label": "Dismiss" }}
            onOKActionDescription="Dismiss"
            className="CSSLoader_MOTD_DismissButton"
            onClick={dismiss}
          >
            <FaTimes
              style={{
                height: ".75em",
              }}
            />
          </DialogButton>
          <span style={{ fontSize: "0.75em", whiteSpace: "pre-line" }}>{motd?.description}</span>
        </Focusable>
      </PanelSection>
    );
  }
  return null;
}
