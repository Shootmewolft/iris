export const RESPONSIVE_CLASS = {
  wideOnly: "hidden min-[900px]:flex",
  narrowOnly: "flex min-[900px]:hidden",
  wideText: "hidden min-[900px]:inline",
  wideBlock: "hidden min-[900px]:block",
  smallUpText: "hidden sm:inline",
  smallOnlyText: "sm:hidden",
  widestBlock: "hidden min-[1200px]:block",
  belowWidest: "min-[1200px]:hidden",
  belowWidestBlock: "block min-[1200px]:hidden",
  belowWidestFlex: "flex min-[1200px]:hidden",
  widestFlex: "hidden min-[1200px]:flex",
  widestText: "hidden min-[1200px]:inline",
} as const;

export const MODE_PILL_CLASS = {
  base: "h-mode-switch rounded-pill px-3 font-ui text-label whitespace-nowrap",
  compactBase: "h-mode-switch-narrow rounded-pill px-3 font-ui text-label whitespace-nowrap sm:h-mode-switch",
  active: "bg-ink px-3.5 font-semibold text-surface",
  idle: "font-medium text-muted hover:text-ink",
} as const;
