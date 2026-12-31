use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::features::highlights::models::{ExportResult, HighlightItem};
use crate::features::highlights::ports::HighlightExporter;
use crate::shared::error::{AppError, AppResult};
use crate::shared::text::sanitize_filename;

#[derive(Debug, Default, Clone)]
pub struct FsMarkdownHighlightExporter;

impl FsMarkdownHighlightExporter {
    pub fn new() -> Self {
        Self
    }
}

impl HighlightExporter for FsMarkdownHighlightExporter {
    fn export_markdown(
        &self,
        items: &[HighlightItem],
        output_dir: &Path,
    ) -> AppResult<ExportResult> {
        fs::create_dir_all(output_dir)
            .map_err(|e| AppError::Io(format!("Error creating export folder: {e}")))?;

        let mut grouped: HashMap<(String, String), Vec<&HighlightItem>> = HashMap::new();
        for item in items {
            grouped
                .entry((item.book_title.clone(), item.author.clone()))
                .or_default()
                .push(item);
        }

        let mut files_written = 0usize;
        for ((title, author), group) in grouped {
            let mut md = format!(
                "---\ntitle: \"{}\"\nauthor: \"{}\"\nsource: Lekt\nhighlights: {}\n---\n\n# {}\n*{}*\n\n",
                title.replace('"', "\\\""),
                author.replace('"', "\\\""),
                group.len(),
                title,
                author
            );
            for h in group {
                let pct = (h.chapter_progress * 100.0).round() as i32;
                md.push_str(&format!("> {}\n\n", h.text.trim().replace('\n', "\n> ")));
                if let Some(note) = &h.annotation {
                    md.push_str(&format!("**Note:** {}\n\n", note.trim()));
                }
                if !h.date_created.is_empty() || pct > 0 {
                    let prefix = if pct > 0 {
                        format!("Chapter {pct}% · ")
                    } else {
                        String::new()
                    };
                    md.push_str(&format!("*{prefix}{}*\n\n", h.date_created));
                }
                md.push_str("---\n\n");
            }
            let fname = format!("{}.md", sanitize_filename(&title));
            fs::write(output_dir.join(fname), md.as_bytes())
                .map_err(|e| AppError::Io(format!("Error writing Markdown: {e}")))?;
            files_written += 1;
        }

        Ok(ExportResult {
            files_written,
            output_dir: output_dir.to_string_lossy().into_owned(),
        })
    }
}
