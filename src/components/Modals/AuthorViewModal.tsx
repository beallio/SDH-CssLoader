import { useEffect, useRef, useState } from "react";
import * as python from "../../python";
import { CssLoaderContextProvider, useCssLoaderState } from "../../state";
import { Focusable, ModalRoot } from "@decky/ui";
import { genericGET } from "../../api";
import { PartialCSSThemeInfo, ThemeQueryResponse, UserInfo } from "../../apiTypes";
import { LoadStatus, StatusMessage } from "../StatusMessage";
import { VariableSizeCard } from "../ThemeManager";
import { themeInstallStatus } from "../ThemeManager/BrowserItemCard";
import { ThemeBrowserCardStyles } from "../Styles";
import { SupporterIcon } from "../SupporterIcon";

export function AuthorViewModalRoot({
  closeModal,
  authorData,
}: {
  closeModal?: any;
  authorData: UserInfo;
}) {
  return (
    <>
      <ModalRoot onCancel={closeModal} onEscKeypress={closeModal}>
        {/* @ts-ignore */}
        <CssLoaderContextProvider cssLoaderStateClass={python!.globalState}>
          <AuthorViewModal closeModal={closeModal} authorData={authorData} />
        </CssLoaderContextProvider>
      </ModalRoot>
    </>
  );
}

function AuthorViewModal({
  authorData,
  closeModal,
}: {
  authorData: UserInfo;
  closeModal: () => {};
}) {
  const { setGlobalState, localThemeList, apiUrl } = useCssLoaderState();

  const [status, setStatus] = useState<LoadStatus>("loading");
  const [themes, setThemes] = useState<PartialCSSThemeInfo[]>([]);

  const firstThemeRef = useRef<HTMLDivElement>();

  async function fetchThemeData() {
    setStatus("loading");
    const data: ThemeQueryResponse | undefined = await genericGET(
      `/users/${authorData.id}/themes?page=1&perPage=50&filters=CSS&order=Most Downloaded`
    );
    if (!data) {
      setStatus("error");
    } else if (data.total === 0) {
      setStatus("empty");
    } else {
      setThemes(data.items);
      setStatus("ok");
    }
  }
  useEffect(() => {
    fetchThemeData();
  }, []);

  useEffect(() => {
    if (status === "ok" && firstThemeRef.current) {
      setTimeout(() => {
        firstThemeRef?.current?.focus();
      }, 10);
    }
  }, [status]);

  return (
    <Focusable>
      {status === "ok" ? (
        <>
          <style>
            {`
            .CSSLoader_AuthorView_Avatar {
              margin-right: 0.25em;
            }
            .CSSLoader_AuthorView_Username {
              font-size: 2em;
              font-weight: bold;
            }
            .CSSLoader_AuthorView_AuthorContainer {
              display: flex;
              margin-bottom: 1em;
              align-items: center;
            }
            .CSSLoader_AuthorView_SupporterIconContainer {
              margin-left: auto;
              transform: translateY(2px);
            }
            `}
          </style>
          <ThemeBrowserCardStyles customCardSize={4} />
          <div className="CSSLoader_AuthorView_AuthorContainer">
            <img
              className="CSSLoader_AuthorView_Avatar"
              src={authorData.avatar}
              height={50}
              width={50}
            />
            <span className="CSSLoader_AuthorView_Username">{authorData.username}</span>
            <div className="CSSLoader_AuthorView_SupporterIconContainer">
              <SupporterIcon author={authorData} />
            </div>
          </div>
          <Focusable
            className="CSSLoader_ThemeCard_Grid_4"
            style={{ display: "flex", flexWrap: "wrap", gap: "5px", justifyContent: "center" }}
          >
            {themes.map((e, i) => {
              return (
                <VariableSizeCard
                  key={e.id}
                  installStatus={themeInstallStatus(localThemeList, e)}
                  apiUrl={apiUrl}
                  onClick={() => {
                    setGlobalState("currentExpandedTheme", e);
                    closeModal();
                  }}
                  refPassthrough={i === 0 ? firstThemeRef : null}
                  cols={4}
                  data={e}
                />
              );
            })}
          </Focusable>
        </>
      ) : (
        <StatusMessage
          status={status}
          message={
            status === "empty"
              ? "This author has no CSS themes yet."
              : status === "error"
              ? "Can't reach DeckThemes."
              : undefined
          }
          onRetry={fetchThemeData}
        />
      )}
    </Focusable>
  );
}
