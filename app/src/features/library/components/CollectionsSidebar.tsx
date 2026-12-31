import { Plus, Trash2, X } from "lucide-react";

interface CollectionsSidebarProps {
  width: number;
  totalBooks: number;
  collections: string[];
  collectionCountMap: Map<string, number>;
  collectionFilter: string;
  onSelectCollection: (col: string) => void;
  creatingCollection: boolean;
  setCreatingCollection: (v: boolean) => void;
  newCollectionName: string;
  setNewCollectionName: (v: string) => void;
  busy: boolean;
  onCreateCollection: () => void;
  onDeleteCollection: () => void;
}

export function CollectionsSidebar({
  width,
  totalBooks,
  collections,
  collectionCountMap,
  collectionFilter,
  onSelectCollection,
  creatingCollection,
  setCreatingCollection,
  newCollectionName,
  setNewCollectionName,
  busy,
  onCreateCollection,
  onDeleteCollection,
}: CollectionsSidebarProps) {
  return (
    <aside
      style={{ width }}
      className="flex shrink-0 flex-col bg-[var(--paper)]"
    >
      <nav className="flex-1 overflow-y-auto py-3" aria-label="Collections">
        <div className="px-4 pb-2 text-[11px] font-medium text-[var(--ink-muted)]">
          Collections
        </div>

        <button
          type="button"
          onClick={() => onSelectCollection("All")}
          className={`flex w-full items-center justify-between border-l-2 px-4 py-2 text-left text-[12px] cursor-pointer ${
            collectionFilter === "All"
              ? "border-l-[var(--accent)] bg-[var(--surface)] font-medium text-[var(--ink)]"
              : "border-l-transparent text-[var(--ink-2)] hover:bg-[var(--surface-alt)] hover:text-[var(--ink)]"
          }`}
        >
          <span className="truncate">All books</span>
          <span className="mono tabular text-[11px] text-[var(--ink-muted)]">{totalBooks}</span>
        </button>

        {collections.map((col) => {
          const active = collectionFilter === col;
          const count = collectionCountMap.get(col) ?? 0;
          return (
            <button
              key={col}
              type="button"
              onClick={() => onSelectCollection(col)}
              className={`flex w-full items-center justify-between gap-2 border-l-2 px-4 py-2 text-left text-[12px] cursor-pointer ${
                active
                  ? "border-l-[var(--accent)] bg-[var(--surface)] font-medium text-[var(--ink)]"
                  : "border-l-transparent text-[var(--ink-2)] hover:bg-[var(--surface-alt)] hover:text-[var(--ink)]"
              }`}
            >
              <span className="truncate">{col}</span>
              <span className="mono tabular shrink-0 text-[11px] text-[var(--ink-muted)]">
                {count}
              </span>
            </button>
          );
        })}

        <div className="mt-2 px-3">
          {!creatingCollection ? (
            <button
              type="button"
              disabled={busy}
              onClick={() => setCreatingCollection(true)}
              className="flex h-7 w-full items-center gap-1.5 px-2 text-[12px] text-[var(--ink-muted)] hover:bg-[var(--surface-alt)] hover:text-[var(--ink)] cursor-pointer"
            >
              <Plus className="h-3.5 w-3.5" />
              New collection
            </button>
          ) : (
            <form
              className="flex flex-col gap-1.5 py-1"
              onSubmit={(e) => {
                e.preventDefault();
                onCreateCollection();
              }}
            >
              <input
                autoFocus
                type="text"
                value={newCollectionName}
                onChange={(e) => setNewCollectionName(e.target.value)}
                placeholder="Collection name"
                className="h-7 border border-[var(--line-soft)] bg-[var(--surface)] px-2 text-[12px] focus:border-[var(--line)]"
              />
              <div className="flex gap-1">
                <button
                  type="submit"
                  disabled={busy || !newCollectionName.trim()}
                  className="btn-primary h-7 flex-1 text-[11px] font-medium cursor-pointer"
                >
                  Create
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setCreatingCollection(false);
                    setNewCollectionName("");
                  }}
                  aria-label="Cancel"
                  className="flex h-7 w-7 items-center justify-center border border-[var(--line-soft)] bg-[var(--surface)] text-[var(--ink-2)] cursor-pointer"
                >
                  <X className="h-3 w-3" />
                </button>
              </div>
            </form>
          )}
        </div>
      </nav>

      {collectionFilter !== "All" && (
        <div className="border-t border-[var(--line-soft)] p-3">
          <button
            type="button"
            disabled={busy}
            onClick={onDeleteCollection}
            className="flex w-full items-center gap-1.5 px-2 py-1 text-[11px] text-[var(--ink-muted)] hover:text-[var(--err)] cursor-pointer"
          >
            <Trash2 className="h-3.5 w-3.5" />
            Delete collection
          </button>
        </div>
      )}
    </aside>
  );
}
