import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../shared/i18n";
import { EMPTY_TERM, TERM_SCOPE, type TermScope } from "./glossary-mapping";
import TermForm from "./TermForm.svelte";

function renderForm(onSubmit = vi.fn(), initial = EMPTY_TERM, scopes?: readonly TermScope[]) {
  render(TermForm, { initial, submitLabel: m["glossary.form.add"](), onSubmit, scopes });
  return { onSubmit };
}

describe("TermForm", () => {
  it("submits the term, its translation and the chosen scope", async () => {
    const user = userEvent.setup();
    const { onSubmit } = renderForm();

    await user.type(screen.getByLabelText(m["glossary.form.source"]()), "storage engine");
    await user.type(screen.getByLabelText(m["glossary.form.translation"]()), "motor de almacenamiento");
    await user.selectOptions(screen.getByLabelText(m["glossary.form.scope"]()), TERM_SCOPE.GLOBAL);
    await user.click(screen.getByRole("button", { name: m["glossary.form.add"]() }));

    expect(onSubmit).toHaveBeenCalledWith({
      source: "storage engine",
      translation: "motor de almacenamiento",
      keepOriginal: false,
      scope: TERM_SCOPE.GLOBAL,
    });
  });

  it("disables the translation when the term stays untranslated", async () => {
    const user = userEvent.setup();
    const { onSubmit } = renderForm();

    await user.type(screen.getByLabelText(m["glossary.form.source"]()), "closure");
    await user.click(screen.getByLabelText(m["glossary.form.keepOriginal"]()));
    await user.click(screen.getByRole("button", { name: m["glossary.form.add"]() }));

    expect(screen.getByLabelText(m["glossary.form.translation"]())).toBeDisabled();
    expect(onSubmit).toHaveBeenCalledWith(expect.objectContaining({ source: "closure", keepOriginal: true }));
  });

  it("explains a blank term instead of submitting it", async () => {
    const user = userEvent.setup();
    const { onSubmit } = renderForm();

    await user.click(screen.getByRole("button", { name: m["glossary.form.add"]() }));

    expect(onSubmit).not.toHaveBeenCalled();
    expect(screen.getByText(m["glossary.form.blank"]())).toBeInTheDocument();
  });

  it("starts from the given values when editing", () => {
    renderForm(vi.fn(), { source: "log", translation: "registro", keepOriginal: false, scope: TERM_SCOPE.GLOBAL });

    expect(screen.getByLabelText(m["glossary.form.source"]())).toHaveValue("log");
    expect(screen.getByLabelText(m["glossary.form.translation"]())).toHaveValue("registro");
    expect(screen.getByLabelText(m["glossary.form.scope"]())).toHaveValue(TERM_SCOPE.GLOBAL);
  });

  it("offers only the given scopes and submits within them", async () => {
    const user = userEvent.setup();
    const { onSubmit } = renderForm(vi.fn(), EMPTY_TERM, [TERM_SCOPE.GLOBAL]);

    const scope = screen.getByLabelText(m["glossary.form.scope"]());
    expect(screen.getAllByRole("option").map((option) => option.textContent)).toEqual([m["glossary.form.scopeGlobal"]()]);
    expect(scope).toHaveValue(TERM_SCOPE.GLOBAL);
    await user.type(screen.getByLabelText(m["glossary.form.source"]()), "overfitting");
    await user.type(screen.getByLabelText(m["glossary.form.translation"]()), "sobreajuste");
    await user.click(screen.getByRole("button", { name: m["glossary.form.add"]() }));

    expect(onSubmit).toHaveBeenCalledWith(expect.objectContaining({ source: "overfitting", scope: TERM_SCOPE.GLOBAL }));
  });
});
