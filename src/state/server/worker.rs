//! The running side of a mock server.
//!
//! [`ServerWorker`] owns a background task serving either HTTP (axum) or
//! WebSocket (tungstenite) traffic, matching each request against the rules in
//! its [`ServerData`] snapshot and replying with the named
//! [`ResponseDataset`]. It reports activity to the UI as [`ServerEvent`]s.
//!
//! The config is captured when the worker starts, so edits made afterwards don't
//! affect the running server until it is restarted — which is what the
//! "restart to apply" note in the UI refers to.

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::Arc,
};

use axum::{
    Router,
    body::to_bytes,
    extract::{Request, State},
    http::{
        StatusCode,
        header::{HeaderName, HeaderValue},
    },
    response::{IntoResponse, Response},
};
use egui::Context;
use futures_util::{SinkExt, StreamExt};
use tokio::{
    net::{TcpListener, TcpStream},
    spawn,
    sync::{mpsc, watch},
};
use tokio_tungstenite::{accept_async, tungstenite::Message};

use crate::state::server::{entity::ServerData, response::ResponseDataset, rule::ConditionKind};

/// Events emitted by a running server worker back to the UI thread.
#[derive(Clone, Debug)]
pub enum ServerEvent {
    /// The listener bound successfully and is accepting traffic.
    Started,
    /// The server failed to bind or serve; it is no longer running.
    Error(String),
    /// A request/message was handled; `matched` is the response dataset name.
    Request {
        info: String,
        matched: Option<String>,
    },
    /// A websocket client connected (`address:port`).
    ClientConnected(String),
    /// A websocket client disconnected (`address:port`).
    ClientDisconnected(String),
}

/// Handle to a running mock server: a shutdown signal + an event stream.
pub struct ServerWorker {
    stop: watch::Sender<bool>,
    events: mpsc::UnboundedReceiver<ServerEvent>,
}

impl ServerWorker {
    /// Spawn an HTTP server task bound to `host:port`.
    ///
    /// Returns immediately — binding happens on the task, so a port conflict
    /// surfaces later as [`ServerEvent::Error`], not as a failure here.
    ///
    /// # Arguments
    /// * `config` - snapshot of the rules to serve; later edits are not seen.
    /// * `ctx` - egui context, repainted when events arrive.
    pub fn start_http(config: ServerData, host: &str, port: u16, ctx: Context) -> Self {
        let (events_tx, events_rx) = mpsc::unbounded_channel();
        let (stop_tx, stop_rx) = watch::channel(false);
        let addr = socket_addr(host, port);
        spawn(run_http(config, addr, events_tx, ctx, stop_rx));
        Self {
            stop: stop_tx,
            events: events_rx,
        }
    }

    /// Spawn a WebSocket server task bound to `host:port`. Same semantics as
    /// [`start_http`](Self::start_http).
    pub fn start_ws(config: ServerData, host: &str, port: u16, ctx: Context) -> Self {
        let (events_tx, events_rx) = mpsc::unbounded_channel();
        let (stop_tx, stop_rx) = watch::channel(false);
        let addr = socket_addr(host, port);
        spawn(run_ws(config, addr, events_tx, ctx, stop_rx));
        Self {
            stop: stop_tx,
            events: events_rx,
        }
    }

    /// Signal the task to shut down. Returns without waiting; the listener stops
    /// accepting once the task observes the flag.
    pub fn stop(&self) {
        let _ = self.stop.send(true);
    }

    /// Poll for one pending event.
    ///
    /// # Returns
    /// The next event, or `None` when nothing is pending or the task has ended
    /// (non-blocking).
    pub fn try_recv(&mut self) -> Option<ServerEvent> {
        self.events.try_recv().ok()
    }
}

/// Resolve `host:port` to a socket address, falling back to loopback when
/// `host` isn't a valid IP.
fn socket_addr(host: &str, port: u16) -> SocketAddr {
    let ip: IpAddr = host.parse().unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST));
    SocketAddr::new(ip, port)
}

// --- HTTP (axum) ---

/// Shared by every request handler: the rules to match and the channel to
/// report activity on.
struct HttpState {
    config: ServerData,
    events: mpsc::UnboundedSender<ServerEvent>,
    ctx: Context,
}

/// Bind and serve HTTP until `stop_rx` flips.
///
/// A single catch-all route handles every method and path, since routing is
/// decided by our own rules rather than axum's router. A bind failure is
/// reported as [`ServerEvent::Error`] and ends the task.
async fn run_http(
    config: ServerData,
    addr: SocketAddr,
    events: mpsc::UnboundedSender<ServerEvent>,
    ctx: Context,
    mut stop_rx: watch::Receiver<bool>,
) {
    let listener = match TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(err) => {
            let _ = events.send(ServerEvent::Error(format!("bind {addr}: {err}")));
            ctx.request_repaint();
            return;
        }
    };

    let _ = events.send(ServerEvent::Started);
    ctx.request_repaint();

    let state = Arc::new(HttpState {
        config,
        events,
        ctx,
    });
    let app = Router::new().fallback(http_handler).with_state(state);

    let shutdown = async move {
        let _ = stop_rx.changed().await;
    };
    let _ = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await;
}

/// Serve one request: match it against the rules, report it, and reply with the
/// matched dataset.
///
/// Bodies are read fully and lossily decoded as UTF-8, since rules match on
/// text. With no matching rule (and no fallback configured) the reply is a plain
/// 404. Dataset headers that aren't valid HTTP headers are skipped rather than
/// failing the response.
async fn http_handler(State(state): State<Arc<HttpState>>, req: Request) -> Response {
    let (parts, body) = req.into_parts();
    let method = parts.method.to_string();
    let path = parts.uri.path().to_string();
    let query = parts.uri.query().unwrap_or("").to_string();
    let headers: Vec<(String, String)> = parts
        .headers
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_string(),
                value.to_str().unwrap_or("").to_string(),
            )
        })
        .collect();
    let body = to_bytes(body, usize::MAX)
        .await
        .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
        .unwrap_or_default();

    let (dataset, matched) = match_http(&state.config, &method, &path, &query, &headers, &body);
    let _ = state.events.send(ServerEvent::Request {
        info: format!("{method} {path}"),
        matched: matched.clone(),
    });
    state.ctx.request_repaint();

    match dataset {
        Some(dataset) => {
            let status = StatusCode::from_u16(dataset.status).unwrap_or(StatusCode::OK);
            let mut response = (status, dataset.body).into_response();
            for (enabled, key, value) in &dataset.headers {
                if !enabled {
                    continue;
                }
                if let (Ok(name), Ok(value)) = (
                    HeaderName::from_bytes(key.as_bytes()),
                    HeaderValue::from_str(value),
                ) {
                    response.headers_mut().insert(name, value);
                }
            }
            response
        }
        None => (StatusCode::NOT_FOUND, "No matching rule").into_response(),
    }
}

// --- WebSocket (tokio + tungstenite) ---

/// Bind and accept websocket clients until `stop_rx` flips, giving each its own
/// task.
///
/// The stop signal is cloned to every client task, so stopping the server also
/// closes the open connections. A bind failure is reported as
/// [`ServerEvent::Error`] and ends the task; failed handshakes are dropped
/// silently.
async fn run_ws(
    config: ServerData,
    addr: SocketAddr,
    events: mpsc::UnboundedSender<ServerEvent>,
    ctx: Context,
    mut stop_rx: watch::Receiver<bool>,
) {
    let listener = match TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(err) => {
            let _ = events.send(ServerEvent::Error(format!("bind {addr}: {err}")));
            ctx.request_repaint();
            return;
        }
    };

    let _ = events.send(ServerEvent::Started);
    ctx.request_repaint();

    let config = Arc::new(config);
    let client_stop = stop_rx.clone();

    loop {
        tokio::select! {
            _ = stop_rx.changed() => break,
            accepted = listener.accept() => {
                if let Ok((stream, peer)) = accepted {
                    spawn(handle_ws_client(
                        stream,
                        peer,
                        config.clone(),
                        events.clone(),
                        ctx.clone(),
                        client_stop.clone(),
                    ));
                }
            }
        }
    }
}

/// Serve one websocket client: handshake, then reply to each text message with
/// the dataset its body matches, until the peer closes or the server stops.
///
/// Emits [`ServerEvent::ClientConnected`] / [`ServerEvent::ClientDisconnected`]
/// around its lifetime, which is what drives the connected-clients list.
async fn handle_ws_client(
    stream: TcpStream,
    peer: SocketAddr,
    config: Arc<ServerData>,
    events: mpsc::UnboundedSender<ServerEvent>,
    ctx: Context,
    mut stop_rx: watch::Receiver<bool>,
) {
    let ws = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(_) => return,
    };
    let peer = peer.to_string();
    let _ = events.send(ServerEvent::ClientConnected(peer.clone()));
    ctx.request_repaint();

    let (mut sender, mut receiver) = ws.split();

    loop {
        tokio::select! {
            _ = stop_rx.changed() => {
                let _ = sender.close().await;
                break;
            }
            message = receiver.next() => {
                match message {
                    Some(Ok(Message::Text(text))) => {
                        let (dataset, matched) = match_ws(&config, text.as_str());
                        if let Some(dataset) = dataset {
                            let _ = sender.send(Message::Text(dataset.body.into())).await;
                        }
                        let _ = events.send(ServerEvent::Request {
                            info: format!("ws {peer}"),
                            matched,
                        });
                        ctx.request_repaint();
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
        }
    }

    let _ = events.send(ServerEvent::ClientDisconnected(peer));
    ctx.request_repaint();
}

// --- Rule matching ---

/// Find the response dataset for an HTTP request: the first matching condition
/// of the URL group whose method + path match, else that group's backup, else
/// the server's global fallback.
///
/// Only the *first* group matching method + path is considered — once a route is
/// found, matching never falls through to a later group, only to that group's
/// backup. Paths compare exactly (no wildcards); methods compare
/// case-insensitively. Header/query conditions with an empty `value` match on
/// key presence alone; body conditions are substring tests.
///
/// # Returns
/// `(dataset, name)` — the resolved dataset and the name the rule asked for.
/// The dataset is `None` if no rule matched or the named dataset is missing;
/// `name` is still returned so the log can show what was attempted.
fn match_http(
    config: &ServerData,
    method: &str,
    path: &str,
    query: &str,
    headers: &[(String, String)],
    body: &str,
) -> (Option<ResponseDataset>, Option<String>) {
    for group in &config.url_groups {
        if group.uri != path || !group.method.to_string().eq_ignore_ascii_case(method) {
            continue;
        }
        for condition in &group.conditions {
            let hit = match condition.match_kind {
                ConditionKind::Header => headers.iter().any(|(key, value)| {
                    key.eq_ignore_ascii_case(&condition.key)
                        && (condition.value.is_empty() || value.contains(&condition.value))
                }),
                ConditionKind::QueryString => {
                    query_contains(query, &condition.key, &condition.value)
                }
                ConditionKind::Body => body.contains(&condition.body),
            };
            if hit {
                return (
                    resolve(config, &condition.response_name),
                    condition.response_name.clone(),
                );
            }
        }
        return (
            resolve(config, &group.backup.response_name),
            group.backup.response_name.clone(),
        );
    }
    // No route matched — use the global fallback.
    (
        resolve(config, &config.http_backup.response_name),
        config.http_backup.response_name.clone(),
    )
}

/// Find the response dataset for a WebSocket message: the first body condition
/// that the message contains, else the websocket backup.
///
/// Conditions are substring tests, so an empty condition body matches every
/// message and shadows the ones after it.
///
/// # Returns
/// `(dataset, name)`, as in [`match_http`].
fn match_ws(config: &ServerData, message: &str) -> (Option<ResponseDataset>, Option<String>) {
    for condition in &config.ws_conditions {
        if message.contains(&condition.body) {
            return (
                resolve(config, &condition.response_name),
                condition.response_name.clone(),
            );
        }
    }
    (
        resolve(config, &config.ws_backup.response_name),
        config.ws_backup.response_name.clone(),
    )
}

/// Look a response dataset up by name.
///
/// # Returns
/// The dataset, or `None` when the rule names none or the name no longer exists
/// (datasets are referenced by name, so renaming one orphans its rules).
fn resolve(config: &ServerData, name: &Option<String>) -> Option<ResponseDataset> {
    let name = name.as_ref()?;
    config
        .responses
        .iter()
        .find(|dataset| &dataset.name == name)
        .cloned()
}

/// Whether the raw query string has a `key` whose value contains `value`.
///
/// # Arguments
/// * `query` - raw `a=1&b=2` string, not percent-decoded.
/// * `value` - empty matches on key presence alone.
fn query_contains(query: &str, key: &str, value: &str) -> bool {
    query.split('&').any(|pair| {
        let mut parts = pair.splitn(2, '=');
        let pair_key = parts.next().unwrap_or("");
        let pair_value = parts.next().unwrap_or("");
        pair_key == key && (value.is_empty() || pair_value.contains(value))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{
        client::request::Method,
        server::{
            entity::ServerData,
            response::ResponseDataset,
            rule::{Condition, ConditionKind, UrlGroup},
        },
    };
    use std::time::Duration;

    #[tokio::test]
    async fn http_serves_matched_backup_and_404() {
        let port = 17987;
        let mut config = ServerData::new("test", port);
        config.responses = vec![
            {
                let mut ds = ResponseDataset::new("ok", "{\"ok\":true}");
                ds.status = 201;
                ds.headers = vec![(true, "X-Test".into(), "yes".into())];
                ds
            },
            ResponseDataset::new("fallback", "backup-body"),
        ];
        config.url_groups = vec![UrlGroup {
            method: Method::Get,
            uri: "/users".into(),
            conditions: vec![{
                let mut c = Condition::default();
                c.match_kind = ConditionKind::QueryString;
                c.key = "id".into();
                c.value = "5".into();
                c.response_name = Some("ok".into());
                c
            }],
            backup: {
                let mut b = Condition::backup();
                b.response_name = Some("fallback".into());
                b
            },
            expanded: true,
        }];

        let worker = ServerWorker::start_http(config, "127.0.0.1", port, egui::Context::default());
        tokio::time::sleep(Duration::from_millis(400)).await;

        let client = reqwest::Client::new();

        // Matching condition -> "ok" dataset.
        let resp = client
            .get(format!("http://127.0.0.1:{port}/users?id=5"))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status().as_u16(), 201);
        assert_eq!(resp.headers().get("x-test").unwrap(), "yes");
        assert_eq!(resp.text().await.unwrap(), "{\"ok\":true}");

        // No condition match -> backup dataset.
        let resp = client
            .get(format!("http://127.0.0.1:{port}/users?id=9"))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.text().await.unwrap(), "backup-body");

        // Unknown path -> 404.
        let resp = client
            .get(format!("http://127.0.0.1:{port}/nope"))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status().as_u16(), 404);

        worker.stop();
    }

    #[tokio::test]
    async fn http_routes_by_method_and_global_fallback() {
        let port = 17989;
        let mut config = ServerData::new("m", port);
        config.responses = vec![
            ResponseDataset::new("get_users", "GET-USERS"),
            ResponseDataset::new("global", "GLOBAL"),
        ];
        config.http_backup = {
            let mut b = Condition::backup();
            b.response_name = Some("global".into());
            b
        };
        config.url_groups = vec![UrlGroup {
            method: Method::Get,
            uri: "/users".into(),
            conditions: vec![],
            backup: {
                let mut b = Condition::backup();
                b.response_name = Some("get_users".into());
                b
            },
            expanded: true,
        }];

        let worker = ServerWorker::start_http(config, "127.0.0.1", port, egui::Context::default());
        tokio::time::sleep(Duration::from_millis(400)).await;
        let client = reqwest::Client::new();

        // GET /users -> group backup (no conditions) = get_users
        let r = client
            .get(format!("http://127.0.0.1:{port}/users"))
            .send()
            .await
            .unwrap();
        assert_eq!(r.text().await.unwrap(), "GET-USERS");
        // POST /users -> method mismatch -> global fallback
        let r = client
            .post(format!("http://127.0.0.1:{port}/users"))
            .send()
            .await
            .unwrap();
        assert_eq!(r.text().await.unwrap(), "GLOBAL");
        // GET /other -> no route -> global fallback
        let r = client
            .get(format!("http://127.0.0.1:{port}/other"))
            .send()
            .await
            .unwrap();
        assert_eq!(r.text().await.unwrap(), "GLOBAL");

        worker.stop();
    }

    #[tokio::test]
    async fn ws_responds_with_matched_dataset() {
        let port = 17988;
        let mut config = ServerData::new("wstest", port);
        config.responses = vec![ResponseDataset::new("pong", "PONG")];
        config.ws_conditions = vec![{
            let mut c = Condition::body();
            c.body = "ping".into();
            c.response_name = Some("pong".into());
            c
        }];

        let worker = ServerWorker::start_ws(config, "127.0.0.1", port, egui::Context::default());
        tokio::time::sleep(Duration::from_millis(400)).await;

        let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}"))
            .await
            .unwrap();
        ws.send(Message::Text("ping please".into())).await.unwrap();
        let reply = ws.next().await.unwrap().unwrap();
        assert_eq!(reply.to_text().unwrap(), "PONG");

        worker.stop();
    }
}
