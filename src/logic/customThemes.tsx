import { ConfirmModal, showModal } from "@decky/ui";
import { useEffect, type ReactNode } from "react";
import * as python from "../python";
import type { ThemeSource } from "../ThemeTypes";
import { markInstalled } from "./updateStatuses";

function ConfirmDetails({ children, onClose }: { children: ReactNode; onClose: () => void }) {
  useEffect(() => onClose, [onClose]);
  return <div style={{ overflowWrap: "anywhere" }}>{children}</div>;
}

function confirm(title: string, action: string, details: ReactNode): Promise<boolean> {
  return new Promise((resolve) => {
    let closed = false;
    function finish(accepted: boolean, dismiss = true) {
      if (closed) return;
      closed = true;
      resolve(accepted);
      if (dismiss) modal.Close();
    }
    const onClose = () => queueMicrotask(() => finish(false, false));
    const modal = showModal(
      <ConfirmModal
        strTitle={title}
        strOKButtonText={action}
        strCancelButtonText="Cancel"
        onOK={() => finish(true)}
        onCancel={() => finish(false)}
        onEscKeypress={() => finish(false)}
      >
        <ConfirmDetails onClose={onClose}>{details}</ConfirmDetails>
      </ConfirmModal>,
      undefined,
      { fnOnClose: onClose }
    );
  });
}

export async function installCustomTheme(
  kind: ThemeSource["kind"],
  location: string,
  id = ""
): Promise<boolean> {
  const state = python.globalState!;
  if (state.getPublicState().isInstalling) {
    python.toast("Install Failed", "Another theme is being installed.");
    return false;
  }
  state.setGlobalState("isInstalling", true);
  let staged: string | undefined;
  let installed = false;
  try {
    const prepared = await python.prepareTheme(kind, location, id);
    if (!prepared.success) {
      python.toast("Install Failed", prepared.result);
      return false;
    }
    const theme = prepared.result;
    staged = theme.token;
    const { replaces, missing_dependencies } = theme;
    const displayName = theme.display_name || theme.name;
    const { warnUnreviewed } = state.getPublicState();
    const needs = missing_dependencies.length
      ? `Needs: ${missing_dependencies.join(", ")} (not installed)`
      : "";
    if (replaces || warnUnreviewed) {
      const accepted = await confirm(
        replaces ? "Replace existing theme?" : "Install theme?",
        replaces ? "Replace" : "Install",
        <>
          <div>Name: {displayName}{displayName !== theme.name && ` (${theme.name})`}</div>
          <div>Author: {theme.author}</div>
          <div>Version: {theme.version}</div>
          <div>Source: {theme.source.label}</div>
          {needs && <div>{needs}</div>}
          {replaces && (
            <p>
              This replaces {replaces.name} version {replaces.version}, installed from{" "}
              {replaces.source?.label ?? "DeckThemes or a manual copy"}. Local changes to its files will be lost.
            </p>
          )}
          {warnUnreviewed && <p>This theme has not been reviewed.</p>}
        </>
      );
      if (!accepted) return false;
    }
    const committed = await python.commitTheme(staged);
    if (!committed.success) {
      python.toast("Install Failed", committed.result);
      return false;
    }
    installed = true;
    await python.reloadBackend();
    const { localThemeList, updateStatuses } = state.getPublicState();
    const current = localThemeList.find((item) => item.name === theme.name);
    if (current) {
      const statuses = markInstalled(updateStatuses, current.id);
      if (!statuses.some(([id]) => id === current.id)) statuses.push([current.id, "installed", false]);
      state.setGlobalState("updateStatuses", statuses);
    }
    python.toast("Theme installed", !replaces && !warnUnreviewed && needs ? needs : theme.display_name);
    return true;
  } catch (error) {
    python.toast("Install Failed", String(error));
    return installed;
  } finally {
    try {
      if (staged !== undefined && !installed) {
        const discarded = await python.discardTheme(staged);
        if (!discarded.success) python.toast("Install Failed", discarded.result);
      }
    } finally {
      state.setGlobalState("isInstalling", false);
    }
  }
}

export async function confirmAddStore(url: string): Promise<boolean> {
  url = url.trim();
  const state = python.globalState!;
  if (!url.startsWith("https://")) {
    python.toast("Add Store Failed", "The address must start with https://.");
    return false;
  }
  if (state.getPublicState().customStores.some((store) => store.url === url)) {
    python.toast("Add Store Failed", "This store has already been added.");
    return false;
  }
  const index = await python.fetchStore(url);
  if (!index.success) {
    python.toast("Add Store Failed", index.result);
    return false;
  }
  const { name, themes } = index.result;
  if (state.getPublicState().warnUnreviewed) {
    const accepted = await confirm(
      "Add store?",
      "Add",
      <>
        <div>Name: {name}</div>
        <div>Address: {url.slice("https://".length)}</div>
        <div>Themes: {themes.length}</div>
        <p>This store has not been reviewed.</p>
      </>
    );
    if (!accepted) return false;
  }
  const saved = await python.saveCustomStores([...state.getPublicState().customStores, { url, name }]);
  if (!saved.success) python.toast("Add Store Failed", saved.result);
  return saved.success;
}
