use crate::state::client::{
    WebsocketEntityData,
    response::{FinalizedRequest, ResponseEntityData},
    worker::{request::RequestWorker, websocket::WebsocketWorker},
};

use egui::Context;

mod request;
mod websocket;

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
            EntityWorker::Websocket(websocket_worker) => websocket_worker.start(),
        }
    }

    pub fn stop(&mut self) {
        match self {
            EntityWorker::None => {}
            EntityWorker::Request(request_worker) => request_worker.stop(),
            EntityWorker::Websocket(websocket_worker) => websocket_worker.stop(),
        }
    }

    pub fn send_request(&mut self, request: FinalizedRequest, ctx: &Context) {
        match self {
            EntityWorker::Request(request_worker) => request_worker.send(request, ctx),
            _ => {}
        }
    }
    pub fn send_websocket(&mut self, request: FinalizedRequest, ctx: &Context) {
        match self {
            EntityWorker::Websocket(websocket_worker) => websocket_worker.send(request, ctx),
            _ => {}
        }
    }

    /// Receiving data from Entity worker
    pub fn recv(&mut self) -> Option<ResponseEntityData> {
        match self {
            EntityWorker::None => None,
            EntityWorker::Request(request_worker) => request_worker.recv(),
            EntityWorker::Websocket(websocket_worker) => websocket_worker.recv(),
        }
    }

    pub fn is_stopped(&self) -> bool {
        match self {
            EntityWorker::None => true,
            EntityWorker::Request(request_worker) => request_worker.is_stopped(),
            EntityWorker::Websocket(websocket_worker) => websocket_worker.is_stopped(),
        }
    }
}

impl Clone for EntityWorker {
    fn clone(&self) -> Self {
        Self::None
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
