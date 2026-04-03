use crate::state::client::request::{Authentication, Method, RequestEntityData};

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
        }
    }
}

#[derive(Clone, Debug)]
pub enum FinalizedRequestBody {
    Raw(String),
    Json(String),
    Xml(String),
    Html(String),
    FormData(Vec<(String, String)>),
}
