import assert from "node:assert/strict";
import test from "node:test";
import {
  DEFAULT_PANE_WIDTHS,
  DEFAULT_TABLE_COLUMNS,
  PANE_BOUNDS,
  TABLE_COLUMN_BOUNDS,
  applyResizeDelta,
  clampWidth,
} from "../src/shared/lib/layout.ts";

test("clamps widths strictly within bounds and handles non-finite input", () => {
  const b = { min: 150, max: 320 };
  assert.equal(clampWidth(100, b), 150);
  assert.equal(clampWidth(400, b), 320);
  assert.equal(clampWidth(220.4, b), 220);
  assert.equal(clampWidth(Number.NaN, b), 150);
});

test("applies positive and negative resize deltas within bounds", () => {
  const b = { min: 260, max: 500 };
  assert.equal(applyResizeDelta(324, 50, b), 374);
  assert.equal(applyResizeDelta(324, -100, b), 260);
  assert.equal(applyResizeDelta(480, 100, b), 500);
});

test("defaults sit cleanly inside their declared bounds", () => {
  for (const key of Object.keys(DEFAULT_PANE_WIDTHS) as (keyof typeof DEFAULT_PANE_WIDTHS)[]) {
    const val = DEFAULT_PANE_WIDTHS[key];
    const b = PANE_BOUNDS[key];
    assert.ok(val >= b.min && val <= b.max, `${key}: ${val} outside [${b.min}, ${b.max}]`);
  }
  for (const key of Object.keys(DEFAULT_TABLE_COLUMNS) as (keyof typeof DEFAULT_TABLE_COLUMNS)[]) {
    const val = DEFAULT_TABLE_COLUMNS[key];
    const b = TABLE_COLUMN_BOUNDS[key];
    assert.ok(val >= b.min && val <= b.max, `${key}: ${val} outside [${b.min}, ${b.max}]`);
  }
});
