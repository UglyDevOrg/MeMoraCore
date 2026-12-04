use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphNodeDto {
    pub id: i32,
    pub kind: String,
    pub title: String,
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub degree: u32,
    #[serde(default)]
    pub cluster: bool,
    #[serde(default)]
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphLinkDto {
    pub id: String,
    pub source: i32,
    pub target: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryGraphDto {
    pub nodes: Vec<GraphNodeDto>,
    pub links: Vec<GraphLinkDto>,
    pub world: f32,
    pub mode: String,
    pub total: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphQuery {
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default)]
    pub kinds: Option<Vec<String>>,
    #[serde(default)]
    pub limit: Option<u32>,
    #[serde(default)]
    pub focus_kind: Option<String>,
    #[serde(default)]
    pub focus_id: Option<i32>,
    #[serde(default)]
    pub depth: Option<u32>,
    #[serde(default)]
    pub pool: Option<u32>,
}

fn default_mode() -> String {
    "overview".into()
}
