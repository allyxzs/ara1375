use ara1375::grafico::chart_svg;
use ara1375::json::parse_collections;
use ara1375::nucleo::{curate, demo_collections, summary_json, Summary};
use ara1375::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;
fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1375 — Curador de Folclore (demo, 2026-12-17)",
        "es" => "ARA 1375 — Curador de Folclore (demo, 2026-12-17)",
        _ => "ARA 1375 — Folklore Curator (demo, 2026-12-17)",
    };
    println!("{}", title);
    for i in &s.items { println!("- {:<28} score {:>5.1}  {:<9} {}", i.name, i.score, i.status, i.meta); }
    println!("{} collections · {} regions · mean score {:.1} · {} on hold · top {}",
        s.count, s.regions, s.mean_score, s.flagged, s.top);
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13750").expect("bind 127.0.0.1:13750");
    println!("ARA 1375 Folklore Curator at http://127.0.0.1:13750");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new(); let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok())).unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara1375\",\"porta\":13750}");
        } else if first.starts_with("GET /api/demo") {
            let s = curate(&demo_collections()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/curate") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_collections(body).and_then(|c| curate(&c)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1375 1.0.0"),
        "demo" => show(&curate(&demo_collections()).unwrap(), lang),
        "curate" => {
            let path = args.get(1).expect("usage: ara1375 curate exemplo/dados.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            show(&curate(&parse_collections(&raw).expect("parse")).expect("curate"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_collections())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => { eprintln!("commands: demo | curate <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
               std::process::exit(2); }
    }
}
