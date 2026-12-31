use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use zip::ZipArchive;

use crate::shared::epub::models::{EpubHealthReport, EpubMetadata};
use crate::shared::error::{AppError, AppResult};

pub type ManifestMap = HashMap<String, (String, String, String)>;

pub fn parse_epub(path: &Path) -> AppResult<EpubMetadata> {
    let file = File::open(path).map_err(|e| AppError::Epub(format!("Cannot open EPUB: {e}")))?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| AppError::Epub(format!("Invalid EPUB/ZIP: {e}")))?;

    let container_xml = read_zip_text(&mut archive, "META-INF/container.xml")
        .ok_or_else(|| AppError::Epub("EPUB is missing META-INF/container.xml".into()))?;

    let opf_path = extract_rootfile_path(&container_xml)
        .ok_or_else(|| AppError::Epub("Missing OPF rootfile path in container.xml".into()))?;

    let opf_dir = match opf_path.rfind('/') {
        Some(idx) => &opf_path[..=idx],
        None => "",
    };

    let opf_xml = read_zip_text(&mut archive, &opf_path)
        .ok_or_else(|| AppError::Epub(format!("Missing OPF file: {opf_path}")))?;

    let (mut meta, cover_id, manifest) = parse_opf(&opf_xml);

    if meta.title.trim().is_empty() {
        meta.title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();
    }
    if meta.authors.trim().is_empty() {
        meta.authors = "Unknown Author".to_string();
    }

    let resolved_cover = cover_id
        .and_then(|id| manifest.get(&id).cloned())
        .or_else(|| {
            manifest
                .values()
                .find(|(href, media, props)| {
                    props.contains("cover-image")
                        || (media.starts_with("image/") && href.to_lowercase().contains("cover"))
                })
                .cloned()
        });

    if let Some((href, media, _)) = resolved_cover {
        let full_path = join_zip_path(opf_dir, &href);
        if let Some(bytes) = read_zip_bytes(&mut archive, &full_path) {
            let ext = if media.contains("png") || href.to_lowercase().ends_with(".png") {
                "png"
            } else if media.contains("webp") || href.to_lowercase().ends_with(".webp") {
                "webp"
            } else {
                "jpg"
            };
            meta.cover_bytes = Some(bytes);
            meta.cover_ext = Some(ext.to_string());
        }
    }

    drop(archive);
    meta.word_count = count_epub_words(path).ok();

    Ok(meta)
}

pub(crate) fn read_zip_bytes(archive: &mut ZipArchive<File>, path: &str) -> Option<Vec<u8>> {
    let target = path.replace('\\', "/");
    if let Ok(mut entry) = archive.by_name(&target) {
        let mut buf = Vec::new();
        if entry.read_to_end(&mut buf).is_ok() {
            return Some(buf);
        }
    }
    let target_lower = percent_decode(&target).to_lowercase();
    for i in 0..archive.len() {
        if let Ok(mut entry) = archive.by_index(i) {
            if entry.name().to_lowercase() == target_lower {
                let mut buf = Vec::new();
                if entry.read_to_end(&mut buf).is_ok() {
                    return Some(buf);
                }
            }
        }
    }
    None
}

pub(crate) fn read_zip_text(archive: &mut ZipArchive<File>, path: &str) -> Option<String> {
    let bytes = read_zip_bytes(archive, path)?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(crate) fn join_zip_path(base_dir: &str, href: &str) -> String {
    let clean_href = href.trim_start_matches('/').replace('\\', "/");
    let combined = if base_dir.is_empty() {
        clean_href
    } else {
        format!("{base_dir}{clean_href}")
    };
    let mut parts: Vec<&str> = Vec::new();
    for seg in combined.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

pub(crate) fn extract_rootfile_path(container_xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(container_xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                if local_name(e.name().as_ref()) == b"rootfile" {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"full-path" {
                            if let Ok(val) = attr.unescape_value() {
                                return Some(val.into_owned());
                            }
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    None
}

pub(crate) fn parse_opf(opf_xml: &str) -> (EpubMetadata, Option<String>, ManifestMap) {
    let mut reader = Reader::from_str(opf_xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();

    let mut meta = EpubMetadata::default();
    let mut authors: Vec<String> = Vec::new();
    let mut cover_id: Option<String> = None;
    let mut manifest: ManifestMap = HashMap::new();
    let mut current_tag: Option<Vec<u8>> = None;
    let mut current_meta_prop: Option<String> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let lname = local_name(e.name().as_ref()).to_vec();
                if lname == b"meta" {
                    let mut prop = None;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"property" {
                            prop = attr.unescape_value().ok().map(|s| s.into_owned());
                        }
                    }
                    current_meta_prop = prop;
                }
                current_tag = Some(lname);
            }
            Ok(Event::Empty(e)) => {
                let ename = e.name();
                let lname = local_name(ename.as_ref());
                if lname == b"meta" {
                    let mut name_attr = String::new();
                    let mut content_attr = String::new();
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"name" => {
                                name_attr = attr.unescape_value().unwrap_or_default().into_owned()
                            }
                            b"content" => {
                                content_attr =
                                    attr.unescape_value().unwrap_or_default().into_owned()
                            }
                            _ => {}
                        }
                    }
                    if name_attr == "cover" && !content_attr.is_empty() {
                        cover_id = Some(content_attr);
                    } else if name_attr == "calibre:series" && !content_attr.is_empty() {
                        meta.series = Some(content_attr);
                    } else if name_attr == "calibre:series_index" && !content_attr.is_empty() {
                        meta.series_index = content_attr.trim().parse::<f64>().ok();
                    }
                } else if lname == b"item" {
                    let mut id = String::new();
                    let mut href = String::new();
                    let mut media = String::new();
                    let mut props = String::new();
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"id" => id = attr.unescape_value().unwrap_or_default().into_owned(),
                            b"href" => {
                                href = attr.unescape_value().unwrap_or_default().into_owned()
                            }
                            b"media-type" => {
                                media = attr.unescape_value().unwrap_or_default().into_owned()
                            }
                            b"properties" => {
                                props = attr.unescape_value().unwrap_or_default().into_owned()
                            }
                            _ => {}
                        }
                    }
                    if !id.is_empty() && !href.is_empty() {
                        manifest.insert(id, (href, media, props));
                    }
                }
            }
            Ok(Event::Text(e)) => {
                let text = e.unescape().unwrap_or_default().trim().to_string();
                if text.is_empty() {
                    buf.clear();
                    continue;
                }
                if let Some(ref tag) = current_tag {
                    match tag.as_slice() {
                        b"title" if meta.title.is_empty() => meta.title = text,
                        b"creator" => authors.push(text),
                        b"publisher" if meta.publisher.is_none() => meta.publisher = Some(text),
                        b"language" if meta.language.is_none() => meta.language = Some(text),
                        b"description" if meta.description.is_none() => {
                            meta.description = Some(strip_tags(&text))
                        }
                        b"date" if meta.pub_year.is_none() => {
                            meta.pub_year = extract_year(&text);
                        }
                        b"subject" => {
                            let clean = text.trim();
                            if !clean.is_empty()
                                && !meta.tags.iter().any(|t| t.eq_ignore_ascii_case(clean))
                            {
                                meta.tags.push(clean.to_string());
                            }
                        }
                        b"meta" => {
                            if current_meta_prop.as_deref() == Some("belongs-to-collection")
                                && meta.series.is_none()
                            {
                                meta.series = Some(text);
                            } else if current_meta_prop.as_deref() == Some("group-position")
                                && meta.series_index.is_none()
                            {
                                meta.series_index = text.trim().parse::<f64>().ok();
                            }
                        }
                        _ => {}
                    }
                }
            }
            Ok(Event::End(_)) => {
                current_tag = None;
                current_meta_prop = None;
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    meta.authors = authors.join(", ");
    (meta, cover_id, manifest)
}

pub(crate) fn local_name(full: &[u8]) -> &[u8] {
    match full.iter().rposition(|&b| b == b':') {
        Some(idx) => &full[idx + 1..],
        None => full,
    }
}

fn strip_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_year(raw: &str) -> Option<i32> {
    let bytes = raw.as_bytes();
    for win in bytes.windows(4) {
        if win.iter().all(|b| b.is_ascii_digit()) {
            if let Ok(s) = std::str::from_utf8(win) {
                if let Ok(y) = s.parse::<i32>() {
                    if (1000..=2100).contains(&y) {
                        return Some(y);
                    }
                }
            }
        }
    }
    None
}

pub fn count_epub_words(path: &Path) -> AppResult<u64> {
    let file = File::open(path).map_err(|e| AppError::Epub(format!("Cannot open EPUB: {e}")))?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| AppError::Epub(format!("Invalid EPUB ZIP: {e}")))?;
    let container_xml = read_zip_text(&mut archive, "META-INF/container.xml")
        .ok_or_else(|| AppError::Epub("Missing META-INF/container.xml".into()))?;
    let opf_path = extract_rootfile_path(&container_xml)
        .ok_or_else(|| AppError::Epub("Missing OPF path".into()))?;
    let opf_dir = match opf_path.rfind('/') {
        Some(idx) => &opf_path[..=idx],
        None => "",
    };
    let opf_xml = read_zip_text(&mut archive, &opf_path)
        .ok_or_else(|| AppError::Epub(format!("Missing OPF file: {opf_path}")))?;
    let (_meta, _cover_id, manifest) = parse_opf(&opf_xml);

    let mut total_words: u64 = 0;
    let xhtml_hrefs: Vec<String> = manifest
        .into_values()
        .filter(|(href, media, _)| {
            media.contains("xhtml")
                || media.contains("html")
                || href.to_lowercase().ends_with(".xhtml")
                || href.to_lowercase().ends_with(".html")
        })
        .map(|(href, _, _)| href)
        .collect();

    for href in xhtml_hrefs {
        let full_path = join_zip_path(opf_dir, &href);
        let Some(xml) = read_zip_text(&mut archive, &full_path) else {
            continue;
        };
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        let mut skip_depth: usize = 0;
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) => {
                    let ename = e.name();
                    let lname = local_name(ename.as_ref());
                    if matches!(lname, b"head" | b"script" | b"style") {
                        skip_depth += 1;
                    }
                }
                Ok(Event::End(e)) => {
                    let ename = e.name();
                    let lname = local_name(ename.as_ref());
                    if matches!(lname, b"head" | b"script" | b"style") && skip_depth > 0 {
                        skip_depth -= 1;
                    }
                }
                Ok(Event::Text(e)) if skip_depth == 0 => {
                    if let Ok(text) = e.unescape() {
                        total_words += text.split_whitespace().count() as u64;
                    }
                }
                Ok(Event::Eof) => break,
                Err(_) => break,
                _ => {}
            }
            buf.clear();
        }
    }

    Ok(total_words)
}

pub fn check_epub_health(path: &Path) -> EpubHealthReport {
    let mut issues = Vec::new();
    let mut warnings = Vec::new();

    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            return EpubHealthReport {
                ok: false,
                chapter_count: 0,
                issues: vec![format!("Cannot open EPUB: {e}")],
                warnings,
            };
        }
    };
    let mut archive = match ZipArchive::new(file) {
        Ok(a) => a,
        Err(e) => {
            return EpubHealthReport {
                ok: false,
                chapter_count: 0,
                issues: vec![format!("Corrupted ZIP archive: {e}")],
                warnings,
            };
        }
    };

    if read_zip_text(&mut archive, "mimetype").is_none() {
        warnings.push("Missing mimetype entry".to_string());
    }

    let Some(container_xml) = read_zip_text(&mut archive, "META-INF/container.xml") else {
        issues.push("Missing META-INF/container.xml".to_string());
        return EpubHealthReport {
            ok: false,
            chapter_count: 0,
            issues,
            warnings,
        };
    };

    let Some(opf_path) = extract_rootfile_path(&container_xml) else {
        issues.push("Missing OPF rootfile path in container.xml".to_string());
        return EpubHealthReport {
            ok: false,
            chapter_count: 0,
            issues,
            warnings,
        };
    };

    let opf_dir = match opf_path.rfind('/') {
        Some(idx) => &opf_path[..=idx],
        None => "",
    };

    let Some(opf_xml) = read_zip_text(&mut archive, &opf_path) else {
        issues.push(format!("Missing OPF file: {opf_path}"));
        return EpubHealthReport {
            ok: false,
            chapter_count: 0,
            issues,
            warnings,
        };
    };

    let (meta, cover_id, manifest) = parse_opf(&opf_xml);
    if meta.title.trim().is_empty() {
        warnings.push("Missing title metadata".to_string());
    }
    if meta.authors.trim().is_empty() {
        warnings.push("Missing author metadata".to_string());
    }
    if meta.language.as_deref().unwrap_or("").trim().is_empty() {
        warnings.push("Missing language metadata".to_string());
    }
    let has_cover = cover_id
        .as_ref()
        .and_then(|id| manifest.get(id))
        .is_some()
        || manifest.values().any(|(href, media, props)| {
            props.contains("cover-image")
                || (media.starts_with("image/") && href.to_lowercase().contains("cover"))
        });
    if !has_cover {
        warnings.push("No embedded cover image".to_string());
    }

    let mut chapter_count = 0usize;
    let xhtml_items: Vec<(String, String)> = manifest
        .into_iter()
        .filter(|(_id, (href, media, _))| {
            media.contains("xhtml")
                || media.contains("html")
                || href.to_lowercase().ends_with(".xhtml")
                || href.to_lowercase().ends_with(".html")
        })
        .map(|(id, (href, _, _))| (id, href))
        .collect();

    for (_id, href) in xhtml_items {
        let full_path = join_zip_path(opf_dir, &href);
        let Some(xml) = read_zip_text(&mut archive, &full_path) else {
            issues.push(format!("Missing chapter file: {full_path}"));
            continue;
        };
        chapter_count += 1;
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Eof) => break,
                Err(e) => {
                    issues.push(format!("Malformed XHTML in {full_path}: {e}"));
                    break;
                }
                _ => {}
            }
            buf.clear();
        }
    }

    if chapter_count == 0 {
        issues.push("EPUB contains no XHTML chapters".to_string());
    }

    EpubHealthReport {
        ok: issues.is_empty(),
        chapter_count,
        issues,
        warnings,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::io::Write;
    use uuid::Uuid;
    use zip::write::SimpleFileOptions;

    pub fn build_test_epub(path: &Path) {
        let f = File::create(path).unwrap();
        let mut z = zip::ZipWriter::new(f);
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        z.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
        )
        .unwrap();
        z.write_all(b"application/epub+zip").unwrap();

        z.start_file("META-INF/container.xml", opts).unwrap();
        z.write_all(
            br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#,
        )
        .unwrap();

        z.start_file("OEBPS/content.opf", opts).unwrap();
        z.write_all(
            br#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>El Libro de Prueba</dc:title>
    <dc:creator>Autor Ejemplo</dc:creator>
    <dc:language>es</dc:language>
    <dc:publisher>Editorial Test</dc:publisher>
    <meta name="calibre:series" content="Saga Demo"/>
    <meta name="calibre:series_index" content="3"/>
  </metadata>
  <manifest>
    <item id="ch1" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine><itemref idref="ch1"/></spine>
</package>"#,
        )
        .unwrap();

        z.start_file("OEBPS/Text/ch1.xhtml", opts).unwrap();
        z.write_all(
            r#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Cap 1</title></head>
<body><h1>Capítulo 1</h1><p>Hola mundo. Esta es una frase de prueba.</p></body></html>"#
                .as_bytes(),
        )
        .unwrap();

        z.finish().unwrap();
    }

    #[test]
    fn parses_epub_metadata_and_series_index() {
        let tmp = std::env::temp_dir().join(format!("lekt_meta_{}.epub", Uuid::new_v4()));
        build_test_epub(&tmp);
        let meta = parse_epub(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(meta.title, "El Libro de Prueba");
        assert_eq!(meta.authors, "Autor Ejemplo");
        assert_eq!(meta.language.as_deref(), Some("es"));
        assert_eq!(meta.publisher.as_deref(), Some("Editorial Test"));
        assert_eq!(meta.series.as_deref(), Some("Saga Demo"));
        assert_eq!(meta.series_index, Some(3.0));
        assert_eq!(meta.word_count, Some(10));
    }

    #[test]
    fn checks_epub_health_for_valid_broken_and_invalid_zip() {
        let ok_path = std::env::temp_dir().join(format!("lekt_health_ok_{}.epub", Uuid::new_v4()));
        build_test_epub(&ok_path);
        let ok_rep = check_epub_health(&ok_path);
        let _ = std::fs::remove_file(&ok_path);
        assert!(ok_rep.ok);
        assert_eq!(ok_rep.chapter_count, 1);
        assert!(ok_rep.issues.is_empty());
        assert!(ok_rep.warnings.iter().any(|w| w.contains("cover")));

        let bad_path =
            std::env::temp_dir().join(format!("lekt_health_bad_{}.epub", Uuid::new_v4()));
        let f = File::create(&bad_path).unwrap();
        let mut z = zip::ZipWriter::new(f);
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        z.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
        )
        .unwrap();
        z.write_all(b"application/epub+zip").unwrap();
        z.start_file("META-INF/container.xml", opts).unwrap();
        z.write_all(br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#).unwrap();
        z.start_file("OEBPS/content.opf", opts).unwrap();
        z.write_all(br#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Broken</dc:title><dc:creator>Test</dc:creator></metadata><manifest><item id="c1" href="ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#).unwrap();
        z.start_file("OEBPS/ch1.xhtml", opts).unwrap();
        z.write_all(b"<html><body><p>Unclosed<div>mismatch</p></div></body></html>")
            .unwrap();
        z.finish().unwrap();

        let bad_rep = check_epub_health(&bad_path);
        let _ = std::fs::remove_file(&bad_path);
        assert!(!bad_rep.ok);
        assert!(bad_rep.issues.iter().any(|m| m.contains("Malformed XHTML")));

        let corrupt_path =
            std::env::temp_dir().join(format!("lekt_health_zip_{}.epub", Uuid::new_v4()));
        std::fs::write(&corrupt_path, b"not a zip").unwrap();
        let corrupt_rep = check_epub_health(&corrupt_path);
        let _ = std::fs::remove_file(&corrupt_path);
        assert!(!corrupt_rep.ok);
        assert!(corrupt_rep.issues.iter().any(|m| m.contains("Corrupted ZIP")));
    }

    #[test]
    fn counts_words_ignoring_head_script_and_style() {
        let p = std::env::temp_dir().join(format!("lekt_wc_{}.epub", Uuid::new_v4()));
        build_test_epub(&p);
        assert_eq!(count_epub_words(&p).unwrap(), 10);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn parses_epub3_collection_and_falls_back_to_filename() {
        let opf = r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:date>1984-06-08</dc:date>
    <dc:subject>Dystopia</dc:subject>
    <dc:subject>dystopia</dc:subject>
    <dc:description>&lt;p&gt;Classic novel&lt;/p&gt;</dc:description>
    <meta property="belongs-to-collection">Big Brother</meta>
    <meta property="group-position">1</meta>
  </metadata>
  <manifest/>
</package>"#;
        let (meta, _, _) = parse_opf(opf);
        assert_eq!(meta.pub_year, Some(1984));
        assert_eq!(meta.tags, vec!["Dystopia"]);
        assert_eq!(meta.description.as_deref(), Some("Classic novel"));
        assert_eq!(meta.series.as_deref(), Some("Big Brother"));
        assert_eq!(meta.series_index, Some(1.0));
    }
}
