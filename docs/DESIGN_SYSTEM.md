# Design System — Lekt (E-Ink Swiss)

**Lekt** uses a calm, minimal industrial **E-Ink Swiss** palette with both **Light (Paper)** and **Dark (Nocturnal)** themes.

## Color Tokens (`app/src/shared/styles/index.css`)

| Token | Light | Dark (`[data-theme="dark"]`) | Usage |
|---|---|---|---|
| `--paper` | `#f3f3ef` | `#111110` | Global canvas, Collections sidebar |
| `--surface` | `#ffffff` | `#181816` | Unified books canvas, cards |
| `--surface-alt` | `#f9f9f6` | `#1f1f1c` | Header, inspector, device sidebar |
| `--row-active` | `#f6f6f2` | `#252521` | Selected row background |
| `--row-hover` | `#fafaf7` | `#1e1e1b` | Hover row background |
| `--ink` | `#141414` | `#ecece6` | Primary text |
| `--ink-2` | `#52524c` | `#a8a89e` | Secondary text, authors |
| `--ink-muted` | `#6b6b63` | `#828279` | Labels, counts, timestamps |
| `--line` | `#141414` | `#ecece6` | Primary button & active borders |
| `--line-soft` | `#d4d4cd` | `#2e2e29` | Panel & input borders |
| `--line-row` | `#ecece6` | `#252521` | Subtle row dividers |
| `--accent` | `#ea580c` | `#f97316` | Active indicator, `Save`/`Sync`/export CTAs |
| `--ok` | `#166534` | `#4ade80` | Healthy status |
| `--warn` | `#92400e` | `#fbbf24` | Warnings / repair needed |
| `--err` | `#991b1b` | `#f87171` | Errors / destructive actions |

## Geometry & Rules

- `0px` border radius and zero drop shadows everywhere.
- No gradients, no marketing banners, no decorative squares next to brand text.
- Clean 3-column `Library` layout (resizable Collections sidebar | unified white/dark books pane | resizable Inspector).
- Active table row uses `--row-active` and a crisp `2px` left accent border.
- Single `44px` top header (`Lekt`, profile picker, `Library | Devices | Highlights | Backup`, theme toggle, device status dot, orange `Sync` when connected).
- `100%` English UI.
