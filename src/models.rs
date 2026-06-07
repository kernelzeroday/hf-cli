use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    #[serde(rename = "_id", default)]
    pub oid: String,
    pub id: String,
    #[serde(default)]
    pub likes: u64,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub private: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub pipeline_tag: Option<String>,
    #[serde(default)]
    pub library_name: Option<String>,
    #[serde(rename = "createdAt", default)]
    pub created_at: Option<String>,
    #[serde(rename = "lastModified", default)]
    pub last_modified: Option<String>,
    #[serde(rename = "modelId", default)]
    pub model_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub sha: Option<String>,
    #[serde(default)]
    pub likes: u64,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub private: bool,
    #[serde(default)]
    pub gated: Option<serde_json::Value>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub pipeline_tag: Option<String>,
    #[serde(default)]
    pub library_name: Option<String>,
    #[serde(rename = "createdAt", default)]
    pub created_at: Option<String>,
    #[serde(rename = "lastModified", default)]
    pub last_modified: Option<String>,
    #[serde(default)]
    pub siblings: Vec<Sibling>,
    #[serde(default)]
    pub safetensors: Option<SafetensorsInfo>,
    #[serde(rename = "cardData", default)]
    pub card_data: Option<CardData>,
    #[serde(rename = "usedStorage", default)]
    pub used_storage: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sibling {
    pub rfilename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetensorsInfo {
    #[serde(default)]
    pub parameters: Option<serde_json::Value>,
    #[serde(default)]
    pub total: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardData {
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub language: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendingEntry {
    #[serde(rename = "repoData")]
    pub repo_data: TrendingRepoData,
    #[serde(rename = "repoType")]
    pub repo_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendingRepoData {
    pub id: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub downloads: u64,
    #[serde(default)]
    pub likes: u64,
    #[serde(default)]
    pub pipeline_tag: Option<String>,
    #[serde(default)]
    pub private: bool,
    #[serde(rename = "lastModified", default)]
    pub last_modified: Option<String>,
    #[serde(rename = "numParameters", default)]
    pub num_parameters: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct TrendingResponse {
    #[serde(rename = "recentlyTrending")]
    pub recently_trending: Vec<TrendingEntry>,
}

#[derive(Debug, Deserialize)]
pub struct ApiError {
    pub error: String,
}
