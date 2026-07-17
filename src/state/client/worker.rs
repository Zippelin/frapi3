//! Background execution for client entities.
//!
//! Each request/WebSocket entity owns an [`EntityWorker`], which runs the actual
//! network work on its own thread and reports back over a channel. The UI never
//! blocks: it pushes work with `send_*` and polls results with
//! [`EntityWorker::recv`] once per frame.

use crate::state::client::{
    response::{EntityResponse, FinalizedRequest},
    worker::{request::RequestWorker, websocket::WebsocketWorker},
};

use egui::Context;

mod request;
mod websocket;

/// The background worker behind an entity, or [`EntityWorker::None`] for kinds
/// that never do network work (folders).
#[derive(Debug)]
pub enum EntityWorker {
    None,
    Request(RequestWorker),
    Websocket(WebsocketWorker),
}

impl EntityWorker {
    /// Create a worker that performs HTTP requests.
    pub fn for_request() -> Self {
        Self::Request(RequestWorker::new())
    }

    /// Create a worker that holds a WebSocket connection.
    pub fn for_websocket() -> Self {
        Self::Websocket(WebsocketWorker::new())
    }

    /// Spin up the worker thread. No-op if already running, or for `None`.
    pub fn start(&mut self) {
        match self {
            EntityWorker::None => {}
            EntityWorker::Request(request_worker) => request_worker.start(),
            EntityWorker::Websocket(websocket_worker) => websocket_worker.start(),
        }
    }

    /// Signal the worker thread to shut down (cancels in-flight work / closes
    /// the socket). No-op for `None`.
    pub fn stop(&mut self) {
        match self {
            EntityWorker::None => {}
            EntityWorker::Request(request_worker) => request_worker.stop(),
            EntityWorker::Websocket(websocket_worker) => websocket_worker.stop(),
        }
    }

    /// Hand a prepared request to the worker thread. Silently ignored unless
    /// this is a [`EntityWorker::Request`].
    ///
    /// # Arguments
    /// * `ctx` - egui context, passed through so the worker can request a
    ///   repaint when the response lands.
    pub fn send_request(&mut self, request: FinalizedRequest, ctx: &Context) {
        if let EntityWorker::Request(request_worker) = self {
            request_worker.send(request, ctx)
        }
    }

    /// Hand a prepared message to the socket thread. Silently ignored unless
    /// this is a [`EntityWorker::Websocket`].
    ///
    /// # Arguments
    /// * `ctx` - egui context, so the worker can request a repaint on activity.
    pub fn send_websocket(&mut self, request: FinalizedRequest, ctx: &Context) {
        if let EntityWorker::Websocket(websocket_worker) = self {
            websocket_worker.send(request, ctx)
        }
    }

    /// Poll for one message from the worker thread.
    ///
    /// # Returns
    /// The next response/info message, or `None` when nothing is pending
    /// (non-blocking).
    pub fn recv(&mut self) -> Option<EntityResponse> {
        match self {
            EntityWorker::None => None,
            EntityWorker::Request(request_worker) => request_worker.recv(),
            EntityWorker::Websocket(websocket_worker) => websocket_worker.recv(),
        }
    }

    /// Whether the worker is idle. Always `true` for `None`.
    pub fn is_stopped(&self) -> bool {
        match self {
            EntityWorker::None => true,
            EntityWorker::Request(request_worker) => request_worker.is_stopped(),
            EntityWorker::Websocket(websocket_worker) => websocket_worker.is_stopped(),
        }
    }
}

/// A worker owns a thread and channels, which can't be duplicated — so cloning
/// an [`Entity`](crate::state::client::Entity) yields a worker-less copy. This
/// is why the entity-list widget, which clones entities to draw them, must call
/// `try_recv` on the tree's node rather than on its clone.
impl Clone for EntityWorker {
    fn clone(&self) -> Self {
        Self::None
    }
}

/// Message sent to a request worker thread over its command channel.
pub enum RequestThreadCommand {
    /// Shut the thread down.
    Stop,
    /// Perform this request, repainting `Context` when done.
    Request(FinalizedRequest, Context),
}

impl RequestThreadCommand {
    /// Build a [`RequestThreadCommand::Request`].
    pub fn request(data: FinalizedRequest, ctx: Context) -> Self {
        Self::Request(data, ctx)
    }
}
