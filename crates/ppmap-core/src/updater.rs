use anyhow::Result;
use serde::Deserialize;
use std::time::Duration;

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/WeskNissenFOX/petitplanet-resource-map/releases/latest";

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: String,
    pub name: String,
    pub notes: String,
    pub html_url: String,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: Option<String>,
}

pub fn parse_semver_tuple(v: &str) -> (u64, u64, u64, u64) {
    let trimmed = v.trim().trim_start_matches(['v', 'V']);
    let mut parts = trimmed
        .split(['.', '-', '+'])
        .filter_map(|p| p.parse::<u64>().ok());
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

pub fn is_newer(remote: &str, current: &str) -> bool {
    parse_semver_tuple(remote) > parse_semver_tuple(current)
}

pub async fn check_latest_release(current_version: &str) -> Result<Option<ReleaseInfo>> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent("PPMap/1.1.2")
        .build()?;
    let rel: GitHubRelease = client
        .get(LATEST_RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    if !is_newer(&rel.tag_name, current_version) {
        return Ok(None);
    }
    Ok(Some(ReleaseInfo {
        version: rel.tag_name.clone(),
        name: rel.name.unwrap_or(rel.tag_name),
        notes: rel.body.unwrap_or_default(),
        html_url: rel.html_url.unwrap_or_else(|| {
            "https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest".to_string()
        }),
    }))
}
