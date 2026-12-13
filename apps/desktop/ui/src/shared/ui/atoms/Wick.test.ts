import { render, screen } from "@testing-library/svelte";
import { m } from "../../i18n";
import Wick from "./Wick.svelte";
import { WICK_MOTION_CLASS, WICK_STATE, type WickState } from "./wick-state";

const EXPECTED_LABEL: Record<WickState, () => string> = {
  [WICK_STATE.QUEUED]: () => m["reader.wick.queued"](),
  [WICK_STATE.TRANSLATING]: () => m["reader.wick.translating"](),
  [WICK_STATE.TRANSLATED]: () => m["reader.wick.translated"](),
  [WICK_STATE.EDITED]: () => m["reader.wick.edited"](),
  [WICK_STATE.STALE]: () => m["reader.wick.stale"](),
  [WICK_STATE.ERROR]: () => m["reader.wick.error"](),
};

describe("Wick", () => {
  it.each(Object.values(WICK_STATE))("carries the i18n label for the %s state", (state) => {
    render(Wick, { state });

    expect(screen.getByRole("img")).toHaveAccessibleName(EXPECTED_LABEL[state]());
  });

  it("flickers while translating when animation is enabled", () => {
    render(Wick, { state: WICK_STATE.TRANSLATING });

    const wick = screen.getByRole("img");
    expect(wick).toHaveClass(WICK_MOTION_CLASS.FLICKER);
    expect(wick).not.toHaveClass(WICK_MOTION_CLASS.STILL);
  });

  it("stays still while translating when animation is disabled", () => {
    render(Wick, { state: WICK_STATE.TRANSLATING, animated: false });

    const wick = screen.getByRole("img");
    expect(wick).toHaveClass(WICK_MOTION_CLASS.STILL);
    expect(wick).not.toHaveClass(WICK_MOTION_CLASS.FLICKER);
  });

  it("does not flicker in a settled state", () => {
    render(Wick, { state: WICK_STATE.TRANSLATED });

    expect(screen.getByRole("img")).not.toHaveClass(WICK_MOTION_CLASS.FLICKER);
  });
});
