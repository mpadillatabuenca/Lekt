import { HelpCircle, Moon, Sun } from "lucide-react";
import { ProfileSwitcher } from "../../../features/profiles/components/ProfileSwitcher";
import type { NavTab } from "../../types/common";

interface AppHeaderProps {
  tab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  activeProfile: string;
  profiles: string[];
  hasLibrary: boolean;
  busy: boolean;
  theme: "light" | "dark";
  onToggleTheme: () => void;
  onOpenGuide: () => void;
  statusLabel: string;
  statusHealthy: "ok" | "err" | "off";
  onStatusClick: () => void;
  showQuickSync: boolean;
  onQuickSync: () => void;
  onSwitchProfile: (name: string) => Promise<void>;
  onCreateProfile: (name: string) => Promise<void>;
}

const TABS: { id: NavTab; label: string }[] = [
  { id: "library", label: "Library" },
  { id: "devices", label: "Devices" },
  { id: "highlights", label: "Highlights" },
  { id: "backup", label: "Backup" },
];

export function AppHeader({
  tab,
  onSelectTab,
  activeProfile,
  profiles,
  hasLibrary,
  busy,
  theme,
  onToggleTheme,
  onOpenGuide,
  statusLabel,
  statusHealthy,
  onStatusClick,
  showQuickSync,
  onQuickSync,
  onSwitchProfile,
  onCreateProfile,
}: AppHeaderProps) {
  return (
    <header className="flex h-11 shrink-0 items-stretch justify-between border-b border-[var(--line-soft)] bg-[var(--surface-alt)]">
      <div className="flex items-stretch">
        <div className="flex items-center border-r border-[var(--line-soft)] px-4">
          <span className="text-[14px] font-bold tracking-[-0.03em] whitespace-nowrap">Lekt</span>
        </div>

        <ProfileSwitcher
          activeProfile={activeProfile}
          profiles={profiles}
          disabled={busy || !hasLibrary}
          onSwitch={onSwitchProfile}
          onCreate={onCreateProfile}
        />

        <nav className="flex items-stretch" aria-label="Main">
          {TABS.map((t) => {
            const active = tab === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => onSelectTab(t.id)}
                className={`relative flex items-center px-3.5 text-[12px] font-medium transition-colors cursor-pointer ${
                  active
                    ? "text-[var(--ink)]"
                    : "text-[var(--ink-muted)] hover:text-[var(--ink)]"
                }`}
              >
                {t.label}
                {active && (
                  <span
                    className="absolute inset-x-0 bottom-0 h-[2px] bg-[var(--accent)]"
                    aria-hidden="true"
                  />
                )}
              </button>
            );
          })}
        </nav>
      </div>

      <div className="flex items-stretch">
        <button
          type="button"
          onClick={onOpenGuide}
          aria-label="Quick guide"
          title="Quick guide"
          className="flex w-10 items-center justify-center border-l border-[var(--line-soft)] text-[var(--ink-2)] hover:bg-[var(--row-hover)] hover:text-[var(--ink)] cursor-pointer"
        >
          <HelpCircle className="h-3.5 w-3.5" />
        </button>

        <button
          type="button"
          onClick={onToggleTheme}
          aria-label={theme === "dark" ? "Switch to light mode" : "Switch to dark mode"}
          title={theme === "dark" ? "Light mode" : "Dark mode"}
          className="flex w-10 items-center justify-center border-l border-[var(--line-soft)] text-[var(--ink-2)] hover:bg-[var(--row-hover)] hover:text-[var(--ink)] cursor-pointer"
        >
          {theme === "dark" ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
        </button>

        <button
          type="button"
          disabled={busy}
          onClick={onStatusClick}
          className="flex items-center gap-2 border-l border-[var(--line-soft)] px-3.5 text-[12px] hover:bg-[var(--row-hover)] cursor-pointer"
        >
          <span
            className={`inline-block h-1.5 w-1.5 ${
              statusHealthy === "ok"
                ? "bg-[var(--ok)]"
                : statusHealthy === "err"
                  ? "bg-[var(--err)]"
                  : "bg-[var(--line-soft)]"
            }`}
            aria-hidden="true"
          />
          <span
            className={statusHealthy === "off" ? "text-[var(--ink-muted)]" : "text-[var(--ink)]"}
          >
            {statusLabel}
          </span>
        </button>

        {showQuickSync && (
          <button
            type="button"
            disabled={busy}
            onClick={onQuickSync}
            className="flex items-center border-l border-[var(--line)] bg-[var(--accent)] px-4 text-[12px] font-semibold text-white hover:bg-[var(--accent-hover)] cursor-pointer"
          >
            Sync
          </button>
        )}
      </div>
    </header>
  );
}
