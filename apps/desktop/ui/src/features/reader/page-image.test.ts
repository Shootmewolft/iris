import { RENDER_WIDTH_STEP_PX, pageImageKey, renderWidthFor } from "./page-image";

describe("renderWidthFor", () => {
  it("scales the container width by the pixel ratio and rounds up to the next bucket", () => {
    expect(renderWidthFor(500, 2)).toBe(4 * RENDER_WIDTH_STEP_PX);
    expect(renderWidthFor(512, 1)).toBe(2 * RENDER_WIDTH_STEP_PX);
    expect(renderWidthFor(513, 1)).toBe(3 * RENDER_WIDTH_STEP_PX);
  });

  it("keeps nearby widths in the same bucket so small resizes reuse the image", () => {
    expect(renderWidthFor(600, 1)).toBe(renderWidthFor(640, 1));
  });

  it("never asks for less than one bucket", () => {
    expect(renderWidthFor(0, 1)).toBe(RENDER_WIDTH_STEP_PX);
  });
});

describe("pageImageKey", () => {
  it("distinguishes document, section and width", () => {
    const keys = new Set([pageImageKey(1, 0, 512), pageImageKey(2, 0, 512), pageImageKey(1, 1, 512), pageImageKey(1, 0, 768)]);
    expect(keys.size).toBe(4);
  });
});
