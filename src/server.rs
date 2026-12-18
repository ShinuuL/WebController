use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{
    Json, Router,
    extract::{
        Query, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
};
use serde::{Deserialize, Serialize};

use crate::pad::Pad;

/// Tempo que o slot fica reservado esperando o mesmo celular reconectar.
fn reconnect_grace() -> Duration {
    std::env::var("WEBCONTROLLER_GRACE_SECS")
        .ok()
        .and_then(|value| value.parse().ok())
        .map(Duration::from_secs)
        .unwrap_or(Duration::from_secs(15))
}

#[derive(Default)]
struct Slot {
    client: Option<String>,
    connected: bool,
    pad: Option<Pad>,
}

pub struct AppState {
    pub token: String,
    slots: Mutex<[Slot; 4]>,
}

impl AppState {
    pub fn new(token: String) -> Self {
        Self {
            token,
            slots: Mutex::new(std::array::from_fn(|_| Slot::default())),
        }
    }
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/join", get(index))
        .route("/ws", get(ws))
        .route("/api/status", get(status))
        .with_state(state)
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../web/index.html"))
}

#[derive(Serialize)]
struct SlotStatus {
    slot: u8,
    client: Option<String>,
    connected: bool,
    gamepad: bool,
}

#[derive(Serialize)]
struct Status {
    connected: usize,
    slots: Vec<SlotStatus>,
}

async fn status(State(state): State<Arc<AppState>>) -> Json<Status> {
    let slots = state.slots.lock().unwrap();
    let connected = slots.iter().filter(|slot| slot.connected).count();
    let slots = slots
        .iter()
        .enumerate()
        .map(|(index, slot)| SlotStatus {
            slot: (index + 1) as u8,
            client: slot.client.clone(),
            connected: slot.connected,
            gamepad: slot.pad.is_some(),
        })
        .collect();
    Json(Status { connected, slots })
}

#[derive(Deserialize)]
struct WsQuery {
    t: Option<String>,
}

async fn ws(
    ws: WebSocketUpgrade,
    Query(query): Query<WsQuery>,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    if query.t.as_deref() != Some(state.token.as_str()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    ws.on_upgrade(move |socket| handle(socket, state))
        .into_response()
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientMsg {
    Join { client: String },
    Input { kind: String, code: String, value: i32 },
    Ping { t: u64 },
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ServerMsg {
    Joined { slot: u8 },
    Full,
    Error { message: String },
    Pong { t: u64, time: u64 },
}

async fn handle(mut socket: WebSocket, state: Arc<AppState>) {
    let Some(client) = join(&mut socket, &state).await else {
        return;
    };

    while let Some(Ok(message)) = socket.recv().await {
        let Message::Text(text) = message else {
            continue;
        };
        let Ok(message) = serde_json::from_str::<ClientMsg>(&text) else {
            continue;
        };
        match message {
            ClientMsg::Join { .. } => {}
            ClientMsg::Input { kind, code, value } => {
                let mut slots = state.slots.lock().unwrap();
                if let Some(slot) = slots
                    .iter_mut()
                    .find(|slot| slot.client.as_deref() == Some(client.as_str()) && slot.connected)
                    && let Some(pad) = slot.pad.as_mut()
                {
                    let _ = pad.send(&kind, &code, value);
                }
            }
            ClientMsg::Ping { t } => {
                let reply = ServerMsg::Pong { t, time: now_ms() };
                let text = serde_json::to_string(&reply).unwrap();
                if socket.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
        }
    }

    disconnect(&state, &client);
}

async fn join(socket: &mut WebSocket, state: &Arc<AppState>) -> Option<String> {
    let message = socket.recv().await?.ok()?;
    let Message::Text(text) = message else {
        return None;
    };
    let ClientMsg::Join { client } = serde_json::from_str(&text).ok()? else {
        return None;
    };

    let reply = {
        let mut slots = state.slots.lock().unwrap();
        if let Some(index) = slots
            .iter()
            .position(|slot| slot.client.as_deref() == Some(client.as_str()))
        {
            slots[index].connected = true;
            ServerMsg::Joined {
                slot: (index + 1) as u8,
            }
        } else if let Some(index) = slots.iter().position(|slot| slot.client.is_none()) {
            match Pad::new() {
                Ok(pad) => {
                    slots[index] = Slot {
                        client: Some(client.clone()),
                        connected: true,
                        pad: Some(pad),
                    };
                    ServerMsg::Joined {
                        slot: (index + 1) as u8,
                    }
                }
                Err(error) => ServerMsg::Error {
                    message: format!(
                        "não deu para criar o gamepad virtual: {error}. Confira o acesso a /dev/uinput."
                    ),
                },
            }
        } else {
            ServerMsg::Full
        }
    };

    let joined = matches!(reply, ServerMsg::Joined { .. });
    let text = serde_json::to_string(&reply).unwrap();
    if socket.send(Message::Text(text.into())).await.is_err() || !joined {
        return None;
    }
    Some(client)
}

fn disconnect(state: &Arc<AppState>, client: &str) {
    {
        let mut slots = state.slots.lock().unwrap();
        if let Some(slot) = slots
            .iter_mut()
            .find(|slot| slot.client.as_deref() == Some(client))
        {
            slot.connected = false;
            if let Some(pad) = slot.pad.as_mut() {
                let _ = pad.release_all();
            }
        }
    }

    let grace = reconnect_grace();
    println!(
        "{client} desconectou; slot reservado por {} s",
        grace.as_secs()
    );
    let state = state.clone();
    let client = client.to_string();
    tokio::spawn(async move {
        tokio::time::sleep(grace).await;
        let mut slots = state.slots.lock().unwrap();
        if let Some(slot) = slots
            .iter_mut()
            .find(|slot| slot.client.as_deref() == Some(client.as_str()) && !slot.connected)
        {
            *slot = Slot::default();
            println!("slot de {client} liberado");
        }
    });
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
