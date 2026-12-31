# Roadmap — Lekt

## `v0.1.0-beta` — Public Beta (Current)

- [x] Rebranded as **Lekt** with custom Swiss SVG/PNG/ICO icons & MIT `LICENSE`.
- [x] Vertical Slicing + Hexagonal (Ports & Adapters) architecture across backend and frontend.
- [x] Resizable, persisted sidebars & table columns with keyboard navigation.
- [x] Minimal E-Ink Swiss UI with **Light & Nocturnal Dark modes**.
- [x] 3-column Library layout with persistent empty/populated **Collections**.
- [x] **Drag & Drop** `.epub` import + **Read-only Calibre import**.
- [x] **Sortable table columns** (`Title`, `Author`, `Collection`, `Progress`).
- [x] **Multi-select & Bulk Actions** (move collection, mark `100%`/`0%`, batch send, remove).
- [x] **Numbered Series (`Series` + `#`)** parsed from EPUB/Calibre and synced to Kobo.
- [x] **Open Library metadata & cover fetch** (`Fetch metadata`).
- [x] **EPUB health check** (`Check EPUB` XHTML/ZIP/metadata validator).
- [x] Multi-device USB hub (Kobo, Kindle, PocketBook, KOReader/Android/Boox) + saved folders.
- [x] Cross-platform USB discovery & native dialogs (Windows, macOS, Linux) + GitHub Releases CI.
- [x] **Safe USB Eject (`Eject safely`)**.
- [x] **Books only on device** detector + 1-click import back into Lekt.
- [x] **Highlights** grouped **`By book` | `Flat`**, per-quote & per-book Markdown copy, Obsidian export.
- [x] **Self-explanatory Backups** (mirror + CSV, `Open folder`, automatic `KoboReader.sqlite` backups).
- [x] Built-in zero-dependency **Wi-Fi Sync** (Web Library, OPDS 1.2, KOSync).

## Future Ideas (`v1.1+`)

- [ ] Optional encrypted cloud relay for syncing reading positions outside home LAN.
- [ ] Export highlights directly from KOReader `.sdr` metadata files.
- [ ] Code signing certificates for Windows SmartScreen & macOS Gatekeeper.
