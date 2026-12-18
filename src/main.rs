mod pad;
mod server;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use server::AppState;

const DEFAULT_PORT: u16 = 7420;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let mut port = std::env::var("WEBCONTROLLER_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let mut forced_ip: Option<IpAddr> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => {
                if let Some(value) = args.next().and_then(|value| value.parse().ok()) {
                    port = value;
                }
            }
            "--ip" => {
                if let Some(value) = args.next().and_then(|value| value.parse().ok()) {
                    forced_ip = Some(value);
                }
            }
            other => eprintln!("argumento ignorado: {other}"),
        }
    }

    let token = std::env::var("WEBCONTROLLER_TOKEN").unwrap_or_else(|_| random_token());
    let mut ips = match forced_ip {
        Some(ip) => vec![ip],
        None => lan_ips(),
    };
    if ips.is_empty() {
        eprintln!("não achei o IP da LAN; usando 127.0.0.1 (o celular não vai alcançar)");
        ips.push(IpAddr::V4(Ipv4Addr::LOCALHOST));
    }

    println!("WebController");
    for ip in ips {
        let url = format!("http://{ip}:{port}/join?t={token}");
        println!("  endereço: {url}");
        print_qr(&url);
    }
    println!("  (o token muda a cada execução; WEBCONTROLLER_TOKEN fixa)");
    println!("  (use --ip <endereço> para anunciar um só)");

    let state = Arc::new(AppState::new(token));
    let app = server::router(state);
    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).await?;
    println!("  ouvindo em 0.0.0.0:{port}");
    axum::serve(listener, app).await
}

fn random_token() -> String {
    use std::io::Read;

    let mut bytes = [0u8; 16];
    if let Ok(mut file) = std::fs::File::open("/dev/urandom")
        && file.read_exact(&mut bytes).is_ok()
    {
        return bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{nanos:032x}")
}

fn lan_ips() -> Vec<IpAddr> {
    let Ok(interfaces) = local_ip_address::list_afinet_netifas() else {
        return Vec::new();
    };
    let mut private = Vec::new();
    let mut other = Vec::new();
    for (name, ip) in interfaces {
        let IpAddr::V4(v4) = ip else {
            continue;
        };
        if v4.is_loopback() {
            continue;
        }
        let virtual_name = [
            "docker", "virbr", "veth", "br-", "tun", "tap", "wg", "tailscale", "vmnet", "podman",
        ]
        .iter()
        .any(|prefix| name.starts_with(prefix));
        if virtual_name {
            continue;
        }
        let list = if v4.is_private() {
            &mut private
        } else {
            &mut other
        };
        if !list.contains(&ip) {
            list.push(ip);
        }
    }
    if private.is_empty() { other } else { private }
}

fn print_qr(text: &str) {
    let Ok(qr) = qrcodegen::QrCode::encode_text(text, qrcodegen::QrCodeEcc::Medium) else {
        println!("  (não deu para gerar o QR)");
        return;
    };
    const BORDER: i32 = 2;
    let total = qr.size() + BORDER * 2;
    for y in (0..total).step_by(2) {
        let mut line = String::new();
        for x in 0..total {
            let top = module(&qr, x - BORDER, y - BORDER);
            let bottom = module(&qr, x - BORDER, y - BORDER + 1);
            line.push(match (top, bottom) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        println!("{line}");
    }
}

fn module(qr: &qrcodegen::QrCode, x: i32, y: i32) -> bool {
    let size = qr.size();
    (0..size).contains(&x) && (0..size).contains(&y) && qr.get_module(x, y)
}
