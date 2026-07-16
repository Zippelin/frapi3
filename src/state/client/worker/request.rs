use std::time::Duration;

use chrono::Local;
use egui::Context;
use reqwest::{Client, StatusCode, header::CONTENT_TYPE, multipart::Form};
use tokio::{
    select, spawn,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, error::TryRecvError, unbounded_channel},
};

use crate::state::client::{
    request::Authentication,
    response::{EntityResponse, FinalizedRequest, FinalizedRequestBody, ResponseEntityData},
    settings::HttpVersion,
    worker::RequestThreadCommand,
};

#[derive(Debug)]
pub struct RequestWorker {
    send_to_thread: Option<UnboundedSender<RequestThreadCommand>>,
    worker_receiver: Option<UnboundedReceiver<EntityResponse>>,
}

impl RequestWorker {
    pub fn new() -> Self {
        Self {
            send_to_thread: None,
            worker_receiver: None,
        }
    }

    pub fn recv(&mut self) -> Option<EntityResponse> {
        // println!("recv");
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

    pub fn send(&mut self, request: FinalizedRequest, ctx: &Context) {
        if let Some(send_to_thread) = &mut self.send_to_thread {
            let _ = send_to_thread.send(RequestThreadCommand::request(request, ctx.clone()));
        }
    }

    pub fn stop(&mut self) {
        if let Some(sender) = &mut self.send_to_thread {
            let _ = sender.send(RequestThreadCommand::Stop);
        }
        self.send_to_thread = None;
        self.worker_receiver = None
    }

    pub fn is_stopped(&self) -> bool {
        self.send_to_thread.is_none() & self.worker_receiver.is_none()
    }
}

// Thread with Http Request
// When it start to work ANY second command will lead to cancellation of prev execution.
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

                        match &request_entity_data.body {
                            FinalizedRequestBody::Raw(raw) => {
                                requester = requester
                                    .body(raw.clone())
                                    .header(CONTENT_TYPE, "text/plain");
                            }
                            FinalizedRequestBody::Json(json) => {
                                requester = requester
                                    .json(&json)
                                    .header(CONTENT_TYPE, "application/json");
                            }
                            FinalizedRequestBody::Xml(xml) => {
                                requester =
                                    requester.body(xml.clone()).header(CONTENT_TYPE, "text/xml");
                            }
                            FinalizedRequestBody::FormData(items) => {
                                requester = requester.header(CONTENT_TYPE, "multipart/form-data");
                                let mut form = Form::new();

                                for (key, value) in items {
                                    form = form.text(key.clone(), value.clone());
                                }
                                requester = requester.multipart(form);
                            }
                            FinalizedRequestBody::Html(html) => {
                                requester = requester
                                    .body(html.clone())
                                    .header(CONTENT_TYPE, "text/html");
                            }
                        }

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
