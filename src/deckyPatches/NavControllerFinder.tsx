import { findModuleExport } from "@decky/ui";

export const NavController = findModuleExport(
  (candidate) => typeof candidate?.prototype?.FindNextFocusableChildInDirection === "function"
);
