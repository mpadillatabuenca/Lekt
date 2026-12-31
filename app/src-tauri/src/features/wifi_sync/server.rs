use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use chrono::Utc;
use serde::Deserialize;
use uuid::Uuid;

use crate::features::library::service::LibraryService;
use crate::features::wifi_sync::md5::koreader_partial_md5;
use crate::features::wifi_sync::models::WifiProgressRecord;
use crate::features::wifi_sync::opds::{build_opds_feed, build_web_library_html};
use crate::features::wifi_sync::ports::KosyncProgressStore;
use crate::shared::epub::ports::EpubEngine;
use crate::shared::error::{AppError, AppResult};
use crate::shared::text::{norm_key, sanitize_filename};

#[derive(Debug, Clone, Deserialize)]
struct KosyncPutPayload {
    document: String,
    #[serde(default)]
    progress: String,
    #[serde(default)]
    percentage: f64,
    #[serde(default)]
    device: String,
}

pub fn detect_lan_ip() -> String {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(_) => return "127.0.0.1".to_string(),
    };
    if socket.connect("8.8.8.8:80").is_err() {
        return "127.0.0.1".to_string();
    }
    socket
        .local_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string())
}

fn write_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn write_download(stream: &mut TcpStream, filename: &str, content_type: &str, body: &[u8]) {
    let safe = filename.replace('"', "_");
    let header = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Disposition: attachment; filename=\"{safe}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn read_http_request(stream: &mut TcpStream) -> Option<(String, String, String, Vec<u8>)> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 2048];
    let header_end;
    loop {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            header_end = pos + 4;
            break;
        }
        if buf.len() > 64 * 1024 {
            return None;
        }
    }

    let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let mut lines = head.lines();
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.split('?').next()?.to_string();

    let mut content_length = 0usize;
    let mut host = String::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().unwrap_or(0);
            } else if k.eq_ignore_ascii_case("host") {
                host = v.trim().to_string();
            }
        }
    }

    let mut body = buf[header_end..].to_vec();
    let cap = content_length.min(1024 * 1024);
    while body.len() < cap {
        let n = stream.read(&mut tmp).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    body.truncate(cap);
    Some((method, path, host, body))
}

fn match_kosync_to_library(library: &LibraryService, document: &str, pct: i32) -> Option<String> {
    let lib = library.get_library().ok()?;
    for book in &lib.books {
        if let Ok(path) = library.book_epub_path(&book.id) {
            if koreader_partial_md5(&path).as_deref() == Some(document) {
                let _ = library.update_book_progress(&book.id, pct);
                return Some(book.title.clone());
            }
        }
    }
    let doc_norm = norm_key(document);
    for book in &lib.books {
        if book.id == document || norm_key(&book.title) == doc_norm {
            let _ = library.update_book_progress(&book.id, pct);
            return Some(book.title.clone());
        }
    }
    if library
        .update_book_progress_if_higher(&doc_norm, pct)
        .unwrap_or(false)
    {
        return Some(document.to_string());
    }
    None
}

fn handle_connection(
    mut stream: TcpStream,
    library: Arc<LibraryService>,
    epub: Arc<dyn EpubEngine>,
    progress_store: Arc<dyn KosyncProgressStore>,
) {
    let Some((method, path, host, body)) = read_http_request(&mut stream) else {
        return;
    };
    let base_url = if host.is_empty() {
        format!("http://{}", detect_lan_ip())
    } else {
        format!("http://{host}")
    };

    if method == "OPTIONS" {
        write_response(&mut stream, "204 No Content", "text/plain", b"");
        return;
    }

    if method == "GET" && path == "/" {
        match library.get_library() {
            Ok(lib) => {
                let items: Vec<_> = lib
                    .books
                    .into_iter()
                    .map(|b| (b.id, b.title, b.authors, b.collection, b.percent_read))
                    .collect();
                let html = build_web_library_html(&lib.active_profile, &items);
                write_response(
                    &mut stream,
                    "200 OK",
                    "text/html; charset=utf-8",
                    html.as_bytes(),
                );
            }
            Err(e) => write_response(
                &mut stream,
                "500 Internal Server Error",
                "text/plain",
                e.to_string().as_bytes(),
            ),
        }
        return;
    }

    if method == "GET" && path == "/opds" {
        match library.get_library() {
            Ok(lib) => {
                let items: Vec<_> = lib
                    .books
                    .into_iter()
                    .map(|b| (b.id, b.title, b.authors, b.collection))
                    .collect();
                let xml = build_opds_feed(&base_url, &lib.active_profile, &items);
                write_response(
                    &mut stream,
                    "200 OK",
                    "application/atom+xml;profile=opds-catalog;kind=acquisition;charset=utf-8",
                    xml.as_bytes(),
                );
            }
            Err(e) => write_response(
                &mut stream,
                "500 Internal Server Error",
                "text/plain",
                e.to_string().as_bytes(),
            ),
        }
        return;
    }

    if method == "GET" && path == "/api/library" {
        match library
            .get_library()
            .and_then(|l| serde_json::to_vec(&l).map_err(AppError::from))
        {
            Ok(json) => write_response(&mut stream, "200 OK", "application/json", &json),
            Err(e) => write_response(
                &mut stream,
                "500 Internal Server Error",
                "text/plain",
                e.to_string().as_bytes(),
            ),
        }
        return;
    }

    if method == "GET" && path.starts_with("/books/") {
        let rest = &path["/books/".len()..];
        if let Some((book_id, fmt)) = rest.split_once('/') {
            let Ok(epub_path) = library.book_epub_path(book_id) else {
                write_response(&mut stream, "404 Not Found", "text/plain", b"Book not found");
                return;
            };
            if !epub_path.exists() {
                write_response(&mut stream, "404 Not Found", "text/plain", b"EPUB missing");
                return;
            }
            let title = library
                .get_book(book_id)
                .map(|b| b.title)
                .unwrap_or_else(|_| book_id.to_string());

            if fmt == "epub" {
                match fs::read(&epub_path) {
                    Ok(bytes) => {
                        let fname = format!("{}.epub", sanitize_filename(&title));
                        write_download(&mut stream, &fname, "application/epub+zip", &bytes);
                    }
                    Err(e) => write_response(
                        &mut stream,
                        "500 Internal Server Error",
                        "text/plain",
                        e.to_string().as_bytes(),
                    ),
                }
                return;
            }
            if fmt == "kepub" {
                let tmp = std::env::temp_dir().join(format!("wifi_{}.kepub.epub", Uuid::new_v4()));
                match epub
                    .to_kepub(&epub_path, &tmp)
                    .and_then(|_| fs::read(&tmp).map_err(AppError::from))
                {
                    Ok(bytes) => {
                        let _ = fs::remove_file(&tmp);
                        let fname = format!("{}.kepub.epub", sanitize_filename(&title));
                        write_download(&mut stream, &fname, "application/epub+zip", &bytes);
                    }
                    Err(e) => {
                        let _ = fs::remove_file(&tmp);
                        write_response(
                            &mut stream,
                            "500 Internal Server Error",
                            "text/plain",
                            e.to_string().as_bytes(),
                        );
                    }
                }
                return;
            }
        }
    }

    if method == "POST" && path == "/users/create" {
        write_response(
            &mut stream,
            "201 Created",
            "application/json",
            br#"{"username":"reader"}"#,
        );
        return;
    }

    if method == "GET" && path == "/users/auth" {
        write_response(
            &mut stream,
            "200 OK",
            "application/json",
            br#"{"authorized":"OK"}"#,
        );
        return;
    }

    if method == "PUT" && path == "/syncs/progress" {
        let Ok(payload) = serde_json::from_slice::<KosyncPutPayload>(&body) else {
            write_response(
                &mut stream,
                "400 Bad Request",
                "application/json",
                br#"{"error":"Invalid JSON"}"#,
            );
            return;
        };
        let norm_pct = if (0.0..=1.0).contains(&payload.percentage) {
            (payload.percentage * 100.0).round() as i32
        } else {
            payload.percentage.round() as i32
        };
        let matched_title =
            match_kosync_to_library(&library, &payload.document, norm_pct.clamp(0, 100));
        let ts = Utc::now().timestamp();
        let rec = WifiProgressRecord {
            document: payload.document.clone(),
            book_title: matched_title,
            progress: payload.progress,
            percentage: norm_pct.clamp(0, 100) as f64,
            device: payload.device,
            timestamp: ts,
        };
        let mut map = progress_store.load();
        map.insert(payload.document.clone(), rec);
        let _ = progress_store.save(&map);

        let resp = serde_json::json!({
            "document": payload.document,
            "timestamp": ts,
        });
        write_response(
            &mut stream,
            "200 OK",
            "application/json",
            resp.to_string().as_bytes(),
        );
        return;
    }

    if method == "GET" && path.starts_with("/syncs/progress/") {
        let doc = &path["/syncs/progress/".len()..];
        let map = progress_store.load();
        if let Some(rec) = map.get(doc) {
            let resp = serde_json::json!({
                "document": rec.document,
                "progress": rec.progress,
                "percentage": rec.percentage / 100.0,
                "device": rec.device,
                "timestamp": rec.timestamp,
            });
            write_response(
                &mut stream,
                "200 OK",
                "application/json",
                resp.to_string().as_bytes(),
            );
        } else {
            write_response(
                &mut stream,
                "404 Not Found",
                "application/json",
                br#"{"error":"Not found"}"#,
            );
        }
        return;
    }

    write_response(&mut stream, "404 Not Found", "text/plain", b"Not found");
}

pub fn spawn_http_server(
    bind_addr: &str,
    library: Arc<LibraryService>,
    epub: Arc<dyn EpubEngine>,
    progress_store: Arc<dyn KosyncProgressStore>,
) -> AppResult<(u16, Arc<AtomicBool>, JoinHandle<()>)> {
    let listener = TcpListener::bind(bind_addr)
        .map_err(|e| AppError::Network(format!("Failed to bind {bind_addr}: {e}")))?;
    let port = listener
        .local_addr()
        .map_err(|e| AppError::Network(format!("Failed to read bound port: {e}")))?
        .port();
    listener
        .set_nonblocking(true)
        .map_err(|e| AppError::Network(format!("Failed to configure listener: {e}")))?;

    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop);

    let handle = thread::spawn(move || {
        while !stop_flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _addr)) => {
                    let lib = Arc::clone(&library);
                    let ep = Arc::clone(&epub);
                    let ps = Arc::clone(&progress_store);
                    thread::spawn(move || {
                        handle_connection(stream, lib, ep, ps);
                    });
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(50));
                }
                Err(_) => {
                    thread::sleep(Duration::from_millis(50));
                }
            }
        }
    });

    Ok((port, stop, handle))
}
