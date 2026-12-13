import { READING_MODE, nextReadingMode, toggledDualMode } from "./reading-mode";

describe("reading modes", () => {
  it("cycles reading, dual and original in order", () => {
    expect(nextReadingMode(READING_MODE.READING)).toBe(READING_MODE.DUAL);
    expect(nextReadingMode(READING_MODE.DUAL)).toBe(READING_MODE.ORIGINAL);
    expect(nextReadingMode(READING_MODE.ORIGINAL)).toBe(READING_MODE.READING);
  });

  it("toggles dual mode on and back to reading", () => {
    expect(toggledDualMode(READING_MODE.READING)).toBe(READING_MODE.DUAL);
    expect(toggledDualMode(READING_MODE.ORIGINAL)).toBe(READING_MODE.DUAL);
    expect(toggledDualMode(READING_MODE.DUAL)).toBe(READING_MODE.READING);
  });
});
