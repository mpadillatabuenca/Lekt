# AGENTS.md — Lekt

Guidance for AI coding agents and contributors working in this repository.

## Repository Layout

| Path | Purpose |
|---|---|
| `app/` | Desktop app (**Lekt** `v0.1.0-beta`): Tauri v2 + Rust backend (`app/src-tauri/`) + React 18 / TypeScript / Tailwind v4 frontend (`app/src/`). |
| `scripts/` | `seed_demo.py` (isolated public-domain Gutenberg `Demo` profile) and `generate_icons.py` (pure-Python Lekt icon generator). |
| `.github/workflows/` | `ci.yml` (tests + build) and `release.yml` (cross-platform Tauri release builds). |
| `docs/` | Hexagonal architecture (`ARCHITECTURE.md`), E-Ink Swiss design system (`DESIGN_SYSTEM.md`), roadmap (`ROADMAP.md`), and screenshots. |

## Architecture: Vertical Slicing + Hexagonal (Ports & Adapters)

- **Backend (`app/src-tauri/src/`):** organized into `shared/` (`error`, `paths`, `text`, `state`, `epub`) and 7 vertical slices under `features/` (`system`, `profiles`, `metadata`, `library`, `highlights`, `devices`, `wifi_sync`).
  - Each slice separates `models.rs`, `ports.rs` (traits), `service.rs` (use-cases depending only on traits/domain), driven adapters (`repository.rs`, `*_adapter.rs`, `*_reader.rs`, `*_exporter.rs`), and thin `commands.rs` (`#[tauri::command]`).
  - `lib.rs` is the composition root (`build_app_state(layout: StorageLayout) -> AppState`).
  - Keep the service dependency graph strictly acyclic; do not import another slice's concrete adapter internals.
- **Frontend (`app/src/`):** organized into `shared/` (`styles/`, `lib/`, `hooks/`, `types/`, `components/`) and vertical slices under `features/` (`system`, `profiles`, `library`, `devices`, `highlights`, `backup`).
  - Pure testable logic lives in dependency-free modules (`shared/lib/errors.ts`, `shared/lib/format.ts`, `shared/lib/layout.ts`, `features/library/filters.ts`, `features/highlights/formatters.ts`).
  - All Tauri calls go through `invokeCommand<T>()` in `src/shared/lib/tauri.ts`; display errors with `extractErrorMessage(err)`.
- **Adding a new feature:** create `features/<name>/` with `models.rs`, `ports.rs` (if touching I/O/OS/DB/network), `service.rs`, adapter(s), and `commands.rs`; wire into `shared/state.rs` and `lib.rs`; mirror under `app/src/features/<name>/`.

## Hard Invariants (Never Violate)

1. **100% DRM-free tooling:** Never add DRM-removal code, keys, or piracy/tracker integrations.
2. **Zero Kobo customization / mods:** Do not read, write, or create anything under `.adds/nm/`, do not edit `Kobo eReader.conf` (`SideloadedMode`), and do not manage screensavers or fonts.
3. **External reader databases are strictly read-only:** Open Calibre's `metadata.db` and PocketBook's `explorer-3.db` with `OpenFlags::SQLITE_OPEN_READ_ONLY`.
4. **Isolated tests:** Always use `StorageLayout::with_root(temp_dir)` in tests. Never touch real user profiles.
5. **Kobo SQLite safety:** Back up `KoboReader.sqlite` before every write or repair, use native `page_size=1024` + `journal_mode=DELETE`, validate `PRAGMA integrity_check = ok`, and preserve intact `user` session columns.
6. **Zero extra Rust crates unless strictly necessary:** Network metadata fetch uses system `curl`; Wi-Fi Sync uses `std::net` + pure-Rust RFC 1321 MD5; icons are generated with pure Python stdlib.
7. **UI language & design system:** 100% English UI following `docs/DESIGN_SYSTEM.md` (E-Ink Swiss light + nocturnal dark mode, `0px` radius, `0` shadows, `0` gradients).
8. **Secrets & local data:** Never commit `*.db`, `*.sqlite`, `node_modules/`, `target/`, `dist/`, or `.env*`.

## Windows / MinGW Build Specifics

- PowerShell ExecutionPolicy may block `npm.ps1` — use **`npm.cmd`** locally on Windows; keep `tauri.conf.json` using `"npm run ..."` so CI works on Linux and macOS.
- `app/src-tauri/Cargo.toml` keeps `crate-type = ["rlib"]` to avoid the MinGW 65,535 DLL export ordinal limit.
- Do **not** enable `protocol-asset` feature in `Cargo.toml`; images are returned as base64 data URLs.
- Native file/folder pickers and `open_folder` use Windows PowerShell STA / `explorer.exe`, macOS `osascript` / `open`, and Linux `zenity` / `xdg-open` in `app/src-tauri/src/features/system/os_adapter.rs`.
- The `warning: linker stderr: .rsrc merge failure: multiple non-default manifests` warning on `x86_64-pc-windows-gnu` is benign.

## Verification Commands

```bash
cd app
npm test
npm run build

cd src-tauri
cargo test
cargo build
```
