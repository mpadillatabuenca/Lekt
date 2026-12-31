import { invokeCommand } from "../../shared/lib/tauri";
import type { ImportResult } from "../../shared/types/common";
import type {
  Book,
  BookUpdate,
  BulkBookUpdate,
  BulkPolishResult,
  EpubHealthReport,
  LibraryResponse,
  OnlineMetadataCandidate,
  PolishResult,
} from "./types";

export const libraryApi = {
  getLibrary: () => invokeCommand<LibraryResponse>("get_library"),
  importEpubs: (paths: string[]) => invokeCommand<ImportResult>("import_epubs", { paths }),
  importFromCalibre: (calibreDir: string) =>
    invokeCommand<ImportResult>("import_from_calibre", { calibreDir }),
  createCollection: (name: string) => invokeCommand<LibraryResponse>("create_collection", { name }),
  deleteCollection: (name: string) => invokeCommand<LibraryResponse>("delete_collection", { name }),
  updateBook: (update: BookUpdate) => invokeCommand<Book>("update_book", { update }),
  bulkUpdateBooks: (req: BulkBookUpdate) => invokeCommand<number>("bulk_update_books", { req }),
  bulkDeleteBooks: (ids: string[]) => invokeCommand<number>("bulk_delete_books", { ids }),
  polishBook: (id: string) => invokeCommand<PolishResult>("polish_book", { id }),
  bulkPolishBooks: (ids: string[]) => invokeCommand<BulkPolishResult>("bulk_polish_books", { ids }),
  recountBookWords: (id: string) => invokeCommand<Book>("recount_book_words", { id }),
  recountAllWords: () => invokeCommand<number>("recount_all_words"),
  checkBookEpubHealth: (id: string) =>
    invokeCommand<EpubHealthReport>("check_book_epub_health", { id }),
  searchOnlineMetadata: (query: string) =>
    invokeCommand<OnlineMetadataCandidate[]>("search_online_metadata", { query }),
  applyOnlineCover: (id: string, coverUrl: string) =>
    invokeCommand<Book>("apply_online_cover", { id, coverUrl }),
  updateBookCover: (id: string, imagePath: string) =>
    invokeCommand<Book>("update_book_cover", { id, imagePath }),
  deleteBook: (id: string) => invokeCommand<void>("delete_book", { id }),
};
