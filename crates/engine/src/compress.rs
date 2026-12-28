//! Makes a recording smaller. The browser on this computer does the work, so nothing else has to be installed.
use crate::{Result, Task, browser::Window, token};
use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, State},
    http::{
        HeaderMap, StatusCode, Uri,
        header::{ACCEPT_RANGES, CONTENT_RANGE, CONTENT_TYPE, RANGE},
    },
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

struct Work {
    page: String,
    bytes: u64,
    from: Mutex<File>,
    to: Mutex<File>,
    said: Mutex<(String, Instant)>,
}

/// Writes a smaller copy of `from` to `to`, which is an MP4 or a WebM like the original.
pub async fn run(browser: &Path, from: &Path, to: &Path, small: bool, task: &Task) -> Result<()> {
    let source = File::open(from).map_err(|_| "missing-file")?;
    let bytes = source.metadata().map_err(|_| "missing-file")?.len();
    let mp4 = !to.extension().is_some_and(|e| e == "webm");
    let setup = serde_json::json!({ "mp4": mp4, "small": small, "bytes": bytes });
    let work = Arc::new(Work {
        page: include_str!("page/compress.html").replace("SETUP", &setup.to_string()),
        bytes,
        from: Mutex::new(source),
        to: Mutex::new(File::create(to).map_err(|_| "disk")?),
        said: Mutex::new((String::new(), Instant::now())),
    });
    // Only this browser knows the address.
    let base = format!("/{}/", token());
    let app = Router::new()
        .route(&base, get(|State(w): State<Arc<Work>>| async move { Html(w.page.clone()) }))
        .route(&format!("{base}mediabunny.js"), get(|| async { ([(CONTENT_TYPE, "text/javascript")], include_str!("page/mediabunny.js")) }))
        .route(&format!("{base}in"), get(read))
        .route(&format!("{base}out"), post(write))
        .route(
            &format!("{base}say"),
            post(|State(w): State<Arc<Work>>, s: String| async move {
                // The last word may overtake the one before it, and stays the last.
                let mut said = w.said.lock().unwrap();
                if said.0 != "done" && !said.0.starts_with("error") {
                    *said = (s, Instant::now());
                }
            }),
        )
        .layer(DefaultBodyLimit::disable())
        .with_state(work.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.map_err(|_| "relay")?;
    let url = format!("http://{}{base}", listener.local_addr().map_err(|_| "relay")?);
    let server = tokio::spawn(async move { drop(axum::serve(listener, app).await) });
    let result = match Window::worker(browser, &url).await {
        Err(e) => Err(e),
        Ok(window) => {
            let r = watch(&work, task).await;
            window.close().await;
            r
        }
    };
    server.abort();
    result
}
async fn watch(work: &Work, task: &Task) -> Result<()> {
    loop {
        tokio::time::sleep(Duration::from_millis(100)).await;
        task.check()?;
        let (said, when) = work.said.lock().unwrap().clone();
        if said == "done" {
            return work.to.lock().unwrap().sync_all().map_err(|_| "disk".into());
        }
        if let Some(e) = said.strip_prefix("error ") {
            eprintln!("compress: {e}");
            return Err(if e == "disk" { "disk" } else { "compress" }.into());
        }
        if when.elapsed() > Duration::from_secs(120) {
            eprintln!("compress: stands still at {said:?}");
            return Err("compress".into());
        }
        task.progress(said.parse().unwrap_or(0.));
    }
}
/// The original, piece by piece.
async fn read(State(w): State<Arc<Work>>, headers: HeaderMap) -> Response {
    const MOST: u64 = 4 << 20;
    let asked = headers.get(RANGE).and_then(|r| r.to_str().ok()?.strip_prefix("bytes=")?.split_once('-').map(|(a, b)| (a.parse::<u64>().ok(), b.parse::<u64>().ok())));
    let (a, b) = match asked {
        Some((Some(a), b)) => (a, b.unwrap_or(u64::MAX)),
        Some((None, Some(last))) => (w.bytes.saturating_sub(last), u64::MAX),
        _ => (0, u64::MAX),
    };
    let b = b.min(w.bytes.saturating_sub(1)).min(a.saturating_add(MOST - 1));
    if a > b || w.bytes == 0 {
        return (StatusCode::RANGE_NOT_SATISFIABLE, [(CONTENT_RANGE, format!("bytes */{}", w.bytes))]).into_response();
    }
    let mut data = vec![0; (b - a + 1) as usize];
    let mut f = w.from.lock().unwrap();
    if f.seek(SeekFrom::Start(a)).and_then(|_| f.read_exact(&mut data)).is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    (StatusCode::PARTIAL_CONTENT, [(CONTENT_RANGE, format!("bytes {a}-{b}/{}", w.bytes)), (ACCEPT_RANGES, "bytes".into())], data).into_response()
}
/// A piece of the smaller copy. The place in the file is the whole query.
async fn write(State(w): State<Arc<Work>>, uri: Uri, data: Bytes) -> StatusCode {
    let Some(at) = uri.query().and_then(|q| q.parse().ok()) else { return StatusCode::BAD_REQUEST };
    let mut f = w.to.lock().unwrap();
    match f.seek(SeekFrom::Start(at)).and_then(|_| f.write_all(&data)) {
        Ok(()) => {
            w.said.lock().unwrap().1 = Instant::now();
            StatusCode::OK
        }
        Err(_) => StatusCode::INSUFFICIENT_STORAGE,
    }
}
