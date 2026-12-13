import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { m } from "../../i18n";
import PasswordForm from "./PasswordForm.svelte";

function renderForm(wrong = false) {
  const onSubmit = vi.fn();
  const onCancel = vi.fn();
  render(PasswordForm, { wrong, busy: false, onSubmit, onCancel });
  return { onSubmit, onCancel };
}

describe("PasswordForm", () => {
  it("submits the typed password", async () => {
    const user = userEvent.setup();
    const { onSubmit } = renderForm();

    await user.type(screen.getByLabelText(m["password.label"]()), "open sesame");
    await user.click(screen.getByRole("button", { name: m["password.submit"]() }));

    expect(onSubmit).toHaveBeenCalledWith("open sesame");
  });

  it("hides the typed characters", () => {
    renderForm();

    expect(screen.getByLabelText(m["password.label"]())).toHaveAttribute("type", "password");
  });

  it("does not submit an empty password", async () => {
    const user = userEvent.setup();
    const { onSubmit } = renderForm();

    await user.click(screen.getByRole("button", { name: m["password.submit"]() }));

    expect(onSubmit).not.toHaveBeenCalled();
  });

  it("explains a wrong password", () => {
    renderForm(true);

    expect(screen.getByText(m["password.wrong"]())).toBeInTheDocument();
  });

  it("explains the PDF is locked as an alert with a single open action", () => {
    renderForm();

    expect(screen.getByRole("alert")).toHaveTextContent(m["password.title"]());
    expect(screen.queryByRole("button", { name: m["password.cancel"]() })).not.toBeInTheDocument();
  });

  it("can be dismissed", async () => {
    const user = userEvent.setup();
    const { onCancel } = renderForm();

    await user.click(screen.getByRole("button", { name: m["password.dismiss"]() }));

    expect(onCancel).toHaveBeenCalledOnce();
  });
});
