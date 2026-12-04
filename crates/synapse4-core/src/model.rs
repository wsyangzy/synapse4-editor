use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RawProfileEntry {
    pub name: String,
    pub payload: String,
    pub hash: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RawSynapse4File {
    pub product_id: u64,
    #[serde(default)]
    pub device_name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub profiles: Vec<RawProfileEntry>,
    #[serde(default)]
    pub macros: Value,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DecodedProfile {
    pub name: String,
    pub original_hash: String,
    pub computed_hash: String,
    pub hash_valid: bool,
    pub data: Value,
    #[serde(default)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DecodedDocument {
    pub product_id: u64,
    pub device_name: String,
    pub category: String,
    pub profiles: Vec<DecodedProfile>,
    pub macros: Value,
    #[serde(default)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct CurvePoint {
    pub x: f64,
    pub y: f64,
}
