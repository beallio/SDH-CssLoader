import { openFilePicker, type FileSelectionType } from "@decky/api";
import { DialogButton, DialogHeader, Focusable, ModalRoot, TextField } from "@decky/ui";
import { useState } from "react";
import { installCustomTheme } from "../../logic/customThemes";
import { fetchThemePath, getHomePath, toast } from "../../python";

export function AddThemeModal({ closeModal }: { closeModal?: () => void }) {
  const [link, setLink] = useState("");

  async function chooseZip() {
    const home = await getHomePath();
    const root = home.success ? home : await fetchThemePath();
    if (!root.success) {
      toast("Install Failed", root.result);
      return;
    }
    // Decky's picker rejects on cancel; FileSelectionType is an ambient const enum.
    const selection = await openFilePicker(
      0 satisfies FileSelectionType.FILE,
      root.result,
      true,
      true,
      undefined,
      ["zip"],
      true,
      false
    ).catch(() => undefined);
    if (!selection?.path) return;
    closeModal?.();
    await installCustomTheme("zip", selection.path);
  }

  return (
    <ModalRoot onCancel={closeModal} onEscKeypress={closeModal}>
      <DialogHeader>Add Theme</DialogHeader>
      <Focusable style={{ display: "flex", flexDirection: "column", gap: "1em" }}>
        <TextField
          label="GitHub repository or ZIP link"
          description="Example: owner/repository"
          value={link}
          onChange={(event) => setLink(event.target.value)}
        />
        <DialogButton
          disabled={!link.trim()}
          onClick={() => {
            closeModal?.();
            installCustomTheme("link", link.trim());
          }}
        >
          Install from Link
        </DialogButton>
        <DialogButton onClick={chooseZip}>Choose ZIP File</DialogButton>
      </Focusable>
    </ModalRoot>
  );
}
