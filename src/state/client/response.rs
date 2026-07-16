use crate::state::client::{
    request::{Authentication, Method, RequestEntityData},
    settings::{HttpVersion, RequestSettings},
    websocket::WebsocketEntityData,
};

#[derive(Clone, Debug)]
pub enum EntityResponse {
    Info(String),
    Data(ResponseEntityData),
}

impl EntityResponse {
    pub fn info(msg: String) -> Self {
        Self::Info(msg)
    }

    pub fn data(data: ResponseEntityData) -> Self {
        Self::Data(data)
    }

    pub fn is_info(&self) -> bool {
        match &self {
            EntityResponse::Info(_) => true,
            EntityResponse::Data(_) => false,
        }
    }

    pub fn is_data(&self) -> bool {
        match &self {
            EntityResponse::Info(_) => false,
            EntityResponse::Data(_) => true,
        }
    }

    pub fn as_data(&self) -> Option<&ResponseEntityData> {
        match &self {
            EntityResponse::Info(_) => None,
            EntityResponse::Data(response_entity_data) => Some(response_entity_data),
        }
    }

    pub fn as_info(&self) -> Option<&String> {
        match &self {
            EntityResponse::Info(value) => Some(value),
            EntityResponse::Data(_) => None,
        }
    }
}

/// Response data stored for each request entity response.
/// This is finalized copy of response data and is used for UI visualization and storage in state.
#[derive(Clone, Debug)]
pub struct ResponseEntityData {
    start_time: String,
    end_time: String,
    time_delta: i64,
    text: String,
    code: u32,
    headers: Vec<(String, String)>,
    request: FinalizedRequest,
    // For UI visualization panel of response
    section: ResponseSection,
}

impl ResponseEntityData {
    // All response text is preprocessed to add new lines for better visualization in raw view.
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

    pub fn start_time(&self) -> &String {
        &self.start_time
    }
    pub fn end_time(&self) -> &String {
        &self.end_time
    }
    pub fn text(&self) -> &String {
        &self.text
    }
    pub fn code(&self) -> &u32 {
        &self.code
    }
    pub fn headers(&self) -> &Vec<(String, String)> {
        &self.headers
    }
    pub fn request(&self) -> &FinalizedRequest {
        &self.request
    }
    pub fn time_delta(&self) -> &i64 {
        &self.time_delta
    }
    pub fn set_section(&mut self, val: ResponseSection) {
        self.section = val
    }
    pub fn section(&mut self) -> &ResponseSection {
        &self.section
    }
}

/// Selected Request Entity Response tab to view
#[derive(Clone, Debug, PartialEq)]
pub enum ResponseSection {
    Body,
    Headers,
    Request,
}

/// This is stored and finalized copy on client request.
/// Added to avoid ambiguities of headers and body type.
#[derive(Clone, Debug)]
pub struct FinalizedRequest {
    pub url: String,
    pub method: Method,
    pub authentication: Authentication,
    pub headers: Vec<(String, String)>,
    pub body: FinalizedRequestBody,
    pub settings: RequestSettings,
}

impl FinalizedRequest {
    pub fn from_body_raw(value: RequestEntityData) -> Self {
        FinalizedRequest::from(value)
    }
    pub fn from_body_json(value: RequestEntityData) -> Self {
        let json_body = value.body.json.clone();
        let mut request = FinalizedRequest::from(value);
        request.body = FinalizedRequestBody::Json(json_body);
        request
    }
    pub fn from_body_xml(value: RequestEntityData) -> Self {
        let xml_body = value.body.xml.clone();
        let mut request = FinalizedRequest::from(value);
        request.body = FinalizedRequestBody::Json(xml_body);
        request
    }
    pub fn from_body_html(value: RequestEntityData) -> Self {
        let xml_body = value.body.html.clone();
        let mut request = FinalizedRequest::from(value);
        request.body = FinalizedRequestBody::Html(xml_body);
        request
    }
    pub fn from_body_form_data(value: RequestEntityData) -> Self {
        let data_body = value.body.form_data.clone();
        let mut request = FinalizedRequest::from(value);
        request.body = FinalizedRequestBody::FormData(data_body);
        request
    }
    /// Converting from WS data repr to Request Data repr.
    /// for Body takes '0' index from messages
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
}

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

#[derive(Clone, Debug)]
pub enum FinalizedRequestBody {
    // Raw data used for WS message storing
    Raw(String),
    Json(String),
    Xml(String),
    Html(String),
    FormData(Vec<(String, String)>),
}

impl FinalizedRequestBody {
    pub fn as_raw(&self) -> String {
        if let Self::Raw(text) = self {
            text.clone()
        } else {
            "".to_string()
        }
    }
}
