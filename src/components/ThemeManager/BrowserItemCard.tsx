import { memo, MutableRefObject, Ref } from "react";
import { globalState } from "../../python";
import { Theme } from "../../ThemeTypes";
import { Focusable, Navigation } from "@decky/ui";
import { AiOutlineDownload } from "react-icons/ai";
import { PartialCSSThemeInfo } from "../../apiTypes";
import { FaBullseye, FaDownload, FaStar } from "react-icons/fa";
import { shortenNumber } from "../../logic/numbers";
import { missingImageUrl } from "../../logic/missingImage";

const cardWidth: Record<number, number> = {
  5: 152,
  4: 195,
  3: 260,
};

export type CardInstallStatus = "installed" | "outdated" | "uninstalled";

export function themeInstallStatus(
  localThemeList: Theme[],
  themeObj: PartialCSSThemeInfo
): CardInstallStatus {
  const local = localThemeList.find(
    (e) => e.name === themeObj.name && e.author === themeObj.specifiedAuthor
  );
  if (!local) return "uninstalled";
  return local.version === themeObj.version ? "installed" : "outdated";
}

// Props only, no global-state subscription: a store page re-renders only the cards whose props changed.
export const VariableSizeCard = memo(function VariableSizeCard({
  data: e,
  cols: size,
  installStatus,
  apiUrl,
  refPassthrough = undefined,
  onClick,
  beforeOpen,
}: {
  data: PartialCSSThemeInfo;
  cols: number;
  installStatus: CardInstallStatus;
  apiUrl: string;
  refPassthrough?: MutableRefObject<HTMLElement | undefined> | null;
  onClick?: () => void;
  /** Runs before the default open action, for example to save the search. */
  beforeOpen?: () => void;
}) {
  function imageURLCreator(): string {
    if (e?.images[0]?.id && e.images[0].id !== "MISSING") {
      return `${apiUrl}/blobs/${e?.images[0].id}`;
    } else {
      return missingImageUrl;
    }
  }

  return (
    <>
      <div style={{ position: "relative" }}>
        {installStatus === "outdated" && (
          <div className="CSSLoader_ThemeCard_NotifBubble">
            <AiOutlineDownload className="CSSLoader_ThemeCard_BubbleIcon" />
          </div>
        )}
        <Focusable
          className={`CSSLoader_ThemeCard_Container`}
          // Callers keep HTMLElement refs for focus(); Focusable's typing wants a div ref.
          ref={refPassthrough as unknown as Ref<HTMLDivElement>}
          focusWithinClassName="gpfocuswithin"
          onActivate={() => {
            if (onClick) {
              onClick();
              return;
            }
            beforeOpen?.();
            globalState!.setGlobalState("currentExpandedTheme", e);
            Navigation.Navigate("/cssloader/expanded-view");
          }}
        >
          <div className={`CSSLoader_ThemeCard_ImageContainer`}>
            <img
              className="CSSLoader_ThemeCard_Image"
              src={imageURLCreator()}
              alt={`${e.displayName} screenshot`}
              loading="lazy"
              decoding="async"
              width={cardWidth[size]}
              height={(cardWidth[size] / 16) * 10}
            />
            <div className="CSSLoader_ThemeCard_ImageDarkener" />
            <div className="CSSLoader_ThemeCard_SupInfoContainer">
              <div className="CSSLoader_ThemeCard_IconInfoContainer">
                <FaDownload />
                <span>{shortenNumber(e.download.downloadCount) ?? e.download.downloadCount}</span>
              </div>
              <div className="CSSLoader_ThemeCard_IconInfoContainer">
                <FaStar />
                <span>{shortenNumber(e.starCount) ?? e.starCount}</span>
              </div>
              <div className="CSSLoader_ThemeCard_IconInfoContainer">
                <FaBullseye />
                <span>{e.target}</span>
              </div>
            </div>
          </div>
          <div className="CSSLoader_ThemeCard_MainInfoContainer">
            <span className="CSSLoader_ThemeCard_Title">{e.displayName}</span>
            <span className="CSSLoader_ThemeCard_SubTitle">
              {e.version} - Last Updated {new Date(e.updated).toLocaleDateString()}
            </span>
            <span className="CSSLoader_ThemeCard_SubTitle">By {e.specifiedAuthor}</span>
          </div>
        </Focusable>
      </div>
    </>
  );
});
