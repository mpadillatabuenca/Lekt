use std::collections::BTreeMap;

pub fn sanitize_filename(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || ch.is_control() {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    let trimmed = out.trim().trim_matches('.').to_string();
    if trimmed.is_empty() {
        "book".to_string()
    } else if trimmed.chars().count() > 80 {
        trimmed.chars().take(80).collect()
    } else {
        trimmed
    }
}

pub fn norm_key(s: &str) -> String {
    s.to_lowercase()
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u")
        .replace('ñ', "n")
        .trim()
        .to_string()
}

pub fn compute_decade(pub_year: Option<i32>) -> Option<String> {
    pub_year.filter(|y| (1000..=2100).contains(y)).map(|y| {
        let d = (y / 10) * 10;
        format!("{d}s")
    })
}

pub fn compute_reading_minutes(word_count: Option<u64>) -> Option<u32> {
    word_count
        .filter(|&w| w > 0)
        .map(|w| ((w as f64) / 250.0).ceil().max(1.0) as u32)
}

pub fn csv_escape(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

pub fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for t in tags {
        let clean = t.trim();
        if !clean.is_empty() && !out.iter().any(|x: &String| x.eq_ignore_ascii_case(clean)) {
            out.push(clean.to_string());
        }
    }
    out
}

pub fn normalize_custom_fields(map: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    map.iter()
        .filter_map(|(k, v)| {
            let ck = k.trim();
            let cv = v.trim();
            if ck.is_empty() || cv.is_empty() {
                None
            } else {
                Some((ck.to_string(), cv.to_string()))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_filenames_and_handles_edges() {
        assert_eq!(sanitize_filename("Dune: Messiah?"), "Dune_ Messiah_");
        assert_eq!(sanitize_filename("..."), "book");
        let long = "a".repeat(120);
        assert_eq!(sanitize_filename(&long).chars().count(), 80);
    }

    #[test]
    fn normalizes_accented_keys() {
        assert_eq!(norm_key("  Rebelión en España  "), "rebelion en espana");
    }

    #[test]
    fn computes_decades_and_reading_minutes() {
        assert_eq!(compute_decade(Some(1994)).as_deref(), Some("1990s"));
        assert_eq!(compute_decade(Some(2001)).as_deref(), Some("2000s"));
        assert_eq!(compute_decade(Some(900)), None);
        assert_eq!(compute_decade(None), None);

        assert_eq!(compute_reading_minutes(Some(50_000)), Some(200));
        assert_eq!(compute_reading_minutes(Some(1)), Some(1));
        assert_eq!(compute_reading_minutes(Some(0)), None);
        assert_eq!(compute_reading_minutes(None), None);
    }

    #[test]
    fn escapes_csv_and_normalizes_tags_and_custom_fields() {
        assert_eq!(csv_escape("A \"B\""), "\"A \"\"B\"\"\"");
        assert_eq!(
            normalize_tags(&["classic".into(), "Classic".into(), "  ".into(), " sci-fi ".into()]),
            vec!["classic", "sci-fi"]
        );

        let mut map = BTreeMap::new();
        map.insert(" Mood ".into(), " Calm ".into());
        map.insert("".into(), "skip".into());
        map.insert("Empty".into(), "   ".into());
        let cleaned = normalize_custom_fields(&map);
        assert_eq!(cleaned.len(), 1);
        assert_eq!(cleaned.get("Mood").map(String::as_str), Some("Calm"));
    }
}
