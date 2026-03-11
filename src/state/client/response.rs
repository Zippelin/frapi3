use crate::state::client::request::RequestEntityData;

#[derive(Clone, Debug)]
pub struct ResponseEntityData {
    pub start_time: String,
    end_time: String,
    text: String,
    code: u32,
    headers: Vec<(String, String)>,
    request: RequestEntityData,
}

impl ResponseEntityData {
    pub fn new(
        start_time: String,
        end_time: String,
        text: String,
        code: u32,
        headers: Vec<(String, String)>,
        request: RequestEntityData,
    ) -> Self {
        Self {
            start_time,
            end_time,
            text,
            code,
            headers,
            request,
        }
    }
}
