//! A tiny server on this computer only. The recorder tab loads from it and sends the recording back.
use crate::{Result, token};
use axum::{
    Router,
    body::Bytes,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, StatusCode, header::CONTENT_TYPE},
    response::{Html, IntoResponse},
    routing::get,
};
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::sync::{Arc, Mutex};
use tokio::{sync::mpsc, task::JoinHandle};

pub enum Heard {
    /// A small picture of the meeting, as JPEG.
    View(Bytes),
    /// A piece of the finished file.
    File(Bytes),
    /// Sound for the transcript, 16 bit at 16 kHz.
    Sound(Vec<i16>),
    Said(Value),
    Gone,
}
pub struct Relay {
    pub url: String,
    pub heard: mpsc::UnboundedReceiver<Heard>,
    say: mpsc::UnboundedSender<&'static str>,
    server: JoinHandle<()>,
}
struct Shared {
    origin: String,
    page: String,
    heard: mpsc::UnboundedSender<Heard>,
    orders: Mutex<Option<mpsc::UnboundedReceiver<&'static str>>>,
}
impl Relay {
    pub async fn start(setup: &Value) -> Result<Relay> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.map_err(|_| "relay")?;
        let origin = format!("http://{}", listener.local_addr().map_err(|_| "relay")?);
        let base = format!("/{}/", token());
        let (tx, heard) = mpsc::unbounded_channel();
        let (say, orders) = mpsc::unbounded_channel();
        let shared = Arc::new(Shared {
            // Nothing in the data may end the script element early.
            page: include_str!("page/recorder.html").replace("SETUP", &setup.to_string().replace('<', "\\u003c")),
            origin: origin.clone(),
            heard: tx,
            orders: Mutex::new(Some(orders)),
        });
        let js = |code: &'static str| get(move || async move { ([(CONTENT_TYPE, "text/javascript")], code) });
        let app = Router::new()
            .route(&base, get(|State(s): State<Arc<Shared>>| async move { Html(s.page.clone()) }))
            .route(&format!("{base}recorder.js"), js(include_str!("page/recorder.js")))
            .route(&format!("{base}worklet.js"), js(include_str!("page/worklet.js")))
            .route(&format!("{base}ws"), get(socket))
            .with_state(shared);
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Ok(Relay { url: format!("{origin}{base}"), heard, say, server })
    }
    pub fn say(&self, order: &'static str) {
        let _ = self.say.send(order);
    }
}
impl Drop for Relay {
    fn drop(&mut self) {
        self.server.abort();
    }
}
async fn socket(State(s): State<Arc<Shared>>, headers: HeaderMap, up: WebSocketUpgrade) -> impl IntoResponse {
    // Other web pages may knock on this port, but only our own page gets in, and only once.
    if headers.get("origin").and_then(|o| o.to_str().ok()) != Some(&s.origin) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Some(orders) = s.orders.lock().unwrap().take() else { return StatusCode::CONFLICT.into_response() };
    up.max_message_size(256 << 20).max_frame_size(256 << 20).on_upgrade(move |w| talk(w, orders, s.heard.clone()))
}
async fn talk(ws: WebSocket, mut orders: mpsc::UnboundedReceiver<&'static str>, heard: mpsc::UnboundedSender<Heard>) {
    let (mut write, mut read) = ws.split();
    let writer = tokio::spawn(async move {
        while let Some(o) = orders.recv().await {
            if write.send(Message::Text(o.into())).await.is_err() {
                break;
            }
        }
    });
    while let Some(Ok(m)) = read.next().await {
        let what = match m {
            Message::Binary(b) if b.first() == Some(&1) => Heard::File(b.slice(1..)),
            Message::Binary(b) if b.first() == Some(&2) => Heard::Sound(b[1..].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()),
            Message::Binary(b) if b.first() == Some(&3) => Heard::View(b.slice(1..)),
            Message::Text(t) => match serde_json::from_str(&t) {
                Ok(v) => Heard::Said(v),
                Err(_) => continue,
            },
            Message::Close(_) => break,
            _ => continue,
        };
        if heard.send(what).is_err() {
            break;
        }
    }
    let _ = heard.send(Heard::Gone);
    writer.abort();
}
