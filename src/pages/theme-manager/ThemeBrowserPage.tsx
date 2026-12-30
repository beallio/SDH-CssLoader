import { DropdownItem, Focusable } from "@decky/ui";
import { CustomStoreBrowser } from "./CustomStoreBrowser";
import {
  ComponentProps,
  FC,
  MutableRefObject,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import isEqual from "lodash/isEqual";
import * as python from "../../python";
import { connectionError, fetchThemePage, logInWithShortToken } from "../../api";
import { ThemeQueryRequest, ThemeQueryResponse } from "../../apiTypes";
import { useCssLoaderState } from "../../state";
import { BrowserSearchFields, VariableSizeCard, LoadMoreButton } from "../../components";
import { themeInstallStatus } from "../../components/ThemeManager/BrowserItemCard";
import { LoadStatus, StatusMessage } from "../../components/StatusMessage";

export const ThemeBrowserPage: FC = () => {
  const {
    browseThemeList: themeArr,
    customStores,
    selectedStoreUrl,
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

  const store = customStores.find(({ url }) => url === selectedStoreUrl);
  return (
    <>
      {customStores.length > 0 && (
        <Focusable>
          <DropdownItem
            label="Store"
            selectedOption={store?.url ?? ""}
            rgOptions={[
              { data: "", label: "DeckThemes" },
              ...customStores.map(({ url, name }) => ({ data: url, label: name })),
            ]}
            onChange={({ data }) => setGlobalState("selectedStoreUrl", data)}
          />
        </Focusable>
      )}
      {store ? (
        <CustomStoreBrowser key={store.url} store={store} />
      ) : (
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
      )}
    </>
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
  const { searchOpts, requiresAuth = false, prevSearchOptsVarName } = fields;
  const {
    backendVersion,
    browserCardSize = 3,
    apiMeData,
    apiUrl,
    localThemeList,
    setGlobalState,
  } = useCssLoaderState();
  const account = requiresAuth ? apiMeData : undefined;
  const [status, setStatus] = useState<LoadStatus>(themeArr.total ? "ok" : "loading");

  const requestSeq = useRef(0);
  const lastRequestOpts = useRef<ThemeQueryRequest>();
  const latestOpts = useRef(searchOpts);
  latestOpts.current = searchOpts;
  // Stable, so typing in the search box does not re-render every card.
  const saveSearch = useCallback(() => {
    if (prevSearchOptsVarName) {
      python.globalState!.setGlobalState(prevSearchOptsVarName, latestOpts.current);
    }
  }, [prevSearchOptsVarName]);
  const searchDebounce = useRef<ReturnType<typeof setTimeout>>();

  function cancelDebounce() {
    if (searchDebounce.current !== undefined) {
      clearTimeout(searchDebounce.current);
      searchDebounce.current = undefined;
    }
  }

  async function loadThemes() {
    cancelDebounce();
    const requestId = ++requestSeq.current;
    const opts = searchOpts;
    lastRequestOpts.current = opts;
    setStatus("loading");
    const data = await fetchThemePage(opts, fetchPath, requiresAuth);
    // Drop replies that are not for the latest requested query.
    if (requestId !== requestSeq.current || !isEqual(opts, latestOpts.current)) return;
    if (data === null) return;
    if (!data) {
      setStatus("error");
      return;
    }
    const empty = !data.total || !data.items?.length;
    setGlobalState(themeArrVarName, empty ? { total: 0, items: [] } : data);
    setSnapIndex(-1);
    setStatus(empty ? "empty" : "ok");
  }

  useEffect(() => {
    if (!isEqual(prevSearchOpts, searchOpts) || themeArr.total === 0) {
      const last = lastRequestOpts.current;
      const searchChanged =
        last &&
        last.search !== searchOpts.search &&
        isEqual({ ...last, search: searchOpts.search }, searchOpts);
      if (searchChanged) {
        cancelDebounce();
        requestSeq.current++;
        searchDebounce.current = setTimeout(loadThemes, 400);
      } else {
        loadThemes();
      }
    }
  }, [searchOpts, prevSearchOpts, account]);

  useEffect(() => cancelDebounce, []);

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
              key={e.id}
              refPassthrough={
                i === indexToSnapTo ? endOfPageRef : i === 0 ? firstCardRef : undefined
              }
              data={e}
              cols={browserCardSize}
              installStatus={themeInstallStatus(localThemeList, e)}
              apiUrl={apiUrl}
              beforeOpen={saveSearch}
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
