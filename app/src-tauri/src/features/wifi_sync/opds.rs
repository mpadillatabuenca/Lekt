use chrono::Utc;

pub fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn build_opds_feed(
    base_url: &str,
    profile_name: &str,
    books: &[(String, String, String, String)],
) -> String {
    let updated = Utc::now().to_rfc3339();
    let mut xml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <id>urn:lekt:{}</id>
  <title>Lekt - {}</title>
  <updated>{}</updated>
  <link rel="self" href="{}/opds" type="application/atom+xml;profile=opds-catalog;kind=acquisition"/>
"#,
        xml_escape(profile_name),
        xml_escape(profile_name),
        updated,
        xml_escape(base_url)
    );
    for (id, title, authors, collection) in books {
        xml.push_str(&format!(
            r#"  <entry>
    <id>urn:book:{}</id>
    <title>{}</title>
    <author><name>{}</name></author>
    <category term="{}"/>
    <updated>{}</updated>
    <link rel="http://opds-spec.org/acquisition" href="{}/books/{}/epub" type="application/epub+zip"/>
  </entry>
"#,
            xml_escape(id),
            xml_escape(title),
            xml_escape(authors),
            xml_escape(collection),
            updated,
            xml_escape(base_url),
            xml_escape(id)
        ));
    }
    xml.push_str("</feed>\n");
    xml
}

pub fn build_web_library_html(
    profile_name: &str,
    books: &[(String, String, String, String, i32)],
) -> String {
    let mut rows = String::new();
    for (id, title, authors, collection, pct) in books {
        rows.push_str(&format!(
            "<tr><td><strong>{}</strong><br><small>{}</small></td><td>{}</td><td class=\"r\">{}%</td><td class=\"r\"><a href=\"/books/{}/epub\">EPUB</a> <a href=\"/books/{}/kepub\">KEPUB</a></td></tr>",
            html_escape(title),
            html_escape(authors),
            html_escape(collection),
            pct,
            html_escape(id),
            html_escape(id)
        ));
    }
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Lekt</title>
<style>
body{{font-family:sans-serif;background:#f3f3ef;color:#141414;margin:0;padding:16px}}
h1{{font-size:16px;margin:0 0 12px;border-bottom:2px solid #141414;padding-bottom:8px}}
table{{width:100%;border-collapse:collapse;background:#fff;border:1px solid #141414}}
th,td{{padding:8px 10px;border-bottom:1px solid #d4d4cd;text-align:left;font-size:13px}}
.r{{text-align:right;white-space:nowrap}}
a{{color:#141414;border:1px solid #141414;padding:3px 7px;text-decoration:none;font-size:11px;margin-left:4px}}
a:hover{{background:#ea580c;color:#fff;border-color:#ea580c}}
</style>
</head>
<body>
<h1>Lekt &middot; {}</h1>
<table>
<thead><tr><th>Book</th><th>Collection</th><th class="r">%</th><th class="r">Download</th></tr></thead>
<tbody>{}</tbody>
</table>
</body>
</html>"#,
        html_escape(profile_name),
        rows
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_escaped_opds_and_html() {
        let books = vec![(
            "abc-1".into(),
            "War & Peace".into(),
            "Leo <Tolstoy>".into(),
            "Classic".into(),
        )];
        let xml = build_opds_feed("http://192.168.1.5:8787", "Default", &books);
        assert!(xml.contains("xmlns=\"http://www.w3.org/2005/Atom\""));
        assert!(xml.contains("War &amp; Peace"));
        assert!(xml.contains("Leo &lt;Tolstoy&gt;"));
        assert!(xml.contains("http://192.168.1.5:8787/books/abc-1/epub"));

        let html = build_web_library_html(
            "Default",
            &[("abc-1".into(), "War & Peace".into(), "Tolstoy".into(), "Classic".into(), 50)],
        );
        assert!(html.contains("War &amp; Peace"));
        assert!(html.contains("/books/abc-1/kepub"));
    }
}
