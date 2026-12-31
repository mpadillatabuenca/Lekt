import { X } from "lucide-react";
import type { Toast } from "../../types/common";

interface ToastBannerProps {
  toast: Toast;
  onDismiss: () => void;
}

export function ToastBanner({ toast, onDismiss }: ToastBannerProps) {
  return (
    <div
      role="status"
      className={`fixed bottom-3 right-3 z-50 flex max-w-md items-center gap-3 border px-3 py-2 text-[12px] ${
        toast.level === "err"
          ? "border-[var(--err)] bg-[var(--err-bg)] text-[var(--err)]"
          : toast.level === "warn"
            ? "border-[var(--warn)] bg-[var(--warn-bg)] text-[var(--warn)]"
            : toast.level === "ok"
              ? "border-[var(--line)] bg-[var(--surface)] text-[var(--ok)]"
              : "border-[var(--line)] bg-[var(--surface)] text-[var(--ink)]"
      }`}
    >
      <span className="truncate">{toast.message}</span>
      <button
        type="button"
        onClick={onDismiss}
        aria-label="Dismiss"
        className="shrink-0 opacity-70 hover:opacity-100 cursor-pointer"
      >
        <X className="h-3.5 w-3.5" />
      </button>
    </div>
  );
}
