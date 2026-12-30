import { DialogButton, Dropdown, Focusable, TextField } from "@decky/ui";
import { useEffect, useMemo, useReducer, useState } from "react";
import { StatusMessage } from "../../components/StatusMessage";
import { installCustomTheme } from "../../logic/customThemes";
import { missingImageUrl } from "../../logic/missingImage";
import { fetchStore } from "../../python";
import { useCssLoaderState } from "../../state";
import type { CustomStore, CustomStoreIndex } from "../../ThemeTypes";

export function CustomStoreBrowser({ store }: { store: CustomStore }) {
  const { backendVersion, browserCardSize, localThemeList, isInstalling } = useCssLoaderState();
  const [result, setResult] = useState<CustomStoreIndex | string>();
  const [refresh, reload] = useReducer((n: number) => n + 1, 0);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<"name" | "author">("name");

  useEffect(() => {
    let active = true;
    setResult(undefined);
    fetchStore(store.url).then((response) => {
      if (active) setResult(response.result);
    });
    return () => {
      active = false;
    };
  }, [store.url, refresh]);

  const entries = useMemo(() => {
    if (!result || typeof result === "string") return [];
    const search = query.trim().toLowerCase();
    return result.themes
      .filter(
        (entry) =>
          entry.manifest_version <= backendVersion &&
          (entry.name.toLowerCase().includes(search) || entry.author.toLowerCase().includes(search))
      )
      .sort((a, b) => a[sort].localeCompare(b[sort]));
  }, [result, query, sort, backendVersion]);

  const versions = useMemo(() => {
    const installed = new Map<string, string>();
    for (const { source } of localThemeList) {
      if (source?.kind === "store" && source.location === store.url) {
        installed.set(source.id, source.version);
      }
    }
    return installed;
  }, [localThemeList, store.url]);

  return (
    <>
      {/* Labels and controls have their own rows, because TextField adds space below its input. */}
      <Focusable
        style={{
          display: "grid",
          gridTemplateColumns: "1fr 25% 20%",
          columnGap: "1em",
          alignItems: "start",
          marginBottom: "1em",
        }}
      >
        <span className="DialogLabel">Search</span>
        <span className="DialogLabel">Sort</span>
        <span />
        <TextField
          {...{ "aria-label": "Search" }}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
        <Dropdown
          menuLabel="Sort"
          selectedOption={sort}
          rgOptions={[
            { data: "name", label: "Name" },
            { data: "author", label: "Author" },
          ]}
          onChange={({ data }) => setSort(data)}
        />
        <DialogButton style={{ width: "100%" }} onClick={reload}>Refresh</DialogButton>
      </Focusable>
      {result === undefined ? (
        <StatusMessage status="loading" />
      ) : typeof result === "string" ? (
        <StatusMessage status="error" message={result} onRetry={reload} />
      ) : !entries.length ? (
        <StatusMessage status="empty" />
      ) : (
        <Focusable
          className={`CSSLoader_ThemeCard_Grid_${browserCardSize}`}
          style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", gap: "5px" }}
        >
          {entries.map((entry) => {
            const version = versions.get(entry.id);
            const action = version === undefined ? "Install" : version === entry.version ? "Reinstall" : "Update";
            return (
              <Focusable
                key={entry.id}
                className="CSSLoader_ThemeCard_Container"
                focusWithinClassName="gpfocuswithin"
                onOKActionDescription={action}
                onActivate={() => {
                  if (!isInstalling) installCustomTheme("store", store.url, entry.id);
                }}
              >
                <div className="CSSLoader_ThemeCard_ImageContainer">
                  <img
                    className="CSSLoader_ThemeCard_Image"
                    src={entry.image || missingImageUrl}
                    alt={`${entry.name} screenshot`}
                    loading="lazy"
                    decoding="async"
                    style={{ width: "100%", height: "100%" }}
                  />
                </div>
                <div className="CSSLoader_ThemeCard_MainInfoContainer">
                  <span className="CSSLoader_ThemeCard_Title">{entry.name}</span>
                  <span className="CSSLoader_ThemeCard_SubTitle">By {entry.author}</span>
                  <span className="CSSLoader_ThemeCard_SubTitle">{action} · {entry.version}</span>
                </div>
              </Focusable>
            );
          })}
        </Focusable>
      )}
    </>
  );
}
