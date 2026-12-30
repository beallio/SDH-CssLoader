import { useCssLoaderState } from "../../state";
import { ThemeBrowser } from "./ThemeBrowserPage";

export function SubmissionsPage() {
  const {
    apiFullToken,
    submissionSearchOpts: searchOpts,
    submissionServerFilters: serverFilters,
    submissionThemeList: themeArr,
    prevSubSearchOpts: prevSearchOpts,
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
          <span>Link your deck to your deckthemes.com account to see your submissions</span>
        </div>
      </>
    );
  }
  return (
    <ThemeBrowser
      themeArr={themeArr}
      themeArrVarName="submissionThemeList"
      searchOpts={searchOpts}
      searchOptsVarName="submissionSearchOpts"
      prevSearchOpts={prevSearchOpts}
      prevSearchOptsVarName="prevSubSearchOpts"
      unformattedFilters={serverFilters}
      unformattedFiltersVarName="submissionServerFilters"
      getTargetsPath="/themes/awaiting_approval/filters?type=CSS"
      fetchPath="/themes/awaiting_approval"
      requiresAuth
    />
  );
}
