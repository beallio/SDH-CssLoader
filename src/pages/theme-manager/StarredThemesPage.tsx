import { useCssLoaderState } from "../../state";
import { ThemeBrowser } from "./ThemeBrowserPage";

export function StarredThemesPage() {
  const {
    apiFullToken,
    starredSearchOpts: searchOpts,
    starredServerFilters: serverFilters,
    starredThemeList: themeArr,
    prevStarSearchOpts: prevSearchOpts,
  } = useCssLoaderState();

  if (!apiFullToken) {
    return (
      <>
        <div
          style={{
            display: "flex",
            flexDirection: "column",
            justifyContent: "center",
            alignItems: "center",
            height: "80%",
          }}
        >
          <span style={{ fontSize: "1.5em", fontWeight: "bold" }}>You Are Not Logged In!</span>
          <span>Link your deck to your deckthemes.com account to sync Starred Themes</span>
        </div>
      </>
    );
  }
  return (
    <ThemeBrowser
      themeArr={themeArr}
      themeArrVarName="starredThemeList"
      searchOpts={searchOpts}
      searchOptsVarName="starredSearchOpts"
      prevSearchOpts={prevSearchOpts}
      prevSearchOptsVarName="prevStarSearchOpts"
      unformattedFilters={serverFilters}
      unformattedFiltersVarName="starredServerFilters"
      getTargetsPath="/users/me/stars/filters?type=CSS"
      fetchPath="/users/me/stars"
      requiresAuth
    />
  );
}
