use std::sync::Arc;

use chrono::Local;
use egui::{Context, mutex::Mutex};
use tokio::{
    select, spawn,
    sync::mpsc::{UnboundedReceiver, UnboundedSender, error::TryRecvError, unbounded_channel},
};
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Message, client::IntoClientRequest},
};

use crate::state::client::{
    response::{FinalizedRequest, ResponseEntityData},
    worker::RequestThreadCommand,
};
use futures_util::{SinkExt, StreamExt};

#[derive(Debug)]
pub struct WebsocketWorker {
    send_to_thread: Option<UnboundedSender<RequestThreadCommand>>,
    worker_receiver: Option<UnboundedReceiver<ResponseEntityData>>,
}

impl WebsocketWorker {
    pub fn new() -> Self {
        Self {
            send_to_thread: None,
            worker_receiver: None,
        }
    }

    pub fn recv(&mut self) -> Option<ResponseEntityData> {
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

    pub fn is_stopped(&self) -> bool {
        self.send_to_thread.is_none() & self.worker_receiver.is_none()
    }
}

async fn request_executor(
    mut initial_command_receiver: UnboundedReceiver<RequestThreadCommand>,
    response_sender: UnboundedSender<ResponseEntityData>,
) {
    println!("staring thread...");
    let received_data = initial_command_receiver.recv().await;
    let start_time = Local::now();

    println!("received command");
    match received_data {
        Some(command) => match command {
            RequestThreadCommand::Stop => {
                println!("stopped");
                return;
            }
            RequestThreadCommand::Request(finalized_request, context) => {
                println!("try connect to: {}", finalized_request.url);
                let request = finalized_request.url.clone().into_client_request().unwrap();
                let ws_stream = connect_async(request).await;

                match ws_stream {
                    Ok((ws_stream, _)) => {
                        println!("connected");
                        let (mut sender, mut receiver) = ws_stream.split();

                        let start_time = Arc::new(Mutex::new(Local::now()));
                        let end_time = Arc::new(Mutex::new(Local::now()));
                        loop {
                            let data_from_client = async {
                                let msg = initial_command_receiver.recv().await;
                                match msg {
                                    Some(val) => match val {
                                        RequestThreadCommand::Stop => {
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

                                            let _ = response_sender.send(ResponseEntityData::new(
                                                start_time[0..start_time.len() - 6].to_string(),
                                                end_time[0..start_time.len() - 6].to_string(),
                                                time_spend.abs().num_milliseconds(),
                                                "Requested Websocket Stop".to_string(),
                                                100,
                                                vec![],
                                                finalized_request.clone(),
                                            ));
                                            false
                                        }
                                        RequestThreadCommand::Request(finalized_request, _) => {
                                            println!("request");
                                            if finalized_request.body.as_raw().is_empty() {
                                                return true;
                                            }
                                            *start_time.lock() = Local::now();
                                            let result = sender
                                                .send(Message::Text(
                                                    finalized_request.body.as_raw().into(),
                                                ))
                                                .await;

                                            println!("sended to ws:{:?}", result);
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

                                                let _ =
                                                    response_sender.send(ResponseEntityData::new(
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
                                                context.request_repaint();

                                                return true;
                                            }
                                            Message::Close(_) => {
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

                                                let _ =
                                                    response_sender.send(ResponseEntityData::new(
                                                        start_time[0..start_time.len() - 6]
                                                            .to_string(),
                                                        end_time[0..start_time.len() - 6]
                                                            .to_string(),
                                                        time_spend.abs().num_milliseconds(),
                                                        "Remote peer requested connection close."
                                                            .to_string(),
                                                        200,
                                                        vec![],
                                                        finalized_request.clone(),
                                                    ));
                                                context.request_repaint();
                                                return false;
                                            }
                                            _ => return true,
                                        },
                                        Err(error) => {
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

                                            let _ = response_sender.send(ResponseEntityData::new(
                                                start_time[0..start_time.len() - 6].to_string(),
                                                end_time[0..start_time.len() - 6].to_string(),
                                                time_spend.abs().num_milliseconds(),
                                                error.to_string(),
                                                500,
                                                vec![],
                                                finalized_request.clone(),
                                            ));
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
                        println!("error connection");
                        let end_time = Local::now();
                        let time_spend: chrono::TimeDelta = start_time - end_time;
                        let start_time = start_time.format("%Y-%m-%d %H:%M:%S.%f").to_string();
                        let end_time = Local::now().format("%Y-%m-%d %H:%M:%S.%f").to_string();

                        let _ = response_sender.send(ResponseEntityData::new(
                            start_time[0..start_time.len() - 6].to_string(),
                            end_time[0..start_time.len() - 6].to_string(),
                            time_spend.abs().num_milliseconds(),
                            err.to_string(),
                            500,
                            vec![],
                            finalized_request.clone(),
                        ));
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
