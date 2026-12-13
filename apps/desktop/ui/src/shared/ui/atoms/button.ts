export const BUTTON_VARIANT = {
  PRIMARY: "primary",
  SECONDARY: "secondary",
  TEXT: "text",
} as const;

export type ButtonVariant = (typeof BUTTON_VARIANT)[keyof typeof BUTTON_VARIANT];

export const BUTTON_SIZE = {
  COMPACT: "compact",
  REGULAR: "regular",
  LARGE: "large",
} as const;

export type ButtonSize = (typeof BUTTON_SIZE)[keyof typeof BUTTON_SIZE];

export const BUTTON_TYPE = {
  BUTTON: "button",
  SUBMIT: "submit",
} as const;

export type ButtonType = (typeof BUTTON_TYPE)[keyof typeof BUTTON_TYPE];

export const BUTTON_VARIANT_CLASS = {
  [BUTTON_VARIANT.PRIMARY]: "rounded-pill bg-accent text-on-accent enabled:hover:bg-accent-strong disabled:bg-disabled",
  [BUTTON_VARIANT.SECONDARY]:
    "rounded-pill border-(length:--control-border) border-ink bg-transparent text-ink enabled:hover:bg-chip disabled:border-disabled disabled:text-disabled",
  [BUTTON_VARIANT.TEXT]: "rounded-piece text-inherit underline underline-offset-4 enabled:hover:text-accent-strong enabled:hover:decoration-2 disabled:text-disabled",
} as const satisfies Record<ButtonVariant, string>;

export const BUTTON_SIZE_CLASS = {
  [BUTTON_SIZE.COMPACT]: "h-control-compact px-4 text-label",
  [BUTTON_SIZE.REGULAR]: "h-control px-5 text-ui",
  [BUTTON_SIZE.LARGE]: "h-control-large px-6 text-ui-large",
} as const satisfies Record<ButtonSize, string>;
