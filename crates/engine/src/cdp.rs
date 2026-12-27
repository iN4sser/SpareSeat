//! A small client for the DevTools protocol, the browser's own remote control.
use crate::Result;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::Duration,
};
use tokio::sync::{mpsc, oneshot};
use tokio_tungstenite::tungstenite::Message;

type Waiting = Arc<Mutex<HashMap<u64, oneshot::Sender<Value>>>>;
#[derive(Clone)]
pub struct Cdp {
    out: mpsc::UnboundedSender<Message>,
    waiting: Waiting,
    next: Arc<AtomicU64>,
    closed: Arc<AtomicBool>,
}
impl Cdp {
    pub async fn connect(address: &str) -> Result<Cdp> {
        let (stream, _) = tokio_tungstenite::connect_async(address).await.map_err(|_| "browser")?;
        let (mut write, mut read) = stream.split();
        let (out, mut queue) = mpsc::unbounded_channel::<Message>();
        let cdp = Cdp { out, waiting: Default::default(), next: Arc::new(AtomicU64::new(1)), closed: Default::default() };
        tokio::spawn(async move {
            while let Some(m) = queue.recv().await {
                if write.send(m).await.is_err() {
                    break;
                }
            }
        });
        let (waiting, closed) = (cdp.waiting.clone(), cdp.closed.clone());
        tokio::spawn(async move {
            while let Some(Ok(m)) = read.next().await {
                let Ok(v) = serde_json::from_slice::<Value>(&m.into_data()) else { continue };
                if let Some(answer) = v["id"].as_u64().and_then(|id| waiting.lock().unwrap().remove(&id)) {
                    let _ = answer.send(v);
                }
            }
            closed.store(true, Relaxed);
            waiting.lock().unwrap().clear();
        });
        Ok(cdp)
    }
    /// True once the person has closed the browser, or it has crashed.
    pub fn closed(&self) -> bool {
        self.closed.load(Relaxed)
    }
    pub async fn call(&self, page: Option<&str>, method: &str, params: Value) -> Result<Value> {
        let id = self.next.fetch_add(1, Relaxed);
        let mut m = json!({ "id": id, "method": method, "params": params });
        if let Some(p) = page {
            m["sessionId"] = p.into();
        }
        let (answer, wait) = oneshot::channel();
        self.waiting.lock().unwrap().insert(id, answer);
        if self.closed() || self.out.send(Message::text(m.to_string())).is_err() {
            return Err("closed".into());
        }
        match tokio::time::timeout(Duration::from_secs(20), wait).await {
            Ok(Ok(mut v)) if v["error"].is_null() => Ok(v["result"].take()),
            Ok(Ok(v)) => Err(format!("{method}: {}", v["error"]["message"].as_str().unwrap_or("refused"))),
            Ok(Err(_)) => Err("closed".into()),
            Err(_) => {
                self.waiting.lock().unwrap().remove(&id);
                Err(format!("{method}: no answer"))
            }
        }
    }
    /// Runs a script in a page and returns its value. `press` counts as a press by the person,
    /// which the browser asks for before it shares a tab.
    pub async fn eval(&self, page: &str, script: &str, press: bool) -> Result<Value> {
        let mut r = self
            .call(Some(page), "Runtime.evaluate", json!({ "expression": script, "awaitPromise": true, "returnByValue": true, "userGesture": press }))
            .await?;
        match r["exceptionDetails"]["exception"]["description"].as_str() {
            Some(e) => Err(e.to_owned()),
            None => Ok(r["result"]["value"].take()),
        }
    }
    pub async fn attach(&self, target: &str) -> Result<String> {
        let r = self.call(None, "Target.attachToTarget", json!({ "targetId": target, "flatten": true })).await?;
        Ok(r["sessionId"].as_str().ok_or("browser")?.to_owned())
    }
}
