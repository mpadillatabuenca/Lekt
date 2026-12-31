use std::collections::HashSet;
use std::fs::File;
use std::io::{Cursor, Read, Write};
use std::path::Path;

use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::shared::epub::models::{EpubPolishOutcome, PolishMetadata};
use crate::shared::epub::reader::{
    extract_rootfile_path, join_zip_path, local_name, parse_opf, read_zip_text,
};
use crate::shared::error::{AppError, AppResult};

fn rel_path_between(from_dir: &str, to_file: &str) -> String {
    let from_parts: Vec<&str> = from_dir.split('/').filter(|s| !s.is_empty()).collect();
    let to_parts: Vec<&str> = to_file.split('/').filter(|s| !s.is_empty()).collect();
    let mut common = 0usize;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    let mut rel = Vec::new();
    for _ in common..from_parts.len() {
        rel.push("..");
    }
    for seg in &to_parts[common..] {
        rel.push(seg);
    }
    rel.join("/")
}

fn write_text_elem<W: Write>(writer: &mut Writer<W>, name: &str, value: &str) -> AppResult<()> {
    writer
        .write_event(Event::Start(BytesStart::new(name)))
        .map_err(|e| AppError::Epub(e.to_string()))?;
    writer
        .write_event(Event::Text(BytesText::new(value)))
        .map_err(|e| AppError::Epub(e.to_string()))?;
    writer
        .write_event(Event::End(BytesEnd::new(name)))
        .map_err(|e| AppError::Epub(e.to_string()))?;
    Ok(())
}

fn write_meta_kv<W: Write>(writer: &mut Writer<W>, name: &str, content: &str) -> AppResult<()> {
    let mut elem = BytesStart::new("meta");
    elem.push_attribute(("name", name));
    elem.push_attribute(("content", content));
    writer
        .write_event(Event::Empty(elem))
        .map_err(|e| AppError::Epub(e.to_string()))?;
    Ok(())
}

fn rewrite_opf(
    opf_xml: &str,
    meta: &PolishMetadata,
    old_cover_ids: &HashSet<String>,
    replace_cover: bool,
) -> AppResult<String> {
    let mut reader = Reader::from_str(opf_xml);
    let mut writer = Writer::new(Cursor::new(Vec::new()));
    let mut buf = Vec::new();

    let mut in_metadata = false;
    let mut in_manifest = false;
    let mut skip_tag: Option<Vec<u8>> = None;
    let mut skip_depth = 0usize;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let lname = local_name(e.name().as_ref()).to_vec();
                if skip_tag.is_some() {
                    skip_depth += 1;
                    buf.clear();
                    continue;
                }
                if lname == b"metadata" {
                    in_metadata = true;
                    writer
                        .write_event(Event::Start(e.to_owned()))
                        .map_err(|err| AppError::Epub(err.to_string()))?;
                } else if lname == b"manifest" {
                    in_manifest = true;
                    writer
                        .write_event(Event::Start(e.to_owned()))
                        .map_err(|err| AppError::Epub(err.to_string()))?;
                } else if in_metadata
                    && matches!(
                        lname.as_slice(),
                        b"title"
                            | b"creator"
                            | b"publisher"
                            | b"language"
                            | b"description"
                            | b"date"
                            | b"subject"
                    )
                {
                    skip_tag = Some(lname);
                    skip_depth = 1;
                } else if in_metadata && lname == b"meta" {
                    let mut is_managed = false;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"property" {
                            let val = attr.unescape_value().unwrap_or_default();
                            if val == "belongs-to-collection" || val == "group-position" {
                                is_managed = true;
                            }
                        }
                        if attr.key.as_ref() == b"name" {
                            let val = attr.unescape_value().unwrap_or_default();
                            if matches!(
                                val.as_ref(),
                                "cover" | "calibre:series" | "calibre:series_index"
                            ) {
                                is_managed = true;
                            }
                        }
                    }
                    if is_managed {
                        skip_tag = Some(lname);
                        skip_depth = 1;
                    } else {
                        writer
                            .write_event(Event::Start(e.to_owned()))
                            .map_err(|err| AppError::Epub(err.to_string()))?;
                    }
                } else {
                    writer
                        .write_event(Event::Start(e.to_owned()))
                        .map_err(|err| AppError::Epub(err.to_string()))?;
                }
            }
            Ok(Event::Empty(e)) => {
                if skip_tag.is_some() {
                    buf.clear();
                    continue;
                }
                let lname = local_name(e.name().as_ref()).to_vec();
                if in_metadata && lname == b"meta" {
                    let mut skip = false;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"name" {
                            let val = attr.unescape_value().unwrap_or_default();
                            if matches!(
                                val.as_ref(),
                                "cover" | "calibre:series" | "calibre:series_index"
                            ) {
                                skip = true;
                            }
                        }
                    }
                    if !skip {
                        writer
                            .write_event(Event::Empty(e.to_owned()))
                            .map_err(|err| AppError::Epub(err.to_string()))?;
                    }
                } else if in_manifest && replace_cover && lname == b"item" {
                    let mut is_old_cover = false;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"id" {
                            let val = attr.unescape_value().unwrap_or_default();
                            if old_cover_ids.contains(val.as_ref()) || val == "lekt-cover-img" {
                                is_old_cover = true;
                            }
                        }
                    }
                    if !is_old_cover {
                        writer
                            .write_event(Event::Empty(e.to_owned()))
                            .map_err(|err| AppError::Epub(err.to_string()))?;
                    }
                } else {
                    writer
                        .write_event(Event::Empty(e.to_owned()))
                        .map_err(|err| AppError::Epub(err.to_string()))?;
                }
            }
            Ok(Event::End(e)) => {
                let lname = local_name(e.name().as_ref()).to_vec();
                if skip_tag.is_some() {
                    skip_depth -= 1;
                    if skip_depth == 0 {
                        skip_tag = None;
                    }
                    buf.clear();
                    continue;
                }
                if lname == b"metadata" && in_metadata {
                    write_text_elem(&mut writer, "dc:title", meta.title.trim())?;
                    for author in meta
                        .authors
                        .split(',')
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                    {
                        write_text_elem(&mut writer, "dc:creator", author)?;
                    }
                    if let Some(pub_name) =
                        meta.publisher.as_deref().filter(|s| !s.trim().is_empty())
                    {
                        write_text_elem(&mut writer, "dc:publisher", pub_name.trim())?;
                    }
                    if let Some(lang) = meta.language.as_deref().filter(|s| !s.trim().is_empty()) {
                        write_text_elem(&mut writer, "dc:language", lang.trim())?;
                    }
                    if let Some(desc) =
                        meta.description.as_deref().filter(|s| !s.trim().is_empty())
                    {
                        write_text_elem(&mut writer, "dc:description", desc.trim())?;
                    }
                    if let Some(year) = meta.pub_year {
                        write_text_elem(&mut writer, "dc:date", &format!("{year}-01-01"))?;
                    }
                    for tag in &meta.tags {
                        let clean = tag.trim();
                        if !clean.is_empty() {
                            write_text_elem(&mut writer, "dc:subject", clean)?;
                        }
                    }
                    if let Some(series) = meta.series.as_deref().filter(|s| !s.trim().is_empty()) {
                        write_meta_kv(&mut writer, "calibre:series", series.trim())?;
                        if let Some(idx) = meta.series_index {
                            let idx_str = if (idx - idx.round()).abs() < 0.001 {
                                format!("{}", idx.round() as i64)
                            } else {
                                format!("{idx}")
                            };
                            write_meta_kv(&mut writer, "calibre:series_index", &idx_str)?;
                        }
                    }
                    if replace_cover {
                        write_meta_kv(&mut writer, "cover", "lekt-cover-img")?;
                    }
                    in_metadata = false;
                    writer
                        .write_event(Event::End(e.to_owned()))
                        .map_err(|err| AppError::Epub(err.to_string()))?;
                } else if lname == b"manifest" && in_manifest {
                    if replace_cover {
                        let mut item = BytesStart::new("item");
                        item.push_attribute(("id", "lekt-cover-img"));
                        item.push_attribute(("href", "lekt_cover.jpg"));
                        item.push_attribute(("media-type", "image/jpeg"));
                        item.push_attribute(("properties", "cover-image"));
                        writer
                            .write_event(Event::Empty(item))
                            .map_err(|err| AppError::Epub(err.to_string()))?;
                    }
                    in_manifest = false;
                    writer
                        .write_event(Event::End(e.to_owned()))
                        .map_err(|err| AppError::Epub(err.to_string()))?;
                } else {
                    writer
                        .write_event(Event::End(e.to_owned()))
                        .map_err(|err| AppError::Epub(err.to_string()))?;
                }
            }
            Ok(Event::Eof) => break,
            Ok(ev) => {
                if skip_tag.is_none() {
                    writer
                        .write_event(ev.into_owned())
                        .map_err(|err| AppError::Epub(err.to_string()))?;
                }
            }
            Err(e) => return Err(AppError::Epub(format!("Invalid OPF XML: {e}"))),
        }
        buf.clear();
    }

    let bytes = writer.into_inner().into_inner();
    String::from_utf8(bytes).map_err(|e| AppError::Epub(format!("OPF UTF-8 error: {e}")))
}

pub fn polish_epub(
    epub_path: &Path,
    meta: &PolishMetadata,
    cover_jpeg_bytes: Option<&[u8]>,
) -> AppResult<EpubPolishOutcome> {
    let src_file =
        File::open(epub_path).map_err(|e| AppError::Epub(format!("Cannot open EPUB: {e}")))?;
    let mut src_archive =
        ZipArchive::new(src_file).map_err(|e| AppError::Epub(format!("Invalid EPUB ZIP: {e}")))?;

    let container_xml = read_zip_text(&mut src_archive, "META-INF/container.xml")
        .ok_or_else(|| AppError::Epub("Missing META-INF/container.xml".into()))?;
    let opf_path = extract_rootfile_path(&container_xml)
        .ok_or_else(|| AppError::Epub("Missing OPF path".into()))?;
    let opf_dir = match opf_path.rfind('/') {
        Some(idx) => opf_path[..=idx].to_string(),
        None => String::new(),
    };
    let opf_xml = read_zip_text(&mut src_archive, &opf_path)
        .ok_or_else(|| AppError::Epub(format!("Missing OPF file: {opf_path}")))?;

    let (_parsed, cover_id, manifest) = parse_opf(&opf_xml);
    let replace_cover = cover_jpeg_bytes.is_some();

    let mut old_cover_ids: HashSet<String> = HashSet::new();
    let mut old_cover_paths: HashSet<String> = HashSet::new();
    let mut old_cover_basenames: Vec<String> = Vec::new();
    let new_cover_full = format!("{opf_dir}lekt_cover.jpg");

    if replace_cover {
        if let Some(cid) = cover_id {
            old_cover_ids.insert(cid);
        }
        for (id, (href, media, props)) in &manifest {
            if old_cover_ids.contains(id)
                || props.contains("cover-image")
                || id == "lekt-cover-img"
            {
                if media.starts_with("image/") || props.contains("cover-image") {
                    old_cover_ids.insert(id.clone());
                    let full = join_zip_path(&opf_dir, href);
                    if full != new_cover_full {
                        if let Some(base) = full.rsplit('/').next() {
                            old_cover_basenames.push(base.to_string());
                        }
                        old_cover_paths.insert(full.to_lowercase());
                    }
                }
            }
        }
    }

    let rewritten_opf = rewrite_opf(&opf_xml, meta, &old_cover_ids, replace_cover)?;

    let tmp_path = epub_path.with_extension("epub.polishing");
    let out_file =
        File::create(&tmp_path).map_err(|e| AppError::Io(format!("Cannot create temp EPUB: {e}")))?;
    let mut dst_archive = ZipWriter::new(out_file);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    dst_archive
        .start_file("mimetype", stored)
        .map_err(|e| AppError::Epub(e.to_string()))?;
    dst_archive
        .write_all(b"application/epub+zip")
        .map_err(|e| AppError::Epub(e.to_string()))?;

    let mut removed_old_covers = 0usize;
    let opf_norm = opf_path.replace('\\', "/").to_lowercase();

    for i in 0..src_archive.len() {
        let mut entry = src_archive
            .by_index(i)
            .map_err(|e| AppError::Epub(e.to_string()))?;
        let name = entry.name().replace('\\', "/");
        let name_lower = name.to_lowercase();

        if name_lower == "mimetype" || entry.is_dir() {
            continue;
        }
        if replace_cover && name_lower == new_cover_full.to_lowercase() {
            continue;
        }
        if replace_cover && old_cover_paths.contains(&name_lower) {
            removed_old_covers += 1;
            continue;
        }

        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|e| AppError::Epub(e.to_string()))?;

        if name_lower == opf_norm {
            dst_archive
                .start_file(&name, deflated)
                .map_err(|e| AppError::Epub(e.to_string()))?;
            dst_archive
                .write_all(rewritten_opf.as_bytes())
                .map_err(|e| AppError::Epub(e.to_string()))?;
        } else if replace_cover
            && !old_cover_basenames.is_empty()
            && (name_lower.ends_with(".xhtml") || name_lower.ends_with(".html"))
        {
            let mut text = String::from_utf8_lossy(&bytes).into_owned();
            let entry_dir = match name.rfind('/') {
                Some(idx) => &name[..idx],
                None => "",
            };
            let rel_new = rel_path_between(entry_dir, &new_cover_full);
            for old_base in &old_cover_basenames {
                if text.contains(old_base) {
                    for attr in ["src=\"", "href=\"", "xlink:href=\""] {
                        let mut search_from = 0usize;
                        while let Some(pos) = text[search_from..].find(attr) {
                            let val_start = search_from + pos + attr.len();
                            if let Some(end_rel) = text[val_start..].find('"') {
                                let val_end = val_start + end_rel;
                                let val = &text[val_start..val_end];
                                if val.ends_with(old_base.as_str()) {
                                    text.replace_range(val_start..val_end, &rel_new);
                                    search_from = val_start + rel_new.len();
                                    continue;
                                }
                                search_from = val_end + 1;
                            } else {
                                break;
                            }
                        }
                    }
                }
            }
            dst_archive
                .start_file(&name, deflated)
                .map_err(|e| AppError::Epub(e.to_string()))?;
            dst_archive
                .write_all(text.as_bytes())
                .map_err(|e| AppError::Epub(e.to_string()))?;
        } else {
            dst_archive
                .start_file(&name, deflated)
                .map_err(|e| AppError::Epub(e.to_string()))?;
            dst_archive
                .write_all(&bytes)
                .map_err(|e| AppError::Epub(e.to_string()))?;
        }
    }

    if let Some(cover_bytes) = cover_jpeg_bytes {
        dst_archive
            .start_file(&new_cover_full, deflated)
            .map_err(|e| AppError::Epub(e.to_string()))?;
        dst_archive
            .write_all(cover_bytes)
            .map_err(|e| AppError::Epub(e.to_string()))?;
    }

    dst_archive
        .finish()
        .map_err(|e| AppError::Epub(e.to_string()))?;
    drop(src_archive);

    std::fs::rename(&tmp_path, epub_path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_path);
        AppError::Io(format!("Failed to replace EPUB: {e}"))
    })?;

    let file_size = std::fs::metadata(epub_path).map(|m| m.len()).unwrap_or(0);
    Ok(EpubPolishOutcome {
        file_size,
        replaced_cover: replace_cover,
        removed_old_covers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::epub::reader::{check_epub_health, parse_epub};
    use uuid::Uuid;

    #[test]
    fn polishes_epub_updating_metadata_and_replacing_old_cover() {
        let p = std::env::temp_dir().join(format!("lekt_polish_{}.epub", Uuid::new_v4()));
        let f = File::create(&p).unwrap();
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
        z.write_all(br#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="uid">urn:uuid:1234</dc:identifier><dc:title>Old Title</dc:title><dc:creator>Old Author</dc:creator><meta name="cover" content="old-cov"/></metadata><manifest><item id="old-cov" href="Images/old_cover.jpg" media-type="image/jpeg"/><item id="ch1" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="ch1"/></spine></package>"#).unwrap();
        z.start_file("OEBPS/Images/old_cover.jpg", opts).unwrap();
        z.write_all(b"OLD_COVER_BYTES").unwrap();
        z.start_file("OEBPS/Text/ch1.xhtml", opts).unwrap();
        z.write_all(br#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>C1</title></head><body><img src="../Images/old_cover.jpg"/><p>Hello polished book.</p></body></html>"#).unwrap();
        z.finish().unwrap();

        let new_meta = PolishMetadata {
            title: "Polished Title".to_string(),
            authors: "New Author".to_string(),
            publisher: Some("Swiss Press".to_string()),
            language: Some("en".to_string()),
            description: Some("A clean edition.".to_string()),
            pub_year: Some(1994),
            tags: vec!["classic".to_string(), "favorite".to_string()],
            series: Some("Demo Series".to_string()),
            series_index: Some(2.0),
        };

        let out = polish_epub(&p, &new_meta, Some(b"NEW_JPEG_BYTES")).unwrap();
        assert!(out.replaced_cover);
        assert_eq!(out.removed_old_covers, 1);

        let check_f = File::open(&p).unwrap();
        let mut check_z = ZipArchive::new(check_f).unwrap();
        let first_entry = check_z.by_index(0).unwrap();
        assert_eq!(first_entry.name(), "mimetype");
        assert_eq!(first_entry.compression(), CompressionMethod::Stored);
        drop(first_entry);

        let names: Vec<String> = (0..check_z.len())
            .map(|i| check_z.by_index(i).unwrap().name().to_string())
            .collect();
        let mut ch1_xml = String::new();
        check_z
            .by_name("OEBPS/Text/ch1.xhtml")
            .unwrap()
            .read_to_string(&mut ch1_xml)
            .unwrap();
        drop(check_z);

        assert!(!names.iter().any(|n| n.contains("old_cover.jpg")));
        assert!(names.iter().any(|n| n.contains("lekt_cover.jpg")));
        assert!(ch1_xml.contains("../lekt_cover.jpg"));

        let parsed = parse_epub(&p).unwrap();
        let health = check_epub_health(&p);
        let _ = std::fs::remove_file(&p);

        assert_eq!(parsed.title, "Polished Title");
        assert_eq!(parsed.authors, "New Author");
        assert_eq!(parsed.publisher.as_deref(), Some("Swiss Press"));
        assert_eq!(parsed.language.as_deref(), Some("en"));
        assert_eq!(parsed.pub_year, Some(1994));
        assert_eq!(parsed.tags, vec!["classic", "favorite"]);
        assert_eq!(parsed.series.as_deref(), Some("Demo Series"));
        assert_eq!(parsed.series_index, Some(2.0));
        assert_eq!(parsed.cover_bytes.as_deref(), Some(&b"NEW_JPEG_BYTES"[..]));
        assert!(health.ok, "Expected healthy EPUB, got issues: {:?}", health.issues);
    }
}
