//! What crosses the wire between a worker thread and the UI.
//!
//! [`FinalizedRequest`] is an immutable snapshot of a request, built on the UI
//! thread and handed to the worker so the worker never touches live state.
//! [`EntityResponse`] is what comes back: either a completed
//! [`ResponseEntityData`] or a plain info/status line.

use crate::state::client::{
    request::{Authentication, Method, RequestEntityData},
    settings::{HttpVersion, RequestSettings},
    websocket::WebsocketEntityData,
};

/// One message from a worker thread: a full response, or a status line (socket
/// opened/closed, error text, …).
#[derive(Clone, Debug)]
pub enum EntityResponse {
    Info(String),
    Data(ResponseEntityData),
}

impl EntityResponse {
    /// Wrap a status line.
    pub fn info(msg: String) -> Self {
        Self::Info(msg)
    }

    /// Wrap a completed response.
    pub fn data(data: ResponseEntityData) -> Self {
        Self::Data(data)
    }

    /// Whether this is a status line.
    pub fn is_info(&self) -> bool {
        match &self {
            EntityResponse::Info(_) => true,
            EntityResponse::Data(_) => false,
        }
    }

    /// Whether this is a completed response.
    pub fn is_data(&self) -> bool {
        match &self {
            EntityResponse::Info(_) => false,
            EntityResponse::Data(_) => true,
        }
    }

    /// The response payload, or `None` if this is a status line.
    pub fn as_data(&self) -> Option<&ResponseEntityData> {
        match &self {
            EntityResponse::Info(_) => None,
            EntityResponse::Data(response_entity_data) => Some(response_entity_data),
        }
    }

    /// The status text, or `None` if this is a response payload.
    pub fn as_info(&self) -> Option<&String> {
        match &self {
            EntityResponse::Info(value) => Some(value),
            EntityResponse::Data(_) => None,
        }
    }
}

/// A completed response, kept in the entity's history and rendered by the
/// responses panel. Holds the request that produced it, so the panel can show
/// what was actually sent.
#[derive(Clone, Debug)]
pub struct ResponseEntityData {
    start_time: String,
    end_time: String,
    /// Round-trip duration in milliseconds.
    time_delta: i64,
    /// Response body.
    text: String,
    /// HTTP status code.
    code: u32,
    headers: Vec<(String, String)>,
    /// Snapshot of the request that produced this response.
    request: FinalizedRequest,
    /// Which sub-tab of this response the UI is showing.
    section: ResponseSection,
}

impl ResponseEntityData {
    /// Build a response record.
    ///
    /// The body is preprocessed on the way in: `><` is split across lines so
    /// single-line markup is readable in the raw view. This means `text` is not
    /// a byte-exact copy of the wire response.
    pub fn new(
        start_time: String,
        end_time: String,
        time_delta: i64,
        text: String,
        code: u32,
        headers: Vec<(String, String)>,
        request: FinalizedRequest,
    ) -> Self {
        let text = text.replace("><", ">\r\n<");
        Self {
            start_time,
            end_time,
            time_delta,
            text,
            code,
            headers,
            request,
            section: ResponseSection::Body,
        }
    }

    /// When the request was sent.
    pub fn start_time(&self) -> &String {
        &self.start_time
    }

    /// When the response completed.
    pub fn end_time(&self) -> &String {
        &self.end_time
    }

    /// The response body (with `><` line-split applied — see
    /// [`ResponseEntityData::new`]).
    pub fn text(&self) -> &String {
        &self.text
    }

    /// The HTTP status code.
    pub fn code(&self) -> &u32 {
        &self.code
    }

    /// The response headers.
    pub fn headers(&self) -> &Vec<(String, String)> {
        &self.headers
    }

    /// The request that produced this response.
    pub fn request(&self) -> &FinalizedRequest {
        &self.request
    }

    /// Round-trip duration, in milliseconds.
    pub fn time_delta(&self) -> &i64 {
        &self.time_delta
    }

    /// Switch which sub-tab of this response is shown.
    pub fn set_section(&mut self, val: ResponseSection) {
        self.section = val
    }

    /// The sub-tab currently shown for this response.
    pub fn section(&mut self) -> &ResponseSection {
        &self.section
    }
}

/// Which sub-tab of a response the panel is showing.
#[derive(Clone, Debug, PartialEq)]
pub enum ResponseSection {
    Body,
    Headers,
    Request,
}

/// An immutable snapshot of a request, handed to a worker thread.
///
/// Unlike [`RequestEntityData`] — which carries every body format at once and is
/// still being edited — this has one resolved [`FinalizedRequestBody`] and a flat
/// header list, so the worker has no ambiguity about what to send.
#[derive(Clone, Debug)]
pub struct FinalizedRequest {
    pub url: String,
    pub method: Method,
    pub authentication: Authentication,
    /// Only the enabled headers, flattened to `(key, value)`.
    pub headers: Vec<(String, String)>,
    /// The single body actually being sent.
    pub body: FinalizedRequestBody,
    pub settings: RequestSettings,
}

impl FinalizedRequest {
    /// Snapshot sending `body.raw` as `text/plain`.
    pub fn from_body_raw(value: RequestEntityData) -> Self {
        let raw_body = value.body.raw.clone();
        let mut request = FinalizedRequest::from(value);
        request.body = FinalizedRequestBody::Raw(raw_body);
        request
    }

    /// Snapshot sending `body.json` as `application/json`.
    pub fn from_body_json(value: RequestEntityData) -> Self {
        let json_body = value.body.json.clone();
        let mut request = FinalizedRequest::from(value);
        request.body = FinalizedRequestBody::Json(json_body);
        request
    }

    /// Snapshot sending `body.xml` as `text/xml`.
    pub fn from_body_xml(value: RequestEntityData) -> Self {
        let xml_body = value.body.xml.clone();
        let mut request = FinalizedRequest::from(value);
        request.body = FinalizedRequestBody::Xml(xml_body);
        request
    }

    /// Snapshot sending `body.html` as `text/html`.
    pub fn from_body_html(value: RequestEntityData) -> Self {
        let html_body = value.body.html.clone();
        let mut request = FinalizedRequest::from(value);
        request.body = FinalizedRequestBody::Html(html_body);
        request
    }

    /// Snapshot sending `body.form_data` as `multipart/form-data`.
    pub fn from_body_form_data(value: RequestEntityData) -> Self {
        let data_body = value.body.form_data.clone();
        let mut request = FinalizedRequest::from(value);
        request.body = FinalizedRequestBody::FormData(data_body);
        request
    }

    /// Snapshot of a WebSocket entity, reusing the request carrier.
    ///
    /// The message at `message_idx` becomes the raw body; the method/auth fields
    /// are unused for sockets and get neutral defaults. Only the
    /// reconnect/timeout settings carry over.
    ///
    /// # Panics
    /// If `message_idx` is out of range for `value.messages`.
    pub fn from_websocket(value: WebsocketEntityData, message_idx: usize) -> Self {
        Self {
            url: value.url.clone(),
            method: Method::Get,
            authentication: Authentication::None,
            headers: value
                .headers
                .iter()
                .filter(|el| el.0)
                .map(|(_, key, value)| (key.clone(), value.clone()))
                .collect(),
            body: FinalizedRequestBody::Raw(value.messages[message_idx].data().clone()),
            // Map WS settings onto the shared request-settings carrier (only the
            // reconnect/timeout trio is meaningful for websockets).
            settings: RequestSettings {
                use_cookies: false,
                http_version: HttpVersion::Auto,
                reconnect_attempts: value.settings.reconnect_attempts,
                reconnect_timeout_ms: value.settings.reconnect_timeout_ms,
                request_timeout_ms: value.settings.request_timeout_ms,
            },
        }
    }

    /// Expand `{{CONTAINER.KEY}}` placeholders in everything that goes on the
    /// wire except the body: the URL, every header key and value, and the auth
    /// credentials. Applied once here, right before the request leaves for the
    /// worker, so the worker only ever sees resolved strings.
    ///
    /// # Arguments
    /// * `env` - the flat `"CONTAINER.KEY" -> value` lookup from
    ///   [`EnvState::lookup_map`](crate::state::env::EnvState::lookup_map).
    ///   Unknown well-formed placeholders resolve to empty; malformed ones are
    ///   left untouched (see [`crate::placeholder`]).
    pub fn resolve_placeholders(&mut self, env: &std::collections::HashMap<String, String>) {
        use crate::placeholder::substitute;

        self.url = substitute(&self.url, env);
        for (key, value) in &mut self.headers {
            *key = substitute(key, env);
            *value = substitute(value, env);
        }
        match &mut self.authentication {
            Authentication::None => {}
            Authentication::Bearer(token) => *token = substitute(token, env),
            Authentication::Basic { login, password } => {
                *login = substitute(login, env);
                *password = substitute(password, env);
            }
        }
    }

    /// Give the URL a scheme when the user didn't type one: a bare host like
    /// `example.com/x` is sent over `default_scheme` (`https` for requests,
    /// `wss` for sockets). An explicit scheme (`http://`, `ws://`, …) is kept.
    ///
    /// Runs after [`resolve_placeholders`](Self::resolve_placeholders) so a
    /// placeholder that expands to a full URL is respected.
    pub fn apply_default_scheme(&mut self, default_scheme: &str) {
        let url = self.url.trim();
        if url.is_empty() {
            return;
        }
        if has_scheme(url) {
            // Keep the explicit scheme; just drop any surrounding whitespace.
            if url.len() != self.url.len() {
                self.url = url.to_string();
            }
        } else {
            self.url = format!("{default_scheme}://{url}");
        }
    }
}

/// Whether `url` begins with a URI scheme (`scheme://`), per RFC 3986: an ASCII
/// letter followed by letters/digits/`+`/`-`/`.`, then `://`.
fn has_scheme(url: &str) -> bool {
    let Some(pos) = url.find("://") else {
        return false;
    };
    let scheme = &url[..pos];
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// Copies everything except the body, keeping only the enabled headers.
///
/// The body is left as an empty placeholder: this conversion can't know which
/// format the user is sending, so every caller must be one of the
/// `FinalizedRequest::from_body_*` constructors, which overwrite it. Using this
/// directly would silently send an empty body.
impl From<RequestEntityData> for FinalizedRequest {
    fn from(value: RequestEntityData) -> Self {
        Self {
            url: value.url.clone(),
            method: value.method.clone(),
            authentication: value.authentication.clone(),
            headers: value
                .headers
                .iter()
                .filter(|el| el.0)
                .map(|el| (el.1.clone(), el.2.clone()))
                .collect(),
            body: FinalizedRequestBody::Raw("".into()),
            settings: value.settings.clone(),
        }
    }
}

/// The one body being sent, already resolved to a single format. The variant
/// picks both the payload encoding and the `Content-Type` the worker sets — see
/// the match in `worker::request`.
#[derive(Clone, Debug)]
pub enum FinalizedRequestBody {
    /// Sent verbatim as `text/plain`. Also carries WebSocket message payloads.
    Raw(String),
    /// Sent as `application/json`.
    Json(String),
    /// Sent verbatim as `text/xml`.
    Xml(String),
    /// Sent verbatim as `text/html`.
    Html(String),
    /// Sent as `multipart/form-data`.
    FormData(Vec<(String, String)>),
}

impl FinalizedRequestBody {
    /// The payload of a [`FinalizedRequestBody::Raw`] body.
    ///
    /// # Returns
    /// The text, or an empty string for any other variant.
    pub fn as_raw(&self) -> String {
        if let Self::Raw(text) = self {
            text.clone()
        } else {
            "".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Body content for every format, so each constructor can be checked to pick
    /// the right field.
    fn data() -> RequestEntityData {
        let mut data = RequestEntityData::default();
        data.body.raw = "raw-text".into();
        data.body.json = r#"{"a":1}"#.into();
        data.body.xml = "<root/>".into();
        data.body.html = "<p>hi</p>".into();
        data.body.form_data = vec![("k".into(), "v".into())];
        data
    }

    // Regression: each constructor must carry its own format's content through.
    // `from_body_raw` used to drop the body entirely, and `from_body_xml` used to
    // wrap XML in the Json variant (sending it JSON-encoded as application/json).
    #[test]
    fn each_constructor_picks_its_own_body_and_variant() {
        match FinalizedRequest::from_body_raw(data()).body {
            FinalizedRequestBody::Raw(text) => assert_eq!(text, "raw-text"),
            other => panic!("expected Raw, got {other:?}"),
        }
        match FinalizedRequest::from_body_json(data()).body {
            FinalizedRequestBody::Json(text) => assert_eq!(text, r#"{"a":1}"#),
            other => panic!("expected Json, got {other:?}"),
        }
        match FinalizedRequest::from_body_xml(data()).body {
            FinalizedRequestBody::Xml(text) => assert_eq!(text, "<root/>"),
            other => panic!("expected Xml, got {other:?}"),
        }
        match FinalizedRequest::from_body_html(data()).body {
            FinalizedRequestBody::Html(text) => assert_eq!(text, "<p>hi</p>"),
            other => panic!("expected Html, got {other:?}"),
        }
        match FinalizedRequest::from_body_form_data(data()).body {
            FinalizedRequestBody::FormData(items) => {
                assert_eq!(items, vec![("k".to_string(), "v".to_string())])
            }
            other => panic!("expected FormData, got {other:?}"),
        }
    }

    #[test]
    fn only_enabled_headers_are_carried_over() {
        let mut source = data();
        source.headers = vec![
            (true, "On".into(), "1".into()),
            (false, "Off".into(), "2".into()),
        ];
        let request = FinalizedRequest::from_body_raw(source);
        assert_eq!(request.headers, vec![("On".to_string(), "1".to_string())]);
    }

    #[test]
    fn resolve_placeholders_expands_url_headers_and_auth() {
        let env: std::collections::HashMap<String, String> = [
            ("API.HOST", "https://example.com"),
            ("API.TOKEN", "secret"),
            ("H.NAME", "X-Trace"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();

        let mut source = RequestEntityData {
            url: "{{API.HOST}}/v1".into(),
            authentication: Authentication::Bearer("{{API.TOKEN}}".into()),
            ..Default::default()
        };
        source.headers = vec![(true, "{{H.NAME}}".into(), "{{API.MISSING}}".into())];

        let mut request = FinalizedRequest::from_body_raw(source);
        request.resolve_placeholders(&env);

        assert_eq!(request.url, "https://example.com/v1");
        // Header key resolved; unknown value resolves to empty.
        assert_eq!(
            request.headers,
            vec![("X-Trace".to_string(), "".to_string())]
        );
        match request.authentication {
            Authentication::Bearer(token) => assert_eq!(token, "secret"),
            other => panic!("expected Bearer, got {other:?}"),
        }
        // Body is carried verbatim (empty here) and never substituted.
        match request.body {
            FinalizedRequestBody::Raw(text) => assert_eq!(text, ""),
            other => panic!("expected Raw, got {other:?}"),
        }
    }

    fn with_url(url: &str) -> FinalizedRequest {
        FinalizedRequest::from_body_raw(RequestEntityData {
            url: url.into(),
            ..Default::default()
        })
    }

    #[test]
    fn default_scheme_only_added_when_absent() {
        // Bare host → gets the default scheme.
        let mut r = with_url("example.com/v1");
        r.apply_default_scheme("https");
        assert_eq!(r.url, "https://example.com/v1");

        // A `host:port` (colon, but no `://`) still counts as scheme-less.
        let mut r = with_url("localhost:8080/x");
        r.apply_default_scheme("https");
        assert_eq!(r.url, "https://localhost:8080/x");

        // Explicit schemes are kept, even a mismatched one.
        for url in ["http://a.com", "https://a.com", "ws://a.com", "wss://a.com"] {
            let mut r = with_url(url);
            r.apply_default_scheme("https");
            assert_eq!(r.url, url);
        }

        // Websocket default.
        let mut r = with_url("echo.example.com");
        r.apply_default_scheme("wss");
        assert_eq!(r.url, "wss://echo.example.com");

        // Empty stays empty (nothing to send).
        let mut r = with_url("   ");
        r.apply_default_scheme("https");
        assert_eq!(r.url, "   ");
    }
}
