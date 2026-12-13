import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import LocalServers from "./LocalServers.svelte";
import { ENGINE_SETUP_ERROR, LOCAL_SERVER_KIND, type DetectedServer } from "./types";

const SERVERS: readonly DetectedServer[] = [
  { id: "lm", kind: LOCAL_SERVER_KIND.LM_STUDIO, host: "127.0.0.1:1234", reachable: true, models: ["qwen-7b", "llama-3-8b"] },
  { id: "ol", kind: LOCAL_SERVER_KIND.OLLAMA, host: "127.0.0.1:11434", reachable: false, models: [] },
];

function renderServers(overrides: Record<string, unknown> = {}) {
  const callbacks = { onRescan: vi.fn(), onUseModel: vi.fn(), onAddServer: vi.fn() };
  render(LocalServers, { servers: SERVERS, inUse: null, ...callbacks, ...overrides });
  return callbacks;
}

describe("LocalServers", () => {
  it("shows each server with its address and how many models it offers or that it does not respond", () => {
    renderServers();

    expect(screen.getByText(m["engines.servers.models"]({ host: "127.0.0.1:1234", count: 2 }))).toBeInTheDocument();
    expect(screen.getByText(m["engines.servers.unreachable"]({ host: "127.0.0.1:11434" }))).toBeInTheDocument();
  });

  it("uses a model from a server after opening its model list", async () => {
    const user = userEvent.setup();
    const { onUseModel } = renderServers();

    const server = m["engines.server.lmStudio"]();
    await user.click(screen.getByRole("button", { name: m["engines.servers.useModel"]({ server }) }));
    const list = screen.getByRole("list", { name: m["engines.servers.modelsOf"]({ server }) });
    const row = within(list).getByText("llama-3-8b").closest("li")!;
    await user.click(within(row).getByRole("button", { name: m["models.action.use"]() }));

    expect(onUseModel).toHaveBeenCalledExactlyOnceWith("lm", "llama-3-8b");
  });

  it("marks the server model in use", async () => {
    const user = userEvent.setup();
    renderServers({ inUse: { kind: LOCAL_SERVER_KIND.LM_STUDIO, model: "qwen-7b" } });

    await user.click(screen.getByRole("button", { name: m["engines.servers.useModel"]({ server: m["engines.server.lmStudio"]() }) }));
    const row = screen.getByText("qwen-7b").closest("li")!;

    expect(within(row).getByText(m["models.state.inUse"]())).toBeInTheDocument();
    expect(within(row).queryByRole("button")).toBeNull();
  });

  it("searches again for a server that does not respond", async () => {
    const user = userEvent.setup();
    const { onRescan } = renderServers();

    await user.click(screen.getByRole("button", { name: m["engines.servers.rescan"]() }));

    expect(onRescan).toHaveBeenCalledOnce();
  });

  it("adds another OpenAI compatible server by its address", async () => {
    const user = userEvent.setup();
    const { onAddServer } = renderServers();

    await user.type(screen.getByRole("textbox", { name: m["engines.servers.customLabel"]() }), "http://localhost:8080/v1");
    await user.click(screen.getByRole("button", { name: m["engines.servers.add"]() }));

    expect(onAddServer).toHaveBeenCalledExactlyOnceWith("http://localhost:8080/v1");
  });

  it("says when nothing answers at the added address", () => {
    renderServers({ customUnreachable: true });

    expect(screen.getByRole("alert")).toHaveTextContent(m["engines.servers.customUnreachable"]());
  });

  it("explains a server that stopped responding while connecting", () => {
    renderServers({ error: ENGINE_SETUP_ERROR.SERVER_UNREACHABLE });

    expect(screen.getByRole("alert")).toHaveTextContent(m["engines.error.serverUnreachable.title"]());
  });
});
