import { DropdownItem, PanelSectionRow, SliderField, ToggleField } from "@decky/ui";
import { useEffect, useState, VFC } from "react";
import * as python from "../python";
import { useCssLoaderState } from "../state";
import { Patch } from "../ThemeTypes";
import { PatchComponent } from "./PatchComponent";

const ComponentWrapper = ({
  data,
  selectedLabel,
  themeName,
  bottomSeparatorValue,
}: {
  data: Patch;
  selectedLabel: string;
  themeName: string;
  bottomSeparatorValue: "standard" | "none";
}) => {
  return (
    <>
      {data.components.map((e) => (
        <PatchComponent
          key={e.name}
          data={e}
          selectedLabel={selectedLabel}
          themeName={themeName}
          patchName={data.name}
          bottomSeparatorValue={bottomSeparatorValue}
        />
      ))}
    </>
  );
};

export const ThemePatch: VFC<{
  data: Patch;
  index: number;
  fullArr: Patch[];
  themeName: string;
  modal?: boolean;
}> = ({ data, index, fullArr, themeName, modal = false }) => {
  const { selectedPreset } = useCssLoaderState();
  const [selectedValue, setSelectedValue] = useState(data.value);
  useEffect(() => {
    setSelectedValue(data.value);
  }, [data.value]);
  const selectedIndex = data.options.indexOf(selectedValue);

  const bottomSeparatorValue = fullArr.length - 1 === index ? "standard" : "none";

  async function setPatchValue(value: string) {
    // No theme-list refresh follows a patch write; keep the shared object current for rows that remount later.
    data.value = value;
    await python.setPatchOfTheme(themeName, data.name, value);
    // This was before all currently toggled themes were part of a dependency, this (and probably lots of the other preset code) can be changed to assume that by default
    if (selectedPreset && selectedPreset.dependencies.includes(themeName)) {
      return python.generatePresetFromThemeNames(selectedPreset.name, selectedPreset.dependencies);
    }
    return;
  }

  switch (data.type) {
    case "slider":
      return (
        <>
          <PanelSectionRow>
            <SliderField
              bottomSeparator={bottomSeparatorValue}
              label={modal ? data.name : <PatchLabel name={data.name} />}
              min={0}
              max={data.options.length - 1}
              value={selectedIndex}
              onChange={(value) => {
                setSelectedValue(data.options[value]);
                setPatchValue(data.options[value]);
              }}
              notchCount={data.options.length}
              notchLabels={data.options.map((e, i) => ({
                notchIndex: i,
                label: e,
                value: i,
              }))}
            />
          </PanelSectionRow>
          <ComponentWrapper
            data={data}
            selectedLabel={selectedValue}
            themeName={themeName}
            bottomSeparatorValue={bottomSeparatorValue}
          />
        </>
      );
    case "checkbox":
      return (
        <>
          <PanelSectionRow>
            <ToggleField
              bottomSeparator={bottomSeparatorValue}
              label={modal ? data.name : <PatchLabel name={data.name} />}
              checked={selectedValue === "Yes"}
              onChange={(bool) => {
                const newValue = bool ? "Yes" : "No";
                setSelectedValue(newValue);
                setPatchValue(newValue);
              }}
            />
          </PanelSectionRow>
          <ComponentWrapper
            data={data}
            selectedLabel={selectedValue}
            themeName={themeName}
            bottomSeparatorValue={bottomSeparatorValue}
          />
        </>
      );
    case "dropdown":
      return (
        <>
          <PanelSectionRow>
            <DropdownItem
              layout="below"
              bottomSeparator={bottomSeparatorValue}
              label={modal ? data.name : <PatchLabel name={data.name} />}
              menuLabel={`${data.name}`}
              rgOptions={data.options.map((x, i) => {
                return { data: i, label: x };
              })}
              selectedOption={selectedIndex}
              onChange={(index) => {
                const newValue = data.options[index.data];
                setSelectedValue(newValue);
                setPatchValue(newValue);
              }}
            />
          </PanelSectionRow>
          <ComponentWrapper
            data={data}
            selectedLabel={selectedValue}
            themeName={themeName}
            bottomSeparatorValue={bottomSeparatorValue}
          />
        </>
      );
    case "none":
      return (
        <>
          <PanelSectionRow>
            {modal ? (
              <span style={{ color: "#dcdedf" }}>{data.name}</span>
            ) : (
              <PatchLabel name={data.name} />
            )}
          </PanelSectionRow>
          <ComponentWrapper
            data={data}
            selectedLabel={selectedValue}
            themeName={themeName}
            bottomSeparatorValue={bottomSeparatorValue}
          />
        </>
      );
    default:
      return null;
  }
};

const PatchLabel = ({ name }: { name: string }) => {
  return (
    <div
      className="DialogLabel"
      style={{
        marginBottom: "0px",
      }}
    >
      {name}
    </div>
  );
};
