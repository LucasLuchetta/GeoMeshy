//! Loopback transport for `geomeshy studio`.
//!
//! It listens only on 127.0.0.1, on a random port by default. Every request that reads or
//! changes anything needs a random token that is handed to the browser in the URL fragment,
//! which browsers never send. The `Host` header is checked so that another site cannot
//! reach the service through DNS rebinding.
//!
//! Each connection has its own thread and carries one request. A shared pool of threads can
//! leave a request waiting behind the ones that wait for events.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};

use crate::{Fault, Service};

include!(concat!(env!("OUT_DIR"), "/ui.rs"));

/// A reference picture or a saved view, in base64.
const LARGEST_BODY: u64 = 32 << 20;
const LARGEST_HEAD: u64 = 32 << 10;
/// For a browser that opens a connection and sends nothing, or stops reading.
const PATIENCE: Duration = Duration::from_secs(60);
const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' blob: data:; font-src 'self'; connect-src 'self' blob:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
const NO_UI: &str = "<!doctype html><meta charset=utf-8><title>GeoMeshy Studio</title><body style=\"font:16px system-ui;max-width:640px;margin:15vh auto;line-height:1.6\"><h1>The interface is not in this build</h1><p>Build it once and compile again:</p><pre>cd studio\nnpm ci\nnpm run build\ncd ..\ncargo build --release -p geomeshy-cli</pre>";

pub struct Loopback {
    listener: TcpListener,
    stopped: AtomicBool,
    token: String,
    addr: SocketAddr,
}

impl Loopback {
    /// Port 0 picks a free one.
    pub fn bind(port: u16) -> Result<Loopback, String> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| e.to_string())?;
        let addr = listener.local_addr().map_err(|e| e.to_string())?;
        let mut raw = [0u8; 24];
        getrandom::fill(&mut raw).map_err(|e| e.to_string())?;
        let token = raw.iter().map(|b| format!("{b:02x}")).collect();
        Ok(Loopback { listener, stopped: AtomicBool::new(false), token, addr })
    }

    /// Address to open, with the token. `project` is opened by the interface.
    pub fn url(&self, project: Option<&str>) -> String {
        let project = project.map(|p| format!("&project={}", encode(p))).unwrap_or_default();
        format!("http://{}/#token={}{project}", self.addr, self.token)
    }

    pub fn serve(&self, service: Arc<Service>) {
        for stream in self.listener.incoming() {
            if self.stopped.load(Ordering::SeqCst) {
                return;
            }
            let Ok(stream) = stream else {
                // Out of file handles, for example: give the others time to end.
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            let (service, token, addr) = (service.clone(), self.token.clone(), self.addr);
            let _ = std::thread::Builder::new().name("request".into()).spawn(move || {
                let _ = stream.set_read_timeout(Some(PATIENCE));
                let _ = stream.set_write_timeout(Some(PATIENCE));
                let _ = stream.set_nodelay(true);
                if let Some(r) = Request::read(stream) {
                    answer(r, &service, &token, addr);
                }
            });
        }
    }

    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        // Wakes the loop above.
        let _ = TcpStream::connect(self.addr);
    }
}

struct Request {
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    body: BufReader<TcpStream>,
}

impl Request {
    /// `None` when the other side closes, waits too long or does not speak HTTP.
    fn read(stream: TcpStream) -> Option<Request> {
        let mut body = BufReader::new(stream);
        let mut head = (&mut body).take(LARGEST_HEAD);
        let mut line = || {
            let mut l = String::new();
            head.read_line(&mut l).ok()?;
            l.ends_with('\n').then(|| l.trim_end().to_string())
        };
        let first = line()?;
        let mut words = first.split(' ');
        let (method, url) = (words.next()?.to_string(), words.next()?.to_string());
        if !words.next()?.starts_with("HTTP/1.") {
            return None;
        }
        let mut headers = Vec::new();
        loop {
            let l = line()?;
            if l.is_empty() {
                break;
            }
            let (k, v) = l.split_once(':')?;
            headers.push((k.to_string(), v.trim().to_string()));
        }
        Some(Request { method, url, headers, body })
    }
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

fn decode(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), Vec::new(), 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten();
        match hex.and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok()) {
            Some(x) => {
                out.push(x);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn header<'a>(r: &'a Request, name: &str) -> &'a str {
    r.headers.iter().find(|h| h.0.eq_ignore_ascii_case(name)).map_or("", |h| &h.1)
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |x, (a, b)| x | (a ^ b)) == 0
}

fn reply(mut r: Request, status: u16, kind: &str, body: Vec<u8>) {
    let head = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: {CSP}\r\nConnection: close\r\n\r\n",
        if status == 200 { "OK" } else { "Error" },
        body.len()
    );
    let out = r.body.get_mut();
    if out.write_all(head.as_bytes()).and_then(|()| out.write_all(&body)).is_ok() {
        let _ = out.shutdown(std::net::Shutdown::Write);
        // Closing with unread input would reset the connection and lose the answer.
        let _ = out.set_read_timeout(Some(Duration::from_millis(500)));
        let _ = std::io::copy(&mut r.body.take(4 * LARGEST_BODY), &mut std::io::sink());
    }
}

fn reply_json(r: Request, status: u16, v: Value) {
    reply(r, status, "application/json", v.to_string().into_bytes());
}

fn answer(mut r: Request, service: &Service, token: &str, addr: SocketAddr) {
    let host = header(&r, "Host");
    if host != addr.to_string() && host != format!("localhost:{}", addr.port()) {
        return reply(r, 403, "text/plain", b"wrong host".to_vec());
    }
    let url = r.url.clone();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let api = matches!(path, "/rpc" | "/blob");
    if api && !same(header(&r, "X-GeoMeshy-Token"), token) {
        return reply_json(r, 401, json!({"error": {"code": "token", "message": "missing or wrong token"}}));
    }
    match (r.method.clone().as_str(), path) {
        ("POST", "/rpc") => {
            let mut body = Vec::new();
            let size = header(&r, "Content-Length").parse().unwrap_or(u64::MAX);
            let read = if size <= LARGEST_BODY { (&mut r.body).take(size).read_to_end(&mut body).ok() } else { None };
            if read.is_none_or(|n| n as u64 != size) {
                return reply_json(r, 413, json!({"error": Fault::from("request too large").json()}));
            }
            let msg: Value = serde_json::from_slice(&body).unwrap_or_default();
            let answer = service.call(msg["method"].as_str().unwrap_or_default(), &msg["params"]);
            reply_json(r, 200, match answer {
                Ok(v) => json!({"result": v}),
                Err(f) => json!({"error": f.json()}),
            });
        }
        ("GET", "/blob") => {
            let q = |k: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == k).map(|p| decode(p.1)).unwrap_or_default();
            match service.blob(&q("project"), &q("kind"), &q("id")) {
                Ok(b) => reply(r, 200, "application/octet-stream", b),
                Err(f) => reply_json(r, 404, json!({"error": f.json()})),
            }
        }
        ("GET", p) => {
            let name = p.trim_start_matches('/');
            let name = if name.is_empty() { "index.html" } else { name };
            match FILES.iter().find(|f| f.0 == name) {
                Some((_, bytes)) => {
                    let kind = match name.rsplit('.').next().unwrap_or("") {
                        "html" => "text/html; charset=utf-8",
                        "js" => "text/javascript; charset=utf-8",
                        "css" => "text/css; charset=utf-8",
                        "svg" => "image/svg+xml",
                        "png" => "image/png",
                        _ => "application/octet-stream",
                    };
                    reply(r, 200, kind, bytes.to_vec());
                }
                None if name == "index.html" => reply(r, 200, "text/html; charset=utf-8", NO_UI.into()),
                None => reply(r, 404, "text/plain", b"not found".to_vec()),
            }
        }
        _ => reply(r, 405, "text/plain", b"not allowed".to_vec()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(addr: SocketAddr, text: &str) -> String {
        let mut s = TcpStream::connect(addr).unwrap();
        s.write_all(text.as_bytes()).unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
        out
    }

    #[test]
    fn needs_the_token_and_the_right_host() {
        let l = Arc::new(Loopback::bind(0).unwrap());
        assert!(l.addr.ip().is_loopback());
        let (server, service) = (l.clone(), Arc::new(Service::new(None, Some(std::env::temp_dir().join("gm-none")))));
        let t = std::thread::spawn(move || server.serve(service));
        let body = r#"{"method":"app.info","params":{}}"#;
        let post = |host: &str, token: &str| {
            send(l.addr, &format!("POST /rpc HTTP/1.1\r\nHost: {host}\r\nX-GeoMeshy-Token: {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()))
        };
        let host = l.addr.to_string();
        assert!(post(&host, &l.token).contains("\"protocol\":1"));
        assert!(post(&host, "no").starts_with("HTTP/1.1 401"));
        assert!(post("evil.example", &l.token).starts_with("HTTP/1.1 403"));
        assert!(send(l.addr, &format!("GET /blob?project=x&kind=object&id=y HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n")).starts_with("HTTP/1.1 401"));
        assert!(send(l.addr, &format!("POST /rpc HTTP/1.1\r\nHost: {host}\r\nX-GeoMeshy-Token: {}\r\nContent-Length: 99999999\r\n\r\n", l.token)).starts_with("HTTP/1.1 413"));
        assert_eq!(send(l.addr, "nonsense\r\n\r\n"), "");
        // Idle connections do not hold up the others.
        let idle: Vec<_> = (0..20).map(|_| TcpStream::connect(l.addr).unwrap()).collect();
        assert!(post(&host, &l.token).contains("\"protocol\":1"));
        drop(idle);
        assert_eq!(decode(&encode("C:\\a b/ç")), "C:\\a b/ç");
        l.stop();
        t.join().unwrap();
    }
}
