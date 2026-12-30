import { replacePatch } from "@decky/ui";
import { NavController } from "./NavControllerFinder";
import { globalState, toast, storeWrite } from "../python";

interface NavNode {
  m_rgChildren: { FindFocusableNode(context: unknown): { m_element: HTMLElement } | null }[];
}

export function enableNavPatch(shouldToast: boolean = false) {
  if (!NavController) {
    toast("CSS Loader", "Could not enable Nav Patch: Steam's navigation controller was not found.");
    return false;
  }
  if (globalState!.getPublicState().navPatchInstance) return true;
  const patch = replacePatch(
    NavController.prototype,
    "FindNextFocusableChildInDirection",
    function (this: NavNode, [index, direction, context]) {
      const step = direction == 1 ? 1 : -1;
      for (let i = index + step; i >= 0 && i < this.m_rgChildren.length; i += step) {
        const node = this.m_rgChildren[i].FindFocusableNode(context);
        const element = node?.m_element;
        if (element && (element.checkVisibility?.() ?? element.offsetParent !== null)) return node;
      }
      return null;
    }
  );
  globalState!.setGlobalState("navPatchInstance", patch);
  shouldToast && toast("CSS Loader", "Nav Patch Enabled");
  return true;
}

export function disableNavPatch(shouldToast: boolean = false) {
  const { navPatchInstance } = globalState!.getPublicState();
  if (!navPatchInstance) return;
  navPatchInstance.unpatch();
  globalState!.setGlobalState("navPatchInstance", undefined);
  shouldToast && toast("CSS Loader", "Nav Patch Disabled");
}

export function setNavPatch(value: boolean, shouldToast: boolean = false) {
  if (value && !enableNavPatch(shouldToast)) return false;
  if (!value) disableNavPatch(shouldToast);
  storeWrite("enableNavPatch", value + "");
  return true;
}
