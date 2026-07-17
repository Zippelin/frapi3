//! The HTTP request worker: runs one request on a background task and reports the
//! response back over a channel.

use std::time::Duration;

use chrono::Local;
use egui::Context;
use reqwest::{Client, StatusCode, header::CONTENT_TYPE, multipart::Form};
use tokio::{
    select, spawn,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, error::TryRecvError, unbounded_channel},
};

use reqwest::RequestBuilder;

use crate::state::client::{
    request::Authentication,
    response::{EntityResponse, FinalizedRequest, FinalizedRequestBody, ResponseEntityData},
    settings::HttpVersion,
    worker::RequestThreadCommand,
};

/// Attach the request body and its `Content-Type`.
///
/// Each variant maps to the content type documented on [`FinalizedRequestBody`].
/// Two reqwest details drive the implementation:
///
/// * `RequestBuilder::header` **appends** — setting `Content-Type` here when
///   reqwest already set one would send two of them, so we only set it for the
///   variants reqwest leaves alone.
/// * `multipart()` sets `Content-Type` itself, including the generated
///   `boundary` (mandatory for multipart), so we must not set it by hand.
///
/// Bodies are sent verbatim: the user types the payload, so `json`/`xml`/`html`
/// go out as raw text rather than through `RequestBuilder::json`, which would
/// re-encode the text as a JSON string literal.
fn apply_body(requester: RequestBuilder, body: &FinalizedRequestBody) -> RequestBuilder {
    match body {
        FinalizedRequestBody::Raw(raw) => requester
            .body(raw.clone())
            .header(CONTENT_TYPE, "text/plain"),
        FinalizedRequestBody::Json(json) => requester
            .body(json.clone())
            .header(CONTENT_TYPE, "application/json"),
        FinalizedRequestBody::Xml(xml) => {
            requester.body(xml.clone()).header(CONTENT_TYPE, "text/xml")
        }
        FinalizedRequestBody::Html(html) => requester
            .body(html.clone())
            .header(CONTENT_TYPE, "text/html"),
        FinalizedRequestBody::FormData(items) => {
            let mut form = Form::new();
            for (key, value) in items {
                form = form.text(key.clone(), value.clone());
            }
            // Sets `multipart/form-data; boundary=...` on our behalf.
            requester.multipart(form)
        }
    }
}

/// Runs one HTTP request on a background task.
///
/// Single-shot by design: the task serves one request and exits, and
/// [`recv`](Self::recv) stops the worker as soon as the response arrives. Each
/// new send therefore goes through [`start`](Self::start) again.
#[derive(Debug)]
pub struct RequestWorker {
    /// Command channel to the task; `None` while stopped.
    send_to_thread: Option<UnboundedSender<RequestThreadCommand>>,
    /// Response channel from the task; `None` while stopped.
    worker_receiver: Option<UnboundedReceiver<EntityResponse>>,
}

impl RequestWorker {
    /// Create a stopped worker. The task starts on [`start`](Self::start).
    pub fn new() -> Self {
        Self {
            send_to_thread: None,
            worker_receiver: None,
        }
    }

    /// Poll for the request's result.
    ///
    /// Receiving a response (or finding the channel closed) stops the worker —
    /// the request is done, so the entity reads as idle again.
    ///
    /// # Returns
    /// The response, or `None` while still in flight (non-blocking).
    pub fn recv(&mut self) -> Option<EntityResponse> {
        match &mut self.worker_receiver {
            Some(worker_receiver) => match worker_receiver.try_recv() {
                Ok(data) => {
                    self.stop();
                    Some(data)
                }
                Err(err) => match err {
                    TryRecvError::Empty => None,
                    TryRecvError::Disconnected => {
                        self.stop();
                        None
                    }
                },
            },
            None => None,
        }
    }

    /// Spawn the request task and wire up the channels. No-op if already running.
    pub fn start(&mut self) {
        let (send_to_thread, thread_receiver) = unbounded_channel::<RequestThreadCommand>();
        let (send_to_worker, worker_receiver) = unbounded_channel::<EntityResponse>();

        if self.send_to_thread.is_some() || self.worker_receiver.is_some() {
            return;
        }

        self.send_to_thread = Some(send_to_thread);
        self.worker_receiver = Some(worker_receiver);

        spawn(request_executor(thread_receiver, send_to_worker));
    }

    /// Hand the request to the task. Dropped silently if the worker isn't
    /// running.
    ///
    /// # Arguments
    /// * `ctx` - egui context, so the task can request a repaint when done.
    pub fn send(&mut self, request: FinalizedRequest, ctx: &Context) {
        if let Some(send_to_thread) = &mut self.send_to_thread {
            let _ = send_to_thread.send(RequestThreadCommand::request(request, ctx.clone()));
        }
    }

    /// Ask the task to stop and drop both channels.
    pub fn stop(&mut self) {
        if let Some(sender) = &mut self.send_to_thread {
            let _ = sender.send(RequestThreadCommand::Stop);
        }
        self.send_to_thread = None;
        self.worker_receiver = None
    }

    /// Whether the worker is idle (no task, no channels).
    pub fn is_stopped(&self) -> bool {
        self.send_to_thread.is_none() & self.worker_receiver.is_none()
    }
}

/// The request task: wait for one command, perform the request, report the
/// result, exit.
///
/// The client is rebuilt per request so the entity's settings (cookie store,
/// HTTP version, timeout) apply. The call is retried up to `reconnect_attempts`
/// extra times. Failures are reported as [`EntityResponse::Info`] rather than
/// returned, since the UI only sees this task through the response channel.
///
/// # Arguments
/// * `command_receiver` - the single command to serve.
/// * `response_sender` - channel the UI polls with [`RequestWorker::recv`].
async fn request_executor(
    mut command_receiver: UnboundedReceiver<RequestThreadCommand>,
    response_sender: UnboundedSender<EntityResponse>,
) {
    let received_data = command_receiver.recv().await;

    if let Some(command) = received_data {
        match command {
            RequestThreadCommand::Stop => (),
            RequestThreadCommand::Request(request_entity_data, ctx) => {
                let request = async {
                    let settings = &request_entity_data.settings;

                    // Build a client honouring the per-request settings.
                    let mut builder = Client::builder();
                    if settings.use_cookies {
                        builder = builder.cookie_store(true);
                    }
                    builder = match settings.http_version {
                        HttpVersion::Auto => builder,
                        HttpVersion::Http1 => builder.http1_only(),
                        HttpVersion::Http2 => builder.http2_prior_knowledge(),
                    };
                    if settings.request_timeout_ms > 0 {
                        builder = builder
                            .timeout(Duration::from_millis(settings.request_timeout_ms as u64));
                    }
                    let client = match builder.build() {
                        Ok(client) => client,
                        Err(err) => {
                            let _ = response_sender
                                .send(EntityResponse::info(format!("Client build error: {err}")));
                            return;
                        }
                    };

                    // Try once, then retry up to `reconnect_attempts` more times.
                    let total_attempts = settings.reconnect_attempts.saturating_add(1);
                    let start_time = Local::now();

                    for attempt in 0..total_attempts {
                        let mut requester = client.request(
                            request_entity_data.method.clone().into(),
                            request_entity_data.url.clone(),
                        );

                        match &request_entity_data.authentication {
                            Authentication::None => {}
                            Authentication::Basic { login, password } => {
                                requester =
                                    requester.basic_auth(login.clone(), Some(password.clone()));
                            }
                            Authentication::Bearer(token) => {
                                requester = requester.bearer_auth(token.clone());
                            }
                        };

                        requester = apply_body(requester, &request_entity_data.body);

                        for (key, value) in &request_entity_data.headers {
                            requester = requester.header(key.clone(), value.clone());
                        }

                        let request_result = requester.send().await;

                        let end_time = Local::now();
                        let time_spend: chrono::TimeDelta = end_time - start_time;

                        match request_result {
                            Ok(result) => {
                                let code = result.status().as_u16() as u32;
                                let headers = result
                                    .headers()
                                    .iter()
                                    .map(|el| {
                                        (
                                            el.0.as_str().to_string(),
                                            el.1.to_str().unwrap_or("<Unknown>").to_string(),
                                        )
                                    })
                                    .collect();
                                let start_time =
                                    start_time.format("%Y-%m-%d %H:%M:%S.%f").to_string();
                                let end_time = end_time.format("%Y-%m-%d %H:%M:%S.%f").to_string();

                                let data = EntityResponse::data(ResponseEntityData::new(
                                    start_time[0..start_time.len() - 6].to_string(),
                                    end_time[0..end_time.len() - 6].to_string(),
                                    time_spend.num_milliseconds(),
                                    match &result.text().await {
                                        Ok(val) => val.clone(),
                                        Err(err) => err.to_string(),
                                    },
                                    code,
                                    headers,
                                    request_entity_data.clone(),
                                ));
                                let _ = response_sender.send(data);
                                return;
                            }
                            Err(err) => {
                                // Retry if attempts remain, waiting the reconnect timeout.
                                if attempt + 1 < total_attempts {
                                    tokio::time::sleep(Duration::from_millis(
                                        settings.reconnect_timeout_ms as u64,
                                    ))
                                    .await;
                                    continue;
                                }

                                let code = err
                                    .status()
                                    .unwrap_or(StatusCode::from_u16(503).unwrap())
                                    .as_u16() as u32;

                                let start_time =
                                    start_time.format("%Y-%m-%d %H:%M:%S.%f").to_string();
                                let end_time =
                                    Local::now().format("%Y-%m-%d %H:%M:%S.%f").to_string();

                                let data = EntityResponse::data(ResponseEntityData::new(
                                    start_time[0..start_time.len() - 6].to_string(),
                                    end_time[0..end_time.len() - 6].to_string(),
                                    time_spend.num_milliseconds(),
                                    err.status()
                                        .unwrap_or(StatusCode::from_u16(503).unwrap())
                                        .canonical_reason()
                                        .unwrap_or("default")
                                        .to_string(),
                                    code,
                                    vec![],
                                    request_entity_data.clone(),
                                ));
                                let _ = response_sender.send(data);
                                return;
                            }
                        }
                    }
                };

                let termination_signal = async { command_receiver.recv().await };

                select! {
                    _ = request => {}
                    _ = termination_signal => {}
                }
                ctx.request_repaint();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::Method as HttpMethod;

    /// Build a request with `body` attached and return its content-type header
    /// values plus the serialized body bytes (`None` for streamed bodies).
    fn build(body: FinalizedRequestBody) -> (Vec<String>, Option<Vec<u8>>) {
        let requester = Client::new().request(HttpMethod::POST, "http://localhost/");
        let request = apply_body(requester, &body).build().unwrap();
        let content_types = request
            .headers()
            .get_all(CONTENT_TYPE)
            .iter()
            .map(|value| value.to_str().unwrap().to_string())
            .collect();
        let bytes = request
            .body()
            .and_then(|b| b.as_bytes())
            .map(|b| b.to_vec());
        (content_types, bytes)
    }

    // Regression: `Content-Type` must appear exactly once. `RequestBuilder::header`
    // appends, so a hand-set header on top of one reqwest already added (via
    // `.json()` / `.multipart()`) used to produce two.
    #[tokio::test]
    async fn every_body_sets_exactly_one_content_type() {
        for body in [
            FinalizedRequestBody::Raw("x".into()),
            FinalizedRequestBody::Json("{}".into()),
            FinalizedRequestBody::Xml("<a/>".into()),
            FinalizedRequestBody::Html("<p/>".into()),
            FinalizedRequestBody::FormData(vec![("k".into(), "v".into())]),
        ] {
            let (content_types, _) = build(body.clone());
            assert_eq!(
                content_types.len(),
                1,
                "expected one Content-Type for {body:?}, got {content_types:?}"
            );
        }
    }

    #[tokio::test]
    async fn text_bodies_are_sent_verbatim_with_their_type() {
        let cases = [
            (FinalizedRequestBody::Raw("hi".into()), "text/plain", "hi"),
            (
                // Must not be re-encoded to "\"{\\\"a\\\":1}\"".
                FinalizedRequestBody::Json(r#"{"a":1}"#.into()),
                "application/json",
                r#"{"a":1}"#,
            ),
            (
                FinalizedRequestBody::Xml("<root/>".into()),
                "text/xml",
                "<root/>",
            ),
            (
                FinalizedRequestBody::Html("<p>hi</p>".into()),
                "text/html",
                "<p>hi</p>",
            ),
        ];
        for (body, expected_type, expected_body) in cases {
            let (content_types, bytes) = build(body.clone());
            assert_eq!(
                content_types,
                vec![expected_type.to_string()],
                "for {body:?}"
            );
            assert_eq!(
                String::from_utf8(bytes.expect("body should be in memory")).unwrap(),
                expected_body,
                "for {body:?}"
            );
        }
    }

    // Regression: multipart is unparseable without the boundary parameter, and
    // reqwest is the only thing that knows the generated boundary.
    #[tokio::test]
    async fn form_data_content_type_carries_a_boundary() {
        let (content_types, _) = build(FinalizedRequestBody::FormData(vec![(
            "k".into(),
            "v".into(),
        )]));
        let content_type = &content_types[0];
        assert!(
            content_type.starts_with("multipart/form-data; boundary="),
            "expected a generated boundary, got {content_type:?}"
        );
    }
}
