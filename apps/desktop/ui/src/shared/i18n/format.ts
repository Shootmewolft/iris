import { getLocale } from "./paraglide/runtime.js";

const DATE_FORMAT: Intl.DateTimeFormatOptions = { dateStyle: "medium" };
const MILLISECONDS_PER_SECOND = 1000;
const SECONDS_FORMAT: Intl.NumberFormatOptions = { style: "unit", unit: "second", maximumFractionDigits: 1 };
const LANGUAGE_DISPLAY: Intl.DisplayNamesOptions = { type: "language" };
const BYTES_PER_GIGABYTE = 1_000_000_000;
const BYTES_PER_MEGABYTE = 1_000_000;
const GIGABYTE_FORMAT: Intl.NumberFormatOptions = { style: "unit", unit: "gigabyte", maximumFractionDigits: 1 };
const MEGABYTE_FORMAT: Intl.NumberFormatOptions = { style: "unit", unit: "megabyte", maximumFractionDigits: 0 };
const PERCENT_FORMAT: Intl.NumberFormatOptions = { style: "percent", maximumFractionDigits: 0 };

export function formatDate(date: Date): string {
  return new Intl.DateTimeFormat(getLocale(), DATE_FORMAT).format(date);
}

export function formatSeconds(milliseconds: number): string {
  return new Intl.NumberFormat(getLocale(), SECONDS_FORMAT).format(milliseconds / MILLISECONDS_PER_SECOND);
}

export function languageName(languageCode: string): string {
  return new Intl.DisplayNames(getLocale(), LANGUAGE_DISPLAY).of(languageCode) ?? languageCode;
}

export function formatBytes(bytes: number): string {
  if (bytes >= BYTES_PER_GIGABYTE) {
    return new Intl.NumberFormat(getLocale(), GIGABYTE_FORMAT).format(bytes / BYTES_PER_GIGABYTE);
  }
  return new Intl.NumberFormat(getLocale(), MEGABYTE_FORMAT).format(bytes / BYTES_PER_MEGABYTE);
}

const LIST_FORMAT: Intl.ListFormatOptions = { style: "long", type: "conjunction" };

export function formatList(items: readonly string[]): string {
  return new Intl.ListFormat(getLocale(), LIST_FORMAT).format(items);
}

export function formatPercent(fraction: number): string {
  return new Intl.NumberFormat(getLocale(), PERCENT_FORMAT).format(fraction);
}

const RELATIVE_FORMAT: Intl.RelativeTimeFormatOptions = { numeric: "auto" };
const MILLISECONDS_PER_DAY = 86_400_000;
const DAYS_PER_WEEK = 7;
const DAYS_PER_MONTH = 30;
const DAYS_PER_YEAR = 365;

const RELATIVE_UNIT = {
  DAY: "day",
  WEEK: "week",
  MONTH: "month",
  YEAR: "year",
} as const satisfies Record<string, Intl.RelativeTimeFormatUnit>;

function startOfDay(date: Date): number {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

export function calendarDaysBetween(earlier: Date, later: Date): number {
  return Math.round((startOfDay(later) - startOfDay(earlier)) / MILLISECONDS_PER_DAY);
}

export function formatRelativeDay(date: Date, now: Date): string {
  const days = calendarDaysBetween(date, now);
  const format = new Intl.RelativeTimeFormat(getLocale(), RELATIVE_FORMAT);
  if (days < DAYS_PER_WEEK) {
    return format.format(-days, RELATIVE_UNIT.DAY);
  }
  if (days < DAYS_PER_MONTH) {
    return format.format(-Math.floor(days / DAYS_PER_WEEK), RELATIVE_UNIT.WEEK);
  }
  if (days < DAYS_PER_YEAR) {
    return format.format(-Math.floor(days / DAYS_PER_MONTH), RELATIVE_UNIT.MONTH);
  }
  return format.format(-Math.floor(days / DAYS_PER_YEAR), RELATIVE_UNIT.YEAR);
}
