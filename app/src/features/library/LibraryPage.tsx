import { useEffect, useMemo, useRef, useState } from "react";
import { FolderInput, LayoutGrid, List, Plus, Search, SlidersHorizontal } from "lucide-react";
import { ResizeHandle } from "../../shared/components/ui/ResizeHandle";
import { useResizableWidth } from "../../shared/hooks/useResizable";
import { DEFAULT_PANE_WIDTHS, PANE_BOUNDS } from "../../shared/lib/layout";
import { extractErrorMessage } from "../../shared/lib/tauri";
import type { Toast } from "../../shared/types/common";
import { devicesApi } from "../devices/api";
import type { DeviceInfo } from "../devices/types";
import { systemApi } from "../system/api";
import { libraryApi } from "./api";
import { BookCoverGrid } from "./components/BookCoverGrid";
import { BookInspector, type BookDraftState } from "./components/BookInspector";
import { BookTable } from "./components/BookTable";
import { CollectionsSidebar } from "./components/CollectionsSidebar";
import {
  collectFilterFacets,
  computeDecadeLabel,
  countActiveExtraFilters,
  customRowsToMap,
  filterAndSortBooks,
  parseTagsInput,
} from "./filters";
import {
  DEFAULT_COLLECTIONS,
  type Book,
  type EpubHealthReport,
  type LengthFilter,
  type LibraryResponse,
  type OnlineMetadataCandidate,
  type SortField,
  type StatusFilter,
  type ViewMode,
} from "./types";

interface LibraryPageProps {
  library: LibraryResponse | null;
  devices: DeviceInfo[];
  busy: boolean;
  setBusy: (v: boolean) => void;
  refreshLibrary: () => Promise<void>;
  refreshDevices: (silent?: boolean) => Promise<void>;
  notify: (level: Toast["level"], message: string) => void;
  onImportEpubs: () => Promise<void>;
  onImportCalibre: () => Promise<void>;
  onOpenGuide: () => void;
}

const EMPTY_DRAFT: BookDraftState = {
  title: "",
  authors: "",
  collection: "",
  series: "",
  seriesIndex: "",
  publisher: "",
  language: "",
  pubYear: "",
  tags: "",
  description: "",
  customRows: [],
  percent: 0,
};

export function LibraryPage({
  library,
  devices,
  busy,
  setBusy,
  refreshLibrary,
  refreshDevices,
  notify,
  onImportEpubs,
  onImportCalibre,
  onOpenGuide,
}: LibraryPageProps) {
  const [viewMode, setViewMode] = useState<ViewMode>("table");
  const [collectionFilter, setCollectionFilter] = useState<string>("All");
  const [statusFilter, setStatusFilter] = useState<StatusFilter>("all");
  const [tagFilter, setTagFilter] = useState<string>("");
  const [decadeFilter, setDecadeFilter] = useState<string>("");
  const [customFilter, setCustomFilter] = useState<string>("");
  const [lengthFilter, setLengthFilter] = useState<LengthFilter>("all");
  const [filtersOpen, setFiltersOpen] = useState(false);

  const [search, setSearch] = useState("");
  const [sortField, setSortField] = useState<SortField>("title");
  const [sortDir, setSortDir] = useState<"asc" | "desc">("asc");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [checkedIds, setCheckedIds] = useState<Set<string>>(new Set());
  const [bulkCollection, setBulkCollection] = useState<string>("");
  const [targetDeviceId, setTargetDeviceId] = useState<string>("");
  const [creatingCollection, setCreatingCollection] = useState(false);
  const [newCollectionName, setNewCollectionName] = useState("");

  const [metaCandidates, setMetaCandidates] = useState<OnlineMetadataCandidate[] | null>(null);
  const [healthReport, setHealthReport] = useState<EpubHealthReport | null>(null);
  const [moreMetaOpen, setMoreMetaOpen] = useState(false);
  const [draft, setDraft] = useState<BookDraftState>(EMPTY_DRAFT);
  const searchRef = useRef<HTMLInputElement | null>(null);
  const collectionsPane = useResizableWidth(
    "lekt-pane-collections",
    DEFAULT_PANE_WIDTHS.collections,
    PANE_BOUNDS.collections,
  );
  const inspectorPane = useResizableWidth(
    "lekt-pane-inspector",
    DEFAULT_PANE_WIDTHS.inspector,
    PANE_BOUNDS.inspector,
  );

  const books = library?.books ?? [];
  const connectedDevices = useMemo(() => devices.filter((d) => d.connected), [devices]);
  const selectedDevice =
    connectedDevices.find((d) => d.id === targetDeviceId) ?? connectedDevices[0] ?? null;

  useEffect(() => {
    if (selectedDevice && selectedDevice.id !== targetDeviceId) {
      setTargetDeviceId(selectedDevice.id);
    }
  }, [selectedDevice?.id, targetDeviceId]);

  const collections = useMemo(() => {
    const set = new Set<string>(library?.stats.collections ?? []);
    return Array.from(set).sort((a, b) => a.localeCompare(b));
  }, [library?.stats.collections]);

  const collectionCountMap = useMemo(() => {
    const map = new Map<string, number>();
    for (const item of library?.stats.originCounts ?? []) {
      map.set(item.name, item.count);
    }
    return map;
  }, [library?.stats.originCounts]);

  const facets = useMemo(() => collectFilterFacets(books), [books]);
  const activeExtraFilterCount = countActiveExtraFilters({
    tagFilter,
    decadeFilter,
    customFilter,
    lengthFilter,
  });

  const inspectorCollections = useMemo(() => {
    const set = new Set<string>([...DEFAULT_COLLECTIONS, ...collections]);
    if (draft.collection.trim()) {
      set.add(draft.collection.trim());
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b));
  }, [collections, draft.collection]);

  useEffect(() => {
    if (!bulkCollection && inspectorCollections.length > 0) {
      setBulkCollection(inspectorCollections[0]);
    }
  }, [bulkCollection, inspectorCollections]);

  const filteredBooks = useMemo(
    () =>
      filterAndSortBooks(books, {
        collectionFilter,
        statusFilter,
        tagFilter,
        decadeFilter,
        customFilter,
        lengthFilter,
        search,
        sortField,
        sortDir,
      }),
    [
      books,
      collectionFilter,
      statusFilter,
      tagFilter,
      decadeFilter,
      customFilter,
      lengthFilter,
      search,
      sortField,
      sortDir,
    ],
  );

  const selectedBook: Book | null = useMemo(() => {
    if (!selectedId) return filteredBooks[0] ?? null;
    return books.find((b) => b.id === selectedId) ?? filteredBooks[0] ?? null;
  }, [books, filteredBooks, selectedId]);

  useEffect(() => {
    if (selectedBook) {
      setDraft({
        title: selectedBook.title,
        authors: selectedBook.authors,
        collection: selectedBook.collection,
        series: selectedBook.series ?? "",
        seriesIndex: selectedBook.seriesIndex != null ? String(selectedBook.seriesIndex) : "",
        publisher: selectedBook.publisher ?? "",
        language: selectedBook.language ?? "",
        pubYear: selectedBook.pubYear != null ? String(selectedBook.pubYear) : "",
        tags: (selectedBook.tags ?? []).join(", "),
        description: selectedBook.description ?? "",
        customRows: Object.entries(selectedBook.customFields ?? {}).map(([key, value]) => ({
          key,
          value,
        })),
        percent: selectedBook.percentRead,
      });
      setMetaCandidates(null);
      setHealthReport(null);
    }
  }, [selectedBook?.id, selectedBook?.updatedAt]);

  useEffect(() => {
    if (collectionFilter !== "All" && !collections.includes(collectionFilter)) {
      setCollectionFilter("All");
    }
  }, [collections, collectionFilter]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const inInput =
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.tagName === "SELECT");
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        searchRef.current?.focus();
        searchRef.current?.select();
      } else if (e.key === "/" && !inInput) {
        e.preventDefault();
        searchRef.current?.focus();
      } else if ((e.key === "ArrowDown" || e.key === "ArrowUp") && !inInput && filteredBooks.length > 0) {
        const curIdx = filteredBooks.findIndex((b) => b.id === selectedBook?.id);
        const delta = e.key === "ArrowDown" ? 1 : -1;
        const nextIdx = curIdx < 0 ? 0 : Math.max(0, Math.min(filteredBooks.length - 1, curIdx + delta));
        if (nextIdx !== curIdx) {
          e.preventDefault();
          setSelectedId(filteredBooks[nextIdx].id);
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [filteredBooks, selectedBook?.id]);

  const toggleSort = (field: SortField) => {
    if (sortField === field) {
      setSortDir((prev) => (prev === "asc" ? "desc" : "asc"));
    } else {
      setSortField(field);
      setSortDir(field === "percentRead" ? "desc" : "asc");
    }
  };

  const toggleCheck = (id: string) => {
    setCheckedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const allVisibleChecked =
    filteredBooks.length > 0 && filteredBooks.every((b) => checkedIds.has(b.id));

  const toggleCheckAll = () => {
    if (allVisibleChecked) {
      setCheckedIds(new Set());
    } else {
      setCheckedIds(new Set(filteredBooks.map((b) => b.id)));
    }
  };

  const buildUpdatePayload = (
    overrides?: Partial<{
      title: string;
      authors: string;
      publisher: string | null;
      pubYear: number | null;
    }>,
  ) => {
    if (!selectedBook) return null;
    const parsedIdx = draft.seriesIndex.trim()
      ? Number.parseFloat(draft.seriesIndex.trim())
      : null;
    const parsedYear = draft.pubYear.trim() ? Number.parseInt(draft.pubYear.trim(), 10) : null;
    return {
      id: selectedBook.id,
      title: (overrides?.title ?? draft.title).trim() || selectedBook.title,
      authors: (overrides?.authors ?? draft.authors).trim() || "Unknown",
      publisher:
        overrides?.publisher !== undefined
          ? overrides.publisher
          : draft.publisher.trim() || null,
      language: draft.language.trim() || null,
      description: draft.description.trim() || null,
      pubYear:
        overrides?.pubYear !== undefined
          ? overrides.pubYear
          : parsedYear != null && Number.isFinite(parsedYear)
            ? parsedYear
            : null,
      tags: parseTagsInput(draft.tags),
      customFields: customRowsToMap(draft.customRows),
      collection: draft.collection.trim() || "Unsorted",
      series: draft.series.trim() ? draft.series.trim() : null,
      seriesIndex: parsedIdx != null && Number.isFinite(parsedIdx) ? parsedIdx : null,
      percentRead: Math.max(0, Math.min(100, Math.round(draft.percent))),
    };
  };

  const derivedDraftDecade = useMemo(() => computeDecadeLabel(draft.pubYear), [draft.pubYear]);

  const dirty = useMemo(() => {
    if (!selectedBook) return false;
    const prevSeriesIdx =
      selectedBook.seriesIndex != null ? String(selectedBook.seriesIndex) : "";
    const prevYear = selectedBook.pubYear != null ? String(selectedBook.pubYear) : "";
    const prevTags = (selectedBook.tags ?? []).join(", ");
    const prevCustomJson = JSON.stringify(selectedBook.customFields ?? {});
    const draftCustomJson = JSON.stringify(customRowsToMap(draft.customRows));
    return (
      draft.title !== selectedBook.title ||
      draft.authors !== selectedBook.authors ||
      draft.collection !== selectedBook.collection ||
      draft.series !== (selectedBook.series ?? "") ||
      draft.seriesIndex !== prevSeriesIdx ||
      draft.publisher !== (selectedBook.publisher ?? "") ||
      draft.language !== (selectedBook.language ?? "") ||
      draft.pubYear !== prevYear ||
      draft.tags !== prevTags ||
      draft.description !== (selectedBook.description ?? "") ||
      draftCustomJson !== prevCustomJson ||
      draft.percent !== selectedBook.percentRead
    );
  }, [selectedBook, draft]);

  const handleCreateCollection = async () => {
    const trimmed = newCollectionName.trim();
    if (!trimmed) return;
    setBusy(true);
    try {
      await libraryApi.createCollection(trimmed);
      await refreshLibrary();
      setCollectionFilter(trimmed);
      setCreatingCollection(false);
      setNewCollectionName("");
      notify("ok", `Collection "${trimmed}" created`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleDeleteCollection = async () => {
    if (collectionFilter === "All") return;
    const count = collectionCountMap.get(collectionFilter) ?? 0;
    const msg =
      count > 0
        ? `Delete collection "${collectionFilter}"?\n\nIts ${count} book${count === 1 ? "" : "s"} will be moved to "Unsorted".`
        : `Delete empty collection "${collectionFilter}"?`;
    if (!window.confirm(msg)) return;
    setBusy(true);
    try {
      await libraryApi.deleteCollection(collectionFilter);
      setCollectionFilter("All");
      await refreshLibrary();
      notify("ok", `Deleted collection "${collectionFilter}"`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleBulkUpdate = async (collection: string | null, percentRead: number | null) => {
    const ids = Array.from(checkedIds);
    if (ids.length === 0) return;
    setBusy(true);
    try {
      const n = await libraryApi.bulkUpdateBooks({ ids, collection, percentRead });
      await refreshLibrary();
      setCheckedIds(new Set());
      notify("ok", `Updated ${n} book${n === 1 ? "" : "s"}`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleBulkPolish = async () => {
    const ids = Array.from(checkedIds);
    if (ids.length === 0) return;
    setBusy(true);
    try {
      const res = await libraryApi.bulkPolishBooks(ids);
      await refreshLibrary();
      setCheckedIds(new Set());
      notify(
        res.failed > 0 ? "warn" : "ok",
        `Polished ${res.polished} EPUB${res.polished === 1 ? "" : "s"}${res.failed ? ` (${res.failed} failed)` : ""}`,
      );
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleBulkSend = async () => {
    if (!selectedDevice || checkedIds.size === 0) return;
    const ids = Array.from(checkedIds);
    setBusy(true);
    let sent = 0;
    try {
      for (const id of ids) {
        try {
          await devicesApi.sendBookToDevice(selectedDevice.kind, selectedDevice.mountPath, id);
          sent++;
        } catch {
          // continue sending remaining books
        }
      }
      await refreshDevices(true);
      setCheckedIds(new Set());
      notify(
        sent === ids.length ? "ok" : "warn",
        `Sent ${sent}/${ids.length} to ${selectedDevice.name}`,
      );
    } finally {
      setBusy(false);
    }
  };

  const handleBulkDelete = async () => {
    const ids = Array.from(checkedIds);
    if (ids.length === 0) return;
    if (!window.confirm(`Remove ${ids.length} selected book${ids.length === 1 ? "" : "s"}?`)) {
      return;
    }
    setBusy(true);
    try {
      const n = await libraryApi.bulkDeleteBooks(ids);
      setCheckedIds(new Set());
      setSelectedId(null);
      await refreshLibrary();
      notify("ok", `Removed ${n} book${n === 1 ? "" : "s"}`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSave = async () => {
    const payload = buildUpdatePayload();
    if (!payload) return;
    setBusy(true);
    try {
      const updated = await libraryApi.updateBook(payload);
      setSelectedId(updated.id);
      await refreshLibrary();
      notify("ok", "Changes saved");
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handlePolishBook = async () => {
    if (!selectedBook) return;
    setBusy(true);
    try {
      if (dirty) {
        const payload = buildUpdatePayload();
        if (payload) await libraryApi.updateBook(payload);
      }
      const res = await libraryApi.polishBook(selectedBook.id);
      await refreshLibrary();
      notify(
        "ok",
        res.replacedCover
          ? `Polished EPUB (cover embedded, ${res.removedOldCovers} old removed)`
          : "Polished EPUB (metadata embedded)",
      );
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleRecountWords = async () => {
    if (!selectedBook) return;
    setBusy(true);
    try {
      const updated = await libraryApi.recountBookWords(selectedBook.id);
      await refreshLibrary();
      notify(
        "ok",
        updated.wordCount != null
          ? `${updated.wordCount.toLocaleString()} words`
          : "Word count updated",
      );
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleFetchMetadata = async () => {
    if (!selectedBook) return;
    const query = `${draft.title} ${draft.authors}`.trim();
    if (!query) return;
    setBusy(true);
    try {
      const list = await libraryApi.searchOnlineMetadata(query);
      setMetaCandidates(list);
      if (list.length === 0) {
        notify("info", "No matches found on Open Library");
      }
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleApplyCandidate = async (cand: OnlineMetadataCandidate) => {
    const payload = buildUpdatePayload({
      title: cand.title,
      authors: cand.authors,
      publisher: cand.publisher ?? (draft.publisher.trim() || null),
      pubYear:
        cand.firstPublishYear ??
        (draft.pubYear.trim() ? Number.parseInt(draft.pubYear, 10) || null : null),
    });
    if (!payload) return;
    setBusy(true);
    try {
      const updated = await libraryApi.updateBook(payload);
      if (cand.coverUrl) {
        try {
          await libraryApi.applyOnlineCover(payload.id, cand.coverUrl);
        } catch {
          notify("warn", "Metadata updated, but cover download failed");
        }
      }
      setMetaCandidates(null);
      setSelectedId(updated.id);
      await refreshLibrary();
      notify("ok", "Metadata applied");
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleCheckHealth = async () => {
    if (!selectedBook) return;
    setBusy(true);
    try {
      const rep = await libraryApi.checkBookEpubHealth(selectedBook.id);
      setHealthReport(rep);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleChangeCover = async () => {
    if (!selectedBook) return;
    setBusy(true);
    try {
      const files = await systemApi.pickFiles(
        "Select cover image",
        "Images",
        ["jpg", "jpeg", "png", "webp"],
        false,
      );
      if (!files || files.length === 0) return;
      const updated = await libraryApi.updateBookCover(selectedBook.id, files[0]);
      setSelectedId(updated.id);
      await refreshLibrary();
      notify("ok", "Cover updated");
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSendToDevice = async () => {
    if (!selectedBook || !selectedDevice) return;
    setBusy(true);
    try {
      await devicesApi.sendBookToDevice(
        selectedDevice.kind,
        selectedDevice.mountPath,
        selectedBook.id,
      );
      await refreshDevices(true);
      notify("ok", `Sent to ${selectedDevice.name}`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async () => {
    if (!selectedBook) return;
    if (!window.confirm(`Remove "${selectedBook.title}" from this library?`)) return;
    setBusy(true);
    try {
      await libraryApi.deleteBook(selectedBook.id);
      setSelectedId(null);
      await refreshLibrary();
      notify("ok", "Book removed");
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex h-full w-full min-w-0 overflow-hidden">
      <CollectionsSidebar
        width={collectionsPane.width}
        totalBooks={books.length}
        collections={collections}
        collectionCountMap={collectionCountMap}
        collectionFilter={collectionFilter}
        onSelectCollection={setCollectionFilter}
        creatingCollection={creatingCollection}
        setCreatingCollection={setCreatingCollection}
        newCollectionName={newCollectionName}
        setNewCollectionName={setNewCollectionName}
        busy={busy}
        onCreateCollection={() => void handleCreateCollection()}
        onDeleteCollection={() => void handleDeleteCollection()}
      />

      <ResizeHandle
        label="Resize collections sidebar"
        direction={1}
        active={collectionsPane.isDragging}
        onPointerDown={collectionsPane.startResize}
        onNudge={collectionsPane.nudge}
        onReset={collectionsPane.reset}
      />

      <div className="flex min-w-0 flex-1 flex-col overflow-hidden bg-[var(--surface)]">
        <div className="flex min-h-12 shrink-0 flex-wrap items-center justify-between gap-x-2 gap-y-1.5 border-b border-[var(--line-row)] bg-[var(--surface)] px-4 py-1.5">
          <div className="flex shrink-0 items-center gap-1.5">
            <button
              type="button"
              disabled={busy}
              onClick={() => void onImportEpubs()}
              className="btn-primary flex h-8 items-center gap-1.5 px-3 text-[12px] font-medium whitespace-nowrap cursor-pointer"
            >
              <Plus className="h-3.5 w-3.5" />
              Add EPUB
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => void onImportCalibre()}
              className="flex h-8 items-center gap-1.5 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[12px] font-medium whitespace-nowrap hover:border-[var(--line)] cursor-pointer"
            >
              <FolderInput className="h-3.5 w-3.5" />
              Import from Calibre
            </button>
          </div>

          <div className="flex flex-wrap items-center gap-1.5">
            <div className="relative flex w-[136px] shrink-0 items-center">
              <Search className="pointer-events-none absolute left-2 h-3.5 w-3.5 text-[var(--ink-muted)]" />
              <input
                ref={searchRef}
                type="search"
                value={search}
                onChange={(e) => setSearch(e.target.value)}
                placeholder="Search..."
                className="h-8 w-full border border-[var(--line-soft)] bg-[var(--surface)] pl-7 pr-2 text-[12px] focus:border-[var(--line)]"
              />
            </div>

            <select
              aria-label="Reading status"
              value={statusFilter}
              onChange={(e) => setStatusFilter(e.target.value as StatusFilter)}
              className="h-8 shrink-0 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[12px] cursor-pointer"
            >
              <option value="all">All books</option>
              <option value="reading">Reading</option>
              <option value="read">Read</option>
              <option value="unread">Unread</option>
            </select>

            <button
              type="button"
              onClick={() => setFiltersOpen((v) => !v)}
              className={`flex h-8 shrink-0 items-center gap-1 border px-2 text-[12px] font-medium whitespace-nowrap cursor-pointer ${
                activeExtraFilterCount > 0
                  ? "border-[var(--accent)] bg-[var(--surface-alt)] text-[var(--ink)]"
                  : filtersOpen
                    ? "border-[var(--line)] bg-[var(--surface-alt)] text-[var(--ink)]"
                    : "border-[var(--line-soft)] bg-[var(--surface)] text-[var(--ink-2)] hover:border-[var(--line)]"
              }`}
            >
              <SlidersHorizontal className="h-3.5 w-3.5" />
              Filters{activeExtraFilterCount > 0 ? ` (${activeExtraFilterCount})` : ""}
            </button>

            <div className="flex shrink-0 border border-[var(--line-soft)]">
              <button
                type="button"
                onClick={() => setViewMode("table")}
                className={`flex h-8 items-center gap-1 px-2 text-[12px] font-medium whitespace-nowrap cursor-pointer ${
                  viewMode === "table"
                    ? "bg-[var(--btn-dark-bg)] text-[var(--btn-dark-ink)]"
                    : "bg-[var(--surface)] text-[var(--ink-2)] hover:bg-[var(--row-hover)]"
                }`}
              >
                <List className="h-3.5 w-3.5" />
                Table
              </button>
              <button
                type="button"
                onClick={() => setViewMode("covers")}
                className={`flex h-8 items-center gap-1 border-l border-[var(--line-soft)] px-2 text-[12px] font-medium whitespace-nowrap cursor-pointer ${
                  viewMode === "covers"
                    ? "bg-[var(--btn-dark-bg)] text-[var(--btn-dark-ink)]"
                    : "bg-[var(--surface)] text-[var(--ink-2)] hover:bg-[var(--row-hover)]"
                }`}
              >
                <LayoutGrid className="h-3.5 w-3.5" />
                Covers
              </button>
            </div>
          </div>
        </div>

        {filtersOpen && (
          <div className="flex shrink-0 flex-wrap items-center gap-2 border-b border-[var(--line-row)] bg-[var(--surface-alt)] px-5 py-2">
            <select
              aria-label="Filter by tag"
              value={tagFilter}
              onChange={(e) => setTagFilter(e.target.value)}
              className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[11px] cursor-pointer"
            >
              <option value="">All tags</option>
              {facets.tags.map((t) => (
                <option key={t} value={t}>
                  {t}
                </option>
              ))}
            </select>

            <select
              aria-label="Filter by decade"
              value={decadeFilter}
              onChange={(e) => setDecadeFilter(e.target.value)}
              className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[11px] cursor-pointer"
            >
              <option value="">All decades</option>
              {facets.decades.map((d) => (
                <option key={d} value={d}>
                  {d}
                </option>
              ))}
            </select>

            <select
              aria-label="Filter by custom field"
              value={customFilter}
              onChange={(e) => setCustomFilter(e.target.value)}
              className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[11px] cursor-pointer"
            >
              <option value="">All custom fields</option>
              {facets.customPairs.map((pair) => (
                <option key={pair} value={pair}>
                  {pair}
                </option>
              ))}
            </select>

            <select
              aria-label="Filter by length"
              value={lengthFilter}
              onChange={(e) => setLengthFilter(e.target.value as LengthFilter)}
              className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[11px] cursor-pointer"
            >
              <option value="all">Any length</option>
              <option value="short">Short (&lt;40k words)</option>
              <option value="medium">Medium (40k–100k)</option>
              <option value="long">Long (100k+ words)</option>
            </select>

            {activeExtraFilterCount > 0 && (
              <button
                type="button"
                onClick={() => {
                  setTagFilter("");
                  setDecadeFilter("");
                  setCustomFilter("");
                  setLengthFilter("all");
                }}
                className="ml-auto text-[11px] text-[var(--ink-muted)] hover:text-[var(--ink)] cursor-pointer"
              >
                Clear filters
              </button>
            )}
          </div>
        )}

        {checkedIds.size > 0 && (
          <div className="flex shrink-0 flex-wrap items-center justify-between gap-2 border-b border-[var(--line-soft)] bg-[var(--surface-alt)] px-5 py-2">
            <div className="flex items-center gap-2.5">
              <span className="mono tabular text-[12px] font-semibold">
                {checkedIds.size} selected
              </span>
              <div className="flex items-center">
                <select
                  aria-label="Move to collection"
                  value={bulkCollection}
                  onChange={(e) => setBulkCollection(e.target.value)}
                  className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[11px] cursor-pointer"
                >
                  {inspectorCollections.map((c) => (
                    <option key={c} value={c}>
                      {c}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void handleBulkUpdate(bulkCollection, null)}
                  className="h-7 border border-l-0 border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
                >
                  Move
                </button>
              </div>
              <button
                type="button"
                disabled={busy}
                onClick={() => void handleBulkUpdate(null, 100)}
                className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
              >
                Mark 100%
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={() => void handleBulkUpdate(null, 0)}
                className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
              >
                Mark 0%
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={() => void handleBulkPolish()}
                className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
              >
                Polish EPUBs
              </button>
              {selectedDevice && (
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void handleBulkSend()}
                  className="btn-primary h-7 px-2.5 text-[11px] font-medium cursor-pointer"
                >
                  Send to {selectedDevice.name}
                </button>
              )}
            </div>
            <div className="flex items-center gap-2">
              <button
                type="button"
                disabled={busy}
                onClick={() => void handleBulkDelete()}
                className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] text-[var(--err)] hover:border-[var(--err)] cursor-pointer"
              >
                Remove
              </button>
              <button
                type="button"
                onClick={() => setCheckedIds(new Set())}
                className="text-[11px] text-[var(--ink-muted)] hover:text-[var(--ink)] cursor-pointer"
              >
                Clear
              </button>
            </div>
          </div>
        )}

        <div className="min-h-0 flex-1 overflow-auto bg-[var(--surface)]">
          {filteredBooks.length === 0 ? (
            books.length === 0 ? (
              <div className="flex h-full items-center justify-center p-8">
                <div className="w-full max-w-[520px] border border-[var(--line-soft)] bg-[var(--surface-alt)] p-6 text-left">
                  <div className="flex items-center gap-2">
                    <span className="inline-block h-1.5 w-1.5 bg-[var(--accent)]" aria-hidden="true" />
                    <span className="mono text-[10px] uppercase tracking-[0.08em] text-[var(--ink-muted)]">
                      QUICK START
                    </span>
                  </div>
                  <h2 className="mt-2 text-[17px] font-semibold tracking-[-0.02em] text-[var(--ink)]">
                    Your library is empty
                  </h2>
                  <div className="mt-4 divide-y divide-[var(--line-row)] border border-[var(--line-row)] bg-[var(--surface)]">
                    <div className="flex items-baseline gap-3 px-3.5 py-2.5 text-[12px]">
                      <span className="mono text-[11px] font-semibold text-[var(--accent)]">01</span>
                      <span className="text-[var(--ink-2)]">
                        Add EPUB files, drag &amp; drop them here, or import from Calibre (read-only).
                      </span>
                    </div>
                    <div className="flex items-baseline gap-3 px-3.5 py-2.5 text-[12px]">
                      <span className="mono text-[11px] font-semibold text-[var(--accent)]">02</span>
                      <span className="text-[var(--ink-2)]">
                        Connect an e-reader over USB or start Wi-Fi Sync in the Devices tab.
                      </span>
                    </div>
                    <div className="flex items-baseline gap-3 px-3.5 py-2.5 text-[12px]">
                      <span className="mono text-[11px] font-semibold text-[var(--accent)]">03</span>
                      <span className="text-[var(--ink-2)]">
                        Mirror your library and portable CSV catalog from the Backup tab anytime.
                      </span>
                    </div>
                  </div>
                  <div className="mt-4 flex flex-wrap items-center gap-2">
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => void onImportEpubs()}
                      className="btn-primary h-8 px-3.5 text-[12px] font-medium cursor-pointer"
                    >
                      + Add EPUB
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => void onImportCalibre()}
                      className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-3.5 text-[12px] font-medium hover:border-[var(--line)] cursor-pointer"
                    >
                      Import from Calibre
                    </button>
                    <button
                      type="button"
                      onClick={onOpenGuide}
                      className="ml-auto text-[12px] text-[var(--ink-muted)] hover:text-[var(--ink)] cursor-pointer"
                    >
                      Quick guide
                    </button>
                  </div>
                </div>
              </div>
            ) : (
              <div className="flex h-full flex-col items-center justify-center gap-3 p-8 text-center">
                <p className="text-[13px] text-[var(--ink-muted)]">
                  {collectionFilter !== "All"
                    ? `No books in "${collectionFilter}" yet`
                    : "No matching books"}
                </p>
              </div>
            )
          ) : viewMode === "table" ? (
            <BookTable
              books={filteredBooks}
              selectedBookId={selectedBook?.id ?? null}
              checkedIds={checkedIds}
              allVisibleChecked={allVisibleChecked}
              sortField={sortField}
              sortDir={sortDir}
              onToggleSort={toggleSort}
              onToggleCheck={toggleCheck}
              onToggleCheckAll={toggleCheckAll}
              onSelectBook={setSelectedId}
            />
          ) : (
            <BookCoverGrid
              books={filteredBooks}
              selectedBookId={selectedBook?.id ?? null}
              onSelectBook={setSelectedId}
            />
          )}
        </div>
      </div>

      <ResizeHandle
        label="Resize book inspector"
        direction={-1}
        active={inspectorPane.isDragging}
        onPointerDown={inspectorPane.startResize}
        onNudge={inspectorPane.nudge}
        onReset={inspectorPane.reset}
      />

      <BookInspector
        width={inspectorPane.width}
        book={selectedBook}
        draft={draft}
        setDraft={setDraft}
        derivedDecade={derivedDraftDecade}
        dirty={dirty}
        busy={busy}
        inspectorCollections={inspectorCollections}
        moreMetaOpen={moreMetaOpen}
        setMoreMetaOpen={setMoreMetaOpen}
        healthReport={healthReport}
        setHealthReport={setHealthReport}
        metaCandidates={metaCandidates}
        setMetaCandidates={setMetaCandidates}
        connectedDevices={connectedDevices}
        selectedDevice={selectedDevice}
        onSelectTargetDevice={setTargetDeviceId}
        onSave={() => void handleSave()}
        onChangeCover={() => void handleChangeCover()}
        onRecountWords={() => void handleRecountWords()}
        onFetchMetadata={() => void handleFetchMetadata()}
        onApplyCandidate={(c) => void handleApplyCandidate(c)}
        onCheckHealth={() => void handleCheckHealth()}
        onPolish={() => void handlePolishBook()}
        onSendToDevice={() => void handleSendToDevice()}
        onDelete={() => void handleDelete()}
      />
    </div>
  );
}
