use ara1711::grafico::chart_svg;
use ara1711::json::parse_races;
use ara1711::nucleo::{clock, demo_races, plan_all, summary_json, Summary};
use ara1711::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1711 — Planejador de Prova de Triatlo (demo, 2026-12-18)",
        "es" => "ARA 1711 — Planificador de Carrera de Triatlón (demo, 2026-12-18)",
        _ => "ARA 1711 — Triathlon Race Planner (demo, 2026-12-18)",
    };
    println!("{title}");
    for p in &s.plans {
        println!(
            "- {:<18} {:<8} total {} | swim {} bike {} run {} (T1 {:.1} T2 {:.1}) | {} g carbs/h, {} ml/h, {} gels, {} bottles | goal {:+.1} min",
            p.name, p.category, p.total_clock, clock(p.swim_min), clock(p.bike_min),
            clock(p.run_min), p.t1_min, p.t2_min, p.carbs_g_h, p.fluid_ml_h, p.gels,
            p.bottles, p.goal_delta_min
        );
    }
    println!("{} races · fastest {} · mean total {:.1} min", s.count, s.fastest, s.mean_total_min);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {code}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:17110").expect("bind 127.0.0.1:17110");
    println!("ARA 1711 Triathlon Race Planner at http://127.0.0.1:17110");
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
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1711\",\"porta\":17110}");
        } else if first.starts_with("GET /api/demo") {
            let s = plan_all(&demo_races()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_races(body).and_then(|r| plan_all(&r)) {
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
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1711 1.0.0"),
        "demo" => show(&plan_all(&demo_races()).unwrap(), lang),
        "plan" | "planejar" => {
            let path = args.get(1).expect("usage: ara1711 plan exemplo/race.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let races = parse_races(&raw).expect("parse races");
            show(&plan_all(&races).expect("plan"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_races())).expect("write chart");
            println!("wrote {out}");
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
