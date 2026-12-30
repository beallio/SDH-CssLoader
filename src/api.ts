import { fetchNoCors } from "@decky/api";
import { CssLoaderState } from "./state";
import {
  toast,
  storeWrite,
  downloadThemeFromUrl,
  reloadBackend,
  prepareTheme,
  discardTheme,
  commitTheme,
} from "./python";
import { ThemeQueryRequest, ThemeQueryResponse } from "./apiTypes";
import { generateParamStr, markInstalled } from "./logic";

var globalState: CssLoaderState | undefined = undefined;
// Logout bumps this; account replies requested before the bump are dropped.
let authGeneration = 0;
export const connectionError = "Can't reach DeckThemes. Check your connection and try again.";
export let pendingLogin: Promise<void> | undefined;

export function setStateClass(s: CssLoaderState): void {
  globalState = s;
}

export function logOut(): void {
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  setGlobalState("apiShortToken", "");
  setGlobalState("apiFullToken", "");
  setGlobalState("apiTokenExpireDate", undefined);
  setGlobalState("apiMeData", undefined);
  authGeneration++;
  pendingLogin = undefined;
  // An empty list makes the Starred and Submissions pages fetch again for the next account.
  setGlobalState("starredThemeList", { total: 0, items: [] });
  setGlobalState("submissionThemeList", { total: 0, items: [] });
  storeWrite("shortToken", "");
}

export function logInWithShortToken(shortTokenInterimValue?: string): Promise<void> {
  if (pendingLogin) return pendingLogin;
  const { apiUrl, apiShortToken } = globalState!.getPublicState();
  const shortTokenValue = shortTokenInterimValue || apiShortToken;
  if (shortTokenValue.length !== 12) {
    toast("Invalid Token", "Token must be 12 characters long.");
    return Promise.resolve();
  }

  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  const generation = authGeneration;
  pendingLogin = fetchNoCors(`${apiUrl}/auth/authenticate_token`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ token: shortTokenValue }),
  })
    .then((res) => res.json())
    .then(async (data) => {
      if (generation !== authGeneration) return;
      if (!data) throw new Error("No json returned!");
      if (!data.token) {
        toast("Error Authenticating", JSON.stringify(data));
        return;
      }
      storeWrite("shortToken", shortTokenValue);
      setGlobalState("apiShortToken", shortTokenValue);
      setGlobalState("apiFullToken", data.token);
      setGlobalState("apiTokenExpireDate", Date.now() + 1000 * 60 * 10);
      const meData = await genericGET("/auth/me", true, data.token);
      if (generation !== authGeneration) return;
      if (!meData?.username) {
        toast("Login Failed", connectionError);
        return;
      }
      setGlobalState("apiMeData", meData);
      toast("Logged In!", `Logged in as ${meData.username}`);
    })
    .catch((err) => {
      if (generation !== authGeneration) return;
      console.error("Error authenticating from short token.", err);
      toast("Login Failed", connectionError);
    })
    .finally(() => {
      if (generation === authGeneration) pendingLogin = undefined;
    });
  return pendingLogin;
}

// This returns the token that is intended to be used in whatever call
export function refreshToken(onError: () => void = () => {}): Promise<string | undefined> {
  const { apiFullToken, apiTokenExpireDate, apiUrl } = globalState!.getPublicState();
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  if (!apiFullToken) {
    return Promise.resolve(undefined);
  }
  if (apiTokenExpireDate === undefined) {
    return Promise.resolve(apiFullToken);
  }
  // @ts-ignore
  if (new Date().valueOf() < apiTokenExpireDate) {
    return Promise.resolve(apiFullToken);
  }
  const generation = authGeneration;
  return fetchNoCors(`${apiUrl}/auth/refresh_token`, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${apiFullToken}`,
    },
  })
    .then((res) => {
      if (res.ok) {
        return res.json();
      }
      throw new Error(`Res not OK!, code ${res.status}`);
    })
    .then((json) => {
      if (json.token) {
        return json.token;
      }
      throw new Error(`No token returned!`);
    })
    .then((token) => {
      if (generation !== authGeneration) return undefined;
      setGlobalState("apiFullToken", token);
      setGlobalState("apiTokenExpireDate", new Date().valueOf() + 1000 * 10 * 60);
      return token;
    })
    .catch((err) => {
      console.error(`Error Refreshing Token!`, err);
      onError();
    });
}

export async function genericGET(
  fetchPath: string,
  requiresAuth: boolean = false,
  customAuthToken: string | undefined = undefined,
  onError: () => void = () => {},
  failSilently: boolean = false
) {
  const { apiUrl } = globalState!.getPublicState();
  function doTheFetching(authToken: string | undefined = undefined) {
    return fetchNoCors(`${apiUrl}${fetchPath}`, {
      method: "GET",
      headers: authToken
        ? {
            Authorization: `Bearer ${authToken}`,
          }
        : {},
    })
      .then((res) => {
        if (res.ok) {
          return res.json();
        }
        throw new Error(`Res not OK!, code ${res.status}`);
      })
      .then((json) => {
        if (json) {
          return json;
        }
        throw new Error(`No json returned!`);
      })
      .catch((err) => {
        if (!failSilently) {
          console.error(`Error fetching ${fetchPath}`, err);
        }
        onError();
      });
  }
  if (requiresAuth) {
    if (customAuthToken) {
      return doTheFetching(customAuthToken);
    }
    return refreshToken(onError).then((token) => {
      if (token) {
        return doTheFetching(token);
      } else {
        toast("Error Refreshing Token!", "");
        return;
      }
    });
  } else {
    return doTheFetching();
  }
}

export async function fetchThemePage(
  searchOpts: ThemeQueryRequest,
  apiPath: string,
  requiresAuth: boolean
): Promise<ThemeQueryResponse | undefined | null> {
  const { filters } = searchOpts;
  const prefix = filters.includes("Desktop")
    ? "-Preset"
    : filters === "Preset"
    ? "BPM-CSS"
    : "BPM-CSS.-Preset";
  const query = filters === "All"
    ? generateParamStr({ ...searchOpts, filters: "" }, prefix)
    : generateParamStr(searchOpts, `${prefix}.`);

  const generation = authGeneration;
  const data = await genericGET(`${apiPath}${query}`, requiresAuth);
  // A dropped account reply is not a network failure.
  if (requiresAuth && generation !== authGeneration) return null;
  return data;
}

export function toggleStar(themeId: string, isStarred: boolean, authToken: string) {
  const { apiUrl } = globalState!.getPublicState();
  return fetchNoCors(`${apiUrl}/users/me/stars/${themeId}`, {
    method: isStarred ? "DELETE" : "POST",
    headers: {
      Authorization: `Bearer ${authToken}`,
    },
  })
    .then((res) => {
      if (res.ok) {
        return true;
      }
      throw new Error(`Res not OK!, code ${res.status}`);
    })
    .catch((err) => {
      console.error(`Error starring theme`, err);
    });
}

export async function installTheme(themeId: string): Promise<boolean> {
  return runInstall(themeId, "Install Failed", async () => {
    const res = await downloadThemeFromUrl(themeId);
    // Most download errors come back inside a successful call as {success: false, message}.
    if (!res.success) return res.result;
    return res.result?.success === false ? res.result.message : undefined;
  });
}

export async function updateTheme(themeId: string): Promise<boolean> {
  const { localThemeList, customStores } = globalState!.getPublicState();
  const theme = localThemeList.find((item) => item.id === themeId);
  if (!theme?.source) return installTheme(themeId);
  const { source } = theme;
  if (source.kind !== "store") {
    toast("Update Failed", "Add this theme again to update it.");
    return false;
  }
  if (!customStores.some((store) => store.url === source.location)) {
    toast("Update Failed", "The store of this theme has been removed.");
    return false;
  }

  return runInstall(themeId, "Update Failed", async () => {
    const prepared = await prepareTheme("store", source.location, source.id);
    if (!prepared.success) return prepared.result;
    const { token, replaces } = prepared.result;
    if (
      replaces?.name !== theme.name ||
      replaces.source?.kind !== "store" ||
      replaces.source.location !== source.location ||
      replaces.source.id !== source.id
    ) {
      await discardTheme(token);
      return "The store now has a different theme with this ID.";
    }
    const committed = await commitTheme(token);
    return committed.success ? undefined : committed.result;
  });
}

async function runInstall(
  themeId: string,
  failureTitle: string,
  install: () => Promise<string | undefined>
): Promise<boolean> {
  if (globalState!.getPublicState().isInstalling) return false;
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  setGlobalState("isInstalling", true);
  try {
    const error = await install();
    if (error !== undefined) {
      toast(failureTitle, String(error));
      return false;
    }
    await reloadBackend();
    // Read the current statuses, not a render snapshot: Update All installs several themes in a row.
    setGlobalState(
      "updateStatuses",
      markInstalled(globalState!.getPublicState().updateStatuses, themeId)
    );
    return true;
  } finally {
    setGlobalState("isInstalling", false);
  }
}
