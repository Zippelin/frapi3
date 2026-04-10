use std::{sync::Arc, time::Duration};

use chrono::Local;
use egui::{Context, mutex::Mutex};
use tokio::{
    select, spawn,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, error::TryRecvError, unbounded_channel},
    time::timeout,
};
use tokio_tungstenite::{
    WebSocketStream, connect_async,
    tungstenite::{Message, client::IntoClientRequest},
};

use crate::state::client::{
    response::{EntityResponse, FinalizedRequest, ResponseEntityData},
    worker::RequestThreadCommand,
};
use futures_util::{
    SinkExt, StreamExt,
    stream::{SplitSink, SplitStream},
};

#[derive(Debug)]
pub struct WebsocketWorker {
    send_to_thread: Option<UnboundedSender<RequestThreadCommand>>,
    worker_receiver: Option<UnboundedReceiver<EntityResponse>>,
}

impl WebsocketWorker {
    pub fn new() -> Self {
        Self {
            send_to_thread: None,
            worker_receiver: None,
        }
    }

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

async fn request_executor(
    mut initial_command_receiver: UnboundedReceiver<RequestThreadCommand>,
    response_sender: UnboundedSender<EntityResponse>,
) {
    // println!("staring thread...");
    let received_data = initial_command_receiver.recv().await;

    // println!("received command");
    match received_data {
        Some(command) => match command {
            RequestThreadCommand::Stop => {
                return;
            }
            RequestThreadCommand::Request(finalized_request, context) => {
                // println!("try connect to: {}", finalized_request.url);
                let request = finalized_request.url.clone().into_client_request().unwrap();

                let ws_stream = connect_async(request);
                let ws_stream = match timeout(Duration::from_secs(2), ws_stream).await {
                    Ok(ws_stream) => Ok(ws_stream),
                    Err(_) => {
                        let data = EntityResponse::Info("Connection timeout".to_string());
                        let _ = response_sender.send(data);
                        context.request_repaint();
                        Err(())
                    }
                };
                if ws_stream.is_err() {
                    return;
                }
                let ws_stream = ws_stream.unwrap();

                match ws_stream {
                    Ok((ws_stream, _)) => {
                        // println!("connected");
                        let (mut sender, mut receiver) = ws_stream.split();

                        let start_time = Arc::new(Mutex::new(Local::now()));
                        let end_time = Arc::new(Mutex::new(Local::now()));
                        loop {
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
                                            // println!("request");
                                            if finalized_request.body.as_raw().is_empty() {
                                                return true;
                                            }
                                            *start_time.lock() = Local::now();

                                            let _ = sender
                                                .send(Message::Text(
                                                    finalized_request.body.as_raw().into(),
                                                ))
                                                .await;

                                            // println!("sended to ws:{:?}", result);
                                            return true;
                                        }
                                    },
                                    None => false,
                                }
                            };

                            let data_from_ws = async {
                                let data = receiver.next().await;

                                match data {
                                    Some(data) => match data {
                                        Ok(message) => match message {
                                            Message::Text(utf8_bytes) => {
                                                println!("from ws msg");
                                                *end_time.lock() = Local::now();
                                                let time_spend: chrono::TimeDelta =
                                                    *start_time.lock() - *end_time.lock();
                                                let start_time = start_time
                                                    .lock()
                                                    .format("%Y-%m-%d %H:%M:%S.%f")
                                                    .to_string();
                                                let end_time = Local::now()
                                                    .format("%Y-%m-%d %H:%M:%S.%f")
                                                    .to_string();

                                                let data =
                                                    EntityResponse::Data(ResponseEntityData::new(
                                                        start_time[0..start_time.len() - 6]
                                                            .to_string(),
                                                        end_time[0..start_time.len() - 6]
                                                            .to_string(),
                                                        time_spend.abs().num_milliseconds(),
                                                        utf8_bytes.to_string(),
                                                        200,
                                                        vec![],
                                                        finalized_request.clone(),
                                                    ));
                                                let _ = response_sender.send(data);
                                                context.request_repaint();

                                                return true;
                                            }
                                            Message::Close(_) => {
                                                let _ = response_sender.send(EntityResponse::Info(
                                                    "Remote peer requested connection close."
                                                        .to_string(),
                                                ));
                                                context.request_repaint();
                                                return false;
                                            }
                                            _ => return true,
                                        },
                                        Err(error) => {
                                            let _ = response_sender
                                                .send(EntityResponse::Info(error.to_string()));
                                            context.request_repaint();
                                            return false;
                                        }
                                    },
                                    None => return false,
                                };
                            };

                            select! {
                                request_proceed_from_client = data_from_client => {
                                    if !request_proceed_from_client {
                                        println!("end");
                                        return ;
                                    }
                                }
                                request_proceed_from_ws = data_from_ws => {
                                    if !request_proceed_from_ws {
                                        println!("end");
                                        return ;
                                    }
                                }
                            };
                        }
                    }
                    Err(err) => {
                        let _ = response_sender.send(EntityResponse::Info(err.to_string()));
                        context.request_repaint();
                        return;
                    }
                }
            }
        },
        None => {
            println!("chan closed");
            return;
        }
    }
}
