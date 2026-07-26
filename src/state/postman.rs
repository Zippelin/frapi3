//! Importing a Postman collection (v2.x export) into our own client tree.
//!
//! Postman's format is a superset of what we model, so this is deliberately
//! lossy: we keep folders, requests, method, URL, headers, basic/bearer auth and
//! the request body, and silently drop everything else (tests, pre-request
//! scripts, examples, cookies, variables, …). The parser is tolerant — unknown
//! fields are ignored and the shape-shifting fields (a URL that is a string or an
//! object, a request that is a bare URL, a header list that is a string) fall
//! back gracefully rather than failing the whole import.
//!
//! The result is a `Vec<PersistedEntity>`, the same representation an app-native
//! import produces, so it feeds straight into the existing merge-strategy flow.

use serde::Deserialize;

use crate::state::{
    client::{
        FolderEntityData,
        request::{Authentication, Method, RequestBody, RequestEntityData},
    },
    persistence::PersistedEntity,
};

/// Read a Postman collection file and convert it to our client entities.
pub fn import_collection(path: &std::path::Path) -> Result<Vec<PersistedEntity>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let collection: Collection = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(to_entities(&collection.item))
}

// --- Postman schema (only the parts we map; everything else is ignored) -------

#[derive(Debug, Deserialize)]
struct Collection {
    #[serde(default)]
    item: Vec<Item>,
}

/// One collection entry: a folder when it has an `item` list, a request when it
/// has a `request` object. (Postman allows both keys, but never uses them
/// together; we treat a folder marker as taking precedence.)
#[derive(Debug, Deserialize)]
struct Item {
    #[serde(default)]
    name: String,
    /// Present (even if empty) on folders.
    item: Option<Vec<Item>>,
    request: Option<Request>,
}

/// A request is usually an object, but a v1-style entry can be a bare URL string.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Request {
    Full(Box<RequestObj>),
    Bare(String),
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RequestObj {
    method: String,
    header: HeaderField,
    url: Url,
    auth: Option<Auth>,
    body: Option<Body>,
}

/// The `header` field is normally an array, but can be a string (or absent).
/// Anything that isn't the array shape is ignored.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum HeaderField {
    List(Vec<HeaderItem>),
    // Any other shape (a string, absent, …) is accepted and ignored.
    Other(#[allow(dead_code)] serde::de::IgnoredAny),
}

impl Default for HeaderField {
    fn default() -> Self {
        HeaderField::Other(serde::de::IgnoredAny)
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct HeaderItem {
    key: String,
    value: String,
    disabled: bool,
}

/// The `url` field is an object (`{ "raw": "..." }`) in v2.1 but can be a plain
/// string in older exports.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Url {
    Obj {
        #[serde(default)]
        raw: String,
    },
    Str(String),
    // Any other shape (absent, null, …) is accepted and treated as no URL.
    Other(#[allow(dead_code)] serde::de::IgnoredAny),
}

impl Default for Url {
    fn default() -> Self {
        Url::Other(serde::de::IgnoredAny)
    }
}

impl Url {
    fn raw(&self) -> String {
        match self {
            Url::Obj { raw } => raw.clone(),
            Url::Str(s) => s.clone(),
            Url::Other(_) => String::new(),
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Auth {
    #[serde(rename = "type")]
    auth_type: String,
    bearer: Vec<KeyValue>,
    basic: Vec<KeyValue>,
}

/// Postman's `{ "key": ..., "value": ... }` pairs used inside `auth`.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct KeyValue {
    key: String,
    value: String,
}

impl Auth {
    /// Look up an auth parameter (`token`, `username`, `password`, …) by key.
    fn param<'a>(list: &'a [KeyValue], key: &str) -> &'a str {
        list.iter()
            .find(|kv| kv.key == key)
            .map(|kv| kv.value.as_str())
            .unwrap_or_default()
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Body {
    mode: String,
    raw: String,
    urlencoded: Vec<BodyField>,
    formdata: Vec<BodyField>,
    graphql: Option<GraphQl>,
    options: Option<BodyOptions>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct BodyField {
    key: String,
    value: String,
    disabled: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct GraphQl {
    query: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct BodyOptions {
    raw: Option<RawOptions>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawOptions {
    /// `"json"`, `"xml"`, `"html"`, `"text"`, … — the raw body's language.
    language: String,
}

// --- Conversion ---------------------------------------------------------------

/// Convert a list of Postman items into client entities, recursing into folders.
fn to_entities(items: &[Item]) -> Vec<PersistedEntity> {
    let mut out = Vec::new();
    for item in items {
        if let Some(children) = &item.item {
            // Folder: keep its name and recurse.
            out.push(PersistedEntity::Folder {
                data: FolderEntityData::new(&item.name, ""),
                children: to_entities(children),
            });
        } else if let Some(request) = &item.request {
            out.push(PersistedEntity::Request(to_request(&item.name, request)));
        }
        // Items that are neither (rare/malformed) are dropped.
    }
    out
}

/// Build one request entity from a Postman request.
fn to_request(name: &str, request: &Request) -> RequestEntityData {
    let mut data = RequestEntityData {
        name: name.to_string(),
        ..Default::default()
    };

    match request {
        Request::Bare(url) => data.url = url.clone(),
        Request::Full(req) => {
            data.url = req.url.raw();
            data.method = Method::from_label(&req.method);
            data.headers = to_headers(&req.header);
            data.authentication = to_auth(req.auth.as_ref());
            data.body = to_body(req.body.as_ref());
        }
    }
    data
}

/// Map Postman headers to our `(enabled, key, value)` rows (a disabled header
/// becomes an unchecked row rather than being dropped).
fn to_headers(field: &HeaderField) -> Vec<(bool, String, String)> {
    match field {
        HeaderField::List(items) => items
            .iter()
            .map(|h| (!h.disabled, h.key.clone(), h.value.clone()))
            .collect(),
        HeaderField::Other(_) => Vec::new(),
    }
}

/// Map Postman auth to ours. Only basic and bearer are modeled; anything else
/// (apikey, oauth2, …) imports as no auth.
fn to_auth(auth: Option<&Auth>) -> Authentication {
    let Some(auth) = auth else {
        return Authentication::None;
    };
    match auth.auth_type.as_str() {
        "bearer" => Authentication::Bearer(Auth::param(&auth.bearer, "token").to_string()),
        "basic" => Authentication::Basic {
            login: Auth::param(&auth.basic, "username").to_string(),
            password: Auth::param(&auth.basic, "password").to_string(),
        },
        _ => Authentication::None,
    }
}

/// Map a Postman body into our per-format body. The `raw` mode is routed to the
/// matching format field (JSON/XML/HTML, else the plain raw tab) using the body
/// options' declared language; url-encoded and form-data both fill the form
/// rows; graphql keeps its query text in the raw tab.
fn to_body(body: Option<&Body>) -> RequestBody {
    let mut out = RequestBody::default();
    let Some(body) = body else {
        return out;
    };

    match body.mode.as_str() {
        "raw" => {
            let language = body
                .options
                .as_ref()
                .and_then(|o| o.raw.as_ref())
                .map(|r| r.language.as_str())
                .unwrap_or("");
            match language {
                "json" => out.json = body.raw.clone(),
                "xml" => out.xml = body.raw.clone(),
                "html" => out.html = body.raw.clone(),
                _ => out.raw = body.raw.clone(),
            }
        }
        "urlencoded" => out.form_data = to_form(&body.urlencoded),
        "formdata" => out.form_data = to_form(&body.formdata),
        "graphql" => {
            if let Some(graphql) = &body.graphql {
                out.raw = graphql.query.clone();
            }
        }
        _ => {}
    }
    out
}

/// Collect enabled form fields into our `(key, value)` pairs.
fn to_form(fields: &[BodyField]) -> Vec<(String, String)> {
    fields
        .iter()
        .filter(|f| !f.disabled)
        .map(|f| (f.key.clone(), f.value.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Vec<PersistedEntity> {
        let collection: Collection = serde_json::from_str(json).unwrap();
        to_entities(&collection.item)
    }

    #[test]
    fn maps_folders_requests_and_fields() {
        let json = r#"{
            "info": { "name": "Demo", "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json" },
            "item": [
                {
                    "name": "Folder A",
                    "item": [
                        {
                            "name": "Get user",
                            "request": {
                                "method": "GET",
                                "header": [
                                    { "key": "Accept", "value": "application/json" },
                                    { "key": "X-Debug", "value": "1", "disabled": true }
                                ],
                                "url": { "raw": "https://api.example.com/users/1" },
                                "auth": { "type": "bearer", "bearer": [ { "key": "token", "value": "abc" } ] }
                            }
                        }
                    ]
                },
                {
                    "name": "Create user",
                    "request": {
                        "method": "POST",
                        "url": "https://api.example.com/users",
                        "body": {
                            "mode": "raw",
                            "raw": "{\"n\":1}",
                            "options": { "raw": { "language": "json" } }
                        }
                    }
                }
            ]
        }"#;

        let entities = parse(json);
        assert_eq!(entities.len(), 2);

        // Folder with one request inside.
        let PersistedEntity::Folder { data, children } = &entities[0] else {
            panic!("expected folder");
        };
        assert_eq!(data.name, "Folder A");
        assert_eq!(children.len(), 1);
        let PersistedEntity::Request(req) = &children[0] else {
            panic!("expected request");
        };
        assert_eq!(req.method, Method::Get);
        assert_eq!(req.url, "https://api.example.com/users/1");
        // Disabled header kept, but unchecked.
        assert_eq!(
            req.headers,
            vec![
                (true, "Accept".into(), "application/json".into()),
                (false, "X-Debug".into(), "1".into()),
            ]
        );
        assert_eq!(req.authentication, Authentication::Bearer("abc".into()));

        // Sibling request with a string URL and a JSON raw body.
        let PersistedEntity::Request(req) = &entities[1] else {
            panic!("expected request");
        };
        assert_eq!(req.method, Method::Post);
        assert_eq!(req.url, "https://api.example.com/users");
        assert_eq!(req.body.json, "{\"n\":1}");
        assert!(req.body.raw.is_empty());
    }

    #[test]
    fn tolerates_bare_and_odd_shapes() {
        // A bare-string request, a string URL, a string header field, basic auth,
        // and url-encoded form data.
        let json = r#"{
            "item": [
                { "name": "Bare", "request": "https://example.com/ping" },
                {
                    "name": "Odd",
                    "request": {
                        "method": "PROPFIND",
                        "header": "",
                        "url": "https://example.com/form",
                        "auth": { "type": "basic", "basic": [
                            { "key": "username", "value": "u" },
                            { "key": "password", "value": "p" }
                        ] },
                        "body": {
                            "mode": "urlencoded",
                            "urlencoded": [
                                { "key": "a", "value": "1" },
                                { "key": "b", "value": "2", "disabled": true }
                            ]
                        }
                    }
                }
            ]
        }"#;

        let entities = parse(json);
        assert_eq!(entities.len(), 2);

        let PersistedEntity::Request(bare) = &entities[0] else {
            panic!("expected request");
        };
        assert_eq!(bare.url, "https://example.com/ping");
        assert_eq!(bare.method, Method::Get); // default for a bare request

        let PersistedEntity::Request(odd) = &entities[1] else {
            panic!("expected request");
        };
        assert_eq!(odd.method, Method::Custom("PROPFIND".into()));
        assert_eq!(odd.url, "https://example.com/form");
        assert!(odd.headers.is_empty()); // string header ignored
        assert_eq!(
            odd.authentication,
            Authentication::Basic {
                login: "u".into(),
                password: "p".into()
            }
        );
        // Only the enabled url-encoded field survives.
        assert_eq!(odd.body.form_data, vec![("a".into(), "1".into())]);
    }

    #[test]
    fn empty_collection_is_empty() {
        assert!(parse(r#"{ "item": [] }"#).is_empty());
        assert!(parse(r#"{}"#).is_empty());
    }
}
