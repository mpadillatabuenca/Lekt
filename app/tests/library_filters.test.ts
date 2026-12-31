import assert from "node:assert/strict";
import test from "node:test";
import {
  collectFilterFacets,
  computeDecadeLabel,
  countActiveExtraFilters,
  customRowsToMap,
  filterAndSortBooks,
  matchesLengthFilter,
  parseTagsInput,
} from "../src/features/library/filters.ts";
import type { Book } from "../src/features/library/types.ts";

function makeBook(overrides: Partial<Book>): Book {
  return {
    id: "id-1",
    title: "Dune",
    authors: "Frank Herbert",
    publisher: "Chilton",
    language: "en",
    description: null,
    pubYear: 1965,
    decade: "1960s",
    tags: ["sci-fi"],
    wordCount: 187_000,
    readingMinutes: 748,
    customFields: { Mood: "Epic" },
    series: "Dune Saga",
    seriesIndex: 1,
    collection: "Physical",
    percentRead: 50,
    fileSize: 1000,
    hasCover: false,
    coverDataUrl: null,
    addedAt: "2026-01-01T00:00:00Z",
    updatedAt: "2026-01-01T00:00:00Z",
    ...overrides,
  };
}

const SAMPLE_BOOKS: Book[] = [
  makeBook({ id: "1", title: "Dune", percentRead: 100, wordCount: 187_000, decade: "1960s" }),
  makeBook({
    id: "2",
    title: "Animal Farm",
    authors: "George Orwell",
    collection: "Library",
    pubYear: 1945,
    decade: "1940s",
    tags: ["classic", "satire"],
    wordCount: 30_000,
    customFields: { Mood: "Sharp" },
    percentRead: 35,
  }),
  makeBook({
    id: "3",
    title: "1984",
    authors: "George Orwell",
    collection: "Physical",
    pubYear: 1949,
    decade: "1940s",
    tags: ["classic", "sci-fi"],
    wordCount: 89_000,
    customFields: { Mood: "Bleak" },
    percentRead: 0,
  }),
];

test("normalizes tag input, custom rows, and decade derivation", () => {
  assert.deepEqual(parseTagsInput("classic, Classic,  sci-fi , ,"), ["classic", "sci-fi"]);
  assert.deepEqual(
    customRowsToMap([
      { key: " Mood ", value: " Calm " },
      { key: "", value: "ignored" },
      { key: "Blank", value: "   " },
    ]),
    { Mood: "Calm" },
  );
  assert.equal(computeDecadeLabel("1994"), "1990s");
  assert.equal(computeDecadeLabel("999"), null);
  assert.equal(computeDecadeLabel("abc"), null);
});

test("evaluates length filter brackets and facet counts", () => {
  assert.equal(matchesLengthFilter(20_000, "short"), true);
  assert.equal(matchesLengthFilter(60_000, "medium"), true);
  assert.equal(matchesLengthFilter(120_000, "long"), true);
  assert.equal(matchesLengthFilter(null, "short"), false);

  const facets = collectFilterFacets(SAMPLE_BOOKS);
  assert.deepEqual(facets.decades, ["1940s", "1960s"]);
  assert.deepEqual(facets.tags, ["classic", "satire", "sci-fi"]);
  assert.deepEqual(facets.customPairs, ["Mood: Bleak", "Mood: Epic", "Mood: Sharp"]);

  assert.equal(
    countActiveExtraFilters({
      tagFilter: "classic",
      decadeFilter: "1940s",
      customFilter: "",
      lengthFilter: "medium",
    }),
    3,
  );
});

test("stacks multiple filters and sorts deterministically", () => {
  const res = filterAndSortBooks(SAMPLE_BOOKS, {
    collectionFilter: "All",
    statusFilter: "unread",
    tagFilter: "sci-fi",
    decadeFilter: "1940s",
    customFilter: "Mood: Bleak",
    lengthFilter: "medium",
    search: "orwell",
    sortField: "title",
    sortDir: "asc",
  });
  assert.equal(res.length, 1);
  assert.equal(res[0].title, "1984");

  const sortedByProgress = filterAndSortBooks(SAMPLE_BOOKS, {
    collectionFilter: "All",
    statusFilter: "all",
    tagFilter: "",
    decadeFilter: "",
    customFilter: "",
    lengthFilter: "all",
    search: "",
    sortField: "percentRead",
    sortDir: "desc",
  });
  assert.deepEqual(
    sortedByProgress.map((b) => b.percentRead),
    [100, 35, 0],
  );
});
