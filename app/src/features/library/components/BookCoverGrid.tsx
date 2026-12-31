import type { Book } from "../types";

interface BookCoverGridProps {
  books: Book[];
  selectedBookId: string | null;
  onSelectBook: (id: string) => void;
}

export function BookCoverGrid({ books, selectedBookId, onSelectBook }: BookCoverGridProps) {
  return (
    <div className="grid grid-cols-[repeat(auto-fill,minmax(144px,1fr))] gap-4 p-5">
      {books.map((book) => {
        const active = selectedBookId === book.id;
        return (
          <button
            key={book.id}
            type="button"
            onClick={() => onSelectBook(book.id)}
            className={`flex flex-col border text-left cursor-pointer ${
              active
                ? "border-[var(--accent)] bg-[var(--row-active)]"
                : "border-[var(--line-soft)] bg-[var(--surface)] hover:border-[var(--line)]"
            }`}
          >
            <div className="relative aspect-[2/3] w-full overflow-hidden border-b border-[var(--line-row)] bg-[var(--paper)]">
              {book.coverDataUrl ? (
                <img
                  src={book.coverDataUrl}
                  alt={book.title}
                  className="h-full w-full object-cover"
                />
              ) : (
                <div className="flex h-full flex-col justify-end p-2.5">
                  <p className="line-clamp-4 text-[12px] font-semibold leading-snug">
                    {book.title}
                  </p>
                  <p className="mt-1 line-clamp-2 text-[10px] text-[var(--ink-2)]">
                    {book.authors}
                  </p>
                </div>
              )}
            </div>
            <div className="flex items-center justify-between gap-2 px-2 py-1.5">
              <span className="truncate text-[11px] font-medium">{book.title}</span>
              <span className="mono tabular shrink-0 text-[10px] text-[var(--ink-muted)]">
                {book.percentRead}%
              </span>
            </div>
          </button>
        );
      })}
    </div>
  );
}
