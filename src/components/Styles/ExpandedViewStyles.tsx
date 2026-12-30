export function ExpandedViewStyles({
  gapBetweenCarouselAndImage,
  imageAreaPadding,
  imageAreaWidth,
  selectedImageHeight,
  selectedImageWidth,
  imageCarouselEntryHeight,
  imageCarouselEntryWidth,
}: {
  gapBetweenCarouselAndImage: number;
  imageAreaPadding: number;
  imageAreaWidth: number;
  selectedImageHeight: number;
  selectedImageWidth: number;
  imageCarouselEntryHeight: number;
  imageCarouselEntryWidth: number;
}) {
  return (
    <style>
      {`
    .CSSLoader_flex {
      display: flex;
    }
    .CSSLoader_blurry-valve-footer-offset {
      margin-bottom: 40px;
    }
    .CSSLoader_flex-col {
      display: flex;
      flex-direction: column;
    }
    .CSSLoader_justify-center {
      justify-content: center;
    }
    .CSSLoader_items-center {
      align-items: center;
    }
    .CSSLoader_justify-between {
      justify-content: space-between;
    }
    .CSSLoader_bold {
      font-weight: bold;
    }
    .CSSLoader_text-sm {
      font-size: 0.75em;
    }
    .CSSLoader_text-lg {
      font-size: 1.25em;
    }
    .CSSLoader_top-offset {
      margin-top: 40px;
      height: calc(100% - 40px);
    }
    .CSSLoader_bg-storeBg {
      background: rgb(27, 40, 56);
    }
    .CSSLoader_gap-1 {
      gap: 1em;
    }
    .CSSLoader_gap-1\\/4 {
      gap: 0.25em;
    }
    .CSSLoader_gap-1\\/2 {
      gap: 0.5em;
    }
    .CSSLoader_image-area-container {
      gap: ${gapBetweenCarouselAndImage}px;
      padding: ${imageAreaPadding}px;
    }
    .CSSLoader_title-container {
      padding: 1em;
      padding-top: 0;
    }
    .CSSLoader_buttons-container {
      position: sticky;
      padding-top: 1em;
      flex: 1;
    }
    .CSSLoader_theme-data-container {
      height: max-content;
      min-height: 100%;
      background: rgba(14, 20, 27, 0.8);
      width: ${imageAreaWidth}px;
    }
    .CSSLoader_button-bg {
      background: #2a4153;
      padding: 1em;
    }
    .CSSLoader_blue-button {
      background: #1a9fff !important;
    }
    .CSSLoader_blue-button.gpfocuswithin {
      background: white !important;
    }
    .CSSLoader_blue-text {
      color: rgb(26, 159, 255);
    }
    .CSSLoader_gray-text {
      color: rgb(124, 142, 163);
    }
    .CSSLoader_star-button {
      min-width: 30% !important;
      padding: 8px 12px !important;
      width: fit-content !important;
    }
    .CSSLoader_padding-horiz-1 {
      padding-left: 1em;
      padding-right: 1em;
    }
    .CSSLoader_selected-image {
      width: ${selectedImageWidth}px;
      height: ${selectedImageHeight}px;
      position: relative;
    }
    .CSSLoader_image-carousel-entry {
      width: ${imageCarouselEntryWidth}px;
      height: ${imageCarouselEntryHeight}px;
      position: relative;
    }
    .CSSLoader_image-carousel-container {
      width: ${imageCarouselEntryWidth}px;
      height: ${selectedImageHeight}px;
      display: flex;
      justify-content: space-around;
      flex-direction: column;
    }
    .CSSLoader_image-number-container {
      width: 3em;
      height: 2em;
      display: flex;
      align-items: center;
      justify-content: center;
      background: #000a;
      position: absolute;
      bottom: 1em;
      right: 1em;
    }
    .CSSLoader_install-text {
      width: 200px;
      white-space: nowrap;
      text-overflow: ellipsis;
      overflow: hidden;
    }
    .CSSLoader_name-text {
      white-space: nowrap;
      text-overflow: ellipsis;
      overflow: hidden;
      font-size: 1.5em;
      font-weight: bold;
    }
    .CSSLoader_target-text {
      background: rgba(59, 90, 114, 0.5) !important;
      color: rgb(26, 159, 255) !important;
      padding: 8px 12px !important;
      width: fit-content !important;
    }
    .CSSLoader_target-text.gpfocuswithin {
      background: white !important;
      color: black !important;
    }
    .CSSLoader_install-button-container {
      display: flex;
      gap: 0.25em;
    }
    .CSSLoader_configure-button {
      width: 40px !important;
      min-width: 40px !important;
      height: 40px !important;
      padding: 0 !important;
      position: relative;
    }
    .CSSLoader_absolute-center {
      position: absolute;
      top: 50%;
      left: 50%;
      transform: translate(-50%, -50%);
    }
    `}
    </style>
  );
}
