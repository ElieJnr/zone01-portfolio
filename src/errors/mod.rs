use serde_derive::Deserialize;

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct ErrPath {
    pub not_found: String,
    pub bad_request: String,
    pub forbidden: String,
    pub not_allowed: String,
    pub too_large: String,
    pub internal_server_error: String,
}
