export interface Book {
  id: string;
  title: string;
  authors: string;
  publisher: string | null;
  language: string | null;
  description: string | null;
  pubYear: number | null;
  decade: string | null;
  tags: string[];
  wordCount: number | null;
  readingMinutes: number | null;
  customFields: Record<string, string>;
  series: string | null;
  seriesIndex: number | null;
  collection: string;
  percentRead: number;
  fileSize: number;
  hasCover: boolean;
  coverDataUrl: string | null;
  addedAt: string;
  updatedAt: string;
}

export interface BookUpdate {
  id: string;
  title: string;
  authors: string;
  publisher: string | null;
  language: string | null;
  description: string | null;
  pubYear: number | null;
  tags: string[];
  customFields: Record<string, string>;
  collection: string;
  percentRead: number;
  series: string | null;
  seriesIndex: number | null;
}

export interface PolishResult {
  fileSize: number;
  replacedCover: boolean;
  removedOldCovers: number;
  book: Book;
}

export interface BulkPolishResult {
  polished: number;
  failed: number;
  errors: string[];
}

export interface BulkBookUpdate {
  ids: string[];
  collection: string | null;
  percentRead: number | null;
}

export interface OnlineMetadataCandidate {
  title: string;
  authors: string;
  publisher: string | null;
  firstPublishYear: number | null;
  coverUrl: string | null;
}

export interface EpubHealthReport {
  ok: boolean;
  chapterCount: number;
  issues: string[];
  warnings: string[];
}

export interface OriginCount {
  name: string;
  count: number;
}

export interface LibraryStats {
  totalBooks: number;
  finishedBooks: number;
  readingBooks: number;
  unreadBooks: number;
  collections: string[];
  originCounts: OriginCount[];
}

export interface LibraryResponse {
  books: Book[];
  stats: LibraryStats;
  libraryDir: string;
  activeProfile: string;
  profiles: string[];
  lastBackupDir: string | null;
  lastBackupAt: string | null;
}

export type StatusFilter = "all" | "reading" | "read" | "unread";
export type LengthFilter = "all" | "short" | "medium" | "long";
export type ViewMode = "table" | "covers";
export type SortField = "title" | "authors" | "collection" | "percentRead";

export const DEFAULT_COLLECTIONS = [
  "Physical",
  "Kobo Store",
  "Library",
  "Public Domain",
  "Other Stores",
];
