export const INSTRUCTION_PLACEHOLDER = {
  GLOSSARY: "{glossary}",
  CONTEXT: "{context}",
} as const;

export function hasRequiredPlaceholders(text: string): boolean {
  return Object.values(INSTRUCTION_PLACEHOLDER).every((placeholder) => text.includes(placeholder));
}

export function instructionsToSave(text: string, defaults: string): string | null {
  return text.trimEnd() === defaults.trimEnd() ? null : text;
}
