use crate::state::client::request::RequestEntityData;

#[derive(Clone, Debug)]
pub struct ResponseEntityData {
    start_time: String,
    end_time: String,
    time_delta: i64,
    text: String,
    code: u32,
    headers: Vec<(String, String)>,
    request: RequestEntityData,
    section: ResponseSection,
}

impl ResponseEntityData {
    pub fn new(
        start_time: String,
        end_time: String,
        time_delta: i64,
        text: String,
        code: u32,
        headers: Vec<(String, String)>,
        request: RequestEntityData,
    ) -> Self {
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
    pub fn request(&self) -> &RequestEntityData {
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
