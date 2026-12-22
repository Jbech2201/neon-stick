mod game;

use std::{
    net::{SocketAddr, UdpSocket},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use futures_util::{SinkExt, StreamExt};
use game::{Game, Input};
use qrcode::render::svg;
use qrcode::QrCode;
use serde::Deserialize;
use tokio::sync::{broadcast, Mutex};
use tower_http::{cors::CorsLayer, services::ServeDir};

const PORT: u16 = 8787;

#[derive(Clone)]
struct AppState {
    inner: Arc<Mutex<Shared>>,
    tx: broadcast::Sender<String>,
    lan_ip: String,
    web_root: PathBuf,
}

struct Shared {
    game: Game,
    stick: Input,
    keys: Input,
    stick_seen: Option<Instant>,
    keys_seen: Option<Instant>,
}

#[derive(Deserialize)]
struct ClientMsg {
    t: String,
    role: Option<String>,
    lx: Option<f32>,
    ly: Option<f32>,
    rx: Option<f32>,
    ry: Option<f32>,
    b: Option<u8>,
    d: Option<u8>,
    f: Option<u8>,
    s: Option<u8>,
}

#[derive(Deserialize)]
struct QrQuery {
    u: Option<String>,
}

#[tokio::main]
async fn main() {
    let web_root = web_root();
    let lan_ip = detect_lan_ip();
    let (tx, _) = broadcast::channel::<String>(32);
    let state = AppState {
        inner: Arc::new(Mutex::new(Shared {
            game: Game::new(),
            stick: Input::default(),
            keys: Input::default(),
            stick_seen: None,
            keys_seen: None,
        })),
        tx: tx.clone(),
        lan_ip: lan_ip.clone(),
        web_root: web_root.clone(),
    };

    tokio::spawn(game_loop(state.clone()));

    let app = Router::new()
        .route("/", get(game_page))
        .route("/stick", get(stick_page))
        .route("/stick/", get(stick_page))
        .route("/ws", get(ws_handler))
        .route("/api/info", get(info))
        .route("/qr.svg", get(qr_svg))
        .nest_service("/game", ServeDir::new(web_root.join("game")))
        .nest_service("/stick-app", ServeDir::new(web_root.join("stick")))
        .nest_service("/vendor", ServeDir::new(web_root.join("vendor")))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], PORT));
    println!();
    println!("  NEON STICK");
    println!("  Game   : http://127.0.0.1:{PORT}");
    println!("  HP     : http://{lan_ip}:{PORT}/stick");
    println!("  Stick  : buka URL HP di browser, landscape lebih enak");
    println!();

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("gagal bind port 8787");
    axum::serve(listener, app).await.expect("server berhenti");
}

async fn game_loop(state: AppState) {
    let mut ticker = tokio::time::interval(Duration::from_millis(16));
    loop {
        ticker.tick().await;
        let payload = {
            let mut shared = state.inner.lock().await;
            let stick_live = shared
                .stick_seen
                .map(|t| t.elapsed() < Duration::from_millis(450))
                .unwrap_or(false);
            let keys_live = shared
                .keys_seen
                .map(|t| t.elapsed() < Duration::from_millis(450))
                .unwrap_or(false);
            let input = merge_input(
                if stick_live {
                    shared.stick
                } else {
                    Input::default()
                },
                if keys_live {
                    shared.keys
                } else {
                    Input::default()
                },
            );
            shared.game.step(input, stick_live);
            let snap = shared.game.snapshot(stick_live);
            serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into())
        };
        let _ = state.tx.send(payload);
    }
}

fn merge_input(stick: Input, keys: Input) -> Input {
    let stick_move = stick.lx.abs() + stick.ly.abs() > 0.08;
    let stick_aim = stick.rx.abs() + stick.ry.abs() > 0.08;
    Input {
        lx: if stick_move { stick.lx } else { keys.lx },
        ly: if stick_move { stick.ly } else { keys.ly },
        rx: if stick_aim { stick.rx } else { keys.rx },
        ry: if stick_aim { stick.ry } else { keys.ry },
        boost: stick.boost || keys.boost,
        dash: stick.dash || keys.dash,
        fire: stick.fire || keys.fire,
        start: stick.start || keys.start,
    }
}

async fn game_page(State(state): State<AppState>) -> impl IntoResponse {
    read_html(state.web_root.join("game/index.html")).await
}

async fn stick_page(State(state): State<AppState>) -> impl IntoResponse {
    read_html(state.web_root.join("stick/index.html")).await
}

async fn read_html(path: PathBuf) -> Response {
    match tokio::fs::read_to_string(path).await {
        Ok(body) => Html(body).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "missing page").into_response(),
    }
}

async fn info(State(state): State<AppState>) -> impl IntoResponse {
    let stick_url = format!("http://{}:{PORT}/stick", state.lan_ip);
    axum::Json(serde_json::json!({
        "lan": state.lan_ip,
        "port": PORT,
        "game": format!("http://127.0.0.1:{PORT}"),
        "stick": stick_url,
    }))
}

async fn qr_svg(State(state): State<AppState>, Query(q): Query<QrQuery>) -> impl IntoResponse {
    let url = q
        .u
        .unwrap_or_else(|| format!("http://{}:{PORT}/stick", state.lan_ip));
    match QrCode::new(url.as_bytes()) {
        Ok(code) => {
            let svg = code
                .render::<svg::Color>()
                .min_dimensions(240, 240)
                .dark_color(svg::Color("#071018"))
                .light_color(svg::Color("#d7fbff"))
                .build();
            ([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response()
        }
        Err(_) => (StatusCode::BAD_REQUEST, "qr failed").into_response(),
    }
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sink, mut stream) = socket.split();
    let mut rx = state.tx.subscribe();
    let mut role = String::from("game");

    let hello = serde_json::json!({
        "t": "hello",
        "stick": format!("http://{}:{PORT}/stick", state.lan_ip),
        "lan": state.lan_ip,
        "port": PORT,
    })
    .to_string();
    if sink.send(Message::Text(hello)).await.is_err() {
        return;
    }

    loop {
        tokio::select! {
            incoming = stream.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(msg) = serde_json::from_str::<ClientMsg>(&text) {
                            if msg.t == "hello" {
                                if let Some(r) = msg.role {
                                    role = r;
                                }
                            } else if msg.t == "i" {
                                let input = Input {
                                    lx: msg.lx.unwrap_or(0.0).clamp(-1.0, 1.0),
                                    ly: msg.ly.unwrap_or(0.0).clamp(-1.0, 1.0),
                                    rx: msg.rx.unwrap_or(0.0).clamp(-1.0, 1.0),
                                    ry: msg.ry.unwrap_or(0.0).clamp(-1.0, 1.0),
                                    boost: msg.b.unwrap_or(0) != 0,
                                    dash: msg.d.unwrap_or(0) != 0,
                                    fire: msg.f.unwrap_or(0) != 0,
                                    start: msg.s.unwrap_or(0) != 0,
                                };
                                let mut shared = state.inner.lock().await;
                                if role == "stick" {
                                    shared.stick = input;
                                    shared.stick_seen = Some(Instant::now());
                                } else {
                                    shared.keys = input;
                                    shared.keys_seen = Some(Instant::now());
                                }
                            }
                        }
                    }
                    Some(Ok(Message::Ping(p))) => {
                        let _ = sink.send(Message::Pong(p)).await;
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
            snap = rx.recv() => {
                match snap {
                    Ok(payload) => {
                        if sink.send(Message::Text(payload)).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(_) => break,
                }
            }
        }
    }
}

fn web_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("web");
    if manifest.exists() {
        return manifest;
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("web")
}

fn detect_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                let ip = addr.ip();
                if !ip.is_loopback() {
                    return ip.to_string();
                }
            }
        }
    }
    "127.0.0.1".into()
}
