import { describe, expect, it } from "vitest";
import { customBaseUrl, localServerRows } from "./local-servers";
import { LOCAL_SERVER_KIND } from "./types";

const lmStudio = { origin: "lmStudio" as const, baseUrl: "http://127.0.0.1:1234", models: ["qwen-7b", "llama-3-8b"] };
const custom = { origin: "custom" as const, baseUrl: "http://localhost:8080", models: ["mistral"] };

describe("localServerRows", () => {
  it("lists LM Studio and Ollama always, marking the ones that did not answer", () => {
    expect(localServerRows([lmStudio], [])).toEqual([
      { id: "http://127.0.0.1:1234", kind: LOCAL_SERVER_KIND.LM_STUDIO, host: "127.0.0.1:1234", reachable: true, models: ["qwen-7b", "llama-3-8b"] },
      { id: "http://127.0.0.1:11434", kind: LOCAL_SERVER_KIND.OLLAMA, host: "127.0.0.1:11434", reachable: false, models: [] },
    ]);
  });

  it("appends servers the reader added after the known ones", () => {
    expect(localServerRows([], [custom]).at(-1)).toEqual({
      id: "http://localhost:8080",
      kind: LOCAL_SERVER_KIND.CUSTOM,
      host: "localhost:8080",
      reachable: true,
      models: ["mistral"],
    });
  });
});

describe("customBaseUrl", () => {
  it("drops spaces, trailing slashes and the API version suffix", () => {
    expect(customBaseUrl("  http://localhost:8080/v1/ ")).toBe("http://localhost:8080");
    expect(customBaseUrl("http://localhost:8080")).toBe("http://localhost:8080");
  });

  it("returns nothing for a blank address", () => {
    expect(customBaseUrl("   ")).toBeNull();
  });
});
