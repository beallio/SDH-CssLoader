import { getGamepadNavigationTrees } from "@decky/ui";

// GamepadUI_Full_Root is Big Picture on current clients; root_1_ on older ones.
const rootIds = ["GamepadUI_Full_Root", "root_1_", "QuickAccess-NA", "MainNavMenuContainer"];

export function getRootDocuments() {
  const documents = new Set<Document>();
  for (const tree of getGamepadNavigationTrees() ?? []) {
    if (!rootIds.includes(tree.m_ID)) continue;
    const root = tree.Root?.Element;
    if (root?.nodeType === Node.ELEMENT_NODE) documents.add(root.ownerDocument);
  }
  return documents;
}
