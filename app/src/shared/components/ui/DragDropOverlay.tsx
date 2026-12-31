import { Upload } from "lucide-react";

export function DragDropOverlay() {
  return (
    <div className="pointer-events-none fixed inset-0 z-50 flex items-center justify-center bg-[var(--paper)]/90 border-2 border-dashed border-[var(--accent)]">
      <div className="flex flex-col items-center gap-2 border border-[var(--line)] bg-[var(--surface)] px-8 py-6">
        <Upload className="h-6 w-6 text-[var(--accent)]" />
        <p className="text-[14px] font-semibold">Drop EPUB files to import</p>
      </div>
    </div>
  );
}
