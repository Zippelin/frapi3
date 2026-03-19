use std::fmt::Display;

#[derive(Clone, Debug)]
pub struct RequestEntityData {
    pub name: String,
    pub url: String,
    pub method: Method,
    pub authentication: Authentication,
    pub headers: Vec<(bool, String, String)>,
    pub body: RequestBody,
    /// Temp field, not for storing
    pub headers_new_line: (String, String),
}

impl Default for RequestEntityData {
    fn default() -> Self {
        Self {
            name: "New Request".into(),
            url: Default::default(),
            method: Default::default(),
            authentication: Default::default(),
            headers: Default::default(),
            body: Default::default(),
            headers_new_line: Default::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Method {
    #[default]
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Method::Get => write!(f, "Get"),
            Method::Post => write!(f, "Post"),
            Method::Put => write!(f, "Put"),
            Method::Patch => write!(f, "Patch"),
            Method::Delete => write!(f, "Delete"),
        }
    }
}

impl Into<reqwest::Method> for Method {
    fn into(self) -> reqwest::Method {
        match self {
            Method::Get => reqwest::Method::GET,
            Method::Post => reqwest::Method::POST,
            Method::Put => reqwest::Method::PUT,
            Method::Patch => reqwest::Method::PATCH,
            Method::Delete => reqwest::Method::DELETE,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Authentication {
    #[default]
    None,
    Bearer(String),
    Basic {
        login: String,
        password: String,
    },
}

impl Authentication {
    pub fn none() -> Self {
        Self::None
    }

    pub fn default_bearer() -> Self {
        Self::Bearer("".into())
    }

    pub fn default_basic() -> Self {
        Self::Basic {
            login: "".into(),
            password: "".into(),
        }
    }
}

impl Display for Authentication {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            Authentication::None => write!(f, "None"),
            Authentication::Bearer(_) => write!(f, "Bearer"),
            Authentication::Basic {
                login: _,
                password: _,
            } => write!(f, "Basic"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct RequestBody {
    pub raw: String,
    pub json: String,
    pub xml: String,
    pub html: String,
    pub form_data: Vec<(String, String)>,
    /// Temp value for new data in FormData
    pub form_data_new_value: (String, String),
}

impl RequestBody {
    pub fn new(
        raw: String,
        json: String,
        xml: String,
        form_data: Vec<(String, String)>,
        html: String,
    ) -> Self {
        Self {
            raw,
            json,
            xml,
            html,
            form_data,
            form_data_new_value: ("".into(), "".into()),
        }
    }
}

impl Default for RequestBody {
    fn default() -> Self {
        Self {
            raw: Default::default(),
            json: Default::default(),
            html: Default::default(),
            xml: Default::default(),
            form_data: Default::default(),
            form_data_new_value: ("".into(), "".into()),
        }
    }
}
