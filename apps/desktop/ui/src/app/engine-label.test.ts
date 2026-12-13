import { describe, expect, it } from "vitest";
import { engineLabel } from "./engine-label";

describe("engineLabel", () => {
  it("shows the model part of an engine id", () => {
    expect(engineLabel("external:lm_studio:qwen3.5-4b")).toBe("qwen3.5-4b");
    expect(engineLabel("iris:opus-mt-en-es")).toBe("opus-mt-en-es");
  });

  it("keeps ids without separators", () => {
    expect(engineLabel("sidecar")).toBe("sidecar");
  });
});
