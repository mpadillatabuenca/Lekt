import { useEffect, useState } from "react";
import { ArrowLeft, ArrowRight, Check, FolderInput, Plus, X } from "lucide-react";
import {
  ONBOARDING_STEP_COUNT,
  isLastOnboardingStep,
  nextOnboardingStep,
  prevOnboardingStep,
  type OnboardingStep,
} from "../state";

interface OnboardingModalProps {
  open: boolean;
  bookCount: number;
  activeProfile: string;
  busy: boolean;
  onClose: () => void;
  onImportEpubs: () => Promise<void>;
  onImportCalibre: () => Promise<void>;
}

const TRUST_GUARANTEES = [
  {
    title: "Local-first & private",
    body: "Books, covers, and SQLite stay on your computer. No accounts or telemetry.",
  },
  {
    title: "Read-only imports",
    body: "Calibre metadata.db and PocketBook databases are opened read-only and never altered.",
  },
  {
    title: "Automatic Kobo backups",
    body: "Every KoboReader.sqlite write or repair creates a timestamped backup first.",
  },
  {
    title: "DRM-free & zero mods",
    body: "No DRM removal and no Kobo firmware patches. Clean standard EPUB and KEPUB.",
  },
];

const TAB_GUIDE = [
  {
    tab: "Library",
    desc: "Edit metadata, covers, tags, custom fields, and Polish changes directly into the EPUB.",
  },
  {
    tab: "Devices",
    desc: "Sync over USB with Kobo, Kindle, PocketBook, or Boox — or run local Wi-Fi Sync (OPDS + KOSync).",
  },
  {
    tab: "Highlights",
    desc: "Browse Kobo annotations and Kindle My Clippings.txt, then export clean Markdown.",
  },
  {
    tab: "Backup",
    desc: "Mirror your library folder and export a portable CSV catalog to any folder or cloud drive.",
  },
];

const SHORTCUTS = [
  { key: "Ctrl+K / /", label: "Focus search" },
  { key: "↑ / ↓", label: "Navigate rows" },
  { key: "Drag borders", label: "Resize panes & columns" },
  { key: "Double-click border", label: "Reset default width" },
];

export function OnboardingModal({
  open,
  bookCount,
  activeProfile,
  busy,
  onClose,
  onImportEpubs,
  onImportCalibre,
}: OnboardingModalProps) {
  const [step, setStep] = useState<OnboardingStep>(0);

  useEffect(() => {
    if (open) {
      setStep(0);
    }
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && !busy) {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, busy, onClose]);

  if (!open) return null;

  const last = isLastOnboardingStep(step);

  return (
    <div
      className="fixed inset-0 z-40 flex items-center justify-center bg-[var(--paper)]/85 p-6"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget && !busy) {
          onClose();
        }
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="onboarding-title"
        className="flex w-full max-w-[600px] flex-col border border-[var(--line)] bg-[var(--surface)]"
      >
        <div className="flex items-center justify-between border-b border-[var(--line-row)] bg-[var(--surface-alt)] px-6 py-3.5">
          <div className="flex items-center gap-2">
            <span className="inline-block h-2 w-2 bg-[var(--accent)]" aria-hidden="true" />
            <span className="mono text-[10px] uppercase tracking-[0.08em] text-[var(--ink-muted)]">
              LEKT · QUICK GUIDE
            </span>
          </div>
          <div className="flex items-center gap-3">
            <span className="mono tabular text-[11px] text-[var(--ink-muted)]">
              0{step + 1} / 0{ONBOARDING_STEP_COUNT}
            </span>
            <button
              type="button"
              disabled={busy}
              onClick={onClose}
              aria-label="Close guide"
              title="Close guide"
              className="flex h-6 w-6 items-center justify-center text-[var(--ink-2)] hover:bg-[var(--row-hover)] hover:text-[var(--ink)] cursor-pointer"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>

        <div className="grid grid-cols-3 gap-px bg-[var(--line-row)]" aria-hidden="true">
          {[0, 1, 2].map((i) => (
            <div
              key={i}
              className={`h-[2px] ${i <= step ? "bg-[var(--accent)]" : "bg-[var(--line-row)]"}`}
            />
          ))}
        </div>

        <div className="min-h-[296px] px-6 py-6">
          {step === 0 && (
            <div>
              <h2
                id="onboarding-title"
                className="text-[19px] font-semibold tracking-[-0.02em] text-[var(--ink)]"
              >
                A calm, local-first home for your EPUBs
              </h2>
              <p className="mt-1.5 text-[13px] text-[var(--ink-2)]">
                Organize your library once and keep Kobo, Kindle, PocketBook, Boox, and KOReader in
                sync — with zero clutter.
              </p>

              <div className="mt-5 grid grid-cols-2 gap-px border border-[var(--line-row)] bg-[var(--line-row)]">
                {TRUST_GUARANTEES.map((item) => (
                  <div key={item.title} className="bg-[var(--surface)] p-3.5">
                    <div className="flex items-center gap-2">
                      <span
                        className="inline-block h-1.5 w-1.5 shrink-0 bg-[var(--accent)]"
                        aria-hidden="true"
                      />
                      <h3 className="text-[12px] font-semibold text-[var(--ink)]">{item.title}</h3>
                    </div>
                    <p className="mt-1 text-[11.5px] leading-[1.45] text-[var(--ink-2)]">
                      {item.body}
                    </p>
                  </div>
                ))}
              </div>
            </div>
          )}

          {step === 1 && (
            <div>
              <h2
                id="onboarding-title"
                className="text-[19px] font-semibold tracking-[-0.02em] text-[var(--ink)]"
              >
                Add books to “{activeProfile}”
              </h2>
              <p className="mt-1.5 text-[13px] text-[var(--ink-2)]">
                Import an existing Calibre library, pick EPUB files, or continue with an empty shelf
                and drag files in later.
              </p>

              <div className="mt-5 flex flex-col gap-2.5">
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void onImportCalibre()}
                  className="flex w-full items-center justify-between gap-4 border border-[var(--line-soft)] bg-[var(--surface)] px-4 py-3.5 text-left transition-colors hover:border-[var(--line)] hover:bg-[var(--row-hover)] cursor-pointer"
                >
                  <div className="flex items-start gap-3">
                    <FolderInput className="mt-0.5 h-4 w-4 shrink-0 text-[var(--accent)]" />
                    <div>
                      <div className="text-[13px] font-semibold text-[var(--ink)]">
                        Import from Calibre (read-only)
                      </div>
                      <div className="mt-0.5 text-[11.5px] text-[var(--ink-2)]">
                        Copies EPUBs, covers, series, collections, and progress without touching
                        Calibre.
                      </div>
                    </div>
                  </div>
                  <span className="shrink-0 border border-[var(--line-soft)] bg-[var(--surface-alt)] px-2.5 py-1 text-[11px] font-medium text-[var(--ink)]">
                    Choose folder
                  </span>
                </button>

                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void onImportEpubs()}
                  className="flex w-full items-center justify-between gap-4 border border-[var(--line-soft)] bg-[var(--surface)] px-4 py-3.5 text-left transition-colors hover:border-[var(--line)] hover:bg-[var(--row-hover)] cursor-pointer"
                >
                  <div className="flex items-start gap-3">
                    <Plus className="mt-0.5 h-4 w-4 shrink-0 text-[var(--accent)]" />
                    <div>
                      <div className="text-[13px] font-semibold text-[var(--ink)]">
                        Add EPUB files
                      </div>
                      <div className="mt-0.5 text-[11.5px] text-[var(--ink-2)]">
                        Choose one or more .epub files from disk, or drag and drop them anywhere in
                        Lekt.
                      </div>
                    </div>
                  </div>
                  <span className="shrink-0 border border-[var(--line-soft)] bg-[var(--surface-alt)] px-2.5 py-1 text-[11px] font-medium text-[var(--ink)]">
                    Browse EPUBs
                  </span>
                </button>
              </div>

              <div className="mt-4 flex items-center justify-between border border-[var(--line-row)] bg-[var(--surface-alt)] px-3.5 py-2.5 text-[12px]">
                <div className="flex items-center gap-2 text-[var(--ink-2)]">
                  <span
                    className={`inline-block h-1.5 w-1.5 ${
                      bookCount > 0 ? "bg-[var(--ok)]" : "bg-[var(--line-soft)]"
                    }`}
                    aria-hidden="true"
                  />
                  <span>
                    {bookCount > 0
                      ? `${bookCount} book${bookCount === 1 ? "" : "s"} currently in ${activeProfile}.`
                      : "Library is empty — you can skip and drop EPUBs anytime."}
                  </span>
                </div>
              </div>
            </div>
          )}

          {step === 2 && (
            <div>
              <h2
                id="onboarding-title"
                className="text-[19px] font-semibold tracking-[-0.02em] text-[var(--ink)]"
              >
                Four tabs, built for speed
              </h2>

              <div className="mt-4 divide-y divide-[var(--line-row)] border border-[var(--line-row)]">
                {TAB_GUIDE.map((row) => (
                  <div key={row.tab} className="grid grid-cols-[96px_1fr] items-baseline gap-3 px-3.5 py-2.5">
                    <span className="mono text-[11.5px] font-semibold text-[var(--ink)]">
                      {row.tab}
                    </span>
                    <span className="text-[12px] text-[var(--ink-2)]">{row.desc}</span>
                  </div>
                ))}
              </div>

              <div className="mt-4 grid grid-cols-2 gap-x-4 gap-y-1.5 border border-[var(--line-row)] bg-[var(--surface-alt)] px-3.5 py-2.5 text-[11px] text-[var(--ink-2)]">
                {SHORTCUTS.map((sc) => (
                  <div key={sc.key} className="flex items-center justify-between gap-2">
                    <span className="mono text-[10.5px] font-medium text-[var(--ink)]">
                      {sc.key}
                    </span>
                    <span className="text-[var(--ink-muted)]">{sc.label}</span>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>

        <div className="flex items-center justify-between border-t border-[var(--line-row)] bg-[var(--surface-alt)] px-6 py-3.5">
          <button
            type="button"
            disabled={busy}
            onClick={onClose}
            className="text-[12px] text-[var(--ink-muted)] hover:text-[var(--ink)] cursor-pointer"
          >
            Skip
          </button>

          <div className="flex items-center gap-2">
            {step > 0 && (
              <button
                type="button"
                disabled={busy}
                onClick={() => setStep((prev) => prevOnboardingStep(prev))}
                className="flex h-8 items-center gap-1.5 border border-[var(--line-soft)] bg-[var(--surface)] px-3 text-[12px] font-medium text-[var(--ink)] hover:border-[var(--line)] cursor-pointer"
              >
                <ArrowLeft className="h-3.5 w-3.5" />
                Back
              </button>
            )}

            {last ? (
              <button
                type="button"
                disabled={busy}
                onClick={onClose}
                className="flex h-8 items-center gap-1.5 border border-[var(--line)] bg-[var(--accent)] px-3.5 text-[12px] font-semibold text-white hover:bg-[var(--accent-hover)] cursor-pointer"
              >
                <Check className="h-3.5 w-3.5" />
                Start using Lekt
              </button>
            ) : (
              <button
                type="button"
                disabled={busy}
                onClick={() => setStep((prev) => nextOnboardingStep(prev))}
                className="btn-primary flex h-8 items-center gap-1.5 px-3.5 text-[12px] font-medium cursor-pointer"
              >
                Next
                <ArrowRight className="h-3.5 w-3.5" />
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
