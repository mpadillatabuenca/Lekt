import type { Book, LengthFilter, SortField, StatusFilter } from "./types";

export interface LibraryFilterState {
  collectionFilter: string;
  statusFilter: StatusFilter;
  tagFilter: string;
  decadeFilter: string;
  customFilter: string;
  lengthFilter: LengthFilter;
  search: string;
  sortField: SortField;
  sortDir: "asc" | "desc";
}

export interface LibraryFacets {
  tags: string[];
  decades: string[];
  customPairs: string[];
}

export function parseTagsInput(raw: string): string[] {
  return raw
    .split(",")
    .map((s) => s.trim())
    .filter(
      (s, idx, arr) =>
        s.length > 0 && arr.findIndex((x) => x.toLowerCase() === s.toLowerCase()) === idx,
    );
}

export function customRowsToMap(rows: { key: string; value: string }[]): Record<string, string> {
  const out: Record<string, string> = {};
  for (const r of rows) {
    const k = r.key.trim();
    const v = r.value.trim();
    if (k && v) out[k] = v;
  }
  return out;
}

export function computeDecadeLabel(pubYearRaw: string): string | null {
  const y = Number.parseInt(pubYearRaw.trim(), 10);
  if (Number.isFinite(y) && y >= 1000 && y <= 2100) {
    return `${Math.floor(y / 10) * 10}s`;
  }
  return null;
}

export function matchesLengthFilter(wordCount: number | null, lengthFilter: LengthFilter): boolean {
  if (lengthFilter === "all") return true;
  const wc = wordCount ?? -1;
  if (wc < 0) return false;
  if (lengthFilter === "short") return wc < 40000;
  if (lengthFilter === "medium") return wc >= 40000 && wc <= 100000;
  return wc > 100000;
}

export function collectFilterFacets(books: Book[]): LibraryFacets {
  const tags = new Set<string>();
  const decades = new Set<string>();
  const customPairs = new Set<string>();
  for (const b of books) {
    for (const t of b.tags ?? []) tags.add(t);
    if (b.decade) decades.add(b.decade);
    for (const [k, v] of Object.entries(b.customFields ?? {})) {
      customPairs.add(`${k}: ${v}`);
    }
  }
  return {
    tags: Array.from(tags).sort((a, b) => a.localeCompare(b)),
    decades: Array.from(decades).sort((a, b) => a.localeCompare(b)),
    customPairs: Array.from(customPairs).sort((a, b) => a.localeCompare(b)),
  };
}

export function countActiveExtraFilters(f: Pick<LibraryFilterState, "tagFilter" | "decadeFilter" | "customFilter" | "lengthFilter">): number {
  return (
    (f.tagFilter ? 1 : 0) +
    (f.decadeFilter ? 1 : 0) +
    (f.customFilter ? 1 : 0) +
    (f.lengthFilter !== "all" ? 1 : 0)
  );
}

export function filterAndSortBooks(books: Book[], state: LibraryFilterState): Book[] {
  const q = state.search.trim().toLowerCase();
  const list = books.filter((b) => {
    if (state.collectionFilter !== "All" && b.collection !== state.collectionFilter) return false;
    if (state.statusFilter === "read" && b.percentRead < 100) return false;
    if (state.statusFilter === "reading" && (b.percentRead <= 0 || b.percentRead >= 100)) {
      return false;
    }
    if (state.statusFilter === "unread" && b.percentRead > 0) return false;
    if (state.tagFilter && !(b.tags ?? []).some((t) => t === state.tagFilter)) return false;
    if (state.decadeFilter && b.decade !== state.decadeFilter) return false;
    if (state.customFilter) {
      const sep = state.customFilter.indexOf(": ");
      if (sep > 0) {
        const ck = state.customFilter.slice(0, sep);
        const cv = state.customFilter.slice(sep + 2);
        if ((b.customFields ?? {})[ck] !== cv) return false;
      }
    }
    if (!matchesLengthFilter(b.wordCount, state.lengthFilter)) return false;
    if (q) {
      const tagStr = (b.tags ?? []).join(" ");
      const cfStr = Object.entries(b.customFields ?? {})
        .map(([k, v]) => `${k} ${v}`)
        .join(" ");
      const hay = `${b.title} ${b.authors} ${b.collection} ${b.series ?? ""} ${b.publisher ?? ""} ${tagStr} ${cfStr}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });

  const dir = state.sortDir === "asc" ? 1 : -1;
  list.sort((a, b) => {
    if (state.sortField === "percentRead") {
      return (a.percentRead - b.percentRead) * dir;
    }
    const av = (a[state.sortField] ?? "").toLowerCase();
    const bv = (b[state.sortField] ?? "").toLowerCase();
    return av.localeCompare(bv) * dir;
  });
  return list;
}
