//! Direct KLIPY delivery. A shared message contains the provider's original
//! GIF URL. No upload, proxy, disk cache or Matrix identifier is involved.
use super::{Item, Preview, Source, transfer};
use matrix_service::auth::Outcome;
use reqwest::{Client, StatusCode, Url, header::CONTENT_TYPE, redirect::Policy};
use serde_json::Value;
use std::{path::PathBuf, sync::Arc, time::Duration};
mod config;

const BASE: &str = "https://api.klipy.com/api/v1/";
const CDN: &str = "https://static.klipy.com/";
const SEARCH_LIMIT: usize = 1024 * 1024;
const IMAGE_LIMIT: usize = 8 * 1024 * 1024;
const STILL_LIMIT: usize = 512 * 1024;
const REQUEST_FAILED: &str = "Could not reach KLIPY. Check your connection and try again.";
const RATE_LIMITED: &str = "KLIPY’s request limit was reached. Try again later.";
const INVALID: &str = "KLIPY returned an unexpected response. Try a different search.";
const TOO_LARGE: &str = "This GIF exceeds the preview limit.";
pub const MISSING: &str = "Set RUSSY_CROSS in your .env file to search KLIPY.";
pub const REJECTED: &str =
    "KLIPY declined this key. Check RUSSY_CROSS or choose another .env file.";

#[derive(Clone, PartialEq, Eq)]
pub struct Link(String);
impl Link {
    // Never treat arbitrary text, redirected hosts or Matrix content URIs
    // as media to retrieve via the public provider.
    pub fn parse(value: &str) -> Option<Self> {
        trusted(value, ".gif").then(|| Self(value.to_owned()))
    }
    pub fn url(&self) -> &str {
        &self.0
    }
    pub async fn poster(&self) -> Outcome<Preview> {
        self.fetch_preview(&client()?, false).await
    }
    pub async fn play(&self) -> Outcome<Preview> {
        self.fetch_preview(&client()?, true).await
    }
    async fn fetch_preview(&self, client: &Client, full: bool) -> Outcome<Preview> {
        let bytes = fetch(client, &self.0, "image/gif", IMAGE_LIMIT).await?;
        let preview = transfer::prepare(Arc::new(bytes), full).await?;
        if !preview.gif {
            return Err(INVALID);
        }
        Ok(preview)
    }
}

fn trusted(value: &str, extension: &str) -> bool {
    if value.len() > 4096
        || !value.starts_with(CDN)
        || value.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }
    Url::parse(value).is_ok_and(|url| {
        url.host_str() == Some("static.klipy.com")
            && url.as_str() == value
            && url.path().to_ascii_lowercase().ends_with(extension)
    })
}

pub(super) struct Asset {
    client: Client,
    still: Option<String>,
    small: Option<Link>,
    pub(super) link: Option<Link>,
}
impl Asset {
    pub(super) async fn animated(&self) -> Outcome<Preview> {
        self.small
            .as_ref()
            .or(self.link.as_ref())
            .ok_or(INVALID)?
            .fetch_preview(&self.client, true)
            .await
    }
    pub(super) async fn poster(&self) -> Outcome<Preview> {
        let bytes = if let Some(still) = &self.still {
            fetch(&self.client, still, "image/jpeg", STILL_LIMIT).await?
        } else {
            fetch(
                &self.client,
                self.small
                    .as_ref()
                    .or(self.link.as_ref())
                    .ok_or(INVALID)?
                    .url(),
                "image/gif",
                IMAGE_LIMIT,
            )
            .await?
        };
        transfer::prepare(Arc::new(bytes), false).await
    }
}

fn client() -> Outcome<Client> {
    Client::builder()
        .https_only(true)
        .referer(false)
        .user_agent(concat!("Russy/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(6))
        .timeout(Duration::from_secs(16))
        .redirect(Policy::none())
        .build()
        .map_err(|_| REQUEST_FAILED)
}

async fn fetch(client: &Client, url: &str, mime: &str, limit: usize) -> Outcome<Vec<u8>> {
    // API keys are in the path. Never propagate reqwest's URL-bearing errors.
    let mut response = client.get(url).send().await.map_err(|_| REQUEST_FAILED)?;
    match response.status() {
        StatusCode::OK => {}
        StatusCode::TOO_MANY_REQUESTS => return Err(RATE_LIMITED),
        StatusCode::FORBIDDEN | StatusCode::UNAUTHORIZED if mime == "application/json" => {
            return Err(REJECTED);
        }
        _ => return Err(REQUEST_FAILED),
    }
    let content = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|x| x.to_str().ok())
        .and_then(|s| s.split(';').next());
    if !content.is_some_and(|value| value.trim().eq_ignore_ascii_case(mime)) {
        return Err(INVALID);
    }
    if response.content_length().is_some_and(|n| n > limit as u64) {
        return Err(TOO_LARGE);
    }
    let mut body = Vec::new();
    while let Some(part) = response.chunk().await.map_err(|_| REQUEST_FAILED)? {
        if part.len() > limit - body.len() {
            return Err(TOO_LARGE);
        }
        body.extend_from_slice(&part);
    }
    Ok(body)
}

fn trending_endpoint(key: &str, page: usize) -> Outcome<Url> {
    let mut url = Url::parse(BASE).map_err(|_| INVALID)?;
    url.path_segments_mut()
        .map_err(|_| INVALID)?
        .pop_if_empty()
        .extend([key, "gifs", "trending"]);
    url.query_pairs_mut().extend_pairs([
        ("page", page.to_string().as_str()),
        ("per_page", "12"),
        ("content_filter", "high"),
        ("format_filter", "gif,jpg"),
    ]);
    Ok(url)
}

fn endpoint(term: &str, key: &str, page: usize) -> Outcome<Url> {
    let term = term.trim();
    if term.is_empty() || term.chars().count() > 80 || term.chars().any(char::is_control) {
        return Err("Search with 1 to 80 characters.");
    }
    let mut url = Url::parse(BASE).map_err(|_| INVALID)?;
    url.path_segments_mut()
        .map_err(|_| INVALID)?
        .pop_if_empty()
        .extend([key, "gifs", "search"]);
    url.query_pairs_mut().extend_pairs([
        ("page", page.to_string().as_str()),
        ("per_page", "12"),
        ("q", term),
        ("content_filter", "high"),
        ("format_filter", "gif,jpg"),
    ]);
    Ok(url)
}

#[derive(Clone)]
pub struct Results {
    pub(super) items: Vec<Item>,
    pub(super) more: bool,
}

pub(super) async fn search(term: String, page: usize, path: Option<PathBuf>) -> Outcome<Results> {
    let key = tokio::task::spawn_blocking(move || config::key(path))
        .await
        .map_err(|_| MISSING)??;
    let url = if term.trim().is_empty() {
        trending_endpoint(&key, page)?
    } else {
        endpoint(&term, &key, page)?
    };
    let client = client()?;
    let bytes = fetch(&client, url.as_str(), "application/json", SEARCH_LIMIT).await?;
    let data: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    // A response must never reflect the application credential into chat.
    if bytes.windows(key.len()).any(|v| v == key.as_bytes()) {
        return Err(INVALID);
    }
    results(&client, &data)
}

fn results(client: &Client, data: &Value) -> Outcome<Results> {
    if data["result"] != true {
        return Err(INVALID);
    }
    let page = &data["data"];
    let rows = page["data"].as_array().ok_or(INVALID)?;
    if rows.len() > 12 {
        return Err(INVALID);
    }
    // Preserve the provider's order. Unavailable entries keep their slot.
    let items = rows
        .iter()
        .map(|row| {
            let title = row["title"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("KLIPY GIF");
            let variants = &row["file"];
            let still = ["sm", "xs", "md"].iter().find_map(|&size| {
                let jpg = &variants[size]["jpg"];
                let raw = jpg["url"].as_str()?;
                (jpg["size"].as_u64()? <= STILL_LIMIT as u64 && trusted(raw, ".jpg"))
                    .then(|| raw.to_owned())
            });
            let select = |size: &str| {
                let gif = &variants[size]["gif"];
                if gif["size"].as_u64()? > IMAGE_LIMIT as u64 {
                    return None;
                }
                Link::parse(gif["url"].as_str()?)
            };
            let link = ["hd", "md", "sm", "xs"].into_iter().find_map(select);
            let small = ["sm", "xs"].into_iter().find_map(select);
            Item {
                title: title
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(160)
                    .collect(),
                source: Source::Online(Arc::new(Asset {
                    client: client.clone(),
                    still,
                    small,
                    link,
                })),
            }
        })
        .collect();
    Ok(Results {
        items,
        more: page["has_next"] == true && !rows.is_empty(),
    })
}

#[cfg(test)]
mod tests;
