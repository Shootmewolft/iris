import { describe, expect, it } from "vitest";
import { bodyRows, headerRows, numericColumns, parseTableGrid } from "./table-grid";

const BENCHMARK = JSON.stringify({
  header_rows: 1,
  rows: [
    [{ text: "Design" }, { text: "Writes/s (k)" }, { text: "Share" }],
    [{ text: "Plain log" }, { text: "410" }, { text: "38.2 %" }],
    [{ text: "B-tree" }, { text: "1,450" }, { text: "" }],
  ],
});

describe("parseTableGrid", () => {
  it("parses the grid json stored for table blocks", () => {
    const grid = parseTableGrid(BENCHMARK);
    expect(grid?.headerRows).toBe(1);
    expect(grid?.rows[1]?.[0]?.text).toBe("Plain log");
    expect(grid?.rows).toHaveLength(3);
  });

  it("rejects text that is not json", () => {
    expect(parseTableGrid("Plain log 410")).toBeUndefined();
  });

  it("rejects json without the grid shape", () => {
    expect(parseTableGrid(JSON.stringify({ rows: [[{ text: "a" }]] }))).toBeUndefined();
    expect(parseTableGrid(JSON.stringify({ header_rows: 0, rows: [[{ value: "a" }]] }))).toBeUndefined();
    expect(parseTableGrid(JSON.stringify({ header_rows: -1, rows: [] }))).toBeUndefined();
    expect(parseTableGrid(JSON.stringify([1, 2]))).toBeUndefined();
  });
});

describe("table layout", () => {
  it("splits header rows from body rows", () => {
    const grid = parseTableGrid(BENCHMARK);
    expect(grid && headerRows(grid)).toHaveLength(1);
    expect(grid && bodyRows(grid)).toHaveLength(2);
  });

  it("treats columns whose body cells are all numbers as numeric", () => {
    const grid = parseTableGrid(BENCHMARK);
    expect(grid && [...numericColumns(grid)]).toEqual([1, 2]);
  });

  it("does not treat an all-empty column as numeric", () => {
    const grid = parseTableGrid(JSON.stringify({ header_rows: 0, rows: [[{ text: "" }, { text: "x" }]] }));
    expect(grid && [...numericColumns(grid)]).toEqual([]);
  });
});
