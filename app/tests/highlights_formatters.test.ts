import assert from "node:assert/strict";
import test from "node:test";
import {
  filterHighlights,
  formatBookHighlightsMarkdown,
  formatHighlightMarkdown,
  groupHighlightsByBook,
} from "../src/features/highlights/formatters.ts";
import type { HighlightItem } from "../src/features/highlights/types.ts";

const ITEMS: HighlightItem[] = [
  {
    bookmarkId: "1",
    bookTitle: "Meditations",
    author: "Marcus Aurelius",
    text: "Line one\nLine two",
    annotation: "Stay calm",
    chapterProgress: 0.4,
    dateCreated: "2026-12-01",
  },
  {
    bookmarkId: "2",
    bookTitle: "Dune",
    author: "Frank Herbert",
    text: "Fear is the mind-killer.",
    annotation: null,
    chapterProgress: 0.2,
    dateCreated: "2026-12-02",
  },
];

test("formats single and book highlight markdown blocks", () => {
  assert.equal(formatHighlightMarkdown(ITEMS[0]), "> Line one\n> Line two\n\n**Note:** Stay calm");
  assert.equal(formatHighlightMarkdown(ITEMS[1]), "> Fear is the mind-killer.");

  const groups = groupHighlightsByBook(ITEMS);
  assert.deepEqual(
    groups.map((g) => g.title),
    ["Dune", "Meditations"],
  );
  const md = formatBookHighlightsMarkdown(groups[1]);
  assert.match(md, /^# Meditations\n\*Marcus Aurelius\*/);
  assert.match(md, /\*\*Note:\*\* Stay calm/);
});

test("filters highlights across title, author, quote, and annotation", () => {
  assert.equal(filterHighlights(ITEMS, "mind-killer").length, 1);
  assert.equal(filterHighlights(ITEMS, "stay calm").length, 1);
  assert.equal(filterHighlights(ITEMS, "  ").length, 2);
});
