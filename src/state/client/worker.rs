use crate::state::client::{
    WebsocketEntityData, request::RequestEntityData, response::ResponseEntityData,
};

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

    pub fn send_request(&mut self, request: RequestEntityData) {
        match self {
            EntityWorker::Request(request_worker) => request_worker.send(request),
            _ => {}
        }
    }
    pub fn send_websocket(&self, request: WebsocketEntityData) {}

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
        let (send_to_thread, mut thread_receiver) = unbounded_channel::<RequestThreadCommand>();
        let (send_to_worker, worker_receiver) = unbounded_channel::<ResponseEntityData>();

        if self.send_to_thread.is_some() || self.worker_receiver.is_some() {
            return;
        }

        self.send_to_thread = Some(send_to_thread);
        self.worker_receiver = Some(worker_receiver);

        spawn(async move {
            let send_to_worker = send_to_worker;

            select! {
                result = thread_receiver.recv() => {
                    match result {
                        Some(command) => match command {
                            RequestThreadCommand::Stop => return,
                            RequestThreadCommand::Request(request) => process_request(request, send_to_worker),

                        },
                        None => return
                    }
                }
            };
        });
    }

    pub fn send(&mut self, request: RequestEntityData) {
        if let Some(send_to_thread) = &mut self.send_to_thread {
            let _ = send_to_thread.send(RequestThreadCommand::request(request));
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
    Request(RequestEntityData),
}

impl RequestThreadCommand {
    pub fn request(data: RequestEntityData) -> Self {
        Self::Request(data)
    }
}

fn process_request(request: RequestEntityData, sender: UnboundedSender<ResponseEntityData>) {
    println!("received data: {request:?}");
    let _ = sender.send(ResponseEntityData::new(
        "start_time".into(),
        "end_time".into(),
        "text".into(),
        200,
        vec![],
        request.clone(),
    ));
}
