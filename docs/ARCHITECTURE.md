# Architecture — Lekt (`v0.1.0-beta`)

**Lekt** is a minimal, local-first desktop library for e-readers built with **Tauri v2**, a **pure Rust backend**, and a **React 18 + TypeScript + Tailwind v4 frontend**.

Its codebase follows the same **Vertical Slicing + Hexagonal Architecture (Ports & Adapters)** pattern used across our Rust/Tauri apps: each business capability owns its models, ports (traits), adapters, application service, and Tauri IPC commands (backend) or UI slice (frontend).

---

## 1. Architectural Approach: Vertical Slicing + Hexagonal

### Core Rules
1. **Vertical slices by domain capability:** Code is organized under `features/<slice>/` on both backend and frontend instead of flat technical folders.
2. **Ports & Adapters inside each slice:**
   - `models.rs` — Entities and DTOs (with `#[serde(rename_all = "camelCase")]`).
   - `ports.rs` — Traits isolating external systems (SQLite, filesystem, USB volumes, OS dialogs, Open Library HTTP via `curl`, Kobo SQLite, ZIP/EPUB engine, JSON stores).
   - `service.rs` — Pure application logic and use-cases depending **only** on port traits and shared domain helpers.
   - `repository.rs` / `*_adapter.rs` / `*_reader.rs` / `*_exporter.rs` — Driven (outbound) adapters implementing the slice's ports.
   - `commands.rs` — Thin `#[tauri::command]` driving (inbound) adapters that delegate directly to `AppState` services (wrapping blocking work in `spawn_blocking` by cloning `Arc<Service>`).
3. **`shared/` holds only cross-cutting core:**
   - `shared/error.rs` — Unified `AppError` / `AppResult<T>` serializing to `{ "code": "...", "message": "..." }`.
   - `shared/paths.rs` — `StorageLayout` (injectable root path for 100% isolated tests, defaulting to `<data_local_dir>/Lekt`).
   - `shared/text.rs` — Pure helpers (`sanitize_filename`, `norm_key`, `compute_decade`, `compute_reading_minutes`, `csv_escape`, `normalize_tags`, `normalize_custom_fields`).
   - `shared/epub/` — Shared `EpubEngine` port and `ZipEpubEngine` adapter (parsing, word counting, XHTML health validation, OPF/cover polishing, EPUB → KEPUB conversion).
   - `shared/state.rs` — `AppState` dependency container injected into Tauri.
4. **Acyclic service dependency graph (DAG):**

```
Leaf Services (no inter-service deps)
├── SystemService         (SystemDialogPort)
├── ProfileService        (ProfileStore)
├── MetadataService       (MetadataGateway)
└── HighlightsService     (KoboHighlightReader, KindleClippingsReader, HighlightExporter)

Mid Layer
└── LibraryService        (LibraryRepository, CalibreSource, ProfileService, MetadataService, EpubEngine)

Top Layer
├── DeviceService         (SavedDeviceStore, VolumeScanner, DeviceEjector, KoboDeviceGateway, LibraryService, HighlightsService)
└── WifiSyncService       (KosyncProgressStore, LibraryService, EpubEngine)
```

### Dependency Direction

```
Driving Adapters (Tauri IPC commands.rs / React UI)
        │
        ▼
Application Layer (features/*/service.rs)
        │
        ▼
Domain Models & Rules (models.rs, shared/text.rs, koreader.rs, kindle_parser.rs, opds.rs, md5.rs)
        ▲
        │
Driven Ports (features/*/ports.rs, shared/epub/ports.rs)
        ▲
        │
Driven Adapters (SQLite, FS, OS Dialogs, USB, curl, ZIP/XML, HTTP/1.1)
```

Because every external dependency sits behind a trait and `StorageLayout` accepts an arbitrary root path, business rules can be tested purely in memory with mock ports **without** touching disk, USB drives, network, or real user libraries.

---

## 2. Folder Layout

```text
lekt/
├── AGENTS.md
├── README.md
├── docs/
│   ├── ARCHITECTURE.md
│   ├── DESIGN_SYSTEM.md
│   └── ROADMAP.md
├── scripts/
│   ├── seed_demo.py                      # Isolated Project Gutenberg Demo profile seeder
│   └── generate_icons.py                 # Pure-Python SVG/PNG/ICO icon generator
├── .github/workflows/release.yml         # Cross-platform Tauri release CI
└── app/
    ├── package.json                      # build, dev, test (node --test), tauri
    ├── tests/                            # Pure frontend unit tests (node --test)
    │   ├── errors.test.ts
    │   ├── format.test.ts
    │   ├── layout.test.ts
    │   ├── library_filters.test.ts
    │   ├── highlights_formatters.test.ts
    │   └── onboarding.test.ts
    ├── src/                              # Frontend (React 18 + TS + Tailwind v4)
    │   ├── main.tsx
    │   ├── App.tsx                       # Thin shell: header, drag-drop, tab router, toast
    │   ├── shared/
    │   │   ├── styles/index.css          # E-Ink Swiss light & nocturnal dark tokens
    │   │   ├── lib/
    │   │   │   ├── errors.ts             # Dependency-free CommandError & extractErrorMessage
    │   │   │   ├── tauri.ts              # Typed invokeCommand<T>() wrapper
    │   │   │   ├── format.ts             # formatBytes, formatShortDate, formatReadingTime, formatSeriesLabel
    │   │   │   └── layout.ts             # Pane & table column bounds and resize helpers
    │   │   ├── hooks/useResizable.ts     # Persisted drag/keyboard resize hook
    │   │   ├── types/common.ts           # NavTab, Toast, ImportResult
    │   │   └── components/
    │   │       ├── layout/AppHeader.tsx  # Single 44px Swiss header
    │   │       └── ui/{ToastBanner,DragDropOverlay,ResizeHandle}.tsx
    │   └── features/                     # Vertical slices (Frontend)
    │       ├── system/api.ts             # pickFiles, pickFolder, openFolder
    │       ├── onboarding/               # state.ts, components/OnboardingModal.tsx
    │       ├── profiles/                 # types, api, components/ProfileSwitcher.tsx
    │       ├── library/                  # types, api, filters.ts, LibraryPage.tsx,
    │       │                             #   components/{CollectionsSidebar,BookTable,BookCoverGrid,BookInspector}.tsx
    │       ├── devices/                  # types, api, DevicesPage.tsx,
    │       │                             #   components/{DeviceDetailPanel,WifiSyncPanel}.tsx
    │       ├── highlights/               # types, api, formatters.ts, HighlightsPage.tsx
    │       └── backup/                   # types, api, BackupPage.tsx
    └── src-tauri/                        # Backend (Tauri v2 + Rust)
        ├── Cargo.toml                    # crate-type = ["rlib"], zero extra HTTP/TLS crates
        ├── tests/
        │   ├── common/mod.rs             # RAII TempDir + synthetic EPUB/Kobo/Calibre builders
        │   └── hexagonal_integration.rs  # End-to-end multi-slice integration tests
        └── src/
            ├── main.rs
            ├── lib.rs                    # Composition root (build_app_state) + 46 IPC handlers
            ├── shared/
            │   ├── mod.rs
            │   ├── error.rs              # AppError + structured JSON serializer
            │   ├── paths.rs              # StorageLayout (injectable root)
            │   ├── text.rs               # Pure text/date/CSV/normalization helpers
            │   ├── state.rs              # AppState
            │   └── epub/                 # Shared EPUB/KEPUB engine
            │       ├── mod.rs
            │       ├── models.rs         # EpubMetadata, PolishMetadata, EpubHealthReport, EpubPolishOutcome
            │       ├── ports.rs          # trait EpubEngine
            │       ├── adapter.rs        # ZipEpubEngine
            │       ├── reader.rs         # parse_epub, count_epub_words, check_epub_health
            │       ├── polisher.rs       # polish_epub (OPF rewrite + cover replacement)
            │       └── kepub.rs          # epub_to_kepub, kepubify_xhtml
            └── features/                 # Vertical slices (Backend)
                ├── mod.rs
                ├── system/               # ports, os_adapter, service, commands
                ├── profiles/             # models, ports, repository, service, commands
                ├── metadata/             # models, ports, openlibrary_adapter, service, commands
                ├── library/              # models, ports, repository, calibre_adapter, service, commands
                ├── highlights/           # models, ports, kindle_parser, kobo_reader, markdown_exporter, service, commands
                ├── devices/              # models, ports, repository, koreader, usb_adapter, kobo_adapter, service, commands
                └── wifi_sync/            # models, ports, md5, opds, repository, server, service, commands
```

---

## 3. Ports & Adapters Inventory

| Slice / Shared | Port Trait | Production Adapter | Test Double / Isolation |
|---|---|---|---|
| `shared::epub` | `EpubEngine` | `ZipEpubEngine` | `StubEpubEngine` in unit tests; real ZIP in integration tests |
| `features::system` | `SystemDialogPort` | `OsSystemDialogAdapter` (Win PS STA / macOS `osascript` / Linux `zenity`) | Mock port (no UI popup) |
| `features::profiles` | `ProfileStore` | `FsProfileStore` (`app_state.json` + `libraries/`) | `MockProfileStore` in unit tests; `TempDir` `StorageLayout` |
| `features::metadata` | `MetadataGateway` | `CurlOpenLibraryAdapter` (system `curl`) | `MockGateway` / `StubMetadataGateway` |
| `features::library` | `LibraryRepository` | `SqliteLibraryRepository` (`library.db` + `books/` + `covers/`) | `InMemLibraryRepo` in unit tests; `TempDir` SQLite |
| `features::library` | `CalibreSource` | `ReadOnlyCalibreSource` (`SQLITE_OPEN_READ_ONLY`) | `StubCalibreSource` / synthetic `metadata.db` |
| `features::highlights` | `KoboHighlightReader` | `SqliteKoboHighlightReader` (`SQLITE_OPEN_READ_ONLY`) | `MockKobo` / synthetic `KoboReader.sqlite` |
| `features::highlights` | `KindleClippingsReader` | `FsKindleClippingsReader` | `MockKindle` / temp `My Clippings.txt` |
| `features::highlights` | `HighlightExporter` | `FsMarkdownHighlightExporter` | `MockExporter` / temp output dir |
| `features::devices` | `SavedDeviceStore` | `JsonSavedDeviceStore` (`saved_devices.json`) | `TempDir` JSON store |
| `features::devices` | `VolumeScanner` | `OsVolumeScanner` (Win `D:\..Z:\` / macOS `/Volumes` / Linux `/mnt`, `/media`, `/run/media`) | Temp mount directories |
| `features::devices` | `DeviceEjector` | `OsDeviceEjector` (Win Shell COM / `diskutil` / `umount`) | Mock ejector |
| `features::devices` | `KoboDeviceGateway` | `KoboSqliteAdapter` (backup + `page_size=1024` rebuild + KEPUB/series sync) | Synthetic `KoboReader.sqlite` in `TempDir` |
| `features::wifi_sync` | `KosyncProgressStore` | `JsonKosyncProgressStore` (`kosync_progress.json`) | `TempDir` JSON store |

---

## 4. Storage Layout & SQLite Schema

Root directory: **`<data_local_dir>/Lekt/`** (e.g. `%LOCALAPPDATA%\Lekt\`, configurable via `StorageLayout::with_root(...)` for tests):

```text
├── app_state.json                 # { "active_profile": "Default" }
├── saved_devices.json             # Saved device folders (kind, name, path)
├── kosync_progress.json           # Persisted KOSync reading progress records
├── kobo_db_backups\               # Automatic KoboReader.sqlite safety backups (max 10)
└── libraries\
    └── <profile>\
        ├── library.db             # Local SQLite database
        ├── books\<uuid>\book.epub # Clean source EPUB
        └── covers\<uuid>.<ext>    # Cover image (resized to max 600×900 JPEG on upload)
```

### `library.db` Tables

#### `books`
| Column | Type | Notes |
|---|---|---|
| `id` | `TEXT PRIMARY KEY` | UUID v4 |
| `title` | `TEXT NOT NULL` | Book title |
| `authors` | `TEXT NOT NULL` | Comma-separated authors |
| `publisher` | `TEXT` | Optional publisher |
| `language` | `TEXT` | ISO language code (e.g. `en`, `es`) |
| `description` | `TEXT` | Plain-text synopsis |
| `pub_year` | `INTEGER` | Added via idempotent `ALTER TABLE`; derives `decade` (`1994 → "1990s"`) |
| `tags` | `TEXT` | JSON string array; added via idempotent `ALTER TABLE` |
| `word_count` | `INTEGER` | Added via idempotent `ALTER TABLE`; derives `readingMinutes` (`ceil(words / 250)`) |
| `custom_fields` | `TEXT` | JSON object (`Record<string, string>`); added via idempotent `ALTER TABLE` |
| `series` | `TEXT` | Optional series name |
| `series_index` | `REAL` | Optional series position; synced to Kobo `SeriesNumber` |
| `collection` | `TEXT NOT NULL DEFAULT 'Unsorted'` | Active collection / origin shelf |
| `percent_read` | `INTEGER NOT NULL DEFAULT 0` | Clamped `0..=100` |
| `file_size` | `INTEGER NOT NULL DEFAULT 0` | Size of `book.epub` in bytes |
| `cover_ext` | `TEXT` | `jpg`, `png`, or `webp` |
| `kobo_path` | `TEXT` | Reserved optional device path |
| `added_at` | `TEXT NOT NULL` | RFC 3339 timestamp |
| `updated_at` | `TEXT NOT NULL` | RFC 3339 timestamp |

#### `collections`
- `name TEXT PRIMARY KEY`, `created_at TEXT NOT NULL`. Persists empty collections cleanly.

#### `settings`
- `key TEXT PRIMARY KEY`, `value TEXT NOT NULL`. Stores `last_backup_dir` and `last_backup_at`.

### External Databases (Safety Guarantees)
- **Calibre `metadata.db`:** Always opened with `OpenFlags::SQLITE_OPEN_READ_ONLY`. Reads `#origen`, `#porcentaje`, `series`, `series_index`, and `.epub` paths. Never written.
- **PocketBook `explorer-3.db`:** Always opened with `OpenFlags::SQLITE_OPEN_READ_ONLY`. Reads book count and reading progress (`cpage / npages`).
- **Kobo `KoboReader.sqlite`:** Backed up with timestamp before every write/repair (keeps latest 10). Repairs rebuild into a fresh `PRAGMA page_size = 1024; PRAGMA journal_mode = DELETE;` database, verify `PRAGMA integrity_check = ok`, and preserve intact `user` session columns before replacing the device file.

---

## 5. Error Contract (`AppError`)

Every Tauri command returns `AppResult<T>` (`Result<T, AppError>`). Errors serialize as:

```json
{ "code": "VALIDATION", "message": "Validation error: Book title cannot be empty." }
```

Error codes: `VALIDATION`, `NOT_FOUND`, `DATABASE`, `IO`, `EPUB`, `DEVICE`, `NETWORK`, `INTERNAL`.

The frontend unwraps errors via `invokeCommand<T>()` (`src/shared/lib/tauri.ts`) into `CommandError` and formats them consistently with `extractErrorMessage(err)` (`src/shared/lib/errors.ts`).

---

## 6. Tauri IPC Command Reference (46 Commands)

- **`features::system` (3):** `pick_files`, `pick_folder`, `open_folder`
- **`features::profiles` (3):** `list_profiles`, `create_profile`, `switch_profile`
- **`features::metadata` (1):** `search_online_metadata`
- **`features::library` (18):** `get_library`, `import_epubs`, `import_from_calibre`, `update_book`, `update_book_cover`, `delete_book`, `export_catalog_csv`, `backup_library`, `create_collection`, `delete_collection`, `bulk_update_books`, `bulk_delete_books`, `check_book_epub_health`, `apply_online_cover`, `polish_book`, `bulk_polish_books`, `recount_book_words`, `recount_all_words`
- **`features::devices` (13 + 4 device/Kobo = 17):**
  - Kobo direct: `detect_kobo`, `list_kobo_db_backups`, `get_kobo_db_backups_dir`, `check_kobo_health`, `backup_kobo_db`, `repair_kobo_db`, `send_book_to_kobo`, `sync_kobo`, `restore_progress_to_kobo`
  - Unified multi-device: `detect_devices`, `add_saved_device`, `remove_saved_device`, `sync_device`, `send_book_to_device`, `eject_device`, `scan_device_only_books`, `import_books_from_device`
- **`features::highlights` (5):** `get_kobo_highlights`, `parse_kindle_clippings`, `export_highlights_list_markdown`, `export_highlights_markdown`, `get_device_highlights`
- **`features::wifi_sync` (3):** `start_wifi_server`, `stop_wifi_server`, `get_wifi_server_status`

### Embedded Wi-Fi Sync HTTP Endpoints (`features::wifi_sync::server`)
- `GET /` — Minimal E-Ink HTML library with EPUB/KEPUB download links
- `GET /opds` — OPDS 1.2 Atom XML acquisition catalog
- `GET /api/library` — JSON library snapshot
- `GET /books/<id>/epub` — Raw EPUB download
- `GET /books/<id>/kepub` — On-the-fly converted `.kepub.epub` download
- `POST /users/create` — KOSync registration compatibility
- `GET /users/auth` — KOSync auth compatibility
- `PUT /syncs/progress` — Save reading progress (matches by KOReader partial MD5, id, or normalized title)
- `GET /syncs/progress/<doc>` — Retrieve saved reading progress

---

## 7. Testing Strategy

1. **Backend unit tests (`cargo test --lib`):** Pure domain helpers (`shared::text`, `shared::error`, `md5`, `opds`, `koreader`, `kindle_parser`, `openlibrary_adapter`), EPUB/KEPUB engine (`reader`, `polisher`, `kepub`), Kobo SQLite rebuild, CSV escaping, and hexagonal service tests using **in-memory mock ports**.
2. **Backend integration tests (`cargo test --test hexagonal_integration`):** Full end-to-end tests wired through `build_app_state(StorageLayout::with_root(temp_dir))`:
   - Profile creation/switching + library import/dedup + full metadata + derived fields + collections CRUD + bulk actions + EPUB polish & health re-check + word recount + read-only Calibre import (verifying Calibre DB bytes remain untouched) + CSV & mirror backup.
   - Synthetic Kobo mount detection, health check, DB backup, `page_size=1024` repair preserving `user`, `send_book_to_kobo`, `sync_kobo`, `restore_progress_to_kobo`, Kobo & Kindle highlights + Markdown export, PocketBook read-only `explorer-3.db` progress pull, KOReader `.sdr` progress pull, `scan_device_only_books` + `import_books_from_device`.
   - Live `WifiSyncService` HTTP/1.1 roundtrip on ephemeral port `0` (`GET /`, `/opds`, `/api/library`, `/books/<id>/epub`, `/books/<id>/kepub`, `POST /users/create`, `GET /users/auth`, `PUT/GET /syncs/progress`).
3. **Frontend unit tests (`npm.cmd test`):** Pure Node test runner (`node --test tests/*.test.ts`) verifying error extraction, formatting helpers, stackable library filters/sorting/facets, and highlight Markdown formatters/grouping.
4. **Typecheck + Production build (`npm.cmd run build`):** `tsc --noEmit && vite build`.
