import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { INITIAL_IMPORT, applyImportStage, finishImport, importSteps } from "./import-progress";
import ImportView from "./ImportView.svelte";

const READING = applyImportStage(applyImportStage(INITIAL_IMPORT, 2, { kind: "opened", sections: 320 }), 2, {
  kind: "reading",
  section: 1,
  sample: 3,
});

function renderImport(ready: boolean) {
  const onStart = vi.fn();
  const onBackground = vi.fn();
  const progress = ready ? finishImport(READING) : READING;
  render(ImportView, { title: "Lectures on Mechanics", steps: importSteps(progress, true), ready, onStart, onBackground });
  return { onStart, onBackground };
}

describe("ImportView", () => {
  it("shows the book being prepared with each reported step and the recognition progress", () => {
    renderImport(false);

    expect(screen.getByRole("heading", { name: m["library.import.title"]({ title: "Lectures on Mechanics" }) })).toBeInTheDocument();
    expect(screen.getByText(m["library.import.openedPages"]({ count: 320 }))).toBeInTheDocument();
    expect(screen.getByText(m["library.import.readingPage"]({ page: 2, total: 320 }))).toBeInTheDocument();
    expect(screen.getByRole("progressbar", { name: m["library.import.progressLabel"]() })).toBeInTheDocument();
    expect(screen.getAllByRole("img", { name: m["library.import.step.done"]() })).toHaveLength(1);
    expect(screen.getByText(m["library.import.detect"]())).toBeInTheDocument();
    expect(screen.getAllByRole("img", { name: m["library.import.step.active"]() })).toHaveLength(2);
    expect(screen.getAllByRole("img", { name: m["library.import.step.pending"]() })).toHaveLength(1);
  });

  it("lets the user keep working in the library while it prepares", async () => {
    const { onBackground, onStart } = renderImport(false);

    expect(screen.getByRole("button", { name: m["library.import.start"]() })).toBeDisabled();
    await userEvent.click(screen.getByRole("button", { name: m["library.import.background"]() }));

    expect(onBackground).toHaveBeenCalledOnce();
    expect(onStart).not.toHaveBeenCalled();
  });

  it("starts reading once the document is ready", async () => {
    const { onStart } = renderImport(true);

    await userEvent.click(screen.getByRole("button", { name: m["library.import.start"]() }));

    expect(onStart).toHaveBeenCalledOnce();
  });
});
