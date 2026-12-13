import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { formatBytes, m } from "../../shared/i18n";
import OcrView from "./OcrView.svelte";
import { OCR_STATUS } from "./ocr";

const SIZE_BYTES = 12_212_656;

describe("OcrView", () => {
  it("names the source and license before downloading", async () => {
    const user = userEvent.setup();
    const onInstall = vi.fn();
    render(OcrView, { status: OCR_STATUS.MISSING, sizeBytes: SIZE_BYTES, onInstall });

    expect(screen.getByText(m["ocr.license"]({ size: formatBytes(SIZE_BYTES) }))).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: m["ocr.install"]() }));

    expect(onInstall).toHaveBeenCalledOnce();
  });

  it("hides the download once installed and reports failures", () => {
    const { rerender } = render(OcrView, { status: OCR_STATUS.INSTALLED, sizeBytes: SIZE_BYTES, onInstall: vi.fn() });
    expect(screen.queryByRole("button", { name: m["ocr.install"]() })).not.toBeInTheDocument();
    expect(screen.getByRole("status")).toHaveTextContent(m["ocr.installed"]());

    rerender({ status: OCR_STATUS.FAILED, sizeBytes: SIZE_BYTES, onInstall: vi.fn() });
    expect(screen.getByRole("status")).toHaveTextContent(m["ocr.failed"]());
  });

  it("blocks the button while downloading", () => {
    render(OcrView, { status: OCR_STATUS.INSTALLING, sizeBytes: SIZE_BYTES, onInstall: vi.fn() });
    expect(screen.getByRole("button", { name: m["ocr.install"]() })).toBeDisabled();
  });
});
