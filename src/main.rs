use ara1547::grafico::chart_svg;
use ara1547::json::parse_notebook;
use ara1547::nucleo::{demo_clauses, notebook, search, summary_json, Summary, DEMO_DATE};
use ara1547::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let (title, footer) = match lang {
        "pt" => (
            "ARA 1547 — Caderno de Direitos Sindicais (demo, 2026-12-18)",
            "Não substitui advogado, sindicato nem órgão oficial; confira o acordo vigente e a legislação atual.",
        ),
        "es" => (
            "ARA 1547 — Cuaderno de Derechos Sindicales (demo, 2026-12-18)",
            "No sustituye a un abogado, al sindicato ni a un organismo oficial; consulta el convenio vigente y la legislación actual.",
        ),
        _ => (
            "ARA 1547 — Union Rights Notebook (demo, 2026-12-18)",
            "Does not replace a lawyer, the union or any official body; check the agreement in force and current legislation.",
        ),
    };
    println!("{}", title);
    for e in &s.entries {
        println!(
            "- {:<28} {:<10} {:>5}d left  {:<10} {} to {}  ({})",
            e.title, e.theme, e.days_left, e.status, e.starts, e.ends, e.source
        );
    }
    println!(
        "{} clauses · {} alerts ({} expired, {} renew now) · {} watch · {} active · most urgent {}",
        s.count, s.alerts, s.expired, s.renew_now, s.watch, s.active, s.nearest
    );
    println!("{}", footer);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:15470").expect("bind 127.0.0.1:15470");
    println!("ARA 1547 Union Rights Notebook at http://127.0.0.1:15470");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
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
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1547\",\"porta\":15470}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = notebook(&demo_clauses(), DEMO_DATE).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/notebook") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            let result = parse_notebook(body).and_then(|(clauses, reference)| {
                notebook(&clauses, reference.as_deref().unwrap_or(DEMO_DATE))
            });
            match result {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1547::json::escape(&e)),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1547 1.0.0"),
        "demo" => show(&notebook(&demo_clauses(), DEMO_DATE).unwrap(), lang),
        "notebook" | "caderno" => {
            let path = args.get(1).expect("usage: ara1547 notebook exemplo/clausulas.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let (clauses, reference) = parse_notebook(&raw).expect("parse clauses");
            let date = reference.as_deref().unwrap_or(DEMO_DATE);
            show(&notebook(&clauses, date).expect("notebook"), lang);
        }
        "search" | "buscar" => {
            let query = args.get(1).map(|s| s.as_str()).unwrap_or("");
            let clauses = demo_clauses();
            for c in search(&clauses, query) {
                println!("- {:<28} {:<10} {} to {}", c.title, c.theme, c.starts, c.ends);
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_clauses())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | notebook <file.json> | search <theme> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
