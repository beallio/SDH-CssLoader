import { DialogButton, Focusable } from "@decky/ui";
import * as python from "../python";

export function DepsOptionSelector({
  themeName,
  closeModal,
  onConfirm,
}: {
  themeName: string;
  closeModal?: () => void;
  onConfirm: (includeDeps: boolean) => Promise<void>;
}) {
  async function enableTheme(enableDeps: boolean, enableDepValues: boolean) {
    closeModal?.();
    const res = await python.setThemeState(themeName, true, enableDeps, enableDepValues);
    if (!res.success || res.result?.success === false) {
      python.toast("Failed to enable theme", res.success ? res.result.message : res.result);
      return;
    }
    if (await python.getInstalledThemes()) await onConfirm(enableDeps);
  }
  return (
    <Focusable style={{ display: "flex" }}>
      <DialogButton onClick={() => enableTheme(true, true)} style={{ margin: "0 10px" }}>
        <span>Enable with configuration {"(Recommended)"}</span>
      </DialogButton>
      <DialogButton onClick={() => enableTheme(true, false)} style={{ margin: "0 10px" }}>
        <span>Enable without configuration</span>
      </DialogButton>
      <DialogButton onClick={() => enableTheme(false, false)} style={{ margin: "0 10px" }}>
        <span>Enable only this theme</span>
      </DialogButton>
    </Focusable>
  );
}
