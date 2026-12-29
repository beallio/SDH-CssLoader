import type { ThemeQueryRequest } from "../apiTypes";

export function generateParamStr(searchOpts: ThemeQueryRequest, filterPrepend = "") {
  let paramString = "?";
  Object.entries(searchOpts).forEach(([key, value], i) => {
    const param = key === "filters" ? filterPrepend + value : value;
    if (param) {
      paramString += `${i !== 0 ? "&" : ""}${key}=${encodeURIComponent(param)}`;
    }
  });
  return paramString;
}
