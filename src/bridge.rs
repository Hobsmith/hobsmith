//! A byte bridge between a TCP port and a Unix socket. Inside a sandbox with no network, it
//! listens on 127.0.0.1:<port> and forwards each connection to a Unix socket bound in from
//! outside; outside, a second bridge forwards that socket to the real local model endpoint. So
//! the agent reaches exactly one endpoint and nothing else (owner's answer to PI-SMT-008).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::thread;

use anyhow::{Context, Result};

fn pump<R: Read + Send + 'static, W: Write + Send + 'static>(mut r: R, mut w: W) {
    thread::spawn(move || {
        let _ = std::io::copy(&mut r, &mut w);
    });
}

/// Listen on TCP `addr` and forward each connection to the Unix socket `sock`. Runs forever.
pub fn tcp_to_unix(addr: &str, sock: &Path) -> Result<()> {
    let l = TcpListener::bind(addr).with_context(|| format!("listening on {addr}"))?;
    for c in l.incoming() {
        let Ok(c) = c else { continue };
        let Ok(u) = UnixStream::connect(sock) else { continue };
        pump(c.try_clone()?, u.try_clone()?);
        pump(u, c);
    }
    Ok(())
}

/// Listen on the Unix socket `sock` and forward each connection to TCP `addr`. Runs forever.
pub fn unix_to_tcp(sock: &Path, addr: &str) -> Result<()> {
    let _ = std::fs::remove_file(sock);
    let l = UnixListener::bind(sock).with_context(|| format!("listening on {}", sock.display()))?;
    for c in l.incoming() {
        let Ok(c) = c else { continue };
        let Ok(t) = TcpStream::connect(addr) else { continue };
        pump(c.try_clone()?, t.try_clone()?);
        pump(t, c);
    }
    Ok(())
}

/// Run an MCP server for a client that asks for `server/discover` first (Copilot CLI): answer that
/// one request as unknown, so that the client goes on with `initialize`, and pass everything else
/// through. Syscribe 0.66 ends on any request before `initialize`.
pub fn mcp_shim(server: &[String]) -> Result<()> {
    use std::io::{BufRead, Write};
    let (program, args) = server.split_first().context("mcp-shim needs the server's command")?;
    let mut child = std::process::Command::new(program).args(args).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().with_context(|| format!("starting {program}"))?;
    let mut to = child.stdin.take().context("server stdin")?;
    let from = child.stdout.take().context("server stdout")?;
    let copy = std::thread::spawn(move || {
        for line in std::io::BufReader::new(from).lines().map_while(Result::ok) {
            let mut out = std::io::stdout().lock();
            if writeln!(out, "{line}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    });
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let m: serde_json::Value = serde_json::from_str(&line).unwrap_or_default();
        if m["method"] == "server/discover" {
            let mut out = std::io::stdout().lock();
            writeln!(out, "{}", serde_json::json!({"jsonrpc": "2.0", "id": m["id"], "error": {"code": -32601, "message": "Method not found"}}))?;
            out.flush()?;
        } else if writeln!(to, "{line}").and_then(|_| to.flush()).is_err() {
            break;
        }
    }
    drop(to);
    let _ = child.wait();
    let _ = copy.join();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_through_both_bridges() {
        let t = tempfile::tempdir().unwrap();
        let sock = t.path().join("llm.sock");
        let echo = TcpListener::bind("127.0.0.1:0").unwrap();
        let echo_addr = echo.local_addr().unwrap().to_string();
        thread::spawn(move || {
            for c in echo.incoming().flatten() {
                let mut c = c;
                let mut buf = [0u8; 5];
                c.read_exact(&mut buf).unwrap();
                c.write_all(&buf).unwrap();
            }
        });
        let s2 = sock.clone();
        thread::spawn(move || unix_to_tcp(&s2, &echo_addr));
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let front = format!("127.0.0.1:{port}");
        let (s3, f2) = (sock.clone(), front.clone());
        for _ in 0..50 {
            if sock.exists() {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(20));
        }
        thread::spawn(move || tcp_to_unix(&f2, &s3));
        thread::sleep(std::time::Duration::from_millis(100));
        let mut c = TcpStream::connect(&front).unwrap();
        c.write_all(b"hello").unwrap();
        let mut back = [0u8; 5];
        c.read_exact(&mut back).unwrap();
        assert_eq!(&back, b"hello");
    }
}
