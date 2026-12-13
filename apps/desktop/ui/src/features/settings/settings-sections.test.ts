import { SETTINGS_SECTION, SECTION_ROWS, shownRows, shownSections } from "./settings-sections";
import { SETTING_ROW, type SettingRow } from "./settings-rows";

function textFor(row: SettingRow): readonly string[] {
  return [row];
}

describe("shownRows", () => {
  it("shows every row for a blank query", () => {
    const shown = shownRows("", textFor);

    expect(shown.size).toBe(Object.values(SETTING_ROW).length);
  });

  it("keeps only the rows whose label or hint matches", () => {
    const shown = shownRows("gpu", (row) => (row === SETTING_ROW.GPU_LAYERS ? ["Capas en la GPU", "VRAM"] : ["Otro"]));

    expect([...shown]).toEqual([SETTING_ROW.GPU_LAYERS]);
  });
});

describe("shownSections", () => {
  it("hides a section without a matching row", () => {
    const sections = shownSections(new Set([SETTING_ROW.GPU_LAYERS]));

    expect(sections).toEqual(new Set([SETTINGS_SECTION.ENGINE]));
  });

  it("places every row in exactly one section", () => {
    const placed = Object.values(SECTION_ROWS).flat();

    expect([...placed].sort()).toEqual([...Object.values(SETTING_ROW)].sort());
  });
});
