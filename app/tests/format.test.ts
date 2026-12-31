import assert from "node:assert/strict";
import test from "node:test";
import {
  formatBytes,
  formatReadingTime,
  formatSeriesLabel,
  formatShortDate,
} from "../src/shared/lib/format.ts";

test("formats byte sizes cleanly", () => {
  assert.equal(formatBytes(0), "0 B");
  assert.equal(formatBytes(-5), "0 B");
  assert.equal(formatBytes(512), "512 B");
  assert.equal(formatBytes(1536), "1.5 KB");
  assert.equal(formatBytes(12 * 1024 * 1024), "12 MB");
});

test("formats reading time and series labels", () => {
  assert.equal(formatReadingTime(45), "45m");
  assert.equal(formatReadingTime(120), "2h");
  assert.equal(formatReadingTime(135), "2h 15m");

  assert.equal(formatSeriesLabel("Dune", 1), "Dune #1");
  assert.equal(formatSeriesLabel("Dune", null), "Dune");
  assert.equal(formatSeriesLabel("   ", 1), null);
});

test("formats ISO dates and handles empty values", () => {
  assert.equal(formatShortDate(""), "—");
  assert.match(formatShortDate("2026-12-31T10:15:00Z"), /^\d{4}-\d{2}-\d{2} \d{2}:\d{2}$/);
});
