import { calendarDaysBetween, formatRelativeDay } from "./format";
import { getLocale } from "./paraglide/runtime.js";

const NOW = new Date(2026, 11, 12, 9, 30);

function relative(value: number, unit: Intl.RelativeTimeFormatUnit): string {
  return new Intl.RelativeTimeFormat(getLocale(), { numeric: "auto" }).format(value, unit);
}

describe("relative days", () => {
  it("counts calendar days, not elapsed hours", () => {
    expect(calendarDaysBetween(new Date(2026, 11, 11, 23, 50), NOW)).toBe(1);
    expect(calendarDaysBetween(new Date(2026, 11, 12, 0, 5), NOW)).toBe(0);
  });

  it("says yesterday and a few days ago in days", () => {
    expect(formatRelativeDay(new Date(2026, 11, 11, 22, 0), NOW)).toBe(relative(-1, "day"));
    expect(formatRelativeDay(new Date(2026, 11, 9), NOW)).toBe(relative(-3, "day"));
  });

  it("switches to weeks, months and years for older dates", () => {
    expect(formatRelativeDay(new Date(2026, 10, 28), NOW)).toBe(relative(-2, "week"));
    expect(formatRelativeDay(new Date(2026, 8, 12), NOW)).toBe(relative(-3, "month"));
    expect(formatRelativeDay(new Date(2024, 11, 1), NOW)).toBe(relative(-2, "year"));
  });
});
