import { BUTTON_VARIANT, BUTTON_VARIANT_CLASS } from "./button";

const ENABLED_HOVER = "enabled:hover:";

describe("button variants", () => {
  it.each(Object.values(BUTTON_VARIANT))("gives the %s button a hover state only while it is enabled", (variant) => {
    expect(BUTTON_VARIANT_CLASS[variant]).toContain(ENABLED_HOVER);
  });
});
