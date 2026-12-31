use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

pub struct TempDir {
    pub path: PathBuf,
}

impl TempDir {
    pub fn new(prefix: &str) -> Self {
        let path = std::env::temp_dir().join(format!("{prefix}_{}", Uuid::new_v4()));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn build_synthetic_epub(
    path: &Path,
    title: &str,
    author: &str,
    series: Option<(&str, f64)>,
    body_text: &str,
    with_old_cover: bool,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let f = File::create(path).unwrap();
    let mut z = ZipWriter::new(f);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    z.start_file("mimetype", stored).unwrap();
    z.write_all(b"application/epub+zip").unwrap();

    z.start_file("META-INF/container.xml", deflated).unwrap();
    z.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#,
    )
    .unwrap();

    let series_xml = match series {
        Some((s, idx)) => format!(
            "<meta name=\"calibre:series\" content=\"{s}\"/><meta name=\"calibre:series_index\" content=\"{idx}\"/>"
        ),
        None => String::new(),
    };
    let cover_meta = if with_old_cover {
        "<meta name=\"cover\" content=\"old-cover\"/>"
    } else {
        ""
    };
    let cover_manifest = if with_old_cover {
        "<item id=\"old-cover\" href=\"Images/old_cover.jpg\" media-type=\"image/jpeg\"/>"
    } else {
        ""
    };

    let opf = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="uid">urn:uuid:{}</dc:identifier>
    <dc:title>{title}</dc:title>
    <dc:creator>{author}</dc:creator>
    <dc:language>en</dc:language>
    <dc:publisher>Origin Press</dc:publisher>
    <dc:date>1994-03-01</dc:date>
    <dc:subject>classic</dc:subject>
    {series_xml}
    {cover_meta}
  </metadata>
  <manifest>
    {cover_manifest}
    <item id="ch1" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine><itemref idref="ch1"/></spine>
</package>"#,
        Uuid::new_v4()
    );
    z.start_file("OEBPS/content.opf", deflated).unwrap();
    z.write_all(opf.as_bytes()).unwrap();

    if with_old_cover {
        z.start_file("OEBPS/Images/old_cover.jpg", deflated).unwrap();
        z.write_all(b"OLD_COVER_DATA").unwrap();
    }

    let img_tag = if with_old_cover {
        "<img src=\"../Images/old_cover.jpg\" alt=\"cover\"/>"
    } else {
        ""
    };
    let xhtml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Chapter 1</title></head>
<body>{img_tag}<h1>Chapter 1</h1><p>{body_text}</p></body></html>"#
    );
    z.start_file("OEBPS/Text/ch1.xhtml", deflated).unwrap();
    z.write_all(xhtml.as_bytes()).unwrap();

    z.finish().unwrap();
}

pub fn build_tiny_jpeg(path: &Path) {
    let img = image::RgbImage::from_pixel(40, 60, image::Rgb([234, 88, 12]));
    img.save_with_format(path, image::ImageFormat::Jpeg).unwrap();
}

pub fn build_synthetic_calibre(cal_dir: &Path, book_title: &str, author: &str, epub_src: &Path) {
    let rel = "Sample Author/Sample Book (1)";
    fs::create_dir_all(cal_dir.join(rel)).unwrap();
    fs::copy(epub_src, cal_dir.join(rel).join("Sample Book.epub")).unwrap();

    let cal_db = Connection::open(cal_dir.join("metadata.db")).unwrap();
    cal_db
        .execute_batch(&format!(
            "CREATE TABLE books (id INTEGER PRIMARY KEY, title TEXT, path TEXT, series_index REAL);
             CREATE TABLE authors (id INTEGER PRIMARY KEY, name TEXT);
             CREATE TABLE books_authors_link (book INTEGER, author INTEGER);
             CREATE TABLE series (id INTEGER PRIMARY KEY, name TEXT);
             CREATE TABLE books_series_link (book INTEGER, series INTEGER);
             CREATE TABLE data (book INTEGER, name TEXT, format TEXT);
             CREATE TABLE custom_columns (id INTEGER PRIMARY KEY, label TEXT, normalized INTEGER);
             CREATE TABLE custom_column_1 (id INTEGER PRIMARY KEY, value TEXT);
             CREATE TABLE books_custom_column_1_link (book INTEGER, value INTEGER);
             CREATE TABLE custom_column_2 (book INTEGER, value INTEGER);
             INSERT INTO books VALUES (1, '{book_title}', '{rel}', 2.5);
             INSERT INTO authors VALUES (1, '{author}');
             INSERT INTO books_authors_link VALUES (1, 1);
             INSERT INTO series VALUES (1, 'Calibre Saga');
             INSERT INTO books_series_link VALUES (1, 1);
             INSERT INTO data VALUES (1, 'Sample Book', 'EPUB');
             INSERT INTO custom_columns VALUES (1, 'origen', 1), (2, 'porcentaje', 0);
             INSERT INTO custom_column_1 VALUES (1, 'Kobo Store');
             INSERT INTO books_custom_column_1_link VALUES (1, 1);
             INSERT INTO custom_column_2 VALUES (1, 80);"
        ))
        .unwrap();
}

pub fn build_synthetic_kobo(mount: &Path) {
    let kobo_dir = mount.join(".kobo");
    fs::create_dir_all(&kobo_dir).unwrap();
    fs::write(
        kobo_dir.join("version"),
        "N367000000001,1,4.39.23027,1,1,000000000393",
    )
    .unwrap();

    let db = Connection::open(kobo_dir.join("KoboReader.sqlite")).unwrap();
    db.execute_batch(
        "PRAGMA page_size = 4096;
         PRAGMA journal_mode = DELETE;
         CREATE TABLE user (UserID TEXT PRIMARY KEY, UserEmail TEXT);
         INSERT INTO user VALUES ('u-1', 'reader@example.com');
         CREATE TABLE content (
             ContentID TEXT PRIMARY KEY,
             ContentType TEXT,
             Title TEXT,
             Attribution TEXT,
             ReadStatus INTEGER,
             ___PercentRead INTEGER,
             DateLastRead TEXT,
             Series TEXT,
             SeriesNumber TEXT,
             SeriesID TEXT
         );
         CREATE TABLE Shelf (
             CreationDate TEXT,
             Id TEXT,
             InternalName TEXT,
             LastModified TEXT,
             Name TEXT PRIMARY KEY,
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
             _IsSynced TEXT,
             PRIMARY KEY (ShelfName, ContentId)
         );
         CREATE TABLE Bookmark (
             BookmarkID TEXT PRIMARY KEY,
             VolumeID TEXT,
             Text TEXT,
             Annotation TEXT,
             ChapterProgress REAL,
             DateCreated TEXT
         );
         INSERT INTO content VALUES ('file:///mnt/onboard/dune.kepub.epub', '6', 'Dune', 'Frank Herbert', 1, 68, NULL, NULL, NULL, NULL);
         INSERT INTO Shelf VALUES ('2026-01-01', 's-old', 'EmptyOld', '2026-01-01', 'EmptyOld', 'UserTag', 'false', 'true', 'false');
         INSERT INTO Bookmark VALUES ('bm-1', 'file:///mnt/onboard/dune.kepub.epub', 'Fear is the mind-killer.', 'Key quote', 0.25, '2026-12-01T10:00:00Z');",
    )
    .unwrap();
}
