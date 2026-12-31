import {
  ChevronDown,
  ChevronUp,
  ImagePlus,
  Plus,
  ShieldCheck,
  Sparkles,
  Trash2,
  Wand2,
  X,
} from "lucide-react";
import { formatReadingTime } from "../../../shared/lib/format";
import type { DeviceInfo } from "../../devices/types";
import type { Book, EpubHealthReport, OnlineMetadataCandidate } from "../types";

export interface BookDraftState {
  title: string;
  authors: string;
  collection: string;
  series: string;
  seriesIndex: string;
  publisher: string;
  language: string;
  pubYear: string;
  tags: string;
  description: string;
  customRows: { key: string; value: string }[];
  percent: number;
}

interface BookInspectorProps {
  width: number;
  book: Book | null;
  draft: BookDraftState;
  setDraft: React.Dispatch<React.SetStateAction<BookDraftState>>;
  derivedDecade: string | null;
  dirty: boolean;
  busy: boolean;
  inspectorCollections: string[];
  moreMetaOpen: boolean;
  setMoreMetaOpen: React.Dispatch<React.SetStateAction<boolean>>;
  healthReport: EpubHealthReport | null;
  setHealthReport: (r: EpubHealthReport | null) => void;
  metaCandidates: OnlineMetadataCandidate[] | null;
  setMetaCandidates: (c: OnlineMetadataCandidate[] | null) => void;
  connectedDevices: DeviceInfo[];
  selectedDevice: DeviceInfo | null;
  onSelectTargetDevice: (id: string) => void;
  onSave: () => void;
  onChangeCover: () => void;
  onRecountWords: () => void;
  onFetchMetadata: () => void;
  onApplyCandidate: (cand: OnlineMetadataCandidate) => void;
  onCheckHealth: () => void;
  onPolish: () => void;
  onSendToDevice: () => void;
  onDelete: () => void;
}

export function BookInspector({
  width,
  book,
  draft,
  setDraft,
  derivedDecade,
  dirty,
  busy,
  inspectorCollections,
  moreMetaOpen,
  setMoreMetaOpen,
  healthReport,
  setHealthReport,
  metaCandidates,
  setMetaCandidates,
  connectedDevices,
  selectedDevice,
  onSelectTargetDevice,
  onSave,
  onChangeCover,
  onRecountWords,
  onFetchMetadata,
  onApplyCandidate,
  onCheckHealth,
  onPolish,
  onSendToDevice,
  onDelete,
}: BookInspectorProps) {
  return (
    <aside
      style={{ width }}
      className="flex shrink-0 flex-col overflow-y-auto bg-[var(--surface-alt)] p-5"
    >
      {!book ? (
        <p className="text-[12px] text-[var(--ink-muted)]">Select a book to edit its details</p>
      ) : (
        <div className="flex flex-1 flex-col gap-3.5">
          <div className="flex gap-3">
            <div className="h-[114px] w-[76px] shrink-0 overflow-hidden border border-[var(--line-soft)] bg-[var(--paper)]">
              {book.coverDataUrl ? (
                <img
                  src={book.coverDataUrl}
                  alt={book.title}
                  className="h-full w-full object-cover"
                />
              ) : null}
            </div>
            <div className="flex min-w-0 flex-1 flex-col justify-between">
              <div className="min-w-0">
                <p className="line-clamp-2 text-[14px] font-bold leading-snug">{book.title}</p>
                <p className="mt-0.5 truncate text-[12px] text-[var(--ink-2)]">{book.authors}</p>
                {book.wordCount != null ? (
                  <p className="mono tabular mt-1 text-[10px] text-[var(--ink-muted)]">
                    {book.wordCount.toLocaleString()} words
                    {book.readingMinutes != null
                      ? ` · ${formatReadingTime(book.readingMinutes)}`
                      : ""}
                  </p>
                ) : (
                  <button
                    type="button"
                    disabled={busy}
                    onClick={onRecountWords}
                    className="mt-1 text-[10px] text-[var(--accent)] hover:underline cursor-pointer"
                  >
                    Count words
                  </button>
                )}
              </div>
              <button
                type="button"
                disabled={busy}
                onClick={onChangeCover}
                className="inline-flex h-7 w-fit items-center gap-1.5 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
              >
                <ImagePlus className="h-3.5 w-3.5" />
                Change cover
              </button>
            </div>
          </div>

          <div className="flex flex-col gap-2.5 border-t border-[var(--line-row)] pt-3">
            <label className="flex flex-col gap-1">
              <span className="text-[11px] font-medium text-[var(--ink-2)]">Title</span>
              <input
                type="text"
                value={draft.title}
                onChange={(e) => setDraft((d) => ({ ...d, title: e.target.value }))}
                className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[12px] focus:border-[var(--line)]"
              />
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-[11px] font-medium text-[var(--ink-2)]">Author</span>
              <input
                type="text"
                value={draft.authors}
                onChange={(e) => setDraft((d) => ({ ...d, authors: e.target.value }))}
                className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[12px] focus:border-[var(--line)]"
              />
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-[11px] font-medium text-[var(--ink-2)]">Collection</span>
              <select
                value={draft.collection}
                onChange={(e) => setDraft((d) => ({ ...d, collection: e.target.value }))}
                className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[12px] focus:border-[var(--line)] cursor-pointer"
              >
                {inspectorCollections.map((c) => (
                  <option key={c} value={c}>
                    {c}
                  </option>
                ))}
              </select>
            </label>

            <div className="grid grid-cols-[1fr_64px] gap-2">
              <label className="flex flex-col gap-1">
                <span className="text-[11px] font-medium text-[var(--ink-2)]">Series</span>
                <input
                  type="text"
                  value={draft.series}
                  onChange={(e) => setDraft((d) => ({ ...d, series: e.target.value }))}
                  placeholder="Optional"
                  className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[12px] focus:border-[var(--line)]"
                />
              </label>
              <label className="flex flex-col gap-1">
                <span className="text-[11px] font-medium text-[var(--ink-2)]">#</span>
                <input
                  type="number"
                  step="0.5"
                  min="0"
                  value={draft.seriesIndex}
                  onChange={(e) => setDraft((d) => ({ ...d, seriesIndex: e.target.value }))}
                  placeholder="1"
                  className="mono tabular h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[12px] focus:border-[var(--line)]"
                />
              </label>
            </div>

            <div className="grid grid-cols-[1fr_76px] gap-2">
              <label className="flex flex-col gap-1">
                <span className="flex items-baseline justify-between text-[11px] font-medium text-[var(--ink-2)]">
                  <span>Year</span>
                  {derivedDecade && (
                    <span className="mono text-[10px] font-normal text-[var(--ink-muted)]">
                      {derivedDecade}
                    </span>
                  )}
                </span>
                <input
                  type="number"
                  min="1000"
                  max="2100"
                  value={draft.pubYear}
                  onChange={(e) => setDraft((d) => ({ ...d, pubYear: e.target.value }))}
                  placeholder="1925"
                  className="mono tabular h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[12px] focus:border-[var(--line)]"
                />
              </label>
              <label className="flex flex-col gap-1">
                <span className="text-[11px] font-medium text-[var(--ink-2)]">Language</span>
                <input
                  type="text"
                  value={draft.language}
                  onChange={(e) => setDraft((d) => ({ ...d, language: e.target.value }))}
                  placeholder="en"
                  className="mono h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[12px] focus:border-[var(--line)]"
                />
              </label>
            </div>

            <label className="flex flex-col gap-1">
              <span className="text-[11px] font-medium text-[var(--ink-2)]">Publisher</span>
              <input
                type="text"
                value={draft.publisher}
                onChange={(e) => setDraft((d) => ({ ...d, publisher: e.target.value }))}
                placeholder="Optional"
                className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[12px] focus:border-[var(--line)]"
              />
            </label>

            <label className="flex flex-col gap-1">
              <span className="text-[11px] font-medium text-[var(--ink-2)]">Tags</span>
              <input
                type="text"
                value={draft.tags}
                onChange={(e) => setDraft((d) => ({ ...d, tags: e.target.value }))}
                placeholder="classic, favorite"
                className="h-8 border border-[var(--line-soft)] bg-[var(--surface)] px-2.5 text-[12px] focus:border-[var(--line)]"
              />
            </label>

            <button
              type="button"
              onClick={() => setMoreMetaOpen((v) => !v)}
              className="flex items-center justify-between border-t border-[var(--line-row)] pt-2 text-[11px] font-medium text-[var(--ink-muted)] hover:text-[var(--ink)] cursor-pointer"
            >
              <span>
                More metadata
                {draft.customRows.length > 0 ? ` (${draft.customRows.length})` : ""}
              </span>
              {moreMetaOpen ? (
                <ChevronUp className="h-3.5 w-3.5" />
              ) : (
                <ChevronDown className="h-3.5 w-3.5" />
              )}
            </button>

            {moreMetaOpen && (
              <div className="flex flex-col gap-2.5 pb-1">
                <label className="flex flex-col gap-1">
                  <span className="text-[11px] font-medium text-[var(--ink-2)]">Description</span>
                  <textarea
                    rows={3}
                    value={draft.description}
                    onChange={(e) => setDraft((d) => ({ ...d, description: e.target.value }))}
                    className="border border-[var(--line-soft)] bg-[var(--surface)] p-2 text-[12px] focus:border-[var(--line)] resize-y"
                  />
                </label>

                <div className="flex flex-col gap-1.5">
                  <div className="flex items-center justify-between">
                    <span className="text-[11px] font-medium text-[var(--ink-2)]">
                      Custom fields
                    </span>
                    <button
                      type="button"
                      onClick={() =>
                        setDraft((d) => ({
                          ...d,
                          customRows: [...d.customRows, { key: "", value: "" }],
                        }))
                      }
                      className="inline-flex items-center gap-0.5 text-[10px] text-[var(--accent)] hover:underline cursor-pointer"
                    >
                      <Plus className="h-3 w-3" />
                      Add
                    </button>
                  </div>
                  {draft.customRows.map((row, idx) => (
                    <div key={idx} className="grid grid-cols-[1fr_1fr_24px] gap-1">
                      <input
                        type="text"
                        value={row.key}
                        placeholder="Key"
                        onChange={(e) =>
                          setDraft((d) => ({
                            ...d,
                            customRows: d.customRows.map((r, i) =>
                              i === idx ? { ...r, key: e.target.value } : r,
                            ),
                          }))
                        }
                        className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[11px]"
                      />
                      <input
                        type="text"
                        value={row.value}
                        placeholder="Value"
                        onChange={(e) =>
                          setDraft((d) => ({
                            ...d,
                            customRows: d.customRows.map((r, i) =>
                              i === idx ? { ...r, value: e.target.value } : r,
                            ),
                          }))
                        }
                        className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[11px]"
                      />
                      <button
                        type="button"
                        aria-label="Remove field"
                        onClick={() =>
                          setDraft((d) => ({
                            ...d,
                            customRows: d.customRows.filter((_, i) => i !== idx),
                          }))
                        }
                        className="flex h-7 w-6 items-center justify-center border border-[var(--line-soft)] text-[var(--ink-muted)] hover:text-[var(--err)] cursor-pointer"
                      >
                        <X className="h-3 w-3" />
                      </button>
                    </div>
                  ))}
                </div>
              </div>
            )}

            <div className="grid grid-cols-3 gap-1.5 pt-0.5">
              <button
                type="button"
                disabled={busy}
                onClick={onFetchMetadata}
                className="inline-flex h-7 items-center justify-center gap-1 border border-[var(--line-soft)] bg-[var(--surface)] px-1.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
                title="Fetch metadata from Open Library"
              >
                <Sparkles className="h-3 w-3" />
                Fetch
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={onCheckHealth}
                className="inline-flex h-7 items-center justify-center gap-1 border border-[var(--line-soft)] bg-[var(--surface)] px-1.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
                title="Validate EPUB structure and XHTML"
              >
                <ShieldCheck className="h-3 w-3" />
                Check
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={onPolish}
                className="inline-flex h-7 items-center justify-center gap-1 border border-[var(--line-soft)] bg-[var(--surface)] px-1.5 text-[11px] font-medium hover:border-[var(--line)] cursor-pointer"
                title="Embed metadata & cover directly into the EPUB file"
              >
                <Wand2 className="h-3 w-3" />
                Polish
              </button>
            </div>

            {healthReport && (
              <div
                className={`border px-2.5 py-2 text-[11px] ${
                  healthReport.ok
                    ? healthReport.warnings.length > 0
                      ? "border-[var(--warn)] bg-[var(--warn-bg)] text-[var(--warn)]"
                      : "border-[var(--ok)] bg-[var(--surface)] text-[var(--ok)]"
                    : "border-[var(--err)] bg-[var(--err-bg)] text-[var(--err)]"
                }`}
              >
                <div className="flex items-center justify-between font-medium">
                  <span>
                    {healthReport.ok
                      ? `Valid · ${healthReport.chapterCount} ch.`
                      : `${healthReport.issues.length} issue(s)`}
                  </span>
                  <button
                    type="button"
                    onClick={() => setHealthReport(null)}
                    aria-label="Close report"
                    className="cursor-pointer opacity-70 hover:opacity-100"
                  >
                    <X className="h-3 w-3" />
                  </button>
                </div>
                {healthReport.issues.map((m, i) => (
                  <div key={`i-${i}`} className="mt-1 text-[10px]">
                    • {m}
                  </div>
                ))}
                {healthReport.warnings.map((m, i) => (
                  <div key={`w-${i}`} className="mt-1 text-[10px]">
                    • {m}
                  </div>
                ))}
              </div>
            )}

            {metaCandidates && metaCandidates.length > 0 && (
              <div className="flex flex-col border border-[var(--line-soft)] bg-[var(--surface)]">
                <div className="flex items-center justify-between border-b border-[var(--line-row)] px-2.5 py-1.5 text-[10px] font-medium text-[var(--ink-muted)]">
                  <span>Open Library matches</span>
                  <button
                    type="button"
                    onClick={() => setMetaCandidates(null)}
                    className="cursor-pointer hover:text-[var(--ink)]"
                  >
                    <X className="h-3 w-3" />
                  </button>
                </div>
                <div className="divide-y divide-[var(--line-row)]">
                  {metaCandidates.slice(0, 4).map((cand, idx) => (
                    <div key={idx} className="flex items-center justify-between gap-2 p-2">
                      <div className="min-w-0">
                        <div className="truncate text-[11px] font-medium">{cand.title}</div>
                        <div className="truncate text-[10px] text-[var(--ink-muted)]">
                          {cand.authors}
                          {cand.firstPublishYear ? ` · ${cand.firstPublishYear}` : ""}
                        </div>
                      </div>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => onApplyCandidate(cand)}
                        className="btn-primary h-6 shrink-0 px-2 text-[10px] font-medium cursor-pointer"
                      >
                        Apply
                      </button>
                    </div>
                  ))}
                </div>
              </div>
            )}

            <div className="flex flex-col gap-1.5 pt-1">
              <div className="flex items-baseline justify-between">
                <span className="text-[11px] font-medium text-[var(--ink-2)]">
                  Reading progress
                </span>
                <span className="mono tabular text-[13px] font-semibold">{draft.percent}%</span>
              </div>
              <input
                type="range"
                min={0}
                max={100}
                value={draft.percent}
                onChange={(e) => setDraft((d) => ({ ...d, percent: Number(e.target.value) }))}
                className="swiss-range"
              />
              <div className="grid grid-cols-3 border border-[var(--line-soft)]">
                {[0, 50, 100].map((v, idx) => (
                  <button
                    key={v}
                    type="button"
                    onClick={() => setDraft((d) => ({ ...d, percent: v }))}
                    className={`mono tabular h-6 text-[11px] cursor-pointer ${
                      idx > 0 ? "border-l border-[var(--line-soft)]" : ""
                    } ${
                      draft.percent === v
                        ? "bg-[var(--btn-dark-bg)] text-[var(--btn-dark-ink)]"
                        : "bg-[var(--surface)] text-[var(--ink-2)] hover:bg-[var(--row-hover)]"
                    }`}
                  >
                    {v}%
                  </button>
                ))}
              </div>
            </div>
          </div>

          <div className="mt-auto flex flex-col gap-2 pt-2">
            <button
              type="button"
              disabled={busy || !dirty}
              onClick={onSave}
              className="h-8 w-full border border-[var(--line)] bg-[var(--accent)] text-[12px] font-semibold text-white hover:bg-[var(--accent-hover)] cursor-pointer"
            >
              Save changes
            </button>

            {selectedDevice &&
              (connectedDevices.length === 1 ? (
                <button
                  type="button"
                  disabled={busy}
                  onClick={onSendToDevice}
                  className="btn-primary h-8 w-full truncate px-3 text-[12px] font-medium cursor-pointer"
                >
                  Send {selectedDevice.format} to {selectedDevice.name}
                </button>
              ) : (
                <div className="flex">
                  <select
                    aria-label="Target device"
                    value={selectedDevice.id}
                    onChange={(e) => onSelectTargetDevice(e.target.value)}
                    className="h-8 min-w-0 flex-1 border border-[var(--line)] bg-[var(--surface)] px-2 text-[11px] cursor-pointer"
                  >
                    {connectedDevices.map((d) => (
                      <option key={d.id} value={d.id}>
                        {d.name}
                      </option>
                    ))}
                  </select>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={onSendToDevice}
                    className="btn-primary h-8 shrink-0 border-l-0 px-3.5 text-[12px] font-medium cursor-pointer"
                  >
                    Send
                  </button>
                </div>
              ))}

            <div className="border-t border-[var(--line-row)] pt-2.5">
              <button
                type="button"
                disabled={busy}
                onClick={onDelete}
                className="inline-flex h-7 items-center gap-1.5 text-[11px] text-[var(--ink-muted)] hover:text-[var(--err)] cursor-pointer"
              >
                <Trash2 className="h-3.5 w-3.5" />
                Remove book
              </button>
            </div>
          </div>
        </div>
      )}
    </aside>
  );
}
