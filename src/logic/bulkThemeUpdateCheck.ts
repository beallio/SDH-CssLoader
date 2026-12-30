import { CustomStore, CustomStoreTheme, Theme } from "../ThemeTypes";
import { genericGET } from "../api";
import { MinimalCSSThemeInfo } from "../apiTypes";
import { fetchStore, globalState, readCustomStores } from "../python";
import { compareThemeUpdates } from "./storeUpdates";

async function fetchThemeIDS(idsToQuery: string[]): Promise<MinimalCSSThemeInfo[]> {
  const queryStr = "?ids=" + idsToQuery.join(".");
  return genericGET(`/themes/ids${queryStr}`)
    .then((data) => (Array.isArray(data) ? data : []))
    .catch((err) => {
      console.error("Error Fetching Theme Updates!", err);
      return [];
    });
}

async function fetchStoreThemes(urls: Set<string>, stores?: CustomStore[]) {
  const results = new Map<string, CustomStoreTheme[]>();
  if (!urls.size) return results;
  const configured = stores ?? (await readCustomStores());
  await Promise.all(
    Array.from(urls, async (url) => {
      if (!configured.some((store) => store.url === url)) return;
      const res = await fetchStore(url);
      if (res.success) results.set(url, res.result.themes);
    })
  );
  return results;
}

export async function bulkThemeUpdateCheck(customThemeArr?: Theme[], stores?: CustomStore[]) {
  const localThemeList = customThemeArr ?? globalState!.getPublicState().localThemeList;
  const ids: string[] = [];
  const urls = new Set<string>();
  for (const { id, source } of localThemeList) {
    if (!source) ids.push(id);
    else if (source.kind === "store") urls.add(source.location);
  }

  const [deckThemes, storeThemes] = await Promise.all([
    ids.length ? fetchThemeIDS(ids) : [],
    fetchStoreThemes(urls, stores),
  ]);
  return compareThemeUpdates(localThemeList, deckThemes, storeThemes);
}
