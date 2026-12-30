import {
  DialogButton,
  Focusable,
  Navigation,
  showModal,
  ScrollPanelGroup,
} from "@decky/ui";
import { useEffect, useRef, useState, VFC } from "react";
import { ImCog } from "react-icons/im";

import * as python from "../../python";
import { genericGET, refreshToken, toggleStar as apiToggleStar, installTheme } from "../../api";

import { useCssLoaderState } from "../../state";
import { Theme } from "../../ThemeTypes";
import { FullCSSThemeInfo, PartialCSSThemeInfo } from "../../apiTypes";
import { ThemeSettingsModalRoot } from "../../components/Modals/ThemeSettingsModal";
import { AuthorViewModalRoot } from "../../components/Modals/AuthorViewModal";
import { ExpandedViewStyles } from "../../components/Styles";
import { StatusMessage } from "../../components/StatusMessage";
import { shortenNumber } from "../../logic/numbers";
import { missingImageUrl } from "../../logic/missingImage";
import { FaRegStar, FaStar } from "react-icons/fa";

export const ExpandedViewPage: VFC = () => {
  const {
    localThemeList: installedThemes,
    currentExpandedTheme,
    isInstalling,
    apiFullToken,
    apiUrl,
    themeSearchOpts,
    setGlobalState,
  } = useCssLoaderState();

  const [fullThemeData, setFullData] = useState<FullCSSThemeInfo>();
  const [loaded, setLoaded] = useState<boolean>(false);
  const [isStarred, setStarred] = useState<boolean>(false);
  const [blurStarButton, setBlurStar] = useState<boolean>(false);

  async function getStarredStatus() {
    if (fullThemeData) {
      genericGET(`/users/me/stars/${fullThemeData.id}`, true).then((data) => {
        if (!data?.starred) return;
        setStarred(true);
        if (fullThemeData.starCount === 0) {
          setFullData({
            ...fullThemeData,
            starCount: 1,
          });
        }
      });
    }
  }

  async function toggleStar() {
    if (!fullThemeData) return;
    if (apiFullToken) {
      setBlurStar(true);
      try {
        const newToken = await refreshToken();
        if (!newToken || !(await apiToggleStar(fullThemeData.id, isStarred, newToken))) {
          python.toast("Star Failed", "Can't reach DeckThemes. Try again later.");
          return;
        }
        setFullData({
          ...fullThemeData,
          starCount: isStarred
            ? Math.max(0, fullThemeData.starCount - 1)
            : fullThemeData.starCount + 1,
        });
        setStarred((cur) => !cur);
      } finally {
        setBlurStar(false);
      }
    } else {
      python.toast("Not Logged In!", "You can only star themes if logged in.");
    }
  }

  function checkIfThemeInstalled(themeObj: PartialCSSThemeInfo) {
    const filteredArr: Theme[] = installedThemes.filter(
      (e: Theme) => e.name === themeObj.name && e.author === themeObj.specifiedAuthor
    );
    if (filteredArr.length > 0) {
      if (filteredArr[0].version === themeObj.version) {
        return "installed";
      } else {
        return "outdated";
      }
    } else {
      return "uninstalled";
    }
  }
  // These are just switch statements I use to determine text/css for the buttons
  // I put them up here just because I find it clearer to read when they aren't inline
  function calcButtonText(installStatus: string) {
    let buttonText = "";
    switch (installStatus) {
      case "installed":
        buttonText = "Reinstall";
        break;
      case "outdated":
        buttonText = "Update";
        break;
      default:
        buttonText = "Install";
        break;
    }
    return buttonText;
  }

  // For some reason, setting the ref as the useEffect dependency didn't work...
  const downloadButtonRef = useRef<HTMLElement>(null);
  const [hasBeenFocused, setHasFocused] = useState<boolean>(false);
  useEffect(() => {
    if (downloadButtonRef?.current && !hasBeenFocused) {
      downloadButtonRef.current.focus();
      setHasFocused(true);
    }
  });

  const themeId = currentExpandedTheme?.id;
  const [focusedImage, setFocusedImage] = useState<number>(0);

  async function fetchThemeData() {
    if (!themeId) return;
    setLoaded(false);
    setFocusedImage(0);
    setStarred(false);
    const data = await genericGET(`/themes/${themeId}`);
    setFullData(data);
    setLoaded(true);
  }

  useEffect(() => {
    fetchThemeData();
  }, [themeId]);

  useEffect(() => {
    if (apiFullToken && fullThemeData) {
      getStarredStatus();
    }
  }, [apiFullToken, fullThemeData]);

  if (themeId && loaded && fullThemeData) {
    const imageAreaWidth = 556;
    const imageAreaPadding = 16;
    const gapBetweenCarouselAndImage = 8;
    const selectedImageWidth =
      fullThemeData.images.length > 1 ? 434.8 : imageAreaWidth - imageAreaPadding * 2;
    const selectedImageHeight = (selectedImageWidth / 16) * 10;
    const imageCarouselEntryWidth =
      imageAreaWidth - imageAreaPadding * 2 - selectedImageWidth - gapBetweenCarouselAndImage;
    const imageCarouselEntryHeight = (imageCarouselEntryWidth / 16) * 10;

    // This returns 'installed', 'outdated', or 'uninstalled'
    const installStatus = checkIfThemeInstalled(fullThemeData);
    return (
      <>
        <ExpandedViewStyles
          {...{
            imageAreaWidth,
            imageAreaPadding,
            gapBetweenCarouselAndImage,
            selectedImageHeight,
            selectedImageWidth,
            imageCarouselEntryHeight,
            imageCarouselEntryWidth,
          }}
        />
        <Focusable
          className="CSSLoader_top-offset CSSLoader_padding-horiz-1 CSSLoader_gap-1 CSSLoader_flex CSSLoader_bg-storeBg CSSLoader_justify-between"
          onCancelActionDescription="Back"
          onCancelButton={() => Navigation.NavigateBack()}
        >
          <ScrollPanelGroup
            // @ts-ignore
            focusable={false}
            className="CSSLoader_flex CSSLoader_blurry-valve-footer-offset"
          >
            {/* Img + Info */}
            <Focusable className="CSSLoader_flex-col CSSLoader_theme-data-container">
              {/* Images */}
              <Focusable className="CSSLoader_flex CSSLoader_image-area-container">
                {/* Vertical Image Carousel */}
                {fullThemeData.images.length > 1 && (
                  <ScrollPanelGroup
                    // @ts-ignore
                    focusable={false}
                    className="CSSLoader_image-carousel-container"
                  >
                    {fullThemeData.images.map((e, id) => {
                      return (
                        <Focusable
                          onFocus={() => {
                            setFocusedImage(id);
                          }}
                          className="CSSLoader_image-carousel-entry"
                          focusWithinClassName="gpfocuswithin"
                          onActivate={() => {}}
                        >
                          <img
                            width={imageCarouselEntryWidth}
                            height={imageCarouselEntryHeight}
                            style={{ objectFit: "contain" }}
                            src={`${apiUrl}/blobs/${fullThemeData.images[id].id}`}
                            alt={`${fullThemeData.displayName} screenshot ${id + 1} of ${fullThemeData.images.length}`}
                          />
                        </Focusable>
                      );
                    })}
                  </ScrollPanelGroup>
                )}

                {/* Selected Image Display */}
                <Focusable
                  className="CSSLoader_selected-image"
                  focusWithinClassName="gpfocuswithin"
                  onActivate={() => {}}
                >
                  <img
                    width={selectedImageWidth}
                    height={selectedImageHeight}
                    style={{ objectFit: "contain" }}
                    src={
                      fullThemeData.images.length > 0
                        ? `${apiUrl}/blobs/${fullThemeData.images?.[focusedImage]?.id}`
                        : missingImageUrl
                    }
                    alt={
                      fullThemeData.images.length > 0
                        ? `${fullThemeData.displayName} screenshot ${focusedImage + 1} of ${fullThemeData.images.length}`
                        : ""
                    }
                  />
                  {fullThemeData.images.length > 1 && (
                    <div className="CSSLoader_image-number-container">
                      <span className="CSSLoader_bold">
                        {focusedImage + 1}/{fullThemeData.images.length}
                      </span>
                    </div>
                  )}
                </Focusable>
              </Focusable>

              <Focusable className="CSSLoader_flex-col CSSLoader_gap-1/4 CSSLoader_title-container CSSLoader_justify-between">
                {/* Info */}
                <div className="CSSLoader_flex-col CSSLoader_gap-1/4">
                  <div className="CSSLoader_flex CSSLoader_gap-1/2 CSSLoader_items-center">
                    <span className="CSSLoader_name-text">{fullThemeData.displayName}</span>
                    <span className="CSSLoader_bold CSSLoader_text-lg">{fullThemeData.version}</span>
                  </div>
                  <div className="CSSLoader_flex CSSLoader_gap-1/4 CSSLoader_gray-text">
                    <Focusable
                      onOKActionDescription="View Profile"
                      focusClassName="gpfocuswithin"
                      onActivate={() => {
                        showModal(<AuthorViewModalRoot authorData={fullThemeData.author} />);
                      }}
                    >
                      By <span className="CSSLoader_blue-text">{fullThemeData.specifiedAuthor}</span>
                    </Focusable>
                    <span>Last Updated {new Date(fullThemeData.updated).toLocaleDateString()}</span>
                  </div>
                </div>
                {/* Description */}
                <Focusable
                  focusWithinClassName="gpfocuswithin"
                  className="CSSLoader_flex-col CSSLoader_gap-1/4"
                  onActivate={() => {}}
                >
                  <span className="CSSLoader_bold">Description</span>
                  <span className={fullThemeData?.description?.length > 400 ? "CSSLoader_text-sm" : ""}>
                    {fullThemeData?.description || (
                      <i
                        style={{
                          color: "#666",
                        }}
                      >
                        No description provided.
                      </i>
                    )}
                  </span>
                </Focusable>
                {/* Targets */}
                <Focusable className="CSSLoader_flex-col CSSLoader_gap-1/4">
                  <span className="CSSLoader_bold">Targets</span>
                  <Focusable className="CSSLoader_flex CSSLoader_gap-1/4">
                    {fullThemeData.targets.map((e) => (
                      <DialogButton
                        onOKActionDescription={`View Other "${e}" Themes`}
                        onClick={() => {
                          setGlobalState("themeSearchOpts", { ...themeSearchOpts, filters: e });
                          setGlobalState("currentTab", "ThemeBrowser");
                          setGlobalState("forceScrollBackUp", true);
                          Navigation.NavigateBack();
                        }}
                        className="CSSLoader_target-text"
                      >
                        {e}
                      </DialogButton>
                    ))}
                  </Focusable>
                </Focusable>
              </Focusable>
            </Focusable>
          </ScrollPanelGroup>
          {/* Buttons */}
          <Focusable className="CSSLoader_flex-col CSSLoader_gap-1 CSSLoader_buttons-container">
            <div className="CSSLoader_button-bg CSSLoader_flex CSSLoader_justify-between CSSLoader_items-center">
              <div className="CSSLoader_flex CSSLoader_gap-1/4 CSSLoader_items-center">
                {isStarred ? <FaStar /> : <FaRegStar />}
                {/* Need to make the text size smaller or else it wraps */}
                <span style={{ fontSize: fullThemeData.starCount >= 100 ? "0.75em" : "1em" }}>
                  {shortenNumber(fullThemeData.starCount) ?? fullThemeData.starCount} Star
                  {fullThemeData.starCount === 1 ? "" : "s"}
                </span>
              </div>
              <DialogButton
                className="CSSLoader_star-button"
                onClick={toggleStar}
                disabled={blurStarButton || !apiFullToken}
              >
                <div className="CSSLoader_flex CSSLoader_items-center CSSLoader_justify-center CSSLoader_gap-1/4">
                  <span>
                    {!apiFullToken ? "Log In to Star" : isStarred ? "Unstar Theme" : "Star Theme"}
                  </span>
                </div>
              </DialogButton>
            </div>
            <div className="CSSLoader_flex-col CSSLoader_gap-1/4 CSSLoader_button-bg">
              <span className="CSSLoader_install-text">Install {fullThemeData.displayName}</span>
              <span className="CSSLoader_bold">
                {shortenNumber(fullThemeData.download.downloadCount) ??
                  fullThemeData.download.downloadCount}{" "}
                Download
                {fullThemeData.download.downloadCount === 1 ? "" : "s"}
              </span>
              <Focusable className="CSSLoader_install-button-container">
                <DialogButton
                  // @ts-ignore
                  ref={downloadButtonRef}
                  className="CSSLoader_blue-button"
                  disabled={isInstalling}
                  onClick={() => {
                    installTheme(fullThemeData.id);
                  }}
                >
                  <span className="CssLoader_ThemeBrowser_ExpandedView_InstallText">
                    {calcButtonText(installStatus)}
                  </span>
                </DialogButton>
                {installStatus === "installed" && (
                  <DialogButton
                    {...{ "aria-label": "Theme Settings" }}
                    onOKActionDescription="Theme Settings"
                    onClick={() => {
                      showModal(
                        <ThemeSettingsModalRoot
                          selectedTheme={
                            installedThemes.find((e) => e.id === fullThemeData.id)?.id ||
                            // using name here because in submissions id is different
                            installedThemes.find((e) => e.name === fullThemeData.name)!.id
                          }
                        />
                      );
                    }}
                    className="CSSLoader_configure-button"
                  >
                    <ImCog className="CSSLoader_absolute-center" />
                  </DialogButton>
                )}
              </Focusable>
            </div>
          </Focusable>
        </Focusable>
      </>
    );
  }
  return (
    <Focusable
      style={{
        marginTop: "40px",
        display: "flex",
        flexDirection: "column",
        alignItems: "center",
        justifyContent: "center",
        flex: "1",
      }}
      onCancelActionDescription="Back"
      onCancelButton={() => Navigation.NavigateBack()}
    >
      {themeId && !loaded ? (
        <StatusMessage status="loading" />
      ) : (
        <>
          <StatusMessage
            status="error"
            message={themeId ? "Couldn't load this theme." : "No theme selected."}
            onRetry={themeId ? fetchThemeData : undefined}
          />
          <DialogButton
            style={{ width: "fit-content", minWidth: "10em" }}
            onClick={() => Navigation.NavigateBack()}
          >
            Back
          </DialogButton>
        </>
      )}
    </Focusable>
  );
};
