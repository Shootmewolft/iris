import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { languageName, m } from "../../shared/i18n";
import EngineSetup from "./EngineSetup.svelte";
import { ENGINE_SETUP_ERROR, ENGINE_SOURCE, LOCAL_SERVER_KIND, type DetectedServer } from "./types";

const SERVERS: readonly DetectedServer[] = [
  { id: "lm", kind: LOCAL_SERVER_KIND.LM_STUDIO, host: "localhost:1234", reachable: true, models: ["qwen-7b", "llama-3-8b"] },
  { id: "ol", kind: LOCAL_SERVER_KIND.OLLAMA, host: "localhost:11434", reachable: false, models: [] },
];
const TARGET_LANGUAGES = ["es", "fr"] as const;

function renderSetup(overrides: Record<string, unknown> = {}) {
  const callbacks = { onConnect: vi.fn(), onPickGguf: vi.fn(), onRescan: vi.fn() };
  render(EngineSetup, {
    servers: SERVERS,
    targetLanguages: TARGET_LANGUAGES,
    targetLang: "es",
    ...callbacks,
    ...overrides,
  });
  return callbacks;
}

describe("EngineSetup", () => {
  it("connects with the selected server model and target language", async () => {
    const user = userEvent.setup();
    const { onConnect } = renderSetup();

    await user.click(screen.getByRole("radio", { name: "qwen-7b" }));
    await user.selectOptions(screen.getByRole("combobox", { name: m["engines.target.label"]() }), languageName("fr"));
    await user.click(screen.getByRole("button", { name: m["engines.connect"]() }));

    expect(onConnect).toHaveBeenCalledExactlyOnceWith({
      source: ENGINE_SOURCE.SERVER,
      serverId: "lm",
      model: "qwen-7b",
      targetLang: "fr",
    });
  });

  it("does not connect before a model is chosen", () => {
    renderSetup();

    expect(screen.getByRole("button", { name: m["engines.connect"]() })).toBeDisabled();
  });

  it("connects with a local GGUF file path", async () => {
    const user = userEvent.setup();
    const { onConnect, onPickGguf } = renderSetup({ ggufPath: "/models/qwen.gguf" });

    await user.click(screen.getByRole("radio", { name: m["engines.gguf.option"]() }));
    await user.click(screen.getByRole("button", { name: m["engines.gguf.pick"]() }));
    await user.click(screen.getByRole("button", { name: m["engines.connect"]() }));

    expect(onPickGguf).toHaveBeenCalledOnce();
    expect(onConnect).toHaveBeenCalledExactlyOnceWith({
      source: ENGINE_SOURCE.GGUF,
      ggufPath: "/models/qwen.gguf",
      targetLang: "es",
    });
  });

  it("explains an error and offers how to continue", async () => {
    const user = userEvent.setup();
    const { onRescan } = renderSetup({ error: ENGINE_SETUP_ERROR.SERVER_UNREACHABLE });

    expect(screen.getByRole("alert")).toHaveTextContent(m["engines.error.serverUnreachable.title"]());
    await user.click(screen.getAllByRole("button", { name: m["engines.servers.rescan"]() })[0]!);

    expect(onRescan).toHaveBeenCalledOnce();
  });
});
