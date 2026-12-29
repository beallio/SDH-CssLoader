import { fetchNoCors } from "@decky/api";
import { CssLoaderState } from "./state";
import { toast, storeWrite, downloadThemeFromUrl, reloadBackend } from "./python";
import { ThemeQueryRequest } from "./apiTypes";
import { generateParamStr, markInstalled } from "./logic";

var globalState: CssLoaderState | undefined = undefined;
// Logout bumps this; account replies requested before the bump are dropped.
let authGeneration = 0;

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
  // An empty list makes the Starred and Submissions pages fetch again for the next account.
  setGlobalState("starredThemeList", { total: 0, items: [] });
  setGlobalState("submissionThemeList", { total: 0, items: [] });
  storeWrite("shortToken", "");
}

export async function logInWithShortToken(
  shortTokenInterimValue?: string | undefined
): Promise<void> {
  const { apiUrl, apiShortToken } = globalState!.getPublicState();
  const shortTokenValue = shortTokenInterimValue ? shortTokenInterimValue : apiShortToken;
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  const generation = authGeneration;
  if (shortTokenValue.length === 12) {
    return fetchNoCors(`${apiUrl}/auth/authenticate_token`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ token: shortTokenValue }),
    })
      .then((res) => res.json())
      .then((json) => {
        if (json) {
          return json;
        }
        throw new Error(`No json returned!`);
      })
      .then((data) => {
        if (generation !== authGeneration) return;
        if (data && data?.token) {
          storeWrite("shortToken", shortTokenValue);
          setGlobalState("apiShortToken", shortTokenValue);
          setGlobalState("apiFullToken", data.token);
          setGlobalState("apiTokenExpireDate", new Date().valueOf() + 1000 * 60 * 10);
          genericGET(`/auth/me`, true, data.token).then((meData) => {
            if (meData?.username && generation === authGeneration) {
              setGlobalState("apiMeData", meData);
              toast("Logged In!", `Logged in as ${meData.username}`);
            }
          });
        } else {
          toast("Error Authenticating", JSON.stringify(data));
        }
      })
      .catch((err) => {
        console.error(`Error authenticating from short token.`, err);
      });
  } else {
    toast("Invalid Token", "Token must be 12 characters long.");
  }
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

export function getThemes(
  searchOpts: ThemeQueryRequest,
  apiPath: string,
  globalStateVarName: string,
  setSnapIndex: (i: number) => void,
  requiresAuth: boolean = false
) {
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  // TODO: Refactor, this works now, just jank
  const prependString =
    // If the user searches for desktop themes, show desktop themes, otherwise only show BPM themes
    (searchOpts.filters.includes("Desktop")
      ? "-Preset"
      : // If the user searches for presets, show presets, otherwise exclude them
      searchOpts.filters === "Preset"
      ? "BPM-CSS"
      : "BPM-CSS.-Preset") +
    // If there are other filters after the prepend, add a ".", otherwise don't
    (searchOpts.filters !== "All" ? "." : "");

  const queryStr = generateParamStr(
    searchOpts.filters !== "All" ? searchOpts : { ...searchOpts, filters: "" },
    prependString
  );
  const generation = authGeneration;
  genericGET(`${apiPath}${queryStr}`, requiresAuth).then((data) => {
    if (requiresAuth && generation !== authGeneration) return;
    if (data.total > 0) {
      setGlobalState(globalStateVarName, data);
    } else {
      setGlobalState(globalStateVarName, { total: 0, items: [] });
    }
    setSnapIndex(-1);
  });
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

/** Returns whether the theme installed. On success it also clears the theme's update marker. */
export async function installTheme(themeId: string): Promise<boolean> {
  const setGlobalState = globalState!.setGlobalState.bind(globalState);
  setGlobalState("isInstalling", true);
  try {
    const res = await downloadThemeFromUrl(themeId);
    // Most download errors come back inside a successful call as {success: false, message}.
    const error = !res.success
      ? res.result
      : res.result?.success === false
      ? res.result.message
      : undefined;
    if (error !== undefined) {
      toast("Install Failed", String(error));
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
