export interface HighlightItem {
  bookmarkId: string;
  bookTitle: string;
  author: string;
  text: string;
  annotation: string | null;
  chapterProgress: number;
  dateCreated: string;
}

export interface ExportResult {
  filesWritten: number;
  outputDir: string;
}

export interface HighlightGroup {
  title: string;
  author: string;
  items: HighlightItem[];
}
