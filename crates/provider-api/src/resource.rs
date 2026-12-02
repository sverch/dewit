use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(transparent)]
pub struct ResourceID(pub serde_json::Value);

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(transparent)]
pub struct ResourceSpec(pub serde_json::Value);

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(transparent)]
pub struct ResourceState(pub serde_json::Value);

#[derive(Serialize, Deserialize, Clone, Debug)]
pub(crate) struct ResourceSchema {
    pub id: serde_json::Value,
    pub spec: serde_json::Value,
    pub state: serde_json::Value,
}
