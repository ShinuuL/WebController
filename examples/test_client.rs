//! Cliente de teste do WebSocket: entra como um celular, aperta A/B, cai e
//! reconecta com o mesmo id (deve voltar ao mesmo slot).
//!
//! Uso (com o servidor rodando e o mesmo token):
//! `WEBCONTROLLER_TOKEN=teste cargo run --example test_client`

use std::thread;
use std::time::Duration;

use tungstenite::Message;

const CLIENT: &str = "teste-cli";

fn connect(token: &str) -> tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>> {
    let url = format!("ws://127.0.0.1:7420/ws?t={token}");
    let (mut socket, _) = tungstenite::connect(url).expect("conectar no servidor");
    socket
        .send(Message::Text(format!(r#"{{"type":"join","client":"{CLIENT}"}}"#).into()))
        .unwrap();
    let reply = socket.read().unwrap();
    println!("servidor: {reply}");
    socket
}

fn main() {
    let token = std::env::var("WEBCONTROLLER_TOKEN").expect("WEBCONTROLLER_TOKEN");

    let mut socket = connect(&token);
    for i in 0..4 {
        let code = if i % 2 == 0 { "BTN_SOUTH" } else { "BTN_EAST" };
        for value in [1, 0] {
            let message =
                format!(r#"{{"type":"input","kind":"key","code":"{code}","value":{value}}}"#);
            socket.send(Message::Text(message.into())).unwrap();
            thread::sleep(Duration::from_millis(300));
        }
    }
    socket.close(None).unwrap();
    drop(socket);
    println!("caiu");

    let mut socket = connect(&token);
    println!("reconectado");
    socket.close(None).unwrap();
    drop(socket);

    // Espera o prazo de reconexão expirar (para o teste com WEBCONTROLLER_GRACE_SECS curto).
    thread::sleep(Duration::from_secs(3));
    println!("fim");
}
