//! `hobsmith watch --serve` (ADR-SMT-030 §3): a small read-only HTTP server over the event stream.
//!
//! - `GET /snapshot`: the snapshot of `hobsmith watch --json --once`.
//! - `GET /events`: server-sent events, each with `id: <seq>`; resumes after `Last-Event-ID` or
//!   `?from=<seq>`, and keeps one item with `?item=<id>`.
//! - `GET /graph/<kind>`: a kind's workflow graph.
//! - `GET /history/<item>`: an item's events so far.
//! - `GET /`: the owner's page given with `--page`, if any.
//!
//! It changes nothing. It answers only requests whose `Host` names the address it listens on, so
//! that a web page elsewhere cannot read it through a name of its own that points here.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value, json};

use crate::config::Config;

struct Request {
    path: String,
    query: Vec<(String, String)>,
    host: String,
    last_event_id: Option<u64>,
}

fn read_request(stream: &TcpStream) -> Result<Request> {
    let mut r = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    r.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let target = parts.next().unwrap_or("/").to_string();
    anyhow::ensure!(method == "GET", "only GET");
    let (mut host, mut last_event_id) = (String::new(), None);
    loop {
        let mut h = String::new();
        if r.read_line(&mut h)? == 0 || h.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            match k.trim().to_ascii_lowercase().as_str() {
                "host" => host = v.trim().to_string(),
                "last-event-id" => last_event_id = v.trim().parse().ok(),
                _ => {}
            }
        }
    }
    let (path, q) = target.split_once('?').unwrap_or((&target, ""));
    let query = q.split('&').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    Ok(Request { path: path.to_string(), query, host, last_event_id })
}

fn respond(mut s: &TcpStream, status: &str, kind: &str, body: &[u8]) -> Result<()> {
    write!(s, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len())?;
    s.write_all(body)?;
    Ok(())
}

fn json_body(s: &TcpStream, v: &Value) -> Result<()> {
    respond(s, "200 OK", "application/json", v.to_string().as_bytes())
}

/// Whether a `Host` header names this server: the address it listens on, or `localhost` for a
/// loopback address, with the same port.
pub(crate) fn host_allowed(host: &str, addr: &std::net::SocketAddr) -> bool {
    let port = addr.port().to_string();
    let Some((name, p)) = host.rsplit_once(':') else { return false };
    if p != port {
        return false;
    }
    let name = name.trim_start_matches('[').trim_end_matches(']');
    name == addr.ip().to_string() || (addr.ip().is_loopback() && name == "localhost")
}

fn events_stream(mut s: &TcpStream, path: &Path, from: u64, item: Option<String>) -> Result<()> {
    write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: keep-alive\r\n\r\n")?;
    let keep = |e: &Value| item.as_deref().is_none_or(|i| e["item"].as_str() == Some(i));
    let send = |mut s: &TcpStream, e: &Value| -> Result<()> {
        write!(s, "id: {}\nevent: {}\ndata: {}\n\n", e["seq"], e["type"].as_str().unwrap_or("event"), e)?;
        Ok(())
    };
    let past = crate::events::read_from(path, from)?;
    let start = past.last().and_then(|e| e["seq"].as_u64()).unwrap_or(from);
    for e in past.iter().filter(|e| keep(e)) {
        send(s, e)?;
    }
    s.flush()?;
    let mut f = crate::events::Follower::new(path, start);
    let mut quiet = 0;
    loop {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let new = f.poll()?;
        for e in new.iter().filter(|e| keep(e)) {
            send(s, e)?;
        }
        quiet = if new.is_empty() { quiet + 1 } else { 0 };
        if quiet >= 30 {
            // A comment keeps the connection open and finds a viewer that has gone.
            s.write_all(b": keep-alive\n\n")?;
            quiet = 0;
        }
        s.flush()?;
    }
}

fn handle(cfg: &Config, stream: TcpStream, addr: &std::net::SocketAddr, page: Option<&Path>) -> Result<()> {
    let req = read_request(&stream)?;
    eprintln!("hobsmith: GET {} (host {})", req.path, req.host);
    if !host_allowed(&req.host, addr) {
        return respond(&stream, "403 Forbidden", "text/plain", b"this server answers only requests addressed to it\n");
    }
    let path = crate::watch::events_path(cfg);
    let q = |k: &str| req.query.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    match req.path.as_str() {
        "/snapshot" => {
            let f = crate::watch::fold(cfg)?;
            let next = crate::model::ModelClient::start(&cfg.model_dir()).and_then(|mut c| crate::drive::actions(cfg, &mut c)).ok().and_then(|a| serde_json::to_value(a).ok());
            json_body(&stream, &crate::watch::snapshot(cfg, &f, next))
        }
        "/events" => {
            let from = req.last_event_id.or_else(|| q("from").and_then(|f| f.parse().ok())).unwrap_or_else(|| crate::watch::fold(cfg).map(|f| f.seq).unwrap_or(0));
            events_stream(&stream, &path, from, q("item"))
        }
        p if p.starts_with("/graph/") => match crate::watch::graph_json(cfg, &p[7..]) {
            Some(g) => json_body(&stream, &json!({"kind": &p[7..], "workflow": g})),
            None => respond(&stream, "404 Not Found", "text/plain", b"no such driven kind\n"),
        },
        p if p.starts_with("/history/") => {
            let item = &p[9..];
            let events: Vec<Value> = crate::events::read_from(&path, 0)?.into_iter().filter(|e| e["item"].as_str() == Some(item)).collect();
            json_body(&stream, &json!({"item": item, "events": events}))
        }
        "/" | "/index.html" => match page {
            Some(p) => respond(&stream, "200 OK", "text/html; charset=utf-8", &std::fs::read(p)?),
            None => respond(&stream, "200 OK", "text/plain", b"hobsmith watch: GET /snapshot, /events, /graph/<kind>, /history/<item>\n"),
        },
        _ => respond(&stream, "404 Not Found", "text/plain", b"not found\n"),
    }
}

/// Serve until stopped. Each request has its own thread; event streams stay open.
pub fn serve(cfg: &Config, addr: &str, page: Option<&Path>) -> Result<()> {
    let listener = TcpListener::bind(addr).with_context(|| format!("listening on {addr}"))?;
    let local = listener.local_addr()?;
    if !local.ip().is_loopback() {
        eprintln!("hobsmith: listening on {local}, beyond this machine, as asked");
    }
    eprintln!("hobsmith: watching at http://{local}/ (snapshot, events, graph, history); stop with Ctrl-C");
    let page: Option<PathBuf> = page.map(Path::to_path_buf);
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let (cfg, page) = (cfg.clone(), page.clone());
        std::thread::spawn(move || {
            let _ = handle(&cfg, stream, &local, page.as_deref());
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_requests_addressed_here_are_answered() {
        let a: std::net::SocketAddr = "127.0.0.1:7878".parse().unwrap();
        assert!(host_allowed("127.0.0.1:7878", &a));
        assert!(host_allowed("localhost:7878", &a));
        assert!(!host_allowed("evil.example:7878", &a));
        assert!(!host_allowed("localhost:80", &a));
        assert!(!host_allowed("", &a));
    }
}
