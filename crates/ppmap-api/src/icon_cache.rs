use anyhow::{Context, Result};
use lru::LruCache;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Semaphore;

#[derive(Debug, Clone)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    /// BGRA8 premultiplied/straight pixels ready for GPUI RenderImage upload.
    pub rgba: Vec<u8>,
}

#[derive(Clone)]
pub struct IconCache {
    http: reqwest::Client,
    disk_dir: PathBuf,
    mem: Arc<Mutex<LruCache<String, Arc<DecodedImage>>>>,
    inflight: Arc<Mutex<HashSet<String>>>,
    net_limit: Arc<Semaphore>,
}

impl IconCache {
    pub fn new(cache_root: PathBuf, capacity: usize) -> Result<Self> {
        let disk_dir = cache_root.join("icons");
        fs::create_dir_all(&disk_dir)?;
        let cap = NonZeroUsize::new(capacity.max(32)).unwrap();
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent("PPMap/1.1.0")
            .build()?;
        Ok(Self {
            http,
            disk_dir,
            mem: Arc::new(Mutex::new(LruCache::new(cap))),
            inflight: Arc::new(Mutex::new(HashSet::new())),
            net_limit: Arc::new(Semaphore::new(12)),
        })
    }

    pub fn get_cached(&self, url: &str) -> Option<Arc<DecodedImage>> {
        self.mem.lock().ok()?.get(url).cloned()
    }

    pub fn mark_inflight(&self, url: &str) -> bool {
        let Ok(mut set) = self.inflight.lock() else {
            return false;
        };
        set.insert(url.to_string())
    }

    pub fn clear_inflight(&self, url: &str) {
        if let Ok(mut set) = self.inflight.lock() {
            set.remove(url);
        }
    }

    fn disk_path(&self, url: &str) -> PathBuf {
        let mut h = Sha256::new();
        h.update(url.as_bytes());
        let name = hex::encode(h.finalize());
        self.disk_dir.join(format!("{name}.bin"))
    }

    pub async fn fetch(&self, url: &str) -> Result<Arc<DecodedImage>> {
        if let Some(hit) = self.get_cached(url) {
            return Ok(hit);
        }

        let path = self.disk_path(url);
        let bytes = if path.is_file() {
            fs::read(&path).context("read cached icon")?
        } else {
            let _permit = self.net_limit.acquire().await.context("icon semaphore")?;
            let resp = self.http.get(url).send().await?.error_for_status()?;
            let b = resp.bytes().await?.to_vec();
            let tmp = path.with_extension("bin.tmp");
            let _ = fs::write(&tmp, &b).and_then(|_| fs::rename(&tmp, &path));
            b
        };

        let decoded = tokio::task::spawn_blocking(move || decode_bytes(&bytes)).await??;
        let arc = Arc::new(decoded);
        if let Ok(mut cache) = self.mem.lock() {
            cache.put(url.to_string(), arc.clone());
        }
        Ok(arc)
    }

    pub fn disk_size_bytes(&self) -> u64 {
        let Ok(rd) = fs::read_dir(&self.disk_dir) else {
            return 0;
        };
        rd.flatten()
            .filter_map(|e| e.metadata().ok().map(|m| m.len()))
            .sum()
    }

    pub fn clear_disk(&self) -> Result<()> {
        if let Ok(mut cache) = self.mem.lock() {
            cache.clear();
        }
        if self.disk_dir.is_dir() {
            for entry in fs::read_dir(&self.disk_dir)? {
                let _ = fs::remove_file(entry?.path());
            }
        }
        Ok(())
    }
}

pub fn decode_bytes(bytes: &[u8]) -> Result<DecodedImage> {
    let img = image::load_from_memory(bytes)?.to_rgba8();
    let (width, height) = img.dimensions();
    Ok(DecodedImage {
        width,
        height,
        rgba: img.into_raw(),
    })
}
