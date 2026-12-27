//! Loopback transport for `geomeshy studio`.
//!
//! It listens only on 127.0.0.1, on a random port by default. Every request that reads or
//! changes anything needs a random token that is handed to the browser in the URL fragment,
//! which browsers never send. The `Host` header is checked so that another site cannot
//! reach the service through DNS rebinding.

use std::io::Read;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use serde_json::{json, Value};
use tiny_http::{Header, Method, Request, Response, Server};

use crate::{Fault, Service};

include!(concat!(env!("OUT_DIR"), "/ui.rs"));

const LARGEST_BODY: u64 = 1 << 20;
const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' blob: data:; font-src 'self'; connect-src 'self' blob:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
const NO_UI: &str = "<!doctype html><meta charset=utf-8><title>GeoMeshy Studio</title><body style=\"font:16px system-ui;max-width:640px;margin:15vh auto;line-height:1.6\"><h1>The interface is not in this build</h1><p>Build it once and compile again:</p><pre>cd studio\nnpm ci\nnpm run build\ncd ..\ncargo build --release -p geomeshy-cli</pre>";

pub struct Loopback {
    server: Arc<Server>,
    token: String,
    addr: SocketAddr,
}

impl Loopback {
    /// Port 0 picks a free one.
    pub fn bind(port: u16) -> Result<Loopback, String> {
        let server = Server::http((Ipv4Addr::LOCALHOST, port)).map_err(|e| e.to_string())?;
        let addr = server.server_addr().to_ip().ok_or("no address")?;
        let mut raw = [0u8; 24];
        getrandom::fill(&mut raw).map_err(|e| e.to_string())?;
        let token = raw.iter().map(|b| format!("{b:02x}")).collect();
        Ok(Loopback { server: Arc::new(server), token, addr })
    }

    /// Address to open, with the token. `project` is opened by the interface.
    pub fn url(&self, project: Option<&str>) -> String {
        let project = project.map(|p| format!("&project={}", encode(p))).unwrap_or_default();
        format!("http://{}/#token={}{project}", self.addr, self.token)
    }

    pub fn serve(&self, service: Arc<Service>) {
        for request in self.server.incoming_requests() {
            let (service, token, addr) = (service.clone(), self.token.clone(), self.addr);
            // Waiting for events holds a request open, so each one has its own thread.
            let _ = std::thread::Builder::new().name("request".into()).spawn(move || answer(request, &service, &token, addr));
        }
    }

    pub fn stop(&self) {
        self.server.unblock();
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
    r.headers().iter().find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name)).map_or("", |h| h.value.as_str())
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |x, (a, b)| x | (a ^ b)) == 0
}

fn reply(r: Request, status: u16, kind: &str, body: Vec<u8>) {
    let mut res = Response::from_data(body).with_status_code(status);
    for (k, v) in [("Content-Type", kind), ("X-Content-Type-Options", "nosniff"), ("Cache-Control", "no-store"),
        ("Referrer-Policy", "no-referrer"), ("Content-Security-Policy", CSP)] {
        if let Ok(h) = Header::from_bytes(k, v) {
            res.add_header(h);
        }
    }
    let _ = r.respond(res);
}

fn reply_json(r: Request, status: u16, v: Value) {
    reply(r, status, "application/json", v.to_string().into_bytes());
}

fn answer(mut r: Request, service: &Service, token: &str, addr: SocketAddr) {
    let host = header(&r, "Host");
    if host != addr.to_string() && host != format!("localhost:{}", addr.port()) {
        return reply(r, 403, "text/plain", b"wrong host".to_vec());
    }
    let url = r.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let api = matches!(path, "/rpc" | "/blob");
    if api && !same(header(&r, "X-GeoMeshy-Token"), token) {
        return reply_json(r, 401, json!({"error": {"code": "token", "message": "missing or wrong token"}}));
    }
    match (r.method().clone(), path) {
        (Method::Post, "/rpc") => {
            let mut body = Vec::new();
            let read = r.as_reader().take(LARGEST_BODY + 1).read_to_end(&mut body);
            if read.is_err() || body.len() as u64 > LARGEST_BODY {
                return reply_json(r, 413, json!({"error": Fault::from("request too large").json()}));
            }
            let msg: Value = serde_json::from_slice(&body).unwrap_or_default();
            let answer = service.call(msg["method"].as_str().unwrap_or_default(), &msg["params"]);
            reply_json(r, 200, match answer {
                Ok(v) => json!({"result": v}),
                Err(f) => json!({"error": f.json()}),
            });
        }
        (Method::Get, "/blob") => {
            let q = |k: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == k).map(|p| decode(p.1)).unwrap_or_default();
            match service.blob(&q("project"), &q("kind"), &q("id")) {
                Ok(b) => reply(r, 200, "application/octet-stream", b),
                Err(f) => reply_json(r, 404, json!({"error": f.json()})),
            }
        }
        (Method::Get, p) => {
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
    use std::io::Write;
    use std::net::TcpStream;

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
        assert_eq!(decode(&encode("C:\\a b/ç")), "C:\\a b/ç");
        l.stop();
        t.join().unwrap();
    }
}
