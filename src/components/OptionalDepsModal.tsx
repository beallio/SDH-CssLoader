import { ModalRoot } from "@decky/ui";
import { DepsOptionSelector } from "./DepsOptionSelector";
import { Theme } from "../ThemeTypes";

interface OptionalDepsModalProps {
  themeData: Theme;
  closeModal?: () => void;
  onConfirm: (includeDeps: boolean) => Promise<void>;
}

export function OptionalDepsModalRoot(props: OptionalDepsModalProps) {
  return (
    <ModalRoot onCancel={props.closeModal} onEscKeypress={props.closeModal}>
      <OptionalDepsModal {...props} />
    </ModalRoot>
  );
}

export function OptionalDepsModal({ themeData, closeModal, onConfirm }: OptionalDepsModalProps) {
  return (
    <>
      <h1
        style={{
          marginBlockEnd: "10px",
          marginBlockStart: "0px",
          overflowX: "hidden",
          fontSize: "1.5em",
          whiteSpace: "nowrap",
        }}
      >
        Enable dependencies for {themeData.name}?
      </h1>
      <span style={{ marginBottom: "10px" }}>
        {themeData.name} enables optional themes to enhance this theme. Disabling these may break
        the theme, or make the theme look completely different. Specific optional themes can be
        configured and or enabled/disabled anytime via the Quick Access Menu.
      </span>
      <span style={{ marginBottom: "10px" }}>
        <b>Enable without configuration</b> will enable optional themes but not overwrite their
        configuration, and <b>Enable only this theme</b> will not enable any optional themes.
      </span>

      <DepsOptionSelector themeName={themeData.name} closeModal={closeModal} onConfirm={onConfirm} />
    </>
  );
}
