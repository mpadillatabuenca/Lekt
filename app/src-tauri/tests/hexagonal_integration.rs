mod common;

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;

use lekt_lib::build_app_state;
use lekt_lib::features::devices::models::DeviceKind;
use lekt_lib::features::library::models::{BookUpdate, BulkBookUpdate};
use lekt_lib::features::wifi_sync::md5::koreader_partial_md5;
use lekt_lib::shared::paths::StorageLayout;
use rusqlite::{Connection, OpenFlags};

use common::{
    build_synthetic_calibre, build_synthetic_epub, build_synthetic_kobo, build_tiny_jpeg, TempDir,
};

fn http_req(port: u16, method: &str, path: &str, body: Option<&str>) -> (String, Vec<u8>) {
    let mut s = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
    let payload = body.unwrap_or("");
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    );
    s.write_all(req.as_bytes()).unwrap();
    let mut raw = Vec::new();
    s.read_to_end(&mut raw).unwrap();
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .expect("HTTP response must have header/body separator");
    let head = String::from_utf8_lossy(&raw[..split]).to_string();
    let body_bytes = raw[split + 4..].to_vec();
    (head, body_bytes)
}

#[test]
fn end_to_end_library_profiles_polish_calibre_and_backup() {
    let tmp = TempDir::new("lekt_int_lib");
    let layout = StorageLayout::with_root(tmp.path.join("appdata")).unwrap();
    let state = build_app_state(layout);

    // 1. Create and switch to isolated profile
    let created = state.profiles.create_profile("Integration").unwrap();
    assert_eq!(created.active_profile, "Integration");
    assert_eq!(state.profiles.switch_profile("Integration").unwrap(), "Integration");

    // 2. Import EPUB + duplicate skip
    let epub_path = tmp.path.join("src").join("dune.epub");
    build_synthetic_epub(
        &epub_path,
        "Dune",
        "Frank Herbert",
        Some(("Dune Saga", 1.0)),
        "In the beginning Arrakis was a desert planet.",
        true,
    );
    let imp = state
        .library
        .import_epubs(vec![
            epub_path.to_string_lossy().into_owned(),
            epub_path.to_string_lossy().into_owned(),
        ])
        .unwrap();
    assert_eq!(imp.imported, 1);
    assert_eq!(imp.skipped, 1);
    assert!(imp.errors.is_empty());

    let lib = state.library.get_library().unwrap();
    assert_eq!(lib.stats.total_books, 1);
    let book = &lib.books[0];
    assert_eq!(book.decade.as_deref(), Some("1990s"));
    assert!(book.word_count.unwrap_or(0) >= 8);
    assert_eq!(book.reading_minutes, Some(1));
    assert_eq!(book.series.as_deref(), Some("Dune Saga"));
    assert_eq!(book.series_index, Some(1.0));

    // 3. Full metadata update + custom fields + tags normalization
    let mut custom = BTreeMap::new();
    custom.insert(" Mood ".into(), " Epic ".into());
    custom.insert("  ".into(), "ignored".into());
    let updated = state
        .library
        .update_book(BookUpdate {
            id: book.id.clone(),
            title: "Dune Revised".into(),
            authors: "Frank Herbert".into(),
            publisher: Some("Chilton Books".into()),
            language: Some("en".into()),
            description: Some("Desert epic.".into()),
            pub_year: Some(1965),
            tags: vec!["Sci-Fi".into(), "sci-fi".into(), "Favorite".into()],
            custom_fields: custom,
            collection: "Physical".into(),
            percent_read: 42,
            series: Some("Dune Chronicles".into()),
            series_index: Some(1.0),
        })
        .unwrap();
    assert_eq!(updated.decade.as_deref(), Some("1960s"));
    assert_eq!(updated.tags, vec!["Sci-Fi", "Favorite"]);
    assert_eq!(updated.custom_fields.get("Mood").map(String::as_str), Some("Epic"));

    // 4. Upload cover + Polish EPUB + Health check
    let cover_jpg = tmp.path.join("new_cover.jpg");
    build_tiny_jpeg(&cover_jpg);
    let with_cover = state
        .library
        .update_book_cover(&updated.id, &cover_jpg.to_string_lossy())
        .unwrap();
    assert!(with_cover.has_cover);

    let polish = state.library.polish_book(&updated.id).unwrap();
    assert!(polish.replaced_cover);
    assert_eq!(polish.removed_old_covers, 1);

    let health = state.library.check_book_epub_health(&updated.id).unwrap();
    assert!(health.ok, "Polished EPUB issues: {:?}", health.issues);

    // 5. Collections CRUD + Bulk ops + Word recount
    let lib_col = state.library.create_collection("Empty Shelf").unwrap();
    assert!(lib_col.stats.collections.contains(&"Empty Shelf".to_string()));
    let bulk_n = state
        .library
        .bulk_update_books(BulkBookUpdate {
            ids: vec![updated.id.clone()],
            collection: Some("Empty Shelf".into()),
            percent_read: Some(100),
        })
        .unwrap();
    assert_eq!(bulk_n, 1);
    let after_del_col = state.library.delete_collection("Empty Shelf").unwrap();
    assert_eq!(after_del_col.books[0].collection, "Unsorted");
    assert_eq!(state.library.recount_all_words().unwrap(), 1);

    // 6. Strictly read-only Calibre import (verify metadata.db byte-for-byte unchanged)
    let cal_dir = tmp.path.join("calibre");
    let cal_epub = tmp.path.join("src").join("calibre_book.epub");
    build_synthetic_epub(
        &cal_epub,
        "Calibre Classic",
        "Sample Author",
        None,
        "Read only import test words.",
        false,
    );
    build_synthetic_calibre(&cal_dir, "Calibre Classic", "Sample Author", &cal_epub);
    let db_before = fs::read(cal_dir.join("metadata.db")).unwrap();

    let cal_imp = state
        .library
        .import_from_calibre(&cal_dir.to_string_lossy())
        .unwrap();
    let db_after = fs::read(cal_dir.join("metadata.db")).unwrap();
    assert_eq!(db_before, db_after, "Calibre metadata.db must never be modified");
    assert_eq!(cal_imp.imported, 1);
    assert!(cal_imp.errors.is_empty());

    let lib_final = state.library.get_library().unwrap();
    assert_eq!(lib_final.stats.total_books, 2);
    let cal_book = lib_final
        .books
        .iter()
        .find(|b| b.title == "Calibre Classic")
        .unwrap();
    assert_eq!(cal_book.collection, "Kobo Store");
    assert_eq!(cal_book.percent_read, 80);
    assert_eq!(cal_book.series.as_deref(), Some("Calibre Saga"));
    assert_eq!(cal_book.series_index, Some(2.5));

    // 7. CSV Export & Mirror Backup
    let backup_dir = tmp.path.join("backup_out");
    let backup = state
        .library
        .backup_library(&backup_dir.to_string_lossy())
        .unwrap();
    assert!(backup.files_copied >= 3);
    assert!(fs::metadata(&backup.csv_path).unwrap().len() > 20);
    let csv = fs::read_to_string(&backup.csv_path).unwrap();
    assert!(csv.contains("Dune Revised"));
    assert!(csv.contains("Calibre Classic"));
}

#[test]
fn end_to_end_kobo_kindle_pocketbook_koreader_and_highlights() {
    let tmp = TempDir::new("lekt_int_dev");
    let layout = StorageLayout::with_root(tmp.path.join("appdata")).unwrap();
    let state = build_app_state(layout);
    state.profiles.create_profile("DevicesTest").unwrap();

    // Seed library with "Dune" (local 10%) and "Meditations" (local 0%)
    let dune_epub = tmp.path.join("dune.epub");
    let med_epub = tmp.path.join("meditations.epub");
    build_synthetic_epub(
        &dune_epub,
        "Dune",
        "Frank Herbert",
        Some(("Dune Saga", 1.0)),
        "Arrakis spice desert planet.",
        false,
    );
    build_synthetic_epub(
        &med_epub,
        "Meditations",
        "Marcus Aurelius",
        None,
        "You have power over your mind.",
        false,
    );
    state
        .library
        .import_epubs(vec![
            dune_epub.to_string_lossy().into_owned(),
            med_epub.to_string_lossy().into_owned(),
        ])
        .unwrap();

    // 1. Synthetic Kobo mount
    let kobo_mount = tmp.path.join("kobo");
    build_synthetic_kobo(&kobo_mount);
    state
        .devices
        .add_saved_device(
            "Test Kobo".into(),
            DeviceKind::Kobo,
            kobo_mount.to_string_lossy().into_owned(),
        )
        .unwrap();

    let health = state
        .devices
        .check_kobo_health(&kobo_mount.to_string_lossy())
        .unwrap();
    assert!(health.integrity_ok);
    assert_eq!(health.page_size, 4096);
    assert_eq!(health.highlight_count, 1);

    // Repair DB -> page_size=1024 preserving user
    let repair = state
        .devices
        .repair_kobo_db(&kobo_mount.to_string_lossy())
        .unwrap();
    assert!(repair.integrity_ok);
    assert_eq!(repair.page_size, 1024);
    assert!(repair.preserved_user);
    assert!(!state.devices.list_kobo_db_backups().unwrap().is_empty());

    // Sync Kobo -> pulls Dune 68%, writes Series/SeriesNumber, creates shelf, sends KEPUBs
    let sync = state
        .devices
        .sync_kobo(&kobo_mount.to_string_lossy())
        .unwrap();
    assert_eq!(sync.sent_books, 2);
    assert_eq!(sync.updated_collections, 1);
    assert_eq!(sync.pulled_progress, 1);

    let kobo_conn = Connection::open_with_flags(
        kobo_mount.join(".kobo").join("KoboReader.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let (series, snum): (Option<String>, Option<String>) = kobo_conn
        .query_row(
            "SELECT Series, SeriesNumber FROM content WHERE Title = 'Dune'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(series.as_deref(), Some("Dune Saga"));
    assert_eq!(snum.as_deref(), Some("1"));
    drop(kobo_conn);

    // Library progress updated to 68%
    let lib = state.library.get_library().unwrap();
    let dune = lib.books.iter().find(|b| b.title == "Dune").unwrap();
    assert_eq!(dune.percent_read, 68);

    // Restore progress back to Kobo
    let restore = state
        .devices
        .restore_progress_to_kobo(&kobo_mount.to_string_lossy())
        .unwrap();
    assert_eq!(restore.restored_books, 1);

    // 2. Kobo highlights + Markdown export
    let hl = state
        .highlights
        .get_device_highlights(true, &kobo_mount.to_string_lossy())
        .unwrap();
    assert_eq!(hl.len(), 1);
    assert_eq!(hl[0].text, "Fear is the mind-killer.");
    let md_out = tmp.path.join("md_export");
    let exp = state
        .highlights
        .export_highlights_markdown(
            &kobo_mount.to_string_lossy(),
            &md_out.to_string_lossy(),
        )
        .unwrap();
    assert_eq!(exp.files_written, 1);
    let md_content = fs::read_to_string(md_out.join("Dune.md")).unwrap();
    assert!(md_content.contains("Fear is the mind-killer."));
    assert!(md_content.contains("**Note:** Key quote"));

    // 3. Kindle saved folder + clippings
    let kindle_dir = tmp.path.join("kindle");
    fs::create_dir_all(kindle_dir.join("documents")).unwrap();
    fs::write(
        kindle_dir.join("documents").join("My Clippings.txt"),
        "Dune (Frank Herbert)\n- Your Highlight | Added Monday\nLitany against fear.\n==========\n",
    )
    .unwrap();
    let k_hl = state
        .highlights
        .get_device_highlights(false, &kindle_dir.to_string_lossy())
        .unwrap();
    assert_eq!(k_hl.len(), 1);

    // 4. PocketBook read-only explorer-3.db + KOReader .sdr progress pull
    let pb_dir = tmp.path.join("pocketbook");
    fs::create_dir_all(pb_dir.join("system").join("explorer-3")).unwrap();
    let pb_db = Connection::open(pb_dir.join("system").join("explorer-3").join("explorer-3.db"))
        .unwrap();
    pb_db
        .execute_batch(
            "CREATE TABLE books (id INTEGER PRIMARY KEY, title TEXT);
             CREATE TABLE books_settings (bookid INTEGER, cpage INTEGER, npages INTEGER);
             INSERT INTO books VALUES (1, 'Meditations');
             INSERT INTO books_settings VALUES (1, 50, 100);",
        )
        .unwrap();
    drop(pb_db);
    let pb_bytes_before =
        fs::read(pb_dir.join("system").join("explorer-3").join("explorer-3.db")).unwrap();
    let pb_sync = state
        .devices
        .sync_device("pb-1", DeviceKind::Pocketbook, &pb_dir.to_string_lossy())
        .unwrap();
    let pb_bytes_after =
        fs::read(pb_dir.join("system").join("explorer-3").join("explorer-3.db")).unwrap();
    assert_eq!(pb_bytes_before, pb_bytes_after, "PocketBook DB must stay read-only");
    assert_eq!(pb_sync.pulled_progress, 1);
    let med = state
        .library
        .get_library()
        .unwrap()
        .books
        .into_iter()
        .find(|b| b.title == "Meditations")
        .unwrap();
    assert_eq!(med.percent_read, 50);

    // KOReader .sdr overrides upward to 77%
    let sdr_dir = pb_dir.join("Books").join("Meditations - Marcus Aurelius.sdr");
    fs::create_dir_all(&sdr_dir).unwrap();
    fs::write(
        sdr_dir.join("metadata.epub.lua"),
        r#"return { ["percent_finished"] = 0.77 }"#,
    )
    .unwrap();
    let sdr_sync = state
        .devices
        .sync_device("pb-1", DeviceKind::Koreader, &pb_dir.to_string_lossy())
        .unwrap();
    assert_eq!(sdr_sync.pulled_progress, 1);

    // 5. Device-only book scan + import
    let extra_epub = pb_dir.join("Books").join("Republic - Plato.epub");
    build_synthetic_epub(&extra_epub, "Republic", "Plato", None, "Justice in the city.", false);
    let missing = state
        .devices
        .scan_device_only_books(DeviceKind::Koreader, &pb_dir.to_string_lossy())
        .unwrap();
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].title, "Republic");
    let imp_dev = state
        .devices
        .import_books_from_device(vec![missing[0].path.clone()])
        .unwrap();
    assert_eq!(imp_dev.imported, 1);
}

#[test]
fn end_to_end_wifi_sync_http_opds_downloads_and_kosync() {
    let tmp = TempDir::new("lekt_int_wifi");
    let layout = StorageLayout::with_root(tmp.path.join("appdata")).unwrap();
    let state = build_app_state(layout);
    state.profiles.create_profile("WifiTest").unwrap();

    let epub_path = tmp.path.join("odyssey.epub");
    build_synthetic_epub(
        &epub_path,
        "The Odyssey",
        "Homer",
        None,
        "Sing in me Muse and through me tell the story.",
        false,
    );
    state
        .library
        .import_epubs(vec![epub_path.to_string_lossy().into_owned()])
        .unwrap();
    let book = state.library.get_library().unwrap().books[0].clone();
    let partial_md5 =
        koreader_partial_md5(&state.library.book_epub_path(&book.id).unwrap()).unwrap();

    let status = state.wifi_sync.start_on("127.0.0.1", 0).unwrap();
    assert!(status.running);
    let port = status.port;
    assert!(port > 0);

    // GET /
    let (h_root, b_root) = http_req(port, "GET", "/", None);
    assert!(h_root.contains("200 OK"));
    assert!(String::from_utf8_lossy(&b_root).contains("The Odyssey"));

    // GET /opds
    let (h_opds, b_opds) = http_req(port, "GET", "/opds", None);
    assert!(h_opds.contains("200 OK"));
    assert!(String::from_utf8_lossy(&b_opds).contains(&format!("/books/{}/epub", book.id)));

    // GET /api/library
    let (h_api, b_api) = http_req(port, "GET", "/api/library", None);
    assert!(h_api.contains("200 OK"));
    assert!(String::from_utf8_lossy(&b_api).contains("The Odyssey"));

    // GET /books/<id>/epub and /books/<id>/kepub
    let (h_epub, b_epub) = http_req(port, "GET", &format!("/books/{}/epub", book.id), None);
    assert!(h_epub.contains("200 OK"));
    assert_eq!(&b_epub[..2], b"PK");

    let (h_kepub, b_kepub) = http_req(port, "GET", &format!("/books/{}/kepub", book.id), None);
    assert!(h_kepub.contains("200 OK"));
    assert_eq!(&b_kepub[..2], b"PK");
    assert!(b_kepub.len() >= b_epub.len());

    // KOSync auth + progress PUT/GET matched by partial MD5
    let (h_create, _) = http_req(port, "POST", "/users/create", Some("{}"));
    assert!(h_create.contains("201 Created"));
    let (h_auth, _) = http_req(port, "GET", "/users/auth", None);
    assert!(h_auth.contains("200 OK"));

    let put = format!(
        r#"{{"document":"{partial_md5}","progress":"/body/p[2]","percentage":0.63,"device":"KOReader"}}"#
    );
    let (h_put, _) = http_req(port, "PUT", "/syncs/progress", Some(&put));
    assert!(h_put.contains("200 OK"));

    let (h_get, b_get) = http_req(port, "GET", &format!("/syncs/progress/{partial_md5}"), None);
    assert!(h_get.contains("200 OK"));
    assert!(String::from_utf8_lossy(&b_get).contains("0.63"));

    // Confirm progress synced back to Lekt library
    let updated_book = state.library.get_book(&book.id).unwrap();
    assert_eq!(updated_book.percent_read, 63);

    let stopped = state.wifi_sync.stop().unwrap();
    assert!(!stopped.running);
}
