use maca_connect_proto::{
    FileEntry, PairTicket, ShareFileRequest, StatusResponse, DEFAULT_PORT,
};
use qrcode::{render::unicode, QrCode};
use std::{
    env,
    io::{Read, Write},
    net::TcpStream,
    path::Path,
    process::ExitCode,
    time::Duration,
};

fn daemon_port() -> u16 {
    env::var("MACA_CONNECT_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

fn local_http(method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), String> {
    let addr = format!("127.0.0.1:{}", daemon_port());
    let mut stream = TcpStream::connect(&addr).map_err(|_| {
        format!(
            "maca-connectd no responde en {}. Inicia el servicio con: systemctl --user enable --now maca-connectd.service",
            addr
        )
    })?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let payload = body.unwrap_or("");
    let req = if body.is_some() {
        format!(
            "{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            method,
            path,
            payload.len(),
            payload
        )
    } else {
        format!(
            "{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            method, path
        )
    };
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("Error enviando solicitud: {}", e))?;

    let mut raw = String::new();
    stream
        .read_to_string(&mut raw)
        .map_err(|e| format!("Error leyendo respuesta: {}", e))?;

    let (head, resp_body) = raw
        .split_once("\r\n\r\n")
        .ok_or_else(|| "Respuesta HTTP inválida desde maca-connectd".to_string())?;
    let status: u16 = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse().ok())
        .unwrap_or(500);
    Ok((status, resp_body.to_string()))
}

fn print_qr(url: &str) {
    if let Ok(code) = QrCode::new(url.as_bytes()) {
        let img = code
            .render::<unicode::Dense1x2>()
            .dark_color(unicode::Dense1x2::Dark)
            .light_color(unicode::Dense1x2::Light)
            .quiet_zone(true)
            .build();
        println!("{}", img);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("Uso: maca-connect [status|--json|pair [--json]|devices|revoke <id>|send <archivo>]");
        return ExitCode::SUCCESS;
    }

    let cmd = args.first().map(String::as_str).unwrap_or("status");
    match cmd {
        "--json" => match local_http("GET", "/local/status", None) {
            Ok((200, body)) => {
                println!("{}", body);
                ExitCode::SUCCESS
            }
            Ok((code, body)) => {
                eprintln!("Error ({}): {}", code, body);
                ExitCode::FAILURE
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                ExitCode::FAILURE
            }
        },
        "status" => match local_http("GET", "/local/status", None) {
            Ok((200, body)) => match serde_json::from_str::<StatusResponse>(&body) {
                Ok(st) => {
                    println!("=== MACA-CONNECT v{} ===", st.version);
                    println!("  Equipo      : {}", st.host_name);
                    println!("  Dirección   : http://{}:{}", st.lan_ip, st.port);
                    println!(
                        "  mDNS Wi-Fi  : {}",
                        if st.mdns_active { "activo (_maca-connect._tcp.local.)" } else { "inactivo" }
                    );
                    println!("  Enlazados   : {} dispositivo(s)", st.paired_count);
                    println!("  Recibidos   : {}", st.incoming_dir);
                    println!("  Compartidos : {} archivo(s) listos para el teléfono", st.shared_count);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Error parseando estado: {}", e);
                    ExitCode::FAILURE
                }
            },
            Ok((code, body)) => {
                eprintln!("Error ({}): {}", code, body);
                ExitCode::FAILURE
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                ExitCode::FAILURE
            }
        },
        "pair" => match local_http("POST", "/local/pair", Some("{}")) {
            Ok((200, body)) => {
                if args.iter().any(|a| a == "--json") {
                    println!("{}", body);
                    return ExitCode::SUCCESS;
                }
                match serde_json::from_str::<PairTicket>(&body) {
                    Ok(t) => {
                        println!("=== ESCANEA CON TU TELÉFONO (MISMO WI-FI) ===");
                        print_qr(&t.url);
                        println!("  Enlace directo : {}", t.url);
                        println!("  PIN manual     : {}", t.pin);
                        println!("  Expira en      : {} minutos", t.expires_in_secs / 60);
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("Error parseando ticket: {}", e);
                        ExitCode::FAILURE
                    }
                }
            }
            Ok((code, body)) => {
                eprintln!("Error ({}): {}", code, body);
                ExitCode::FAILURE
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                ExitCode::FAILURE
            }
        },
        "devices" => match local_http("GET", "/local/status", None) {
            Ok((200, body)) => match serde_json::from_str::<StatusResponse>(&body) {
                Ok(st) => {
                    if st.devices.is_empty() {
                        println!("No hay dispositivos enlazados. Usa: maca-connect pair");
                    } else {
                        println!("=== DISPOSITIVOS ENLAZADOS ===");
                        for d in st.devices {
                            println!("  [{}] {}", d.id, d.name);
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    ExitCode::FAILURE
                }
            },
            Ok((code, body)) => {
                eprintln!("Error ({}): {}", code, body);
                ExitCode::FAILURE
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                ExitCode::FAILURE
            }
        },
        "revoke" => {
            let Some(id) = args.get(1) else {
                eprintln!("Uso: maca-connect revoke <id>");
                return ExitCode::FAILURE;
            };
            match local_http("DELETE", &format!("/local/devices/{}", id), None) {
                Ok((204, _)) => {
                    println!("  [OK] Dispositivo {} desvinculado.", id);
                    ExitCode::SUCCESS
                }
                Ok((code, body)) => {
                    eprintln!("Error ({}): {}", code, body);
                    ExitCode::FAILURE
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    ExitCode::FAILURE
                }
            }
        }
        "send" => {
            let Some(file_arg) = args.get(1) else {
                eprintln!("Uso: maca-connect send <ruta_archivo>");
                return ExitCode::FAILURE;
            };
            let abs = match std::fs::canonicalize(Path::new(file_arg)) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("No se encontró el archivo '{}': {}", file_arg, e);
                    return ExitCode::FAILURE;
                }
            };
            let req = ShareFileRequest {
                path: abs.to_string_lossy().to_string(),
            };
            let json_body = serde_json::to_string(&req).unwrap_or_default();
            match local_http("POST", "/local/share", Some(&json_body)) {
                Ok((200, body)) => match serde_json::from_str::<FileEntry>(&body) {
                    Ok(fe) => {
                        println!(
                            "  [OK] '{}' ({} KB) listo para descargar desde tu teléfono.",
                            fe.name,
                            (fe.size_bytes / 1024).max(1)
                        );
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        ExitCode::FAILURE
                    }
                },
                Ok((code, body)) => {
                    eprintln!("Error ({}): {}", code, body);
                    ExitCode::FAILURE
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!(
                "Subcomando desconocido: '{}'. Usa: status, pair, devices, revoke o send.",
                other
            );
            ExitCode::FAILURE
        }
    }
}
