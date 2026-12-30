import { Focusable } from "@decky/ui";
import {
  ComponentProps,
  FC,
  MutableRefObject,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import isEqual from "lodash/isEqual";
import * as python from "../../python";
import { connectionError, getThemes, logInWithShortToken } from "../../api";
import { ThemeQueryRequest, ThemeQueryResponse } from "../../apiTypes";
import { useCssLoaderState } from "../../state";
import { BrowserSearchFields, VariableSizeCard, LoadMoreButton } from "../../components";
import { LoadStatus, StatusMessage } from "../../components/StatusMessage";

export const ThemeBrowserPage: FC = () => {
  const {
    browseThemeList: themeArr,
    themeSearchOpts: searchOpts,
    apiShortToken,
    apiFullToken,
    serverFilters,
    prevSearchOpts,
    forceScrollBackUp,
    setGlobalState,
  } = useCssLoaderState();

  // Runs upon opening the page every time
  useLayoutEffect(() => {
    python.getBackendVersion();
    if (apiShortToken && !apiFullToken) {
      logInWithShortToken();
    }
    // Installed themes aren't used on this page, but they are used on other pages, so fetching them here means that as you navigate to the others they will be already loaded
    python.getInstalledThemes();
  }, []);

  const firstCardRef = useRef<HTMLElement>();
  useLayoutEffect(() => {
    if (forceScrollBackUp) {
      // Valve would RE FOCUS THE ONE YOU LAST CLICKED ON after this ran, so i had to add a delay
      setTimeout(() => {
        firstCardRef?.current && firstCardRef.current?.focus();
        setGlobalState("forceScrollBackUp", false);
      }, 100);
    }
  }, []);

  return (
    <ThemeBrowser
      themeArr={themeArr}
      themeArrVarName="browseThemeList"
      searchOpts={searchOpts}
      searchOptsVarName="themeSearchOpts"
      prevSearchOpts={prevSearchOpts}
      prevSearchOptsVarName="prevSearchOpts"
      unformattedFilters={serverFilters}
      unformattedFiltersVarName="serverFilters"
      getTargetsPath="/themes/filters?type=CSS"
      fetchPath="/themes"
      firstCardRef={firstCardRef}
    />
  );
};

export function ThemeBrowser({
  themeArr,
  themeArrVarName,
  fetchPath,
  firstCardRef,
  prevSearchOpts,
  ...fields
}: Omit<ComponentProps<typeof BrowserSearchFields>, "onReload"> & {
  themeArr: ThemeQueryResponse;
  themeArrVarName: string;
  fetchPath: string;
  firstCardRef?: MutableRefObject<HTMLElement | undefined>;
  prevSearchOpts: ThemeQueryRequest;
}) {
  const { searchOpts, requiresAuth, prevSearchOptsVarName } = fields;
  const { backendVersion, browserCardSize = 3, apiMeData } = useCssLoaderState();
  const account = requiresAuth ? apiMeData : undefined;
  const [status, setStatus] = useState<LoadStatus>(themeArr.total ? "ok" : "loading");

  async function loadThemes() {
    setStatus("loading");
    const result = await getThemes(searchOpts, fetchPath, themeArrVarName, setSnapIndex, requiresAuth);
    if (result) setStatus(result);
  }

  useEffect(() => {
    if (!isEqual(prevSearchOpts, searchOpts) || themeArr.total === 0) {
      loadThemes();
    }
  }, [searchOpts, prevSearchOpts, account]);

  const endOfPageRef = useRef<HTMLElement>();
  const [indexToSnapTo, setSnapIndex] = useState<number>(-1);
  useEffect(() => {
    if (endOfPageRef?.current) {
      endOfPageRef?.current?.focus();
    }
  }, [indexToSnapTo]);

  const searchFields = (
    <BrowserSearchFields
      {...fields}
      onReload={() => {
        loadThemes();
        python.reloadBackend();
      }}
    />
  );
  if (status !== "ok") {
    return (
      <>
        {searchFields}
        <StatusMessage
          status={status}
          message={status === "error" ? connectionError : undefined}
          onRetry={loadThemes}
        />
      </>
    );
  }

  return (
    <>
      {searchFields}
      {/* I wrap everything in a Focusable, because that ensures that the dpad/stick navigation works correctly */}
      <Focusable
        className={`CSSLoader_ThemeCard_Grid_${browserCardSize}`}
        style={{
          display: "flex",
          flexWrap: "wrap",
          justifyContent: "center",
          rowGap: "5px",
          columnGap: "5px",
        }}
      >
        {themeArr.items
          .filter((e) => e.manifestVersion <= backendVersion)
          .map((e, i) => (
            <VariableSizeCard
              refPassthrough={
                i === indexToSnapTo ? endOfPageRef : i === 0 ? firstCardRef : undefined
              }
              data={e}
              cols={browserCardSize}
              searchOpts={searchOpts}
              prevSearchOptsVarName={prevSearchOptsVarName}
            />
          ))}
      </Focusable>
      <div
        style={{
          marginTop: "1em",
          marginBottom: "1em",
          display: "flex",
          alignItems: "center",
          justifyContent: "center",
        }}
      >
        <div style={{ maxWidth: "50%" }}>
          <LoadMoreButton
            themeArr={themeArr}
            themeArrVarName={themeArrVarName}
            origSearchOpts={searchOpts}
            requiresAuth={requiresAuth}
            fetchPath={fetchPath}
            setSnapIndex={setSnapIndex}
          />
        </div>
      </div>
    </>
  );
}
