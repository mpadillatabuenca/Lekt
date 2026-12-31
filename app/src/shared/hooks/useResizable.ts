import { useCallback, useEffect, useRef, useState } from "react";
import { applyResizeDelta, clampWidth, type WidthBounds } from "../lib/layout";

function readStoredNumber(key: string, fallback: number, bounds: WidthBounds): number {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return fallback;
    const parsed = Number.parseFloat(raw);
    return Number.isFinite(parsed) ? clampWidth(parsed, bounds) : fallback;
  } catch {
    return fallback;
  }
}

function writeStoredValue(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    // ignore storage errors
  }
}

function readStoredColumns<K extends string>(
  key: string,
  defaults: Record<K, number>,
  bounds: Record<K, WidthBounds>,
): Record<K, number> {
  const out = { ...defaults };
  try {
    const raw = localStorage.getItem(key);
    if (!raw) return out;
    const parsed = JSON.parse(raw) as Partial<Record<K, unknown>>;
    for (const col of Object.keys(defaults) as K[]) {
      const val = parsed[col];
      if (typeof val === "number" && Number.isFinite(val)) {
        out[col] = clampWidth(val, bounds[col]);
      }
    }
  } catch {
    // ignore corrupt storage
  }
  return out;
}

export function useResizableWidth(storageKey: string, defaultWidth: number, bounds: WidthBounds) {
  const [width, setWidth] = useState<number>(() =>
    readStoredNumber(storageKey, defaultWidth, bounds),
  );
  const [isDragging, setIsDragging] = useState(false);
  const widthRef = useRef(width);
  const cleanupRef = useRef<(() => void) | null>(null);

  useEffect(() => {
    widthRef.current = width;
  }, [width]);

  useEffect(() => {
    return () => {
      cleanupRef.current?.();
    };
  }, []);

  const persist = useCallback(
    (next: number) => {
      widthRef.current = next;
      setWidth(next);
      writeStoredValue(storageKey, String(next));
    },
    [storageKey],
  );

  const startResize = useCallback(
    (e: React.PointerEvent<HTMLElement>, direction: 1 | -1) => {
      if (e.button !== 0) return;
      e.preventDefault();
      cleanupRef.current?.();

      const startX = e.clientX;
      const startWidth = widthRef.current;
      const prevCursor = document.body.style.cursor;
      const prevSelect = document.body.style.userSelect;
      document.body.style.cursor = "col-resize";
      document.body.style.userSelect = "none";
      setIsDragging(true);

      const onMove = (ev: PointerEvent) => {
        const delta = (ev.clientX - startX) * direction;
        const next = applyResizeDelta(startWidth, delta, bounds);
        widthRef.current = next;
        setWidth(next);
      };

      const finish = () => {
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", finish);
        window.removeEventListener("pointercancel", finish);
        document.body.style.cursor = prevCursor;
        document.body.style.userSelect = prevSelect;
        setIsDragging(false);
        writeStoredValue(storageKey, String(widthRef.current));
        cleanupRef.current = null;
      };

      cleanupRef.current = finish;
      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", finish);
      window.addEventListener("pointercancel", finish);
    },
    [bounds, storageKey],
  );

  const nudge = useCallback(
    (delta: number) => {
      persist(applyResizeDelta(widthRef.current, delta, bounds));
    },
    [bounds, persist],
  );

  const reset = useCallback(() => {
    persist(clampWidth(defaultWidth, bounds));
  }, [bounds, defaultWidth, persist]);

  return { width, isDragging, startResize, nudge, reset };
}

export function useResizableColumns<K extends string>(
  storageKey: string,
  defaults: Record<K, number>,
  bounds: Record<K, WidthBounds>,
) {
  const [widths, setWidths] = useState<Record<K, number>>(() =>
    readStoredColumns(storageKey, defaults, bounds),
  );
  const [activeColumn, setActiveColumn] = useState<K | null>(null);
  const widthsRef = useRef(widths);
  const cleanupRef = useRef<(() => void) | null>(null);

  useEffect(() => {
    widthsRef.current = widths;
  }, [widths]);

  useEffect(() => {
    return () => {
      cleanupRef.current?.();
    };
  }, []);

  const persistMap = useCallback(
    (next: Record<K, number>) => {
      widthsRef.current = next;
      setWidths(next);
      writeStoredValue(storageKey, JSON.stringify(next));
    },
    [storageKey],
  );

  const startColumnResize = useCallback(
    (col: K, e: React.PointerEvent<HTMLElement>) => {
      if (e.button !== 0) return;
      e.preventDefault();
      e.stopPropagation();
      cleanupRef.current?.();

      const startX = e.clientX;
      const startWidth = widthsRef.current[col];
      const prevCursor = document.body.style.cursor;
      const prevSelect = document.body.style.userSelect;
      document.body.style.cursor = "col-resize";
      document.body.style.userSelect = "none";
      setActiveColumn(col);

      const onMove = (ev: PointerEvent) => {
        const delta = ev.clientX - startX;
        const nextWidth = applyResizeDelta(startWidth, delta, bounds[col]);
        const next = { ...widthsRef.current, [col]: nextWidth };
        widthsRef.current = next;
        setWidths(next);
      };

      const finish = () => {
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", finish);
        window.removeEventListener("pointercancel", finish);
        document.body.style.cursor = prevCursor;
        document.body.style.userSelect = prevSelect;
        setActiveColumn(null);
        writeStoredValue(storageKey, JSON.stringify(widthsRef.current));
        cleanupRef.current = null;
      };

      cleanupRef.current = finish;
      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", finish);
      window.addEventListener("pointercancel", finish);
    },
    [bounds, storageKey],
  );

  const resetColumn = useCallback(
    (col: K) => {
      persistMap({ ...widthsRef.current, [col]: clampWidth(defaults[col], bounds[col]) });
    },
    [bounds, defaults, persistMap],
  );

  const resetAll = useCallback(() => {
    persistMap({ ...defaults });
  }, [defaults, persistMap]);

  return { widths, activeColumn, startColumnResize, resetColumn, resetAll };
}
