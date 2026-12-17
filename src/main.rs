use ara1199::catalogo::{catalog, catalog_json, demo_json, json_str, search, ROLES, THEMES};
use ara1199::grafico::chart_svg;
use ara1199::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn demo(lang: &str) {
    let title = match lang {
        "pt" => "ARA 1199 — Central Suprema Pessoas (demo, 2026-12-17)",
        "es" => "ARA 1199 — Central Suprema de Personas (demo, 2026-12-17)",
        _ => "ARA 1199 — People Supreme Central (demo, 2026-12-17)",
    };
    let all = catalog();
    println!("{}", title);
    println!(
        "{} entries · {} agents (ara1100-ara1198) · {} themes · {} roles (incl. hub)",
        all.len(),
        all.len() - 1,
        THEMES.len(),
        ROLES.len()
    );
    for t in THEMES {
        let name = match lang { "pt" => t.pt, "es" => t.es, _ => t.en };
        println!("- {:<26} ara{}-ara{}  {}", t.key, t.start, t.start + t.count - 1, name);
    }
    for e in [&all[0], &all[50], &all[98], &all[99]] {
        println!("- ara{} {:<38} {}", e.number, e.name(lang), e.url());
    }
}

fn catalog_cmd(args: &[String], lang: &str) {
    let (mut q, mut theme, mut role) = (String::new(), String::new(), String::new());
    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" => { theme = args.get(i + 1).cloned().unwrap_or_default(); i += 2; }
            "--role" => { role = args.get(i + 1).cloned().unwrap_or_default(); i += 2; }
            "--lang" => { i += 2; }
            other if other.ends_with(".json") => {
                let raw = std::fs::read_to_string(other).expect("read search example");
                q = json_str(&raw, "q");
                theme = json_str(&raw, "theme");
                role = json_str(&raw, "role");
                i += 1;
            }
            other => { q = other.to_string(); i += 1; }
        }
    }
    let found = search(&q, &theme, &role);
    for e in &found {
        println!("ara{} {:<38} {:<26} {:<10} {}", e.number, e.name(lang), e.theme, e.role, e.url());
    }
    println!("{} agents", found.len());
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11990").expect("bind 127.0.0.1:11990");
    println!("ARA 1199 People Supreme Central at http://127.0.0.1:11990");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1199\",\"porta\":11990}");
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &demo_json());
        } else if first.starts_with("GET /api/catalog") {
            let query = first.split_whitespace().nth(1).unwrap_or("");
            let param = |k: &str| {
                query.split(['?', '&']).find_map(|p| p.strip_prefix(&format!("{}=", k)))
                    .unwrap_or("").replace("%20", " ").replace('+', " ")
            };
            respond(&mut stream, "200 OK", "application/json",
                &catalog_json(&param("q"), &param("theme"), &param("role")));
        } else if first.starts_with("POST /api/search") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            respond(&mut stream, "200 OK", "application/json",
                &catalog_json(&json_str(body, "q"), &json_str(body, "theme"), &json_str(body, "role")));
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1199 1.0.0"),
        "demo" => demo(lang),
        "catalog" | "catalogo" => catalog_cmd(&args, lang),
        "grafico" => {
            let out = args.get(2).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | catalog [text|file.json] [--theme key] [--role key] | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
