use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::shared::error::{AppError, AppResult};

const KOBO_STYLE_TAG: &str =
    r#"<style type="text/css">div#book-inner { margin-top: 0; margin-bottom: 0; }</style>"#;

pub fn epub_to_kepub(src: &Path, dst: &Path) -> AppResult<()> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| AppError::Io(format!("Could not create target directory: {e}")))?;
    }

    let in_file =
        File::open(src).map_err(|e| AppError::Epub(format!("Cannot open source EPUB: {e}")))?;
    let mut archive =
        ZipArchive::new(in_file).map_err(|e| AppError::Epub(format!("Invalid ZIP/EPUB: {e}")))?;

    let out_file =
        File::create(dst).map_err(|e| AppError::Io(format!("Cannot create KEPUB output: {e}")))?;
    let mut writer = ZipWriter::new(out_file);

    if let Ok(mut mt) = archive.by_name("mimetype") {
        let mut buf = Vec::new();
        let _ = mt.read_to_end(&mut buf);
        writer
            .start_file(
                "mimetype",
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
            )
            .map_err(|e| AppError::Epub(e.to_string()))?;
        writer
            .write_all(&buf)
            .map_err(|e| AppError::Epub(e.to_string()))?;
    }

    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| AppError::Epub(e.to_string()))?;
        let name = entry.name().to_string();
        if name == "mimetype" || entry.is_dir() {
            continue;
        }
        let mut buf = Vec::new();
        entry
            .read_to_end(&mut buf)
            .map_err(|e| AppError::Epub(format!("Failed reading {name}: {e}")))?;

        let lower = name.to_lowercase();
        let is_content_doc = (lower.ends_with(".xhtml")
            || lower.ends_with(".html")
            || lower.ends_with(".htm"))
            && !lower.ends_with("nav.xhtml")
            && !lower.ends_with("toc.xhtml");

        let out_bytes = if is_content_doc {
            let text = String::from_utf8_lossy(&buf);
            if text.contains("class=\"koboSpan\"") || text.contains("class='koboSpan'") {
                buf
            } else {
                kepubify_xhtml(&text).into_bytes()
            }
        } else {
            buf
        };

        writer
            .start_file(&name, deflated)
            .map_err(|e| AppError::Epub(e.to_string()))?;
        writer
            .write_all(&out_bytes)
            .map_err(|e| AppError::Epub(e.to_string()))?;
    }

    writer
        .finish()
        .map_err(|e| AppError::Epub(format!("Failed closing KEPUB: {e}")))?;
    Ok(())
}

pub fn kepubify_xhtml(input: &str) -> String {
    let lower = input.to_lowercase();
    let (Some(body_open_start), Some(body_close_start)) =
        (find_tag_open(&lower, "body"), lower.rfind("</body>"))
    else {
        return input.to_string();
    };
    let Some(rel_end) = lower[body_open_start..].find('>') else {
        return input.to_string();
    };
    let body_open_end = body_open_start + rel_end + 1;
    if body_open_end > body_close_start {
        return input.to_string();
    }

    let mut head_part = input[..body_open_start].to_string();
    if let Some(head_end) = head_part.to_lowercase().rfind("</head>") {
        head_part.insert_str(head_end, KOBO_STYLE_TAG);
    }

    let body_open_tag = &input[body_open_start..body_open_end];
    let body_inner = &input[body_open_end..body_close_start];
    let tail = &input[body_close_start..];

    let wrapped_inner = wrap_text_nodes_with_kobo_spans(body_inner);

    format!(
        "{head_part}{body_open_tag}<div id=\"book-columns\"><div id=\"book-inner\">{wrapped_inner}</div></div>{tail}"
    )
}

fn find_tag_open(lower_html: &str, tag: &str) -> Option<usize> {
    let needle = format!("<{tag}");
    let mut start = 0;
    while let Some(pos) = lower_html[start..].find(&needle) {
        let abs = start + pos;
        let after = abs + needle.len();
        if let Some(ch) = lower_html[after..].chars().next() {
            if ch == '>' || ch.is_whitespace() || ch == '/' {
                return Some(abs);
            }
        }
        start = after;
    }
    None
}

fn wrap_text_nodes_with_kobo_spans(html: &str) -> String {
    let mut out = String::with_capacity(html.len() + html.len() / 4);
    let mut skip_depth = SkipTagCounter::default();
    let mut para_idx: usize = 1;
    let mut seg_idx: usize = 1;
    let mut in_comment = false;

    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if in_comment {
            if let Some(end) = html[i..].find("-->") {
                out.push_str(&html[i..i + end + 3]);
                i += end + 3;
                in_comment = false;
            } else {
                out.push_str(&html[i..]);
                break;
            }
            continue;
        }

        if bytes[i] == b'<' {
            if html[i..].starts_with("<!--") {
                in_comment = true;
                out.push_str("<!--");
                i += 4;
                continue;
            }
            if let Some(gt_rel) = html[i..].find('>') {
                let tag_raw = &html[i..i + gt_rel + 1];
                let inner = tag_raw[1..tag_raw.len() - 1].trim();
                let is_closing = inner.starts_with('/');
                let is_self_closing = inner.ends_with('/');
                let name_slice = inner
                    .trim_start_matches('/')
                    .split(|c: char| c.is_whitespace() || c == '/')
                    .next()
                    .unwrap_or("")
                    .to_lowercase();

                if is_skip_tag(&name_slice) && !is_self_closing {
                    skip_depth.update(&name_slice, is_closing);
                } else if is_block_tag(&name_slice) && is_closing {
                    para_idx += 1;
                    seg_idx = 1;
                }

                out.push_str(tag_raw);
                i += gt_rel + 1;
                continue;
            }
            out.push('<');
            i += 1;
        } else {
            let next_lt = html[i..].find('<').map(|p| i + p).unwrap_or(bytes.len());
            let text_chunk = &html[i..next_lt];
            if skip_depth.any_active() || text_chunk.trim().is_empty() {
                out.push_str(text_chunk);
            } else {
                for sentence in split_sentences(text_chunk) {
                    if sentence.trim().is_empty() {
                        out.push_str(sentence);
                    } else {
                        out.push_str(&format!(
                            "<span class=\"koboSpan\" id=\"kobo.{para_idx}.{seg_idx}\">{sentence}</span>"
                        ));
                        seg_idx += 1;
                    }
                }
            }
            i = next_lt;
        }
    }

    out
}

fn is_skip_tag(tag: &str) -> bool {
    matches!(tag, "script" | "style" | "pre" | "code" | "svg" | "math")
}

fn is_block_tag(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "blockquote"
    )
}

#[derive(Default)]
struct SkipTagCounter {
    script: usize,
    style: usize,
    pre: usize,
    code: usize,
    svg: usize,
    math: usize,
}

impl SkipTagCounter {
    fn slot(&mut self, tag: &str) -> Option<&mut usize> {
        match tag {
            "script" => Some(&mut self.script),
            "style" => Some(&mut self.style),
            "pre" => Some(&mut self.pre),
            "code" => Some(&mut self.code),
            "svg" => Some(&mut self.svg),
            "math" => Some(&mut self.math),
            _ => None,
        }
    }

    fn update(&mut self, tag: &str, closing: bool) {
        if let Some(c) = self.slot(tag) {
            if closing {
                *c = c.saturating_sub(1);
            } else {
                *c += 1;
            }
        }
    }

    fn any_active(&self) -> bool {
        self.script + self.style + self.pre + self.code + self.svg + self.math > 0
    }
}

fn split_sentences(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((_idx, ch)) = chars.next() {
        if matches!(ch, '.' | '!' | '?') {
            if let Some(&(next_idx, next_ch)) = chars.peek() {
                if next_ch.is_whitespace() {
                    parts.push(&text[start..next_idx]);
                    start = next_idx;
                }
            }
        }
    }
    if start < text.len() {
        parts.push(&text[start..]);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::epub::reader::tests::build_test_epub;
    use uuid::Uuid;

    #[test]
    fn converts_epub_to_valid_kepub_with_kobospans() {
        let src = std::env::temp_dir().join(format!("lekt_kepub_src_{}.epub", Uuid::new_v4()));
        let dst =
            std::env::temp_dir().join(format!("lekt_kepub_dst_{}.kepub.epub", Uuid::new_v4()));
        build_test_epub(&src);
        epub_to_kepub(&src, &dst).unwrap();

        let f = File::open(&dst).unwrap();
        let mut z = ZipArchive::new(f).unwrap();
        assert_eq!(z.by_index(0).unwrap().name(), "mimetype");
        let mut ch1 = String::new();
        z.by_name("OEBPS/Text/ch1.xhtml")
            .unwrap()
            .read_to_string(&mut ch1)
            .unwrap();
        drop(z);

        let _ = fs::remove_file(&src);
        let _ = fs::remove_file(&dst);

        assert!(ch1.contains("id=\"book-columns\""));
        assert!(ch1.contains("id=\"book-inner\""));
        assert!(ch1.contains("class=\"koboSpan\" id=\"kobo.1.1\""));
        assert!(ch1.contains("Hola mundo."));
        assert!(ch1.contains("Esta es una frase de prueba."));
    }

    #[test]
    fn skips_script_style_code_pre_and_svg_tags() {
        let html = "<html><head></head><body><script>var a = 1;</script><pre>code.</pre><svg><text>svg</text></svg><p>Real text.</p></body></html>";
        let out = kepubify_xhtml(html);
        assert!(out.contains("<script>var a = 1;</script>"));
        assert!(out.contains("<pre>code.</pre>"));
        assert!(out.contains("<svg><text>svg</text></svg>"));
        assert!(out.contains("class=\"koboSpan\"") && out.contains("Real text."));
    }

    #[test]
    fn epub_to_kepub_preserves_already_kepubified_xhtml() {
        let src = std::env::temp_dir().join(format!("lekt_kepub_idem_{}.epub", Uuid::new_v4()));
        let mid =
            std::env::temp_dir().join(format!("lekt_kepub_mid_{}.kepub.epub", Uuid::new_v4()));
        let dst =
            std::env::temp_dir().join(format!("lekt_kepub_fin_{}.kepub.epub", Uuid::new_v4()));
        build_test_epub(&src);
        epub_to_kepub(&src, &mid).unwrap();
        epub_to_kepub(&mid, &dst).unwrap();

        let mut a = String::new();
        let mut b = String::new();
        ZipArchive::new(File::open(&mid).unwrap())
            .unwrap()
            .by_name("OEBPS/Text/ch1.xhtml")
            .unwrap()
            .read_to_string(&mut a)
            .unwrap();
        ZipArchive::new(File::open(&dst).unwrap())
            .unwrap()
            .by_name("OEBPS/Text/ch1.xhtml")
            .unwrap()
            .read_to_string(&mut b)
            .unwrap();

        let _ = fs::remove_file(&src);
        let _ = fs::remove_file(&mid);
        let _ = fs::remove_file(&dst);

        assert_eq!(a, b);
    }
}
