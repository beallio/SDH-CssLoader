import { getGamepadNavigationTrees } from "@decky/ui";

const rootIds = ["root_1_", "QuickAccess-NA", "MainNavMenuContainer"];

export function getRootDocuments() {
  const documents = new Set<Document>();
  for (const tree of getGamepadNavigationTrees() ?? []) {
    if (!rootIds.includes(tree.m_ID)) continue;
    const root = tree.Root?.Element;
    if (root?.nodeType === Node.ELEMENT_NODE) documents.add(root.ownerDocument);
  }
  return documents;
}
