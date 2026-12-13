import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import PagePane from "./PagePane.svelte";
import { PAGE_IMAGE_STATUS, type PageImage } from "./page-image";

class StubResizeObserver {
  observe() {}
  unobserve() {}
  disconnect() {}
}

beforeAll(() => {
  vi.stubGlobal("ResizeObserver", StubResizeObserver);
});

afterAll(() => {
  vi.unstubAllGlobals();
});

function renderPane(image: PageImage | undefined, paired?: string) {
  const onRetry = vi.fn();
  const onPair = vi.fn();
  render(PagePane, { page: 42, image, onWidth: vi.fn(), onRetry, paired, onPair });
  return { onRetry, onPair };
}

const REGIONS = [
  { paragraphId: "7", x: 0.1, y: 0.2, width: 0.5, height: 0.1 },
  { paragraphId: "8", x: 0.1, y: 0.4, width: 0.5, height: 0.2 },
];

describe("PagePane", () => {
  it("announces that the page is being drawn", () => {
    renderPane({ status: PAGE_IMAGE_STATUS.LOADING });

    expect(screen.getByText(m["reader.page.loading"]())).toBeInTheDocument();
    expect(screen.getByText(m["reader.page.original"]({ page: 42 }))).toBeInTheDocument();
  });

  it("shows the rendered page as an image", () => {
    renderPane({ status: PAGE_IMAGE_STATUS.READY, dataUrl: "data:image/png;base64,AAAA", widthPx: 512, heightPx: 724, regions: [] });

    expect(screen.getByRole("img", { name: m["reader.page.alt"]({ page: 42 }) })).toHaveAttribute("src", "data:image/png;base64,AAAA");
  });

  it("marks where the paired paragraph sits on the page", () => {
    renderPane({ status: PAGE_IMAGE_STATUS.READY, dataUrl: "data:image/png;base64,AAAA", widthPx: 512, heightPx: 724, regions: REGIONS }, "8");

    const regions = screen.getAllByTestId("page-region");
    expect(regions.map((region) => region.dataset.paired)).toEqual(["false", "true"]);
    expect(regions[1]).toHaveStyle({ left: "10%", top: "40%", width: "50%", height: "20%" });
  });

  it("pairs the paragraph under the pointer and lets it go on leaving", async () => {
    const user = userEvent.setup();
    const { onPair } = renderPane({ status: PAGE_IMAGE_STATUS.READY, dataUrl: "data:image/png;base64,AAAA", widthPx: 512, heightPx: 724, regions: REGIONS });
    const first = screen.getAllByTestId("page-region")[0] as HTMLElement;

    await user.hover(first);
    await user.unhover(first);

    expect(onPair.mock.calls).toEqual([["7"], [undefined]]);
  });

  it("explains a failed render and retries on request", async () => {
    const user = userEvent.setup();
    const { onRetry } = renderPane({ status: PAGE_IMAGE_STATUS.FAILED });

    expect(screen.getByRole("alert")).toHaveTextContent(m["reader.page.errorTitle"]());

    await user.click(screen.getByRole("button", { name: m["reader.page.retry"]() }));

    expect(onRetry).toHaveBeenCalledOnce();
  });
});
