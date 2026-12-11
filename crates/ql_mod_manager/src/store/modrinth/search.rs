use std::{collections::BTreeMap, sync::Arc};

use ql_core::IntoJsonError;
use serde::Deserialize;

use crate::store::{ModError, Query, QueryType};

pub async fn do_request(query: &Query, offset: usize) -> Result<Search, ModError> {
    const SEARCH_URL: &str = "https://api.modrinth.com/v2/search";

    let mut params = BTreeMap::from([
        ("index", query.sort.to_modrinth_index().to_owned()),
        ("limit", "100".to_owned()),
        ("offset", offset.to_string()),
    ]);
    if !query.name.is_empty() {
        params.insert("query", query.name.clone());
    }

    let mut filters = vec![
        vec![format!("project_type:{}", query.kind.to_modrinth_str())],
        vec![format!("versions:{}", query.version)],
    ];

    if let QueryType::Mods | QueryType::ModPacks = query.kind
        && !query.loader.is_vanilla()
    {
        filters.push(vec![format!(
            "categories:'{}'",
            query.loader.to_modrinth_str()
        )]);
    }
    if query.server_side && matches!(query.kind, QueryType::Mods | QueryType::ModPacks) {
        filters.push(vec![
            "server_side:required".to_owned(),
            "server_side:optional".to_owned(),
        ]);
    }
    if query.open_source {
        filters.push(vec!["open_source:true".to_owned()]);
    }
    if !query.categories.is_empty() {
        let iter = query
            .categories
            .iter()
            .map(|c| format!("categories:{}", c.slug));
        if query.categories_use_all {
            // Each element has their own vec![]
            filters.extend(iter.map(|n| vec![n]));
        } else {
            // All in single vec![] inside filters
            filters.push(iter.collect());
        }
    }

    let filters = serde_json::to_string(&filters).json_to()?;
    params.insert("facets", filters);

    // Shared API client with timeouts + User-Agent, bounded retries on
    // transient failures, and friendly errors. This used to be a bare
    // `ql_core::CLIENT` request with no timeout, no retry and no
    // User-Agent — one dropped connection (`UnexpectedEof`) failed the
    // whole store load with a raw hyper error.
    let text = super::fetch_text_with_retry(|| super::api_get(SEARCH_URL).query(&params)).await?;

    let json: Search = match serde_json::from_str(&text) {
        Ok(json) => json,
        Err(e) => {
            #[derive(Deserialize)]
            struct Error {
                error: String,
                description: String,
            }

            if let Ok(error) = serde_json::from_str::<Error>(&text) {
                return Err(ModError::ApiError {
                    error_id: error.error,
                    description: error.description,
                });
            }

            return Err(e).json(text).map_err(ModError::Json);
        }
    };

    Ok(json)
}

#[derive(Deserialize, Debug, Clone)]
pub struct Search {
    pub hits: Vec<Entry>,
    // pub offset: usize,
    pub limit: usize,
    #[serde(default)]
    pub total_hits: usize,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Entry {
    pub title: Arc<str>,
    pub project_id: Arc<str>,
    pub icon_url: Option<String>,
    pub description: String,
    pub downloads: usize,
    pub slug: String,
    pub project_type: String,
    // pub author: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub display_categories: Vec<String>,
    // pub versions: Vec<String>,
    // pub follows: usize,
    // pub date_created: String,
    // pub date_modified: String,
    // pub latest_version: String,
    // pub license: String,
    // pub client_side: String,
    // pub server_side: String,
    // pub featured_gallery: Option<String>,
    // pub color: Option<usize>,
    // pub thread_id: Option<String>,
    // pub monetization_status: Option<String>,
    #[serde(default)]
    pub gallery: Vec<String>, // URLs
}
