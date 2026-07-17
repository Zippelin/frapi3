//! The WebSocket worker: owns an open connection on a background task, pumping
//! messages both ways until stopped.

use std::{sync::Arc, time::Duration};

use chrono::Local;
use egui::{Context, mutex::Mutex};
use tokio::{
    select, spawn,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, error::TryRecvError, unbounded_channel},
    time::timeout,
};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Message, client::IntoClientRequest},
};

use crate::state::client::{
    response::{EntityResponse, FinalizedRequest, ResponseEntityData},
    worker::RequestThreadCommand,
};
use futures_util::{SinkExt, StreamExt};

/// Owns a WebSocket connection on a background task.
///
/// Unlike [`RequestWorker`](super::request::RequestWorker) — which runs one
/// request and finishes — this stays alive across messages: the socket is opened
/// on the first send and kept open, so [`recv`](Self::recv) can keep yielding
/// server-pushed messages until [`stop`](Self::stop).
#[derive(Debug)]
pub struct WebsocketWorker {
    /// Command channel to the task; `None` while stopped.
    send_to_thread: Option<UnboundedSender<RequestThreadCommand>>,
    /// Inbound messages from the task; `None` while stopped.
    worker_receiver: Option<UnboundedReceiver<EntityResponse>>,
}

impl WebsocketWorker {
    /// Create a stopped worker. The task starts on [`start`](Self::start).
    pub fn new() -> Self {
        Self {
            send_to_thread: None,
            worker_receiver: None,
        }
    }

    /// Poll for one message from the socket task.
    ///
    /// Unlike the request worker, a delivered message does *not* stop the
    /// worker — the socket stays open. A disconnected channel does stop it.
    ///
    /// # Returns
    /// The next message, or `None` when nothing is pending (non-blocking).
    pub fn recv(&mut self) -> Option<EntityResponse> {
        match &mut self.worker_receiver {
            Some(worker_receiver) => match worker_receiver.try_recv() {
                Ok(data) => Some(data),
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

    /// Spawn the socket task and wire up the channels. No-op if already running.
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

    /// Queue a message for the socket task (connecting on the first one).
    /// Dropped silently if the worker isn't running.
    ///
    /// # Arguments
    /// * `ctx` - egui context, so the task can request a repaint on activity.
    pub fn send(&mut self, request: FinalizedRequest, ctx: &Context) {
        if let Some(send_to_thread) = &mut self.send_to_thread {
            let _ = send_to_thread.send(RequestThreadCommand::request(request, ctx.clone()));
        }
    }

    /// Ask the task to close the socket and drop both channels.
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

/// The socket task: connect on the first command, then pump messages both ways
/// until told to stop or the socket closes.
///
/// Connection is retried up to `reconnect_attempts` extra times on error or
/// timeout; a connect timeout of 0 means "use the 2s default". Failures are
/// reported as [`EntityResponse::Info`] rather than returned, since the UI only
/// ever sees this task through the response channel.
///
/// # Arguments
/// * `initial_command_receiver` - commands from the UI (first one carries the
///   URL and opens the socket).
/// * `response_sender` - channel the UI polls with [`WebsocketWorker::recv`].
async fn request_executor(
    mut initial_command_receiver: UnboundedReceiver<RequestThreadCommand>,
    response_sender: UnboundedSender<EntityResponse>,
) {
    let received_data = initial_command_receiver.recv().await;

    if let Some(command) = received_data {
        match command {
            RequestThreadCommand::Stop => {}
            RequestThreadCommand::Request(finalized_request, context) => {
                let settings = &finalized_request.settings;
                let connect_timeout = if settings.request_timeout_ms > 0 {
                    Duration::from_millis(settings.request_timeout_ms as u64)
                } else {
                    Duration::from_secs(2)
                };
                let total_attempts = settings.reconnect_attempts.saturating_add(1);

                // Connect, retrying on timeout/error up to `reconnect_attempts` times.
                let mut connected = None;
                for attempt in 0..total_attempts {
                    let request = match finalized_request.url.clone().into_client_request() {
                        Ok(request) => request,
                        Err(err) => {
                            let _ = response_sender
                                .send(EntityResponse::Info(format!("Invalid URL: {err}")));
                            context.request_repaint();
                            return;
                        }
                    };

                    match timeout(connect_timeout, connect_async(request)).await {
                        Ok(Ok((stream, _))) => {
                            connected = Some(stream);
                            break;
                        }
                        Ok(Err(err)) => {
                            if attempt + 1 >= total_attempts {
                                let _ = response_sender.send(EntityResponse::Info(err.to_string()));
                                context.request_repaint();
                                return;
                            }
                        }
                        Err(_) => {
                            if attempt + 1 >= total_attempts {
                                let _ = response_sender
                                    .send(EntityResponse::Info("Connection timeout".to_string()));
                                context.request_repaint();
                                return;
                            }
                        }
                    }

                    tokio::time::sleep(Duration::from_millis(settings.reconnect_timeout_ms as u64))
                        .await;
                }

                let Some(ws_stream) = connected else {
                    return;
                };

                {
                    let (mut sender, mut receiver) = ws_stream.split();

                    // Stamped on send and on receive to time each round trip.
                    let start_time = Arc::new(Mutex::new(Local::now()));
                    let end_time = Arc::new(Mutex::new(Local::now()));
                    loop {
                        // Outbound: a command from the UI. Yields `false` to end
                        // the pump loop (stop requested, or channel closed).
                        let data_from_client = async {
                            let msg = initial_command_receiver.recv().await;
                            match msg {
                                Some(val) => match val {
                                    RequestThreadCommand::Stop => {
                                        let _ = response_sender.send(EntityResponse::Info(
                                            "Requested Websocket Stop".to_string(),
                                        ));

                                        let _ = sender.close().await;
                                        false
                                    }
                                    RequestThreadCommand::Request(finalized_request, _) => {
                                        // An empty body means "connect only" —
                                        // the socket is already open by now, so
                                        // there is nothing to send.
                                        if finalized_request.body.as_raw().is_empty() {
                                            return true;
                                        }
                                        *start_time.lock() = Local::now();

                                        let _ = sender
                                            .send(Message::Text(
                                                finalized_request.body.as_raw().into(),
                                            ))
                                            .await;

                                        true
                                    }
                                },
                                None => false,
                            }
                        };

                        // Inbound: a frame from the peer. Text frames become
                        // responses (synthetic status 200 — sockets have no
                        // status codes); anything else is ignored. Yields
                        // `false` to end the pump loop (closed or errored).
                        let data_from_ws = async {
                            let data = receiver.next().await;

                            match data {
                                Some(data) => match data {
                                    Ok(message) => match message {
                                        Message::Text(utf8_bytes) => {
                                            *end_time.lock() = Local::now();
                                            let time_spend: chrono::TimeDelta =
                                                *end_time.lock() - *start_time.lock();
                                            let start_time = start_time
                                                .lock()
                                                .format("%Y-%m-%d %H:%M:%S.%f")
                                                .to_string();
                                            let end_time = Local::now()
                                                .format("%Y-%m-%d %H:%M:%S.%f")
                                                .to_string();

                                            let data =
                                                EntityResponse::Data(ResponseEntityData::new(
                                                    start_time[0..start_time.len() - 6].to_string(),
                                                    end_time[0..end_time.len() - 6].to_string(),
                                                    time_spend.num_milliseconds(),
                                                    utf8_bytes.to_string(),
                                                    200,
                                                    vec![],
                                                    finalized_request.clone(),
                                                ));
                                            let _ = response_sender.send(data);
                                            context.request_repaint();

                                            true
                                        }
                                        Message::Close(_) => {
                                            let _ = response_sender.send(EntityResponse::Info(
                                                "Remote peer requested connection close."
                                                    .to_string(),
                                            ));
                                            context.request_repaint();
                                            false
                                        }
                                        _ => true,
                                    },
                                    Err(error) => {
                                        let _ = response_sender
                                            .send(EntityResponse::Info(error.to_string()));
                                        context.request_repaint();
                                        false
                                    }
                                },
                                None => false,
                            }
                        };

                        // Wait on both directions at once; whichever fires
                        // first is handled, and the loser is cancelled (both
                        // sides are cancellation-safe channel/stream reads).
                        // Either returning `false` ends the task.
                        select! {
                            request_proceed_from_client = data_from_client => {
                                if !request_proceed_from_client {
                                    return ;
                                }
                            }
                            request_proceed_from_ws = data_from_ws => {
                                if !request_proceed_from_ws {
                                    return ;
                                }
                            }
                        };
                    }
                }
            }
        }
    }
}
