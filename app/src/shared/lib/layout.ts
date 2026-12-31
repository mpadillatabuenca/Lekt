export interface WidthBounds {
  min: number;
  max: number;
}

export function clampWidth(value: number, bounds: WidthBounds): number {
  if (!Number.isFinite(value)) return bounds.min;
  return Math.max(bounds.min, Math.min(bounds.max, Math.round(value)));
}

export function applyResizeDelta(current: number, delta: number, bounds: WidthBounds): number {
  return clampWidth(current + delta, bounds);
}

export const DEFAULT_PANE_WIDTHS = {
  collections: 200,
  inspector: 324,
  devices: 220,
} as const;

export const PANE_BOUNDS = {
  collections: { min: 150, max: 320 },
  inspector: { min: 260, max: 500 },
  devices: { min: 170, max: 360 },
} as const;

export type LibraryTableColumn = "title" | "authors" | "collection" | "percentRead";

export const DEFAULT_TABLE_COLUMNS: Record<LibraryTableColumn, number> = {
  title: 290,
  authors: 170,
  collection: 120,
  percentRead: 88,
};

export const TABLE_COLUMN_BOUNDS: Record<LibraryTableColumn, WidthBounds> = {
  title: { min: 140, max: 600 },
  authors: { min: 100, max: 380 },
  collection: { min: 80, max: 260 },
  percentRead: { min: 68, max: 140 },
};
