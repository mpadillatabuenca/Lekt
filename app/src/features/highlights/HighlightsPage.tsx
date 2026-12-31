import { useEffect, useMemo, useState } from "react";
import { Copy, Download, FileText, RefreshCw, Search } from "lucide-react";
import { extractErrorMessage } from "../../shared/lib/tauri";
import type { Toast } from "../../shared/types/common";
import type { DeviceInfo } from "../devices/types";
import { systemApi } from "../system/api";
import { highlightsApi } from "./api";
import {
  filterHighlights,
  formatBookHighlightsMarkdown,
  formatHighlightMarkdown,
  groupHighlightsByBook,
} from "./formatters";
import type { HighlightItem } from "./types";

interface HighlightsPageProps {
  devices: DeviceInfo[];
  busy: boolean;
  setBusy: (v: boolean) => void;
  notify: (level: Toast["level"], message: string) => void;
}

const FILE_SOURCE = "__file__";

export function HighlightsPage({ devices, busy, setBusy, notify }: HighlightsPageProps) {
  const highlightDevices = useMemo(
    () =>
      devices.filter(
        (d) =>
          d.connected && (d.kind === "kobo" || d.kind === "kindle" || d.highlightCount > 0),
      ),
    [devices],
  );

  const [sourceId, setSourceId] = useState<string>(highlightDevices[0]?.id ?? FILE_SOURCE);
  const [items, setItems] = useState<HighlightItem[]>([]);
  const [query, setQuery] = useState("");
  const [groupMode, setGroupMode] = useState<"book" | "flat">("book");

  useEffect(() => {
    if (sourceId !== FILE_SOURCE && !highlightDevices.some((d) => d.id === sourceId)) {
      setSourceId(highlightDevices[0]?.id ?? FILE_SOURCE);
    }
  }, [highlightDevices, sourceId]);

  const activeDevice =
    sourceId === FILE_SOURCE ? null : highlightDevices.find((d) => d.id === sourceId) ?? null;

  const loadFromDevice = async (dev: DeviceInfo) => {
    setBusy(true);
    try {
      const list = await highlightsApi.getDeviceHighlights(dev.kind, dev.mountPath);
      setItems(list);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  useEffect(() => {
    if (activeDevice) {
      void loadFromDevice(activeDevice);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [activeDevice?.id]);

  const handleLoadKindleFile = async () => {
    setBusy(true);
    try {
      const files = await systemApi.pickFiles(
        "Select My Clippings.txt",
        "Text files",
        ["txt"],
        false,
      );
      if (!files || files.length === 0) return;
      const list = await highlightsApi.parseKindleClippings(files[0]);
      setSourceId(FILE_SOURCE);
      setItems(list);
      notify("ok", `Loaded ${list.length} highlights`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const filtered = useMemo(() => filterHighlights(items, query), [items, query]);
  const groupedByBook = useMemo(() => groupHighlightsByBook(filtered), [filtered]);

  const copyMarkdown = async (text: string, label: string) => {
    try {
      await navigator.clipboard.writeText(text);
      notify("ok", `Copied ${label}`);
    } catch {
      notify("warn", "Could not access clipboard");
    }
  };

  const handleExportMarkdown = async () => {
    if (filtered.length === 0) return;
    setBusy(true);
    try {
      const dir = await systemApi.pickFolder("Select export folder");
      if (!dir) return;
      const res = await highlightsApi.exportHighlightsListMarkdown(filtered, dir);
      notify("ok", `Exported ${res.filesWritten} file${res.filesWritten === 1 ? "" : "s"}`);
    } catch (err) {
      notify("err", extractErrorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex h-full w-full flex-col overflow-hidden bg-[var(--surface)]">
      <div className="flex h-12 shrink-0 items-center justify-between gap-3 border-b border-[var(--line-row)] bg-[var(--surface)] px-5">
        <div className="flex items-center gap-2">
          <div className="flex border border-[var(--line-soft)]">
            {highlightDevices.map((dev, idx) => (
              <button
                key={dev.id}
                type="button"
                onClick={() => setSourceId(dev.id)}
                className={`h-8 px-3 text-[12px] font-medium cursor-pointer ${
                  idx > 0 ? "border-l border-[var(--line-soft)]" : ""
                } ${
                  sourceId === dev.id
                    ? "bg-[var(--btn-dark-bg)] text-[var(--btn-dark-ink)]"
                    : "bg-[var(--surface)] text-[var(--ink-2)] hover:bg-[var(--row-hover)]"
                }`}
              >
                {dev.name}
              </button>
            ))}
            <button
              type="button"
              onClick={() => setSourceId(FILE_SOURCE)}
              className={`h-8 px-3 text-[12px] font-medium cursor-pointer ${
                highlightDevices.length > 0 ? "border-l border-[var(--line-soft)]" : ""
              } ${
                sourceId === FILE_SOURCE
                  ? "bg-[var(--btn-dark-bg)] text-[var(--btn-dark-ink)]"
                  : "bg-[var(--surface)] text-[var(--ink-2)] hover:bg-[var(--row-hover)]"
              }`}
            >
              Kindle .txt
            </button>
          </div>

          {activeDevice ? (
            <button
              type="button"
              disabled={busy}
              onClick={() => void loadFromDevice(activeDevice)}
              className="flex h-8 items-center gap-1.5 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
            >
              <RefreshCw className="h-3 w-3" />
              Reload
            </button>
          ) : (
            <button
              type="button"
              disabled={busy}
              onClick={() => void handleLoadKindleFile()}
              className="flex h-8 items-center gap-1.5 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
            >
              <FileText className="h-3 w-3" />
              Load .txt
            </button>
          )}
        </div>

        <div className="flex items-center gap-2">
          <div className="flex border border-[var(--line-soft)]">
            <button
              type="button"
              onClick={() => setGroupMode("book")}
              className={`h-8 px-2.5 text-[11px] font-medium cursor-pointer ${
                groupMode === "book"
                  ? "bg-[var(--btn-dark-bg)] text-[var(--btn-dark-ink)]"
                  : "bg-[var(--surface)] text-[var(--ink-2)] hover:bg-[var(--row-hover)]"
              }`}
            >
              By book
            </button>
            <button
              type="button"
              onClick={() => setGroupMode("flat")}
              className={`h-8 border-l border-[var(--line-soft)] px-2.5 text-[11px] font-medium cursor-pointer ${
                groupMode === "flat"
                  ? "bg-[var(--btn-dark-bg)] text-[var(--btn-dark-ink)]"
                  : "bg-[var(--surface)] text-[var(--ink-2)] hover:bg-[var(--row-hover)]"
              }`}
            >
              Flat
            </button>
          </div>

          <div className="relative flex items-center">
            <Search className="pointer-events-none absolute left-2.5 h-3.5 w-3.5 text-[var(--ink-muted)]" />
            <input
              type="search"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Filter..."
              className="h-8 w-44 border border-[var(--line-soft)] bg-[var(--surface)] pl-8 pr-2 text-[12px] focus:border-[var(--line)]"
            />
          </div>

          <button
            type="button"
            disabled={busy || filtered.length === 0}
            onClick={() => void handleExportMarkdown()}
            className="flex h-8 items-center gap-1.5 border border-[var(--line)] bg-[var(--accent)] px-3 text-[12px] font-semibold text-white hover:bg-[var(--accent-hover)] cursor-pointer"
          >
            <Download className="h-3.5 w-3.5" />
            Export Markdown
          </button>
        </div>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto">
        {filtered.length === 0 ? (
          <div className="flex h-full items-center justify-center p-8">
            <p className="text-[13px] text-[var(--ink-muted)]">No highlights</p>
          </div>
        ) : groupMode === "book" ? (
          <div className="mx-auto flex max-w-3xl flex-col gap-5 p-6">
            {groupedByBook.map((group) => (
              <section
                key={`${group.title}-${group.author}`}
                className="border border-[var(--line-soft)] bg-[var(--surface)]"
              >
                <div className="flex items-center justify-between gap-4 border-b border-[var(--line-row)] bg-[var(--surface-alt)] px-4 py-2.5">
                  <div className="min-w-0 truncate">
                    <span className="text-[13px] font-semibold">{group.title}</span>
                    <span className="ml-2 text-[12px] text-[var(--ink-2)]">{group.author}</span>
                    <span className="mono tabular ml-2 text-[11px] text-[var(--ink-muted)]">
                      {group.items.length}
                    </span>
                  </div>
                  <button
                    type="button"
                    onClick={() =>
                      void copyMarkdown(formatBookHighlightsMarkdown(group), `"${group.title}"`)
                    }
                    className="inline-flex h-7 shrink-0 items-center gap-1 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
                  >
                    <Copy className="h-3 w-3" />
                    Copy Markdown
                  </button>
                </div>

                <div className="divide-y divide-[var(--line-row)]">
                  {group.items.map((h) => (
                    <article key={h.bookmarkId} className="p-4">
                      <div className="flex items-start justify-between gap-3">
                        <blockquote className="flex-1 border-l-2 border-[var(--accent)] pl-3 text-[13px] leading-relaxed text-[var(--ink)]">
                          {h.text}
                        </blockquote>
                        <button
                          type="button"
                          onClick={() => void copyMarkdown(formatHighlightMarkdown(h), "quote")}
                          aria-label="Copy quote"
                          title="Copy quote as Markdown"
                          className="flex h-7 w-7 shrink-0 items-center justify-center border border-[var(--line-soft)] text-[var(--ink-muted)] hover:border-[var(--line)] hover:text-[var(--ink)] cursor-pointer"
                        >
                          <Copy className="h-3 w-3" />
                        </button>
                      </div>
                      {h.annotation && (
                        <p className="mt-2 bg-[var(--paper)] px-2.5 py-1.5 text-[12px] text-[var(--ink-2)]">
                          {h.annotation}
                        </p>
                      )}
                      <div className="mono tabular mt-2 text-[10px] text-[var(--ink-muted)]">
                        {h.dateCreated.slice(0, 10) || "—"}
                      </div>
                    </article>
                  ))}
                </div>
              </section>
            ))}
          </div>
        ) : (
          <div className="mx-auto max-w-3xl divide-y divide-[var(--line-row)] px-5">
            {filtered.map((h) => (
              <article key={h.bookmarkId} className="py-4">
                <div className="flex items-baseline justify-between gap-4">
                  <div className="min-w-0 truncate text-[12px] font-semibold">
                    {h.bookTitle}
                    <span className="ml-2 font-normal text-[var(--ink-2)]">{h.author}</span>
                  </div>
                  <div className="flex shrink-0 items-center gap-2">
                    <span className="mono tabular text-[11px] text-[var(--ink-muted)]">
                      {h.dateCreated.slice(0, 10) || "—"}
                    </span>
                    <button
                      type="button"
                      onClick={() => void copyMarkdown(formatHighlightMarkdown(h), "quote")}
                      aria-label="Copy quote"
                      className="flex h-6 w-6 items-center justify-center border border-[var(--line-soft)] text-[var(--ink-muted)] hover:border-[var(--line)] hover:text-[var(--ink)] cursor-pointer"
                    >
                      <Copy className="h-3 w-3" />
                    </button>
                  </div>
                </div>
                <blockquote className="mt-2 border-l-2 border-[var(--accent)] pl-3 text-[13px] leading-relaxed text-[var(--ink)]">
                  {h.text}
                </blockquote>
                {h.annotation && (
                  <p className="mt-2 bg-[var(--paper)] px-2.5 py-1.5 text-[12px] text-[var(--ink-2)]">
                    {h.annotation}
                  </p>
                )}
              </article>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
