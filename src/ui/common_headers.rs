//! Well-known HTTP header names and their common values, offered as click/type
//! suggestions in the header tables (request headers and server response
//! headers). Shared so both tables suggest the same set.

/// Common header names for the key-cell dropdown.
const KEYS: &[&str] = &[
    "Content-Type",
    "Cache-Control",
    "Content-Length",
    "Content-Encoding",
    "Content-Disposition",
    "Set-Cookie",
    "Authorization",
    "Accept",
    "Accept-Encoding",
    "User-Agent",
    "Access-Control-Allow-Origin",
    "Access-Control-Allow-Methods",
    "Access-Control-Allow-Headers",
    "ETag",
    "Last-Modified",
    "Location",
    "Server",
    "Date",
    "Vary",
    "Connection",
    "Retry-After",
    "WWW-Authenticate",
    "X-Content-Type-Options",
    "X-Frame-Options",
];

/// The common header names, owned for the suggestion widget.
pub fn keys() -> Vec<String> {
    KEYS.iter().map(|k| (*k).to_string()).collect()
}

/// Common values for `key` (empty when none are well-known), owned for the
/// suggestion widget.
pub fn values(key: &str) -> Vec<String> {
    let values: &[&str] = match key.to_ascii_lowercase().as_str() {
        "content-type" => &[
            "application/json",
            "text/html; charset=utf-8",
            "text/plain; charset=utf-8",
            "application/xml",
            "application/octet-stream",
            "text/css",
            "application/javascript",
            "multipart/form-data",
        ],
        "cache-control" => &[
            "no-cache",
            "no-store",
            "max-age=3600",
            "public, max-age=31536000",
            "private",
            "must-revalidate",
        ],
        "content-encoding" => &["gzip", "br", "deflate", "identity"],
        "accept" => &["application/json", "*/*", "text/html"],
        "accept-encoding" => &["gzip, deflate, br", "identity"],
        "authorization" => &["Bearer ", "Basic "],
        "connection" => &["keep-alive", "close"],
        "access-control-allow-origin" => &["*"],
        "access-control-allow-methods" => &["GET, POST, PUT, PATCH, DELETE, OPTIONS"],
        "access-control-allow-headers" => &["Content-Type, Authorization"],
        "vary" => &["Accept-Encoding", "Origin", "Accept"],
        "x-content-type-options" => &["nosniff"],
        "x-frame-options" => &["DENY", "SAMEORIGIN"],
        "content-disposition" => &["inline", "attachment"],
        "www-authenticate" => &["Bearer", "Basic"],
        _ => &[],
    };
    values.iter().map(|v| (*v).to_string()).collect()
}
