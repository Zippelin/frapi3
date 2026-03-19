use crate::state::client::{
    WebsocketEntityData,
    request::Authentication,
    response::{FinalizedRequest, FinalizedRequestBody, ResponseEntityData},
};

use chrono::Local;
use egui::Context;
use reqwest::{Client, StatusCode, header::CONTENT_TYPE, multipart::Form};
use tokio::{
    select, spawn,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, error::TryRecvError, unbounded_channel},
};

#[derive(Debug)]
pub enum EntityWorker {
    None,
    Request(RequestWorker),
    Websocket(WebsocketWorker),
}

impl EntityWorker {
    pub fn for_request() -> Self {
        Self::Request(RequestWorker::new())
    }

    pub fn for_websocket() -> Self {
        Self::Websocket(WebsocketWorker::new())
    }

    pub fn start(&mut self) {
        match self {
            EntityWorker::None => {}
            EntityWorker::Request(request_worker) => request_worker.start(),
            EntityWorker::Websocket(websocket_worker) => {}
        }
    }

    pub fn stop(&mut self) {
        match self {
            EntityWorker::None => {}
            EntityWorker::Request(request_worker) => request_worker.stop(),
            EntityWorker::Websocket(websocket_worker) => {}
        }
    }

    pub fn send_request(&mut self, request: FinalizedRequest, ctx: &Context) {
        match self {
            EntityWorker::Request(request_worker) => request_worker.send(request, ctx),
            _ => {}
        }
    }
    pub fn send_websocket(&self, request: WebsocketEntityData) {}

    /// Receiving data from Entity worker
    pub fn recv(&mut self) -> Option<ResponseEntityData> {
        match self {
            EntityWorker::None => None,
            EntityWorker::Request(request_worker) => request_worker.recv(),
            EntityWorker::Websocket(websocket_worker) => None,
        }
    }
}

impl Clone for EntityWorker {
    fn clone(&self) -> Self {
        Self::None
    }
}

#[derive(Debug)]
pub struct RequestWorker {
    send_to_thread: Option<UnboundedSender<RequestThreadCommand>>,
    worker_receiver: Option<UnboundedReceiver<ResponseEntityData>>,
}

impl RequestWorker {
    pub fn new() -> Self {
        Self {
            send_to_thread: None,
            worker_receiver: None,
        }
    }

    pub fn recv(&mut self) -> Option<ResponseEntityData> {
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
        let (send_to_worker, worker_receiver) = unbounded_channel::<ResponseEntityData>();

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
}

#[derive(Debug)]
pub struct WebsocketWorker {}

impl WebsocketWorker {
    pub fn new() -> Self {
        Self {}
    }
}

pub enum RequestThreadCommand {
    Stop,
    Request(FinalizedRequest, Context),
}

impl RequestThreadCommand {
    pub fn request(data: FinalizedRequest, ctx: Context) -> Self {
        Self::Request(data, ctx)
    }
}

// Thread with Http Request
// When it start to work ANY second command will lead to cancellation of prev execution.
async fn request_executor(
    mut command_receiver: UnboundedReceiver<RequestThreadCommand>,
    response_sender: UnboundedSender<ResponseEntityData>,
) {
    let received_data = command_receiver.recv().await;

    match received_data {
        Some(command) => match command {
            RequestThreadCommand::Stop => return,
            RequestThreadCommand::Request(request_entity_data, ctx) => {
                let request = async {
                    let start_time = Local::now();

                    let builder = Client::builder();
                    // TODO: setup cookies and other settings

                    let client = match builder.build() {
                        Ok(val) => val,
                        Err(err) => {
                            let end_time = Local::now();
                            let time_spend: chrono::TimeDelta = start_time - end_time;
                            let start_time = start_time.format("%Y-%m-%d %H:%M:%S.%f").to_string();
                            let end_time = Local::now().format("%Y-%m-%d %H:%M:%S.%f").to_string();

                            let _ = response_sender.send(ResponseEntityData::new(
                                start_time[0..start_time.len() - 6].to_string(),
                                end_time[0..end_time.len() - 6].to_string(),
                                time_spend.abs().num_milliseconds(),
                                format!("Builder error: {err}"),
                                503,
                                vec![],
                                request_entity_data.clone(),
                            ));
                            return;
                        }
                    };

                    let mut requester = client.request(
                        request_entity_data.method.clone().into(),
                        request_entity_data.url.clone(),
                    );

                    match &request_entity_data.authentication {
                        Authentication::None => {}
                        Authentication::Basic { login, password } => {
                            requester = requester.basic_auth(login.clone(), Some(password.clone()));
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

                    let start_time = Local::now();
                    let request_result = requester.send().await;

                    let end_time = Local::now();
                    let time_spend: chrono::TimeDelta = start_time - end_time;

                    match request_result {
                        Ok(result) => {
                            let code = result.status().as_u16().clone() as u32;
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
                            let start_time = start_time.format("%Y-%m-%d %H:%M:%S.%f").to_string();
                            let end_time = Local::now().format("%Y-%m-%d %H:%M:%S.%f").to_string();
                            let _ = response_sender.send(ResponseEntityData::new(
                                start_time[0..start_time.len() - 6].to_string(),
                                end_time[0..start_time.len() - 6].to_string(),
                                time_spend.abs().num_milliseconds(),
                                match &result.text().await {
                                    Ok(val) => val.clone(),
                                    Err(err) => err.to_string(),
                                },
                                code,
                                headers,
                                request_entity_data.clone(),
                            ));
                        }
                        Err(err) => {
                            let code = err
                                .status()
                                .unwrap_or(StatusCode::from_u16(503).unwrap())
                                .as_u16() as u32;

                            let start_time = start_time.format("%Y-%m-%d %H:%M:%S.%f").to_string();
                            let end_time = Local::now().format("%Y-%m-%d %H:%M:%S.%f").to_string();
                            let _ = response_sender.send(ResponseEntityData::new(
                                start_time[0..start_time.len() - 6].to_string(),
                                end_time[0..start_time.len() - 6].to_string(),
                                time_spend.abs().num_milliseconds(),
                                err.status()
                                    .unwrap_or(StatusCode::from_u16(503).unwrap())
                                    .canonical_reason()
                                    .unwrap_or("default")
                                    .to_string(),
                                code,
                                vec![],
                                request_entity_data.clone(),
                            ));
                        }
                    }
                };

                let termination_signal = async { command_receiver.recv().await };

                select! {
                    _ = request => {
                        println!("Done executing");

                    }
                    _ = termination_signal => {
                          println!("Execution canceled");
                    }
                }
                ctx.request_repaint();
            }
        },
        None => return,
    }
}
