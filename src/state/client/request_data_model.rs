use std::fmt::Display;

#[derive(Clone, Debug)]
pub struct RequestEntityData {
    pub name: String,
    pub url: String,
    pub method: Method,
    pub authentication: Authentication,
    pub headers: Vec<(String, String)>,
    pub headers_new_line: (String, String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Method {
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

#[derive(Clone, Debug, PartialEq)]
pub enum Authentication {
    None,
    Bearer(String),
    Basic { login: String, password: String },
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
