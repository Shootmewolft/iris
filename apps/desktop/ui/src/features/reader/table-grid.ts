export interface TableCell {
  readonly text: string;
}

export interface TableGrid {
  readonly headerRows: number;
  readonly rows: readonly (readonly TableCell[])[];
}

const GRID_KEY = {
  HEADER_ROWS: "header_rows",
  ROWS: "rows",
  TEXT: "text",
} as const;

const NUMERIC_CELL = /^[\s\d.,%+\-−–()$€£¥×]*\d[\s\d.,%+\-−–()$€£¥×]*$/u;
const NO_ROWS = 0;

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function parseCell(value: unknown): TableCell | undefined {
  if (!isRecord(value)) {
    return undefined;
  }
  const text = value[GRID_KEY.TEXT];
  return typeof text === "string" ? { text } : undefined;
}

function parseRow(value: unknown): TableCell[] | undefined {
  if (!Array.isArray(value)) {
    return undefined;
  }
  const cells = value.map(parseCell);
  return cells.every((cell) => cell !== undefined) ? cells : undefined;
}

export function parseTableGrid(json: string): TableGrid | undefined {
  let value: unknown;
  try {
    value = JSON.parse(json);
  } catch {
    return undefined;
  }
  if (!isRecord(value)) {
    return undefined;
  }
  const headerRows = value[GRID_KEY.HEADER_ROWS];
  const rows = value[GRID_KEY.ROWS];
  if (typeof headerRows !== "number" || !Number.isInteger(headerRows) || headerRows < NO_ROWS || !Array.isArray(rows)) {
    return undefined;
  }
  const parsed = rows.map(parseRow);
  return parsed.every((row) => row !== undefined) ? { headerRows, rows: parsed } : undefined;
}

export function headerRows(grid: TableGrid): readonly (readonly TableCell[])[] {
  return grid.rows.slice(NO_ROWS, grid.headerRows);
}

export function bodyRows(grid: TableGrid): readonly (readonly TableCell[])[] {
  return grid.rows.slice(grid.headerRows);
}

export function numericColumns(grid: TableGrid): ReadonlySet<number> {
  const body = bodyRows(grid);
  const width = Math.max(NO_ROWS, ...grid.rows.map((row) => row.length));
  const numeric = new Set<number>();
  for (let column = NO_ROWS; column < width; column += 1) {
    const texts = body.map((row) => row[column]?.text.trim() ?? "").filter((text) => text.length > NO_ROWS);
    if (texts.length > NO_ROWS && texts.every((text) => NUMERIC_CELL.test(text))) {
      numeric.add(column);
    }
  }
  return numeric;
}
