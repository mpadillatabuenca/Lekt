use std::fs;
use std::path::Path;

use crate::features::highlights::models::HighlightItem;
use crate::features::highlights::ports::KindleClippingsReader;
use crate::shared::error::{AppError, AppResult};

pub fn parse_kindle_clippings_text(raw: &str) -> Vec<HighlightItem> {
    let cleaned = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut items = Vec::new();

    for (idx, block) in cleaned.split("==========").enumerate() {
        let lines: Vec<&str> = block
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect();
        if lines.len() < 3 {
            continue;
        }
        let header = lines[0];
        let meta = lines[1];
        let body = lines[2..].join("\n");
        if body.trim().is_empty() {
            continue;
        }

        let (title, author) = if let Some(pos) = header.rfind('(') {
            if header.ends_with(')') && pos > 0 {
                (
                    header[..pos].trim().to_string(),
                    header[pos + 1..header.len() - 1].trim().to_string(),
                )
            } else {
                (header.to_string(), "Unknown Author".to_string())
            }
        } else {
            (header.to_string(), "Unknown Author".to_string())
        };

        let date_created = meta
            .split('|')
            .last()
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        items.push(HighlightItem {
            bookmark_id: format!("kindle-{idx}"),
            book_title: title,
            author,
            text: body,
            annotation: None,
            chapter_progress: 0.0,
            date_created,
        });
    }

    items
}

#[derive(Debug, Default, Clone)]
pub struct FsKindleClippingsReader;

impl FsKindleClippingsReader {
    pub fn new() -> Self {
        Self
    }
}

impl KindleClippingsReader for FsKindleClippingsReader {
    fn read_kindle_clippings(&self, clippings_path: &Path) -> AppResult<Vec<HighlightItem>> {
        let raw = fs::read_to_string(clippings_path)
            .map_err(|e| AppError::Io(format!("Could not read My Clippings.txt: {e}")))?;
        Ok(parse_kindle_clippings_text(&raw))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_kindle_clippings_with_bom_and_multiple_books() {
        let raw = "\u{feff}Meditations (Marcus Aurelius)\r\n- Your Highlight on page 12 | Added on Monday\r\nYou have power over your mind.\r\n==========\r\nDune (Frank Herbert)\r\n- Your Bookmark on page 5 | Added on Tuesday\r\n==========\r\nDune (Frank Herbert)\r\n- Your Highlight on page 42 | Added on Wednesday\r\nFear is the mind-killer.\r\n==========\r\n";
        let items = parse_kindle_clippings_text(raw);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].book_title, "Meditations");
        assert_eq!(items[0].author, "Marcus Aurelius");
        assert_eq!(items[0].text, "You have power over your mind.");
        assert_eq!(items[0].date_created, "Added on Monday");
        assert_eq!(items[1].book_title, "Dune");
        assert_eq!(items[1].text, "Fear is the mind-killer.");
    }

    #[test]
    fn handles_header_without_author_parentheses() {
        let raw = "Anonymous Essay\n- Highlight | Added Friday\nShort quote.\n==========";
        let items = parse_kindle_clippings_text(raw);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].book_title, "Anonymous Essay");
        assert_eq!(items[0].author, "Unknown Author");
    }
}
