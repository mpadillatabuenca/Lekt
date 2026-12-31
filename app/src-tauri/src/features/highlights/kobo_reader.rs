use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use crate::features::highlights::models::HighlightItem;
use crate::features::highlights::ports::KoboHighlightReader;
use crate::shared::error::{AppError, AppResult};

#[derive(Debug, Default, Clone)]
pub struct SqliteKoboHighlightReader;

impl SqliteKoboHighlightReader {
    pub fn new() -> Self {
        Self
    }
}

impl KoboHighlightReader for SqliteKoboHighlightReader {
    fn read_kobo_highlights(&self, mount_path: &Path) -> AppResult<Vec<HighlightItem>> {
        let db_path = mount_path.join(".kobo").join("KoboReader.sqlite");
        let conn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| AppError::Database(format!("Error opening KoboReader.sqlite: {e}")))?;

        let mut stmt = conn
            .prepare(
                r#"
                SELECT b.BookmarkID,
                       COALESCE(c.Title, 'Untitled'),
                       COALESCE(c.Attribution, 'Unknown Author'),
                       b.Text,
                       b.Annotation,
                       COALESCE(b.ChapterProgress, 0.0),
                       COALESCE(b.DateCreated, '')
                FROM Bookmark b
                LEFT JOIN content c ON c.ContentID = b.VolumeID AND c.ContentType = '6'
                WHERE b.Text IS NOT NULL AND trim(b.Text) != ''
                ORDER BY c.Title ASC, b.ChapterProgress ASC
                "#,
            )
            .map_err(|e| AppError::Database(format!("Error querying highlights: {e}")))?;

        let rows = stmt
            .query_map([], |r| {
                Ok(HighlightItem {
                    bookmark_id: r.get(0)?,
                    book_title: r.get(1)?,
                    author: r.get(2)?,
                    text: r.get(3)?,
                    annotation: r
                        .get::<_, Option<String>>(4)?
                        .filter(|s| !s.trim().is_empty()),
                    chapter_progress: r.get(5)?,
                    date_created: r.get(6)?,
                })
            })
            .map_err(|e| AppError::Database(format!("Error reading highlights: {e}")))?;

        Ok(rows.filter_map(|x| x.ok()).collect())
    }
}
