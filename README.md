# Lekt

**A minimal, local-first desktop library for Kobo, Kindle, PocketBook, Boox, and KOReader.**  
No Docker. No self-hosted server. No accounts. No telemetry. No DRM removal. No Kobo firmware mods.

Built with **Tauri v2 + pure Rust + React/TypeScript/Tailwind v4** in a calm **E-Ink Swiss** interface with light and nocturnal dark modes.

![Lekt library view](docs/screenshots/library-light.png)

---

## Why Lekt?

- **Zero telemetry** — 100% local-first (`%LOCALAPPDATA%\Lekt`, `~/Library/Application Support/Lekt`, or `~/.local/share/Lekt`).
- **Zero DRM removal** — operates strictly on user-owned DRM-free EPUB/KEPUB files.
- **Zero Kobo mods** — no NickelMenu, no `Kobo eReader.conf` edits, no screensavers or custom fonts.
- **Read-only external DBs** — Calibre's `metadata.db` and PocketBook's `explorer-3.db` are always opened strictly read-only.
- **Automatic SQLite safety** — timestamped backups of `KoboReader.sqlite` before every sync, progress restore, or `page_size=1024` repair.

---

## Screenshots

| Covers Grid | Nocturnal Dark Mode | Wi-Fi Sync & OPDS |
| :---: | :---: | :---: |
| ![Covers grid](docs/screenshots/covers-grid.png) | ![Dark mode](docs/screenshots/library-dark.png) | ![Wi-Fi Sync](docs/screenshots/wifi-sync.png) |

---

## Features (`v0.1.0-beta`)

### Library
- **3-column E-Ink Swiss workspace** with **resizable, persisted sidebars & table columns** (double-click to reset) and arrow-key row navigation.
- **Drag & Drop `.epub` import** anywhere onto the window + **Read-only Calibre import** (`#origen`, `#porcentaje`, `series`, `series_index`).
- **Sortable table** (`Title`, `Author`, `Collection`, `Progress`), **Covers grid**, **multi-select & bulk actions** (move collection, mark `100%`/`0%`, bulk send, bulk polish, remove).
- **Full metadata & EPUB Polish:** edit `title`, `author`, `publisher`, `language`, `year`, `tags`, `description`, `series`/`#`, and custom `key/value` fields with automatic derived fields (**decade** from year, **reading time** from word count), 1-click Open Library metadata/cover fetch, XHTML health validation, and **`Polish`** (embeds updated metadata & replaces stale covers directly inside the `.epub`).
- **Stackable multi-filters:** combine collection, reading status, search, tag, decade, custom field, and book length at once.
- **Multi-profile libraries** with persistent empty/populated collections.

### Devices & Wi-Fi Sync
- **Cross-platform USB detection** (Windows, macOS `/Volumes`, Linux `/media` & `/run/media`) for **Kobo**, **Kindle**, **PocketBook**, and **KOReader / Android / Boox**, plus saved folders.
- **Kobo:** pure Rust EPUB → KEPUB converter (`koboSpan`), collections, numbered series (`Series`/`SeriesNumber`/`SeriesID`), progress pull, `Restore progress`, `Backup DB`, and **`Repair DB` (`page_size=1024`, preserving intact `user` session columns)**.
- **Safe USB Eject (`Eject safely`)** and **Books only on device** scanner + 1-click import back into Lekt.
- **Built-in Wi-Fi Sync** (zero extra crates): minimal E-Ink Web Library (`/`), **OPDS 1.2** feed (`/opds`), on-the-fly EPUB/KEPUB streaming, and **KOSync** progress sync for KOReader.

### Highlights & Backup
- **Highlights:** reads directly from connected **Kobo** or **Kindle** (`documents/My Clippings.txt`), or any `.txt` file. Toggle **`By book` | `Flat`**, filter, copy single quotes or whole-book Markdown, or export `.md` files with YAML frontmatter for Obsidian/Notion.
- **Backup:** 1-click **Library Backup** (mirror + `lekt_catalog.csv`) with `Open folder` shortcuts, plus automatic **Kobo Database Backups** history.

---

## Download (Beta)

Pre-built installers for **Windows**, **macOS (Universal)**, and **Linux** are published via GitHub Actions on the [Releases](https://github.com/mpadillatabuenca/Lekt/releases) page.

> **Note on unsigned beta builds:** Because Lekt is an independent open-source beta without paid code-signing certificates yet, **Windows SmartScreen** or **macOS Gatekeeper** may show a warning on first launch. All binaries are built transparently from this MIT-licensed repository by GitHub Actions.

On Linux, install `zenity` for native file/folder pickers.

---

## Architecture & Repository Layout

Lekt follows a **Vertical Slicing + Hexagonal (Ports & Adapters)** architecture on both backend and frontend. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the full diagram, port/adapter inventory, SQLite schema, and IPC command reference.

| Path | Description |
|---|---|
| [app/](app/) | **Lekt** desktop app (Tauri v2 + Rust + React/TypeScript). |
| [scripts/seed_demo.py](scripts/seed_demo.py) | Downloads 10 public-domain Project Gutenberg classics into an isolated `Demo` profile (`--clean` to remove). |
| [scripts/generate_icons.py](scripts/generate_icons.py) | Pure-Python generator for Lekt's SVG, PNG, and multi-size ICO icons. |
| [.github/workflows/](.github/workflows/) | CI (`ci.yml`) and cross-platform GitHub Releases (`release.yml`). |
| [docs/](docs/) | Architecture, E-Ink Swiss design system, roadmap, and screenshots. |
| [AGENTS.md](AGENTS.md) | Repository invariants, build notes, and contributor guide. |

---

## Development

```bash
cd app
npm install

# Frontend unit tests (node --test)
npm test

# Typecheck + production bundle
npm run build

# Rust backend unit + hexagonal integration tests
cd src-tauri
cargo test

# Run desktop app in dev mode (from app/)
cd ..
npm run tauri dev
```

*(On Windows PowerShell with restricted script policies, use `npm.cmd`.)*

---

## License

[MIT](LICENSE)
