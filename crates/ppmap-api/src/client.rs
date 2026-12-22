use crate::index::MiracleIndex;
use crate::models::{ExportBundle, IconEntry};
use anyhow::{Context, Result};
use reqwest::StatusCode;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use tracing::warn;

const BASE_URL: &str = "https://api.miracleparade.com/v1";
const EXPORT_TTL: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataSource {
    Live,
    Cache,
    StaleCache,
}

pub struct MiracleClient {
    http: reqwest::Client,
    cache_dir: PathBuf,
}

impl MiracleClient {
    pub fn new(cache_dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&cache_dir)?;
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("PPMap/1.1.1 (MiracleParade API client)")
            .build()?;
        Ok(Self { http, cache_dir })
    }

    fn export_cache_path(&self) -> PathBuf {
        self.cache_dir.join("miracle_export.json")
    }

    fn icons_cache_path(&self) -> PathBuf {
        self.cache_dir.join("miracle_icons.json")
    }

    fn is_fresh(path: &PathBuf) -> bool {
        let Ok(meta) = fs::metadata(path) else {
            return false;
        };
        let Ok(modified) = meta.modified() else {
            return false;
        };
        SystemTime::now()
            .duration_since(modified)
            .map(|age| age < EXPORT_TTL)
            .unwrap_or(false)
    }

    async fn get_bytes_with_retry(&self, url: &str) -> Result<Vec<u8>> {
        let mut backoff = Duration::from_secs(2);
        for attempt in 0..3 {
            let resp = self.http.get(url).send().await?;
            if resp.status() == StatusCode::TOO_MANY_REQUESTS {
                let wait = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok())
                    .map(Duration::from_secs)
                    .unwrap_or(backoff)
                    .min(Duration::from_secs(30));
                warn!(attempt, wait_secs = wait.as_secs(), "MiracleParade 429; waiting");
                tokio::time::sleep(wait).await;
                backoff *= 2;
                continue;
            }
            return Ok(resp.error_for_status()?.bytes().await?.to_vec());
        }
        anyhow::bail!("rate limited by MiracleParade API after retries")
    }

    pub async fn load_index(&self, force_refresh: bool) -> Result<(MiracleIndex, DataSource)> {
        let exp_path = self.export_cache_path();
        let ico_path = self.icons_cache_path();

        if !force_refresh && Self::is_fresh(&exp_path) && Self::is_fresh(&ico_path) {
            if let (Ok(exp_bytes), Ok(ico_bytes)) = (fs::read(&exp_path), fs::read(&ico_path))
                && let (Ok(val), Ok(icons)) = (
                    serde_json::from_slice::<serde_json::Value>(&exp_bytes),
                    serde_json::from_slice::<Vec<IconEntry>>(&ico_bytes),
                )
            {
                let bundle = ExportBundle::from_json_value(val);
                if bundle.total_entries() > 0 {
                    return Ok((MiracleIndex::from_bundle(bundle, icons), DataSource::Cache));
                }
            }
        }

        let live_res = self.fetch_live_pair().await;
        match live_res {
            Ok((exp_bytes, ico_bytes)) => {
                write_atomic(&exp_path, &exp_bytes);
                write_atomic(&ico_path, &ico_bytes);
                let val: serde_json::Value =
                    serde_json::from_slice(&exp_bytes).context("parse /v1/export json")?;
                let icons: Vec<IconEntry> =
                    serde_json::from_slice(&ico_bytes).unwrap_or_default();
                let bundle = ExportBundle::from_json_value(val);
                Ok((MiracleIndex::from_bundle(bundle, icons), DataSource::Live))
            }
            Err(err) => {
                // Graceful fallback to stale cache when offline or rate-limited.
                if let Ok(exp_bytes) = fs::read(&exp_path)
                    && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&exp_bytes)
                {
                    let icons: Vec<IconEntry> = fs::read(&ico_path)
                        .ok()
                        .and_then(|b| serde_json::from_slice(&b).ok())
                        .unwrap_or_default();
                    let bundle = ExportBundle::from_json_value(val);
                    if bundle.total_entries() > 0 {
                        warn!(%err, "using stale MiracleParade cache");
                        return Ok((
                            MiracleIndex::from_bundle(bundle, icons),
                            DataSource::StaleCache,
                        ));
                    }
                }
                Err(err)
            }
        }
    }

    async fn fetch_live_pair(&self) -> Result<(Vec<u8>, Vec<u8>)> {
        let exp_url = format!("{BASE_URL}/export");
        let ico_url = format!("{BASE_URL}/icons?lang=eng");
        let (exp_bytes, ico_bytes) = tokio::try_join!(
            self.get_bytes_with_retry(&exp_url),
            self.get_bytes_with_retry(&ico_url)
        )?;
        Ok((exp_bytes, ico_bytes))
    }

    pub fn cache_size_bytes(&self) -> u64 {
        [self.export_cache_path(), self.icons_cache_path()]
            .iter()
            .filter_map(|p| fs::metadata(p).ok().map(|m| m.len()))
            .sum()
    }

    pub fn clear_cache(&self) {
        let _ = fs::remove_file(self.export_cache_path());
        let _ = fs::remove_file(self.icons_cache_path());
    }
}

fn write_atomic(path: &PathBuf, bytes: &[u8]) {
    let tmp = path.with_extension("json.tmp");
    let _ = fs::write(&tmp, bytes).and_then(|_| fs::rename(&tmp, path));
}
