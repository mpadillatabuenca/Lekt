interface ResizeHandleProps {
  label: string;
  direction: 1 | -1;
  active: boolean;
  onPointerDown: (e: React.PointerEvent<HTMLDivElement>, direction: 1 | -1) => void;
  onNudge: (delta: number) => void;
  onReset: () => void;
}

export function ResizeHandle({
  label,
  direction,
  active,
  onPointerDown,
  onNudge,
  onReset,
}: ResizeHandleProps) {
  return (
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label={label}
      tabIndex={0}
      title="Drag to resize · Double-click to reset"
      onPointerDown={(e) => onPointerDown(e, direction)}
      onDoubleClick={onReset}
      onKeyDown={(e) => {
        if (e.key === "ArrowLeft") {
          e.preventDefault();
          onNudge(-16 * direction);
        } else if (e.key === "ArrowRight") {
          e.preventDefault();
          onNudge(16 * direction);
        } else if (e.key === "Home" || e.key === "0") {
          e.preventDefault();
          onReset();
        }
      }}
      className="group relative z-20 -mx-[3px] flex w-[7px] shrink-0 cursor-col-resize items-stretch justify-center select-none touch-none focus:outline-none"
    >
      <span
        aria-hidden="true"
        className={`block h-full transition-colors ${
          active
            ? "w-[2px] bg-[var(--accent)]"
            : "w-px bg-[var(--line-soft)] group-hover:w-[2px] group-hover:bg-[var(--accent)] group-focus-visible:w-[2px] group-focus-visible:bg-[var(--accent)]"
        }`}
      />
    </div>
  );
}
