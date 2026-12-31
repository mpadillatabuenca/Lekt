use std::path::PathBuf;
use std::process::Command;

use serde::Deserialize;
use uuid::Uuid;

use crate::features::metadata::models::OnlineMetadataCandidate;
use crate::features::metadata::ports::MetadataGateway;
use crate::shared::error::{AppError, AppResult};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

#[derive(Debug, Deserialize)]
struct OlSearchResponse {
    #[serde(default)]
    docs: Vec<OlDoc>,
}

#[derive(Debug, Deserialize)]
struct OlDoc {
    title: Option<String>,
    #[serde(default)]
    author_name: Vec<String>,
    #[serde(default)]
    publisher: Vec<String>,
    first_publish_year: Option<i32>,
    cover_i: Option<i64>,
}

pub fn parse_openlibrary_json(raw: &str) -> AppResult<Vec<OnlineMetadataCandidate>> {
    let parsed: OlSearchResponse = serde_json::from_str(raw)
        .map_err(|e| AppError::Network(format!("Invalid Open Library response: {e}")))?;
    let mut out = Vec::new();
    for doc in parsed.docs.into_iter().take(5) {
        let Some(title) = doc.title.filter(|t| !t.trim().is_empty()) else {
            continue;
        };
        let authors = if doc.author_name.is_empty() {
            "Unknown".to_string()
        } else {
            doc.author_name
                .into_iter()
                .take(3)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let publisher = doc.publisher.into_iter().next();
        let cover_url = doc
            .cover_i
            .map(|cid| format!("https://covers.openlibrary.org/b/id/{cid}-L.jpg"));
        out.push(OnlineMetadataCandidate {
            title,
            authors,
            publisher,
            first_publish_year: doc.first_publish_year,
            cover_url,
        });
    }
    Ok(out)
}

fn curl_command() -> Command {
    let mut cmd = Command::new("curl");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[derive(Debug, Default, Clone)]
pub struct CurlOpenLibraryAdapter;

impl CurlOpenLibraryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl MetadataGateway for CurlOpenLibraryAdapter {
    fn search(&self, query: &str) -> AppResult<Vec<OnlineMetadataCandidate>> {
        let url = format!(
            "https://openlibrary.org/search.json?q={}&limit=5&fields=title,author_name,publisher,first_publish_year,cover_i",
            url_encode(query)
        );
        let output = curl_command()
            .args(["-fsSL", "--max-time", "15", "-A", "Lekt/0.1", &url])
            .output()
            .map_err(|e| AppError::Network(format!("Failed to invoke curl: {e}")))?;

        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(AppError::Network(if err.is_empty() {
                "Open Library request failed.".to_string()
            } else {
                format!("Open Library error: {err}")
            }));
        }

        let raw = String::from_utf8_lossy(&output.stdout);
        parse_openlibrary_json(&raw)
    }

    fn download_cover(&self, cover_url: &str) -> AppResult<PathBuf> {
        let tmp = std::env::temp_dir().join(format!("lekt_cover_{}.jpg", Uuid::new_v4()));
        let output = curl_command()
            .args([
                "-fsSL",
                "--max-time",
                "15",
                "-A",
                "Lekt/0.1",
                "-o",
                &tmp.to_string_lossy(),
                cover_url,
            ])
            .output()
            .map_err(|e| AppError::Network(format!("Failed to download cover: {e}")))?;

        if !output.status.success() || !tmp.exists() {
            let _ = std::fs::remove_file(&tmp);
            return Err(AppError::Network(
                "Failed to download cover image from Open Library.".into(),
            ));
        }
        Ok(tmp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_openlibrary_search_json() {
        let json = r#"{
            "docs": [
                {
                    "title": "Dune",
                    "author_name": ["Frank Herbert"],
                    "publisher": ["Chilton Books"],
                    "first_publish_year": 1965,
                    "cover_i": 12345
                }
            ]
        }"#;
        let res = parse_openlibrary_json(json).unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].title, "Dune");
        assert_eq!(res[0].authors, "Frank Herbert");
        assert_eq!(res[0].first_publish_year, Some(1965));
        assert_eq!(
            res[0].cover_url.as_deref(),
            Some("https://covers.openlibrary.org/b/id/12345-L.jpg")
        );
    }

    #[test]
    fn handles_missing_title_and_invalid_json() {
        assert!(parse_openlibrary_json("not json").is_err());
        let json = r#"{"docs": [{"title": "  "}, {"title": "Valid"}]}"#;
        let res = parse_openlibrary_json(json).unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].authors, "Unknown");
    }
}
