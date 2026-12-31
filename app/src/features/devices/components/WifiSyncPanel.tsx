import { Copy } from "lucide-react";
import type { WifiServerStatus } from "../types";

interface WifiSyncPanelProps {
  wifiStatus: WifiServerStatus | null;
  portInput: string;
  busy: boolean;
  onPortChange: (v: string) => void;
  onToggleWifi: () => void;
  onCopyUrl: (url: string) => void;
}

export function WifiSyncPanel({
  wifiStatus,
  portInput,
  busy,
  onPortChange,
  onToggleWifi,
  onCopyUrl,
}: WifiSyncPanelProps) {
  return (
    <section className="w-full max-w-2xl border border-[var(--line-soft)] bg-[var(--surface)]">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--line-row)] px-5 py-4">
        <div className="flex items-center gap-3">
          <h2 className="text-[15px] font-semibold">Wi-Fi Sync</h2>
          <span
            className={`mono text-[11px] font-semibold ${
              wifiStatus?.running ? "text-[var(--ok)]" : "text-[var(--ink-muted)]"
            }`}
          >
            {wifiStatus?.running ? "Running" : "Stopped"}
          </span>
        </div>
        <div className="flex items-center gap-2">
          <input
            aria-label="Port"
            type="number"
            min={1024}
            max={65535}
            disabled={busy || wifiStatus?.running}
            value={portInput}
            onChange={(e) => onPortChange(e.target.value)}
            className="mono tabular h-8 w-20 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[12px]"
          />
          <button
            type="button"
            disabled={busy}
            onClick={onToggleWifi}
            className={`h-8 border border-[var(--line)] px-4 text-[12px] font-semibold cursor-pointer ${
              wifiStatus?.running
                ? "bg-[var(--surface)] text-[var(--ink)] hover:bg-[var(--row-hover)]"
                : "bg-[var(--accent)] text-white hover:bg-[var(--accent-hover)]"
            }`}
          >
            {wifiStatus?.running ? "Stop server" : "Start server"}
          </button>
        </div>
      </div>

      {!wifiStatus?.running && (
        <div className="border-b border-[var(--line-soft)] px-5 py-3 text-[12px] text-[var(--ink-2)]">
          Share books over your local Wi-Fi via browser, OPDS, or KOReader.
        </div>
      )}

      {wifiStatus?.running && (
        <div className="divide-y divide-[var(--line-row)] border-b border-[var(--line-soft)]">
          {[
            { label: "Web", url: wifiStatus.webUrl },
            { label: "OPDS", url: wifiStatus.opdsUrl },
            { label: "KOReader", url: wifiStatus.kosyncUrl },
          ].map((row) => (
            <div key={row.label} className="flex items-center justify-between gap-3 px-5 py-2.5">
              <span className="w-20 shrink-0 text-[11px] text-[var(--ink-muted)]">{row.label}</span>
              <span className="mono min-w-0 flex-1 truncate text-[12px]">{row.url}</span>
              <button
                type="button"
                onClick={() => onCopyUrl(row.url)}
                aria-label={`Copy ${row.label} URL`}
                className="flex h-7 w-7 shrink-0 items-center justify-center border border-[var(--line-soft)] hover:border-[var(--line)] cursor-pointer"
              >
                <Copy className="h-3 w-3" />
              </button>
            </div>
          ))}
        </div>
      )}

      {wifiStatus && wifiStatus.syncedItems.length > 0 && (
        <table className="w-full border-collapse text-left">
          <thead className="border-b border-[var(--line-soft)] bg-[var(--surface-alt)]">
            <tr>
              <th className="px-5 py-2 text-[11px] font-medium text-[var(--ink-muted)]">Document</th>
              <th className="px-4 py-2 text-[11px] font-medium text-[var(--ink-muted)]">Device</th>
              <th className="w-16 px-5 py-2 text-right text-[11px] font-medium text-[var(--ink-muted)]">
                %
              </th>
            </tr>
          </thead>
          <tbody>
            {wifiStatus.syncedItems.map((item) => (
              <tr key={item.document} className="border-b border-[var(--line-row)] last:border-b-0">
                <td className="max-w-[260px] truncate px-5 py-2 text-[12px]">
                  {item.bookTitle || item.document}
                </td>
                <td className="px-4 py-2 text-[12px] text-[var(--ink-2)]">{item.device || "—"}</td>
                <td className="mono tabular px-5 py-2 text-right text-[12px]">
                  {Math.round(item.percentage)}%
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}
