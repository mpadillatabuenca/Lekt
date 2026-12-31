use std::fs;
use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use walkdir::WalkDir;

use crate::shared::text::norm_key;

pub fn parse_koreader_sdr_percent(lua_text: &str) -> Option<i32> {
    let marker = "[\"percent_finished\"]";
    let start = lua_text.find(marker)?;
    let after = &lua_text[start + marker.len()..];
    let val_part = after.split('=').nth(1)?;
    let num_str: String = val_part
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    let val = num_str.parse::<f64>().ok()?;
    let pct = (val * 100.0).round() as i32;
    Some(pct.clamp(0, 100))
}

pub fn scan_koreader_sdr_progress(root: &Path) -> Vec<(String, i32)> {
    let mut found = Vec::new();
    for entry in WalkDir::new(root)
        .max_depth(4)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let p = entry.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !name.starts_with("metadata.") || !name.ends_with(".lua") || !p.is_file() {
            continue;
        }
        let Some(sdr_dir) = p.parent() else { continue };
        let sdr_name = sdr_dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if !sdr_name.ends_with(".sdr") {
            continue;
        }
        let book_stem = sdr_name.trim_end_matches(".sdr");
        let title_guess = book_stem.split(" - ").next().unwrap_or(book_stem);
        if let Ok(text) = fs::read_to_string(p) {
            if let Some(pct) = parse_koreader_sdr_percent(&text) {
                found.push((norm_key(title_guess), pct));
            }
        }
    }
    found
}

pub fn read_kindle_version(root: &Path) -> (String, String) {
    let ver_path = root.join("system").join("version.txt");
    let raw = fs::read_to_string(ver_path).unwrap_or_default();
    let first = raw.lines().next().unwrap_or("").trim();
    if first.is_empty() {
        return ("Kindle".to_string(), String::new());
    }
    ("Kindle".to_string(), first.to_string())
}

pub fn inspect_pocketbook_db(root: &Path) -> Option<(usize, Vec<(String, i32)>)> {
    let db_path = root
        .join("system")
        .join("explorer-3")
        .join("explorer-3.db");
    if !db_path.exists() {
        return None;
    }
    let conn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    let count: usize = conn
        .query_row("SELECT count(*) FROM books", [], |r| r.get::<_, usize>(0))
        .unwrap_or(0);
    let mut progress = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT b.title, bs.cpage, bs.npages FROM books b
         JOIN books_settings bs ON bs.bookid = b.id
         WHERE bs.cpage > 0 AND bs.npages > 0",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| {
            let title: String = r.get(0).unwrap_or_default();
            let cpage: i64 = r.get(1).unwrap_or(0);
            let npages: i64 = r.get(2).unwrap_or(0);
            Ok((title, cpage, npages))
        }) {
            for (title, cpage, npages) in rows.flatten() {
                if npages > 0 && !title.is_empty() {
                    let pct = ((cpage as f64 / npages as f64) * 100.0).round() as i32;
                    progress.push((title, pct.clamp(0, 100)));
                }
            }
        }
    }
    Some((count, progress))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_koreader_sdr_multiline_and_single_line() {
        let multi = r#"
return {
    ["doc_pages"] = 320,
    ["percent_finished"] = 0.642,
}
"#;
        assert_eq!(parse_koreader_sdr_percent(multi), Some(64));
        assert_eq!(
            parse_koreader_sdr_percent(r#"return { ["percent_finished"] = 1.2 }"#),
            Some(100)
        );
        assert_eq!(
            parse_koreader_sdr_percent(r#"return { ["percent_finished"] = -0.1 }"#),
            Some(0)
        );
        assert_eq!(parse_koreader_sdr_percent("return {}"), None);
    }
}
