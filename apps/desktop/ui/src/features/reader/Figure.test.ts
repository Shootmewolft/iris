import { render, screen, waitFor } from "@testing-library/svelte";
import { m } from "../../shared/i18n";
import Figure from "./Figure.svelte";

const IMAGE = { dataUrl: "data:image/png;base64,AAAA", widthPx: 512, heightPx: 256 };
const CSS_WIDTH = 400;

class ImmediateResizeObserver {
  constructor(private readonly callback: (entries: { target: Element }[]) => void) {}
  observe(target: Element) {
    this.callback([{ target }]);
  }
  unobserve() {}
  disconnect() {}
}

beforeAll(() => {
  vi.stubGlobal("ResizeObserver", ImmediateResizeObserver);
  Object.defineProperty(HTMLElement.prototype, "clientWidth", { configurable: true, get: () => CSS_WIDTH });
});

afterAll(() => {
  vi.unstubAllGlobals();
});

describe("Figure", () => {
  it("draws the cropped figure with the caption translation as alt text", async () => {
    const load = vi.fn(async () => IMAGE);
    render(Figure, { id: "4", alt: "Figura 1: el registro.", targetLang: "es", load });
    const image = await screen.findByRole("img", { name: "Figura 1: el registro." });
    expect(image).toHaveAttribute("src", IMAGE.dataUrl);
    expect(load).toHaveBeenCalledWith("4", expect.any(Number));
  });

  it("falls back to a generic alt text without a caption", async () => {
    render(Figure, { id: "4", targetLang: "es", load: async () => IMAGE });
    expect(await screen.findByRole("img", { name: m["reader.figure.alt"]() })).toBeInTheDocument();
  });

  it("shows a loading state while the figure is drawn", () => {
    render(Figure, { id: "4", targetLang: "es", load: () => new Promise(() => {}) });
    expect(screen.getByText(m["reader.figure.loading"]())).toBeInTheDocument();
  });

  it("describes the image in words when the book has a description but the image cannot be drawn", async () => {
    const description = "The Strange Case of Dr. Jekyll and Mr. Hyde, by Robert Louis Stevenson";
    render(Figure, { id: "4", targetLang: "es", description, load: async () => undefined });
    const figure = await screen.findByRole("figure", { name: description });
    expect(figure).toHaveTextContent(description);
    expect(screen.queryByText(m["reader.figure.loading"]())).toBeNull();
  });

  it("leaves only the caption when the figure cannot be drawn", async () => {
    const { container } = render(Figure, { id: "4", targetLang: "es", load: async () => undefined });
    await waitFor(() => expect(container.querySelector("figure")).toBeNull());
  });
});
