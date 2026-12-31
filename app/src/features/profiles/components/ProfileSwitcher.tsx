import { useState } from "react";
import { Plus, X } from "lucide-react";

interface ProfileSwitcherProps {
  activeProfile: string;
  profiles: string[];
  disabled: boolean;
  onSwitch: (name: string) => Promise<void>;
  onCreate: (name: string) => Promise<void>;
}

export function ProfileSwitcher({
  activeProfile,
  profiles,
  disabled,
  onSwitch,
  onCreate,
}: ProfileSwitcherProps) {
  const [creating, setCreating] = useState(false);
  const [newName, setNewName] = useState("");

  const handleSubmit = async () => {
    const trimmed = newName.trim();
    if (!trimmed) return;
    await onCreate(trimmed);
    setCreating(false);
    setNewName("");
  };

  return (
    <div className="flex items-center gap-1.5 border-r border-[var(--line-soft)] px-2.5">
      {!creating ? (
        <>
          <select
            aria-label="Profile"
            value={activeProfile}
            disabled={disabled}
            onChange={(e) => void onSwitch(e.target.value)}
            className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[12px] text-[var(--ink)] cursor-pointer"
          >
            {profiles.map((p) => (
              <option key={p} value={p}>
                {p}
              </option>
            ))}
          </select>
          <button
            type="button"
            disabled={disabled}
            onClick={() => setCreating(true)}
            aria-label="New profile"
            title="New profile"
            className="flex h-7 w-7 items-center justify-center border border-[var(--line-soft)] bg-[var(--surface)] text-[var(--ink-2)] hover:border-[var(--line)] hover:text-[var(--ink)] cursor-pointer"
          >
            <Plus className="h-3.5 w-3.5" />
          </button>
        </>
      ) : (
        <form
          className="flex items-center gap-1"
          onSubmit={(e) => {
            e.preventDefault();
            void handleSubmit();
          }}
        >
          <input
            autoFocus
            type="text"
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
            placeholder="Name"
            className="h-7 w-24 border border-[var(--line)] bg-[var(--surface)] px-2 text-[12px]"
          />
          <button
            type="submit"
            disabled={disabled || !newName.trim()}
            className="btn-primary h-7 px-2 text-[11px] font-medium cursor-pointer"
          >
            Add
          </button>
          <button
            type="button"
            onClick={() => {
              setCreating(false);
              setNewName("");
            }}
            aria-label="Cancel"
            className="flex h-7 w-6 items-center justify-center border border-[var(--line-soft)] bg-[var(--surface)] text-[var(--ink-2)] cursor-pointer"
          >
            <X className="h-3 w-3" />
          </button>
        </form>
      )}
    </div>
  );
}
