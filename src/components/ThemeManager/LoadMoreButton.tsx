import { DialogButton } from "@decky/ui";
import { useState } from "react";
import { ThemeQueryRequest, ThemeQueryResponse } from "../../apiTypes";
import { connectionError, fetchThemePage } from "../../api";
import { toast } from "../../python";
import { useCssLoaderState } from "../../state";

export function LoadMoreButton({
  fetchPath = "/themes",
  origSearchOpts,
  themeArr,
  themeArrVarName,
  requiresAuth = false,
  setSnapIndex,
}: {
  fetchPath: string;
  origSearchOpts: ThemeQueryRequest;
  themeArrVarName: string;
  themeArr: ThemeQueryResponse;
  requiresAuth?: boolean;
  setSnapIndex: (i: number) => void;
}) {
  const { getGlobalState, setGlobalState } = useCssLoaderState();
  const [loading, setLoading] = useState(false);

  async function loadMore() {
    setLoading(true);
    const page = Math.ceil(themeArr.items.length / origSearchOpts.perPage) + 1;
    const data = await fetchThemePage({ ...origSearchOpts, page }, fetchPath, requiresAuth);
    setLoading(false);
    if (data === null || getGlobalState(themeArrVarName) !== themeArr) return;
    if (!data?.items) {
      toast("Load More Failed", connectionError);
      return;
    }
    setGlobalState(themeArrVarName, {
      total: data.total,
      items: [...themeArr.items, ...data.items],
    });
    setSnapIndex(themeArr.items.length - 1);
  }

  if (themeArr.items.length >= themeArr.total) return null;
  return (
    <DialogButton onClick={loadMore} disabled={loading}>
      Load More
    </DialogButton>
  );
}
