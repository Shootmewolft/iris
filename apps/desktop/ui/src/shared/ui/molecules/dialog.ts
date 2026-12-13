export const FOCUSABLE_SELECTOR = [
  "a[href]",
  "button:not([disabled])",
  "input:not([disabled])",
  "select:not([disabled])",
  "textarea:not([disabled])",
  '[tabindex]:not([tabindex="-1"])',
].join(", ");

const FIRST = 0;
const STEP = 1;

export function focusableWithin(root: HTMLElement): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)];
}

export function wrappedFocusTarget(focusable: readonly HTMLElement[], active: Element | null, backwards: boolean): HTMLElement | undefined {
  const first = focusable[FIRST];
  const last = focusable[focusable.length - STEP];
  if (backwards && active === first) {
    return last;
  }
  if (!backwards && active === last) {
    return first;
  }
  return undefined;
}

export const DIALOG_SIZE = {
  REGULAR: "regular",
  LARGE: "large",
} as const;

export type DialogSize = (typeof DIALOG_SIZE)[keyof typeof DIALOG_SIZE];

export const DIALOG_PANEL_CLASS = {
  [DIALOG_SIZE.REGULAR]: "max-w-reading gap-5 rounded-panel p-6 shadow-floating",
  [DIALOG_SIZE.LARGE]: "max-w-dialog gap-7 rounded-dialog px-10 py-9 shadow-dialog",
} as const satisfies Record<DialogSize, string>;

export const DIALOG_TITLE_CLASS = {
  [DIALOG_SIZE.REGULAR]: "text-section",
  [DIALOG_SIZE.LARGE]: "text-dialog-title",
} as const satisfies Record<DialogSize, string>;
