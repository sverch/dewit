use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Hash, Eq, PartialEq, JsonSchema)]
pub struct ResourceID {
    pub name: String,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub namespace: Option<String>,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct Reference {
    pub resource_id: ResourceID,
    pub field: String,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub enum ReferenceOr {
    #[serde(rename = "$reference")]
    Reference(Reference),

    #[serde(rename = "$literal")]
    Literal(serde_json::Value),

    #[serde(rename = "$list")]
    List(Vec<ReferenceOr>),

    #[serde(rename = "$map")]
    Map(BTreeMap<String, ReferenceOr>),
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct Resource {
    pub resource_id: ResourceID,
    pub fields: BTreeMap<String, ReferenceOr>,
}

#[derive(Deserialize, Serialize, JsonSchema)]
pub struct Resources {
    pub resources: Vec<Resource>,
}
