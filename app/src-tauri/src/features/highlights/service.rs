use std::path::Path;
use std::sync::Arc;

use crate::features::highlights::models::{ExportResult, HighlightItem};
use crate::features::highlights::ports::{
    HighlightExporter, KindleClippingsReader, KoboHighlightReader,
};
use crate::shared::error::AppResult;

pub struct HighlightsService {
    kobo_reader: Arc<dyn KoboHighlightReader>,
    kindle_reader: Arc<dyn KindleClippingsReader>,
    exporter: Arc<dyn HighlightExporter>,
}

impl HighlightsService {
    pub fn new(
        kobo_reader: Arc<dyn KoboHighlightReader>,
        kindle_reader: Arc<dyn KindleClippingsReader>,
        exporter: Arc<dyn HighlightExporter>,
    ) -> Self {
        Self {
            kobo_reader,
            kindle_reader,
            exporter,
        }
    }

    pub fn get_kobo_highlights(&self, mount_path: &str) -> AppResult<Vec<HighlightItem>> {
        self.kobo_reader.read_kobo_highlights(Path::new(mount_path))
    }

    pub fn parse_kindle_clippings(&self, clippings_path: &str) -> AppResult<Vec<HighlightItem>> {
        self.kindle_reader
            .read_kindle_clippings(Path::new(clippings_path))
    }

    pub fn get_device_highlights(
        &self,
        is_kobo: bool,
        mount_path: &str,
    ) -> AppResult<Vec<HighlightItem>> {
        let mount = Path::new(mount_path);
        if is_kobo {
            return self.kobo_reader.read_kobo_highlights(mount);
        }
        let kindle_clippings = mount.join("documents").join("My Clippings.txt");
        if kindle_clippings.exists() {
            return self.kindle_reader.read_kindle_clippings(&kindle_clippings);
        }
        let root_clippings = mount.join("My Clippings.txt");
        if root_clippings.exists() {
            return self.kindle_reader.read_kindle_clippings(&root_clippings);
        }
        Ok(Vec::new())
    }

    pub fn export_highlights_list_markdown(
        &self,
        items: &[HighlightItem],
        output_dir: &str,
    ) -> AppResult<ExportResult> {
        self.exporter.export_markdown(items, Path::new(output_dir))
    }

    pub fn export_highlights_markdown(
        &self,
        mount_path: &str,
        output_dir: &str,
    ) -> AppResult<ExportResult> {
        let items = self.get_kobo_highlights(mount_path)?;
        self.export_highlights_list_markdown(&items, output_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockKobo;
    impl KoboHighlightReader for MockKobo {
        fn read_kobo_highlights(&self, _mount: &Path) -> AppResult<Vec<HighlightItem>> {
            Ok(vec![HighlightItem {
                bookmark_id: "1".into(),
                book_title: "Book A".into(),
                author: "Auth A".into(),
                text: "Quote".into(),
                annotation: Some("Note".into()),
                chapter_progress: 0.5,
                date_created: "2026-01-01".into(),
            }])
        }
    }

    struct MockKindle;
    impl KindleClippingsReader for MockKindle {
        fn read_kindle_clippings(&self, _p: &Path) -> AppResult<Vec<HighlightItem>> {
            Ok(vec![])
        }
    }

    struct MockExporter;
    impl HighlightExporter for MockExporter {
        fn export_markdown(
            &self,
            items: &[HighlightItem],
            output_dir: &Path,
        ) -> AppResult<ExportResult> {
            Ok(ExportResult {
                files_written: items.len(),
                output_dir: output_dir.to_string_lossy().into_owned(),
            })
        }
    }

    #[test]
    fn dispatches_kobo_highlights_and_exports_via_ports() {
        let svc = HighlightsService::new(
            Arc::new(MockKobo),
            Arc::new(MockKindle),
            Arc::new(MockExporter),
        );
        let items = svc.get_device_highlights(true, "/fake/kobo").unwrap();
        assert_eq!(items.len(), 1);
        let exp = svc
            .export_highlights_markdown("/fake/kobo", "/fake/out")
            .unwrap();
        assert_eq!(exp.files_written, 1);
    }
}
