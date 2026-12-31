"""Seed or clean an isolated 'Demo' profile for Lekt screenshots and demos.

Safety:
- Only writes to <app-data>/Lekt/libraries/Demo,
  <app-data>/Lekt/demo_devices, demo:* keys in
  saved_devices.json / kosync_progress.json, and active_profile in app_state.json.
- Never touches your Default profile, external Calibre folders, or removable USB devices.
"""

from __future__ import annotations

import argparse
import csv
import json
import os
import posixpath
import shutil
import sqlite3
import tempfile
import urllib.request
import uuid
import xml.etree.ElementTree as ET
import zipfile
from datetime import datetime, timezone
from pathlib import Path

def resolve_app_root() -> Path:
    if os.name == "nt":
        return Path(os.environ.get("LOCALAPPDATA", Path.home() / "AppData" / "Local")) / "Lekt"
    if os.uname().sysname == "Darwin":
        return Path.home() / "Library" / "Application Support" / "Lekt"
    return Path(os.environ.get("XDG_DATA_HOME", Path.home() / ".local" / "share")) / "Lekt"


APP_ROOT = resolve_app_root()
DEMO_LIB_DIR = APP_ROOT / "libraries" / "Demo"
DEMO_DEVICES_DIR = APP_ROOT / "demo_devices"
SAVED_DEVICES_PATH = APP_ROOT / "saved_devices.json"
KOSYNC_PROGRESS_PATH = APP_ROOT / "kosync_progress.json"
APP_STATE_PATH = APP_ROOT / "app_state.json"
CACHE_DIR = Path(tempfile.gettempdir()) / "lekt_demo_cache"

COLLECTIONS = ["Classics", "Fiction", "Philosophy", "Sci-Fi", "To Read"]

# Globally public-domain classics from Project Gutenberg (EPUB3 with covers)
DEMO_BOOKS = [
    {
        "pg_id": 1342,
        "title": "Pride and Prejudice",
        "authors": "Jane Austen",
        "collection": "Classics",
        "percent_read": 100,
        "series": None,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1813,
        "tags": ["british", "classic", "romance"],
        "custom_fields": {"Mood": "Witty", "Edition": "Illustrated"},
    },
    {
        "pg_id": 64317,
        "title": "The Great Gatsby",
        "authors": "F. Scott Fitzgerald",
        "collection": "Fiction",
        "percent_read": 74,
        "series": None,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1925,
        "tags": ["american", "classic", "jazz-age"],
        "custom_fields": {"Mood": "Reflective", "Edition": "First"},
    },
    {
        "pg_id": 2680,
        "title": "Meditations",
        "authors": "Marcus Aurelius",
        "collection": "Philosophy",
        "percent_read": 62,
        "series": None,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1862,
        "tags": ["stoicism", "philosophy", "favorite"],
        "custom_fields": {"Mood": "Calm"},
    },
    {
        "pg_id": 35,
        "title": "The Time Machine",
        "authors": "H. G. Wells",
        "collection": "Sci-Fi",
        "percent_read": 100,
        "series": None,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1895,
        "tags": ["sci-fi", "novella"],
        "custom_fields": {"Mood": "Thoughtful"},
    },
    {
        "pg_id": 11,
        "title": "Alice's Adventures in Wonderland",
        "authors": "Lewis Carroll",
        "collection": "Fiction",
        "percent_read": 100,
        "series": None,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1865,
        "tags": ["fantasy", "classic"],
        "custom_fields": {"Mood": "Playful"},
    },
    {
        "pg_id": 1661,
        "title": "The Adventures of Sherlock Holmes",
        "authors": "Arthur Conan Doyle",
        "collection": "Fiction",
        "percent_read": 48,
        "series": "Sherlock Holmes",
        "series_index": 1.0,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1892,
        "tags": ["mystery", "british", "stories"],
        "custom_fields": {"Mood": "Sharp"},
    },
    {
        "pg_id": 132,
        "title": "The Art of War",
        "authors": "Sun Tzu",
        "collection": "Philosophy",
        "percent_read": 100,
        "series": None,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1910,
        "tags": ["strategy", "philosophy"],
        "custom_fields": {"Mood": "Focused"},
    },
    {
        "pg_id": 84,
        "title": "Frankenstein",
        "authors": "Mary Shelley",
        "collection": "Sci-Fi",
        "percent_read": 100,
        "series": None,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1818,
        "tags": ["gothic", "sci-fi", "classic"],
        "custom_fields": {"Mood": "Thoughtful"},
    },
    {
        "pg_id": 2701,
        "title": "Moby-Dick",
        "authors": "Herman Melville",
        "collection": "Classics",
        "percent_read": 22,
        "series": None,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1851,
        "tags": ["american", "adventure", "classic"],
        "custom_fields": {"Mood": "Epic"},
    },
    {
        "pg_id": 1727,
        "title": "The Odyssey",
        "authors": "Homer",
        "collection": "Classics",
        "percent_read": 0,
        "series": None,
        "publisher": "Project Gutenberg",
        "language": "en",
        "pub_year": 1900,
        "tags": ["epic", "classic"],
        "custom_fields": {"Mood": "Epic"},
    },
]

KOBO_HIGHLIGHTS = [
    (
        "Meditations",
        "Marcus Aurelius",
        "You have power over your mind—not outside events. Realize this, and you will find strength.",
        "Good reminder to stay focused on what I can actually control.",
        0.18,
        "2026-12-10T21:14:00Z",
    ),
    (
        "Meditations",
        "Marcus Aurelius",
        "The happiness of your life depends upon the quality of your thoughts.",
        None,
        0.34,
        "2026-12-11T22:02:00Z",
    ),
    (
        "Meditations",
        "Marcus Aurelius",
        "Waste no more time arguing about what a good man should be. Be one.",
        "Simple and direct.",
        0.59,
        "2026-12-14T20:45:00Z",
    ),
    (
        "The Great Gatsby",
        "F. Scott Fitzgerald",
        "So we beat on, boats against the current, borne back ceaselessly into the past.",
        "One of the strongest closing lines in fiction.",
        0.95,
        "2026-12-18T23:10:00Z",
    ),
    (
        "The Great Gatsby",
        "F. Scott Fitzgerald",
        "Reserving judgments is a matter of infinite hope.",
        None,
        0.04,
        "2026-12-15T19:20:00Z",
    ),
    (
        "Pride and Prejudice",
        "Jane Austen",
        "I declare after all there is no enjoyment like reading! How much sooner one tires of any thing than of a book!",
        "Literally the thesis of this app.",
        0.27,
        "2026-12-03T18:30:00Z",
    ),
    (
        "The Time Machine",
        "H. G. Wells",
        "We should strive to welcome change and challenges, because they are what help us grow.",
        None,
        0.41,
        "2026-12-06T21:55:00Z",
    ),
    (
        "The Adventures of Sherlock Holmes",
        "Arthur Conan Doyle",
        "You see, but you do not observe. The distinction is clear.",
        "A Scandal in Bohemia.",
        0.12,
        "2026-12-21T20:08:00Z",
    ),
    (
        "Frankenstein",
        "Mary Shelley",
        "Nothing is so painful to the human mind as a great and sudden change.",
        None,
        0.66,
        "2026-11-29T22:40:00Z",
    ),
    (
        "The Art of War",
        "Sun Tzu",
        "Opportunities multiply as they are seized.",
        "Worth revisiting before launch.",
        0.43,
        "2026-12-24T17:15:00Z",
    ),
]

KINDLE_CLIPPINGS = [
    (
        "The Great Gatsby",
        "F. Scott Fitzgerald",
        "page 44 | Added on Friday, December 18, 2026 9:12 PM",
        "I like large parties. They're so intimate. At small parties there isn't any privacy.",
    ),
    (
        "Pride and Prejudice",
        "Jane Austen",
        "page 112 | Added on Monday, December 14, 2026 8:05 PM",
        "There is a stubbornness about me that never can bear to be frightened at the will of others.",
    ),
    (
        "The Art of War",
        "Sun Tzu",
        "location 214-218 | Added on Sunday, December 20, 2026 6:40 PM",
        "In the midst of chaos, there is also opportunity.",
    ),
    (
        "The Adventures of Sherlock Holmes",
        "Arthur Conan Doyle",
        "location 612-615 | Added on Tuesday, December 22, 2026 10:15 PM",
        "It is a capital mistake to theorize before one has data.",
    ),
    (
        "Moby-Dick",
        "Herman Melville",
        "page 81 | Added on Wednesday, December 23, 2026 7:50 PM",
        "I know not all that may be coming, but be it what it will, I'll go to it laughing.",
    ),
    (
        "Alice's Adventures in Wonderland",
        "Lewis Carroll",
        "location 405-409 | Added on Saturday, December 26, 2026 4:25 PM",
        "Begin at the beginning, and go on till you come to the end: then stop.",
    ),
]


def safe_filename(name: str) -> str:
    invalid = '<>:"/\\|?*'
    cleaned = "".join("_" if ch in invalid else ch for ch in name).strip().strip(".")
    return cleaned[:80] or "book"


def download_epub(pg_id: int) -> Path:
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    cached = CACHE_DIR / f"pg_{pg_id}.epub"
    if cached.exists() and cached.stat().st_size > 10_000:
        return cached

    url = f"https://www.gutenberg.org/ebooks/{pg_id}.epub3.images"
    req = urllib.request.Request(url, headers={"User-Agent": "LektDemoSeeder/0.1"})
    print(f"Downloading Project Gutenberg #{pg_id}...")
    with urllib.request.urlopen(req, timeout=45) as resp:
        data = resp.read()
    if len(data) < 5_000:
        raise RuntimeError(f"Downloaded file for PG #{pg_id} looks unexpectedly small ({len(data)} bytes)")
    cached.write_bytes(data)
    return cached


def extract_cover_from_epub(epub_path: Path) -> tuple[bytes | None, str | None]:
    with zipfile.ZipFile(epub_path, "r") as zf:
        names = set(zf.namelist())
        opf_path = None
        if "META-INF/container.xml" in names:
            try:
                root = ET.fromstring(zf.read("META-INF/container.xml"))
                for elem in root.iter():
                    if elem.tag.endswith("rootfile") and elem.attrib.get("full-path"):
                        opf_path = elem.attrib["full-path"]
                        break
            except ET.ParseError:
                pass

        if opf_path and opf_path in names:
            try:
                opf_dir = posixpath.dirname(opf_path)
                opf_root = ET.fromstring(zf.read(opf_path))
                cover_id = None
                manifest_items: dict[str, tuple[str, str, str]] = {}
                for elem in opf_root.iter():
                    tag = elem.tag.split("}")[-1]
                    if tag == "meta" and elem.attrib.get("name") == "cover":
                        cover_id = elem.attrib.get("content")
                    elif tag == "item" and elem.attrib.get("id") and elem.attrib.get("href"):
                        manifest_items[elem.attrib["id"]] = (
                            elem.attrib["href"],
                            elem.attrib.get("media-type", ""),
                            elem.attrib.get("properties", ""),
                        )

                candidate_href = None
                for _item_id, (href, mtype, props) in manifest_items.items():
                    if "cover-image" in props and mtype.startswith("image/"):
                        candidate_href = href
                        break
                if not candidate_href and cover_id and cover_id in manifest_items:
                    candidate_href = manifest_items[cover_id][0]

                if candidate_href:
                    resolved = posixpath.normpath(
                        posixpath.join(opf_dir, candidate_href) if opf_dir else candidate_href
                    )
                    if resolved in names:
                        ext = Path(resolved).suffix.lower().lstrip(".")
                        if ext == "jpeg":
                            ext = "jpg"
                        if ext not in ("jpg", "png", "webp"):
                            ext = "jpg"
                        return zf.read(resolved), ext
            except ET.ParseError:
                pass

        for name in sorted(names):
            lower = name.lower()
            if "cover" in lower and lower.endswith((".jpg", ".jpeg", ".png", ".webp")):
                ext = Path(lower).suffix.lstrip(".")
                if ext == "jpeg":
                    ext = "jpg"
                return zf.read(name), ext
    return None, None


def count_words_in_epub(epub_path: Path) -> int:
    import re
    total = 0
    with zipfile.ZipFile(epub_path, "r") as zf:
        for name in zf.namelist():
            if name.lower().endswith((".xhtml", ".html")):
                try:
                    raw = zf.read(name).decode("utf-8", errors="ignore")
                    raw = re.sub(r"<(head|script|style)[^>]*>.*?</\1>", " ", raw, flags=re.S | re.I)
                    text = re.sub(r"<[^>]+>", " ", raw)
                    total += len(text.split())
                except Exception:
                    pass
    return total


def load_json_list(path: Path) -> list:
    if not path.exists():
        return []
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        return data if isinstance(data, list) else []
    except Exception:
        return []


def load_json_dict(path: Path) -> dict:
    if not path.exists():
        return {}
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
        return data if isinstance(data, dict) else {}
    except Exception:
        return {}


def clean_demo() -> None:
    if DEMO_LIB_DIR.exists():
        shutil.rmtree(DEMO_LIB_DIR)
        print(f"Removed {DEMO_LIB_DIR}")
    if DEMO_DEVICES_DIR.exists():
        shutil.rmtree(DEMO_DEVICES_DIR)
        print(f"Removed {DEMO_DEVICES_DIR}")

    saved = [d for d in load_json_list(SAVED_DEVICES_PATH) if not str(d.get("id", "")).startswith("demo:")]
    if SAVED_DEVICES_PATH.exists():
        SAVED_DEVICES_PATH.write_text(json.dumps(saved, indent=2), encoding="utf-8")

    kosync = {
        k: v
        for k, v in load_json_dict(KOSYNC_PROGRESS_PATH).items()
        if not str(k).startswith("demo:")
    }
    if KOSYNC_PROGRESS_PATH.exists():
        KOSYNC_PROGRESS_PATH.write_text(json.dumps(kosync, indent=2), encoding="utf-8")

    APP_ROOT.mkdir(parents=True, exist_ok=True)
    APP_STATE_PATH.write_text(json.dumps({"active_profile": "Default"}, indent=2), encoding="utf-8")
    print("Demo cleaned and active profile restored to 'Default'.")


def seed_demo() -> None:
    clean_demo()

    books_dir = DEMO_LIB_DIR / "books"
    covers_dir = DEMO_LIB_DIR / "covers"
    books_dir.mkdir(parents=True, exist_ok=True)
    covers_dir.mkdir(parents=True, exist_ok=True)

    backup_dest = DEMO_DEVICES_DIR / "Google Drive Backup"
    backup_dest.mkdir(parents=True, exist_ok=True)

    now = datetime.now(timezone.utc).isoformat().replace("+00:00", "Z")
    db_path = DEMO_LIB_DIR / "library.db"
    conn = sqlite3.connect(db_path)
    conn.executescript(
        """
        CREATE TABLE IF NOT EXISTS books (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            authors TEXT NOT NULL,
            publisher TEXT,
            language TEXT,
            description TEXT,
            pub_year INTEGER,
            tags TEXT,
            word_count INTEGER,
            custom_fields TEXT,
            series TEXT,
            series_index REAL,
            collection TEXT NOT NULL DEFAULT 'Classics',
            percent_read INTEGER NOT NULL DEFAULT 0,
            file_size INTEGER NOT NULL DEFAULT 0,
            cover_ext TEXT,
            kobo_path TEXT,
            added_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS collections (
            name TEXT PRIMARY KEY,
            created_at TEXT NOT NULL
        );
        """
    )

    for col in COLLECTIONS:
        conn.execute(
            "INSERT OR IGNORE INTO collections (name, created_at) VALUES (?, ?)",
            (col, now),
        )

    seeded_books = []
    for meta in DEMO_BOOKS:
        src_epub = download_epub(meta["pg_id"])
        book_id = str(uuid.uuid4())
        bdir = books_dir / book_id
        bdir.mkdir(parents=True, exist_ok=True)
        dst_epub = bdir / "book.epub"
        shutil.copy2(src_epub, dst_epub)
        file_size = dst_epub.stat().st_size

        cover_bytes, cover_ext = extract_cover_from_epub(dst_epub)
        if cover_bytes and cover_ext:
            (covers_dir / f"{book_id}.{cover_ext}").write_bytes(cover_bytes)
        else:
            cover_ext = None

        wc = count_words_in_epub(dst_epub)
        conn.execute(
            """
            INSERT INTO books (
                id, title, authors, publisher, language, description,
                pub_year, tags, word_count, custom_fields,
                series, series_index, collection, percent_read, file_size, cover_ext,
                kobo_path, added_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NULL, ?, ?)
            """,
            (
                book_id,
                meta["title"],
                meta["authors"],
                meta["publisher"],
                meta["language"],
                f"Public-domain edition from Project Gutenberg (#{meta['pg_id']}).",
                meta.get("pub_year"),
                json.dumps(meta.get("tags", [])),
                wc,
                json.dumps(meta.get("custom_fields", {})),
                meta["series"],
                meta.get("series_index"),
                meta["collection"],
                meta["percent_read"],
                file_size,
                cover_ext,
                now,
                now,
            ),
        )
        seeded_books.append((book_id, dst_epub, meta))

    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)",
        ("last_backup_dir", str(backup_dest)),
    )
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)",
        ("last_backup_at", now),
    )
    conn.commit()
    conn.close()

    # Sample CSV catalog inside the demo backup folder
    csv_path = backup_dest / "catalogo_libros_demo.csv"
    with csv_path.open("w", encoding="utf-8-sig", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["Title", "Author", "Collection", "Progress", "Series"])
        for _id, _p, m in seeded_books:
            writer.writerow([m["title"], m["authors"], m["collection"], m["percent_read"], m["series"] or ""])

    # 1. Mock Kobo Clara Colour folder (page_size=1024, journal_mode=DELETE)
    kobo_root = DEMO_DEVICES_DIR / "Kobo Clara Colour"
    kobo_dot = kobo_root / ".kobo"
    kobo_dot.mkdir(parents=True, exist_ok=True)
    (kobo_dot / "version").write_text("N367000000000,4.39.23027,4.39.23027,1,1,000000000393", encoding="utf-8")

    kobo_db = kobo_dot / "KoboReader.sqlite"
    kc = sqlite3.connect(kobo_db)
    kc.execute("PRAGMA page_size = 1024;")
    kc.execute("PRAGMA journal_mode = DELETE;")
    kc.executescript(
        """
        CREATE TABLE user (UserID TEXT PRIMARY KEY, UserEmail TEXT);
        CREATE TABLE content (
            ContentID TEXT PRIMARY KEY,
            ContentType TEXT,
            Title TEXT,
            Attribution TEXT,
            ReadStatus INTEGER DEFAULT 0,
            ___PercentRead INTEGER DEFAULT 0,
            DateLastRead TEXT
        );
        CREATE TABLE Shelf (
            CreationDate TEXT,
            Id TEXT PRIMARY KEY,
            InternalName TEXT,
            LastModified TEXT,
            Name TEXT,
            Type TEXT,
            _IsDeleted TEXT,
            _IsVisible TEXT,
            _IsSynced TEXT
        );
        CREATE TABLE ShelfContent (
            ShelfName TEXT,
            ContentId TEXT,
            DateModified TEXT,
            _IsDeleted TEXT,
            _IsSynced TEXT
        );
        CREATE TABLE Bookmark (
            BookmarkID TEXT PRIMARY KEY,
            VolumeID TEXT,
            Text TEXT,
            Annotation TEXT,
            ChapterProgress REAL,
            DateCreated TEXT
        );
        INSERT INTO user VALUES ('demo-user', 'demo@example.com');
        """
    )

    title_to_cid: dict[str, str] = {}
    for col in ["Classics", "Fiction", "Philosophy", "Sci-Fi"]:
        sid = str(uuid.uuid4())
        kc.execute(
            "INSERT INTO Shelf VALUES (?, ?, ?, ?, ?, 'UserTag', 'false', 'true', 'false')",
            (now, sid, col, now, col),
        )

    for _id, _p, m in seeded_books:
        cid = f"file:///mnt/onboard/Lekt/{safe_filename(m['authors'])}/{safe_filename(m['title'])}.kepub.epub"
        title_to_cid[m["title"]] = cid
        pct = m["percent_read"]
        status = 2 if pct >= 100 else (1 if pct > 0 else 0)
        kc.execute(
            "INSERT INTO content VALUES (?, '6', ?, ?, ?, ?, ?)",
            (cid, m["title"], m["authors"], status, pct, now if pct > 0 else None),
        )
        kc.execute(
            "INSERT INTO ShelfContent VALUES (?, ?, ?, 'false', 'false')",
            (m["collection"], cid, now),
        )

    for idx, (btitle, _author, text, note, cprog, created) in enumerate(KOBO_HIGHLIGHTS, start=1):
        kc.execute(
            "INSERT INTO Bookmark VALUES (?, ?, ?, ?, ?, ?)",
            (f"demo-bm-{idx}", title_to_cid[btitle], text, note, cprog, created),
        )

    kc.commit()
    ic = kc.execute("PRAGMA integrity_check;").fetchone()[0]
    ps = kc.execute("PRAGMA page_size;").fetchone()[0]
    kc.close()
    print(f"Kobo demo DB created (integrity_check={ic}, page_size={ps}).")

    # 2. Mock Kindle Paperwhite folder
    kindle_root = DEMO_DEVICES_DIR / "Kindle Paperwhite"
    kindle_docs = kindle_root / "documents"
    kindle_sys = kindle_root / "system"
    kindle_out = kindle_docs / "Lekt"
    kindle_sys.mkdir(parents=True, exist_ok=True)
    kindle_out.mkdir(parents=True, exist_ok=True)
    (kindle_sys / "version.txt").write_text("Kindle 5.16.21\n", encoding="utf-8")

    clippings_lines = []
    for title, author, meta_line, body in KINDLE_CLIPPINGS:
        clippings_lines.append(f"{title} ({author})\r\n- Your Highlight on {meta_line}\r\n\r\n{body}\r\n==========\r\n")
    (kindle_docs / "My Clippings.txt").write_text("".join(clippings_lines), encoding="utf-8")

    for _id, src_epub, m in seeded_books[:6]:
        dest_author = kindle_out / safe_filename(m["authors"])
        dest_author.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src_epub, dest_author / f"{safe_filename(m['title'])} - {safe_filename(m['authors'])}.epub")

    # 3. Mock Boox Palma folder with KOReader .sdr progress
    boox_root = DEMO_DEVICES_DIR / "Boox Palma"
    (boox_root / "koreader").mkdir(parents=True, exist_ok=True)
    boox_books = boox_root / "Books" / "Lekt"
    boox_books.mkdir(parents=True, exist_ok=True)
    for _id, src_epub, m in seeded_books[:4]:
        dest_author = boox_books / safe_filename(m["authors"])
        dest_author.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src_epub, dest_author / f"{safe_filename(m['title'])} - {safe_filename(m['authors'])}.epub")

    gatsby_sdr = boox_books / "F. Scott Fitzgerald" / "The Great Gatsby - F. Scott Fitzgerald.sdr"
    gatsby_sdr.mkdir(parents=True, exist_ok=True)
    (gatsby_sdr / "metadata.epub.lua").write_text(
        'return {\n    ["percent_finished"] = 0.74,\n    ["doc_pages"] = 180,\n}\n',
        encoding="utf-8",
    )

    # Register demo saved devices (preserving any existing non-demo entries)
    saved = [d for d in load_json_list(SAVED_DEVICES_PATH) if not str(d.get("id", "")).startswith("demo:")]
    saved.extend(
        [
            {"id": "demo:kobo", "name": "Kobo Clara Colour", "kind": "kobo", "path": str(kobo_root)},
            {"id": "demo:kindle", "name": "Kindle Paperwhite", "kind": "kindle", "path": str(kindle_root)},
            {"id": "demo:boox", "name": "Boox Palma", "kind": "android", "path": str(boox_root)},
        ]
    )
    SAVED_DEVICES_PATH.write_text(json.dumps(saved, indent=2), encoding="utf-8")

    # Register demo KOSync Wi-Fi progress records
    now_ts = int(datetime.now(timezone.utc).timestamp())
    kosync = {
        k: v
        for k, v in load_json_dict(KOSYNC_PROGRESS_PATH).items()
        if not str(k).startswith("demo:")
    }
    kosync.update(
        {
            "demo:gatsby": {
                "document": "demo:gatsby",
                "bookTitle": "The Great Gatsby",
                "progress": "/body/DocFragment[7]/body/p[12]",
                "percentage": 74.0,
                "device": "Boox Palma",
                "timestamp": now_ts - 1200,
            },
            "demo:meditations": {
                "document": "demo:meditations",
                "bookTitle": "Meditations",
                "progress": "/body/DocFragment[5]/body/p[8]",
                "percentage": 62.0,
                "device": "Kobo Clara Colour",
                "timestamp": now_ts - 4800,
            },
            "demo:sherlock": {
                "document": "demo:sherlock",
                "bookTitle": "The Adventures of Sherlock Holmes",
                "progress": "/body/DocFragment[4]/body/p[19]",
                "percentage": 48.0,
                "device": "Android Phone",
                "timestamp": now_ts - 9600,
            },
        }
    )
    KOSYNC_PROGRESS_PATH.write_text(json.dumps(kosync, indent=2), encoding="utf-8")

    # Switch active profile to Demo
    APP_STATE_PATH.write_text(json.dumps({"active_profile": "Demo"}, indent=2), encoding="utf-8")

    cover_count = len(list(covers_dir.iterdir()))
    print(f"Seeded {len(seeded_books)} books ({cover_count} covers) into 'Demo' profile.")
    print(f"Mock devices created under {DEMO_DEVICES_DIR}.")


def main() -> None:
    parser = argparse.ArgumentParser(description="Seed or clean the isolated Demo profile.")
    parser.add_argument("--clean", action="store_true", help="Remove Demo profile and mock devices.")
    args = parser.parse_args()
    if args.clean:
        clean_demo()
    else:
        seed_demo()


if __name__ == "__main__":
    main()
