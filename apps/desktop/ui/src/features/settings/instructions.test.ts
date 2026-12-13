import { hasRequiredPlaceholders, instructionsToSave } from "./instructions";

const DEFAULT = "Translate.\nGlossary: {glossary}\nContext: {context}\n";

describe("hasRequiredPlaceholders", () => {
  it("needs both the glossary and the context placeholders", () => {
    expect(hasRequiredPlaceholders("Use {glossary} and {context}")).toBe(true);
    expect(hasRequiredPlaceholders("Use {glossary} only")).toBe(false);
    expect(hasRequiredPlaceholders("Use {context} only")).toBe(false);
  });
});

describe("instructionsToSave", () => {
  it("saves nothing custom when the text equals the default", () => {
    expect(instructionsToSave(DEFAULT.trimEnd(), DEFAULT)).toBeNull();
  });

  it("saves the edited text", () => {
    expect(instructionsToSave("Academic tone.\n{glossary}\n{context}", DEFAULT)).toBe("Academic tone.\n{glossary}\n{context}");
  });
});
