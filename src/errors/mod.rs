use serde_derive::Deserialize;

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
pub struct ErrPath {
    pub error: String,
}
