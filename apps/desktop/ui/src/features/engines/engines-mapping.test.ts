import { describe, expect, it } from "vitest";
import { ENGINE_SETUP_ERROR, ENGINE_SOURCE, LOCAL_SERVER_KIND } from "./types";
import { choiceFor, serverModelInUse, setupErrorFor, toDetectedServer } from "./engines-mapping";

const lmStudio = { origin: "lmStudio" as const, baseUrl: "http://127.0.0.1:1234", models: ["hy-mt2-1.8b", "qwen3.5-4b"] };

describe("engine mapping", () => {
  it("maps a discovered server to a detected server keyed by its URL", () => {
    expect(toDetectedServer(lmStudio)).toEqual({
      id: "http://127.0.0.1:1234",
      kind: LOCAL_SERVER_KIND.LM_STUDIO,
      host: "http://127.0.0.1:1234",
      reachable: true,
      models: ["hy-mt2-1.8b", "qwen3.5-4b"],
    });
  });

  it("builds a server choice with the Hy-MT prompt for Hy-MT models", () => {
    const selection = { source: ENGINE_SOURCE.SERVER, serverId: lmStudio.baseUrl, model: "hy-mt2-1.8b", targetLang: "es" } as const;
    expect(choiceFor(selection, [lmStudio])).toEqual({
      origin: "lmStudio",
      baseUrl: "http://127.0.0.1:1234",
      model: "hy-mt2-1.8b",
      ggufPath: null,
      promptStyle: "hyMt",
      targetLang: "es",
    });
  });

  it("uses the generic prompt for other models", () => {
    const selection = { source: ENGINE_SOURCE.SERVER, serverId: lmStudio.baseUrl, model: "qwen3.5-4b", targetLang: "es" } as const;
    expect(choiceFor(selection, [lmStudio])?.promptStyle).toBe("generic");
  });

  it("builds a sidecar choice from a GGUF file", () => {
    const selection = { source: ENGINE_SOURCE.GGUF, ggufPath: "/models/Hy-MT2-1.8B-Q4_K_M.gguf", targetLang: "es" } as const;
    expect(choiceFor(selection, [])).toEqual({
      origin: "sidecar",
      baseUrl: null,
      model: null,
      ggufPath: "/models/Hy-MT2-1.8B-Q4_K_M.gguf",
      promptStyle: "hyMt",
      targetLang: "es",
    });
  });

  it("maps backend error codes to setup errors", () => {
    expect(setupErrorFor({ code: "engineUnreachable" })).toBe(ENGINE_SETUP_ERROR.SERVER_UNREACHABLE);
    expect(setupErrorFor({ code: "sidecarFailed" })).toBe(ENGINE_SETUP_ERROR.MODEL_LOAD_FAILED);
    expect(setupErrorFor({ code: "fileNotFound" })).toBe(ENGINE_SETUP_ERROR.FILE_NOT_FOUND);
    expect(setupErrorFor(new Error("boom"))).toBe(ENGINE_SETUP_ERROR.MODEL_LOAD_FAILED);
  });
});

describe("serverModelInUse", () => {
  const status = { phase: "ready" as const, origin: "ollama" as const, engineId: null, model: "llama3", tier: null, device: null, targetLang: "es", developerMode: false, basicFallback: false };

  it("names the local server kind and model the engine uses", () => {
    expect(serverModelInUse(status)).toEqual({ kind: LOCAL_SERVER_KIND.OLLAMA, model: "llama3" });
  });

  it("is empty for the built-in engine or without a model", () => {
    expect(serverModelInUse({ ...status, origin: "sidecar" })).toBeNull();
    expect(serverModelInUse({ ...status, model: null })).toBeNull();
    expect(serverModelInUse(null)).toBeNull();
  });
});
