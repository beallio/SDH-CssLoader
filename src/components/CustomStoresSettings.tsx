import { DialogButton, Field, Focusable, TextField, ToggleField } from "@decky/ui";
import { useState } from "react";
import { booleanStoreWrite } from "../backend/pythonMethods/storeUtils";
import { confirmAddStore } from "../logic/customThemes";
import { saveCustomStores, toast } from "../python";
import { useCssLoaderState } from "../state";

export function CustomStoresSettings() {
  const { customStores, warnUnreviewed, setGlobalState } = useCssLoaderState();
  const [address, setAddress] = useState("");
  const [saving, setSaving] = useState(false);

  async function addStore() {
    setSaving(true);
    try {
      if (await confirmAddStore(address)) setAddress("");
    } finally {
      setSaving(false);
    }
  }

  async function removeStore(url: string) {
    setSaving(true);
    try {
      const result = await saveCustomStores(customStores.filter((store) => store.url !== url));
      if (!result.success) toast("Remove Store Failed", result.result);
    } finally {
      setSaving(false);
    }
  }

  return (
    <Focusable>
      <ToggleField
        checked={warnUnreviewed}
        label="Show warnings for unreviewed sources"
        description="Ask before you add a store or install a theme that has not been reviewed."
        onChange={(enabled) => {
          setGlobalState("warnUnreviewed", enabled);
          booleanStoreWrite("warnUnreviewed", enabled);
        }}
      />
      <TextField
        label="Store address"
        value={address}
        disabled={saving}
        onChange={(event) => setAddress(event.target.value)}
      />
      <DialogButton disabled={saving || !address.trim()} onClick={addStore}>
        Add Store
      </DialogButton>
      {customStores.map(({ name, url }) => (
        <Field key={url} label={name} description={<span style={{ overflowWrap: "anywhere" }}>{url}</span>}>
          <DialogButton
            aria-label={`Remove ${name}`}
            onOKActionDescription={`Remove ${name}`}
            disabled={saving}
            onClick={() => removeStore(url)}
          >
            Remove
          </DialogButton>
        </Field>
      ))}
    </Focusable>
  );
}
