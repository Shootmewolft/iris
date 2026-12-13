import { isTypingTarget } from "./keys";

describe("isTypingTarget", () => {
  it("recognises text inputs, text areas, selects and editable content", () => {
    const editable = document.createElement("div");
    editable.setAttribute("contenteditable", "true");
    for (const element of [document.createElement("input"), document.createElement("textarea"), document.createElement("select"), editable]) {
      expect(isTypingTarget(element)).toBe(true);
    }
  });

  it("does not treat buttons, the body or missing targets as typing", () => {
    expect(isTypingTarget(document.createElement("button"))).toBe(false);
    expect(isTypingTarget(document.body)).toBe(false);
    expect(isTypingTarget(null)).toBe(false);
  });
});
