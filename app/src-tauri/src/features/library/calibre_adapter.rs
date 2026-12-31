use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use crate::features::library::models::CalibreBookRecord;
use crate::features::library::ports::CalibreSource;
use crate::shared::error::{AppError, AppResult};

#[derive(Debug, Default, Clone)]
pub struct ReadOnlyCalibreSource;

impl ReadOnlyCalibreSource {
    pub fn new() -> Self {
        Self
    }
}

impl CalibreSource for ReadOnlyCalibreSource {
    fn read_calibre_books(&self, calibre_dir: &Path) -> AppResult<Vec<CalibreBookRecord>> {
        let cal_db_path = calibre_dir.join("metadata.db");
        if !cal_db_path.exists() {
            return Err(AppError::NotFound(format!(
                "metadata.db not found in {}",
                calibre_dir.display()
            )));
        }

        let cal_conn = Connection::open_with_flags(&cal_db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| {
                AppError::Database(format!("Failed to open Calibre metadata.db read-only: {e}"))
            })?;

        let origen_col: Option<(i64, bool)> = cal_conn
            .query_row(
                "SELECT id, normalized FROM custom_columns WHERE label = 'origen'",
                [],
                |r| Ok((r.get(0)?, r.get::<_, i64>(1)? != 0)),
            )
            .ok();
        let pct_col: Option<i64> = cal_conn
            .query_row(
                "SELECT id FROM custom_columns WHERE label = 'porcentaje'",
                [],
                |r| r.get(0),
            )
            .ok();

        let mut stmt = cal_conn
            .prepare(
                r#"
                SELECT b.id, b.title, b.path,
                       (SELECT group_concat(a.name, ', ')
                        FROM books_authors_link bal
                        JOIN authors a ON a.id = bal.author
                        WHERE bal.book = b.id),
                       (SELECT s.name
                        FROM books_series_link bsl
                        JOIN series s ON s.id = bsl.series
                        WHERE bsl.book = b.id LIMIT 1),
                       b.series_index,
                       (SELECT d.name
                        FROM data d
                        WHERE d.book = b.id AND upper(d.format) = 'EPUB' LIMIT 1)
                FROM books b
                ORDER BY b.id ASC
                "#,
            )
            .map_err(|e| AppError::Database(format!("Error querying Calibre books: {e}")))?;

        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<f64>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                ))
            })
            .map_err(|e| AppError::Database(format!("Error reading Calibre rows: {e}")))?;

        let mut records = Vec::new();
        for row in rows.flatten() {
            let (bid, title, rel_path, authors, series, series_index, epub_name) = row;
            let epub_path = epub_name.map(|fname| calibre_dir.join(&rel_path).join(format!("{fname}.epub")));
            let collection = origen_col.and_then(|(cid, normalized)| {
                if normalized {
                    let sql = format!(
                        "SELECT cc.value FROM books_custom_column_{cid}_link l JOIN custom_column_{cid} cc ON cc.id = l.value WHERE l.book = ?1 LIMIT 1"
                    );
                    cal_conn.query_row(&sql, [bid], |r| r.get::<_, String>(0)).ok()
                } else {
                    let sql = format!("SELECT value FROM custom_column_{cid} WHERE book = ?1 LIMIT 1");
                    cal_conn.query_row(&sql, [bid], |r| r.get::<_, String>(0)).ok()
                }
            });
            let percent_read = pct_col.and_then(|cid| {
                let sql = format!("SELECT value FROM custom_column_{cid} WHERE book = ?1 LIMIT 1");
                cal_conn.query_row(&sql, [bid], |r| r.get::<_, i32>(0)).ok()
            });

            records.push(CalibreBookRecord {
                title,
                authors,
                series,
                series_index,
                collection,
                percent_read,
                epub_path,
            });
        }

        Ok(records)
    }
}
