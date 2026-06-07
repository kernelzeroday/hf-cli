use anyhow::{Context, Result, bail};
use reqwest::Client;

use crate::models::*;

const BASE_URL: &str = "https://huggingface.co";

pub struct HfClient {
    http: Client,
}

impl HfClient {
    pub fn new() -> Result<Self> {
        let http = Client::builder()
            .user_agent("hf-cli/0.1")
            .build()
            .context("failed to create HTTP client")?;
        Ok(Self { http })
    }

    pub async fn search(
        &self,
        query: Option<&str>,
        pipeline: Option<&str>,
        library: Option<&str>,
        sort: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Model>> {
        let mut url = format!("{BASE_URL}/api/models?limit={limit}&direction=-1");

        if let Some(q) = query {
            if !q.is_empty() {
                url.push_str(&format!("&search={}", urlencoding(q)));
            }
        }
        if let Some(p) = pipeline {
            url.push_str(&format!("&pipeline_tag={}", urlencoding(p)));
        }
        if let Some(l) = library {
            url.push_str(&format!("&library={}", urlencoding(l)));
        }
        let sort_field = sort.unwrap_or("downloads");
        url.push_str(&format!("&sort={sort_field}"));

        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .context("failed to fetch search results")?;

        if !resp.status().is_success() {
            let body = resp.text().await.unwrap_or_default();
            if let Ok(api_err) = serde_json::from_str::<ApiError>(&body) {
                bail!("{}", api_err.error);
            }
            bail!("search request failed: {body}");
        }

        let models: Vec<Model> = resp
            .json()
            .await
            .context("failed to parse search results")?;

        Ok(models)
    }

    pub async fn model_info(&self, id: &str) -> Result<ModelInfo> {
        let url = format!("{BASE_URL}/api/models/{id}");
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .context("failed to fetch model info")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if let Ok(api_err) = serde_json::from_str::<ApiError>(&body) {
                bail!("{}", api_err.error);
            }
            if status.as_u16() == 401 || status.as_u16() == 404 {
                bail!("model '{id}' not found (or is private/gated)");
            }
            bail!("request failed with status {status}");
        }

        let info: ModelInfo = resp
            .json()
            .await
            .context("failed to parse model info")?;

        Ok(info)
    }

    pub async fn trending(&self) -> Result<Vec<TrendingEntry>> {
        let url = format!("{BASE_URL}/api/trending");
        let resp: TrendingResponse = self
            .http
            .get(&url)
            .send()
            .await
            .context("failed to fetch trending models")?
            .json()
            .await
            .context("failed to parse trending response")?;

        Ok(resp
            .recently_trending
            .into_iter()
            .filter(|e| e.repo_type == "model")
            .collect())
    }
}

fn urlencoding(s: &str) -> String {
    s.replace(' ', "+")
        .replace('&', "%26")
        .replace('=', "%3D")
        .replace('#', "%23")
}
