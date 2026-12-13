export const TEXT_SIZE = {
  SMALL: "small",
  MEDIUM: "medium",
  LARGE: "large",
  EXTRA_LARGE: "extraLarge",
} as const;

export type TextSize = (typeof TEXT_SIZE)[keyof typeof TEXT_SIZE];

export const TEXT_SIZE_ATTRIBUTE = "data-text-size";

export function applyTextSize(root: HTMLElement, size: TextSize): void {
  root.setAttribute(TEXT_SIZE_ATTRIBUTE, size);
}
