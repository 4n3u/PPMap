use crate::types::{
    AppSettings, CodexMap, OmnidexMap, merge_codex_same_uid, merge_omnidex_same_uid,
};
use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct StateStore {
    pub state_dir: PathBuf,
    pub cache_dir: PathBuf,
}

impl StateStore {
    pub fn default_dirs() -> Result<Self> {
        let proj = ProjectDirs::from("", "PPMap", "PPMap")
            .context("unable to resolve OS application directories")?;
        let base = proj.data_local_dir().to_path_buf();
        let state_dir = base.join("state");
        let cache_dir = base.join("cache");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&cache_dir)?;
        Ok(Self {
            state_dir,
            cache_dir,
        })
    }

    pub fn from_root(root: impl AsRef<Path>) -> Result<Self> {
        let state_dir = root.as_ref().join("state");
        let cache_dir = root.as_ref().join("cache");
        fs::create_dir_all(&state_dir)?;
        fs::create_dir_all(&cache_dir)?;
        Ok(Self {
            state_dir,
            cache_dir,
        })
    }

    pub fn settings_path(&self) -> PathBuf {
        self.state_dir.join("settings.json")
    }

    pub fn load_settings(&self) -> AppSettings {
        read_json(&self.settings_path()).unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<()> {
        write_json_atomic(&self.settings_path(), settings)
    }

    pub fn codex_path(&self, uid: u64) -> PathBuf {
        if uid > 0 {
            self.state_dir.join(format!("star_map_{uid}.json"))
        } else {
            self.state_dir.join("star_map.json")
        }
    }

    pub fn load_codex(&self, uid: u64) -> CodexMap {
        read_json(&self.codex_path(uid)).unwrap_or_default()
    }

    pub fn save_and_merge_codex(&self, uid: u64, fresh: &CodexMap) -> Result<CodexMap> {
        let merged = if uid > 0 {
            let existing = self.load_codex(uid);
            merge_codex_same_uid(&existing, fresh)
        } else {
            // Unknown UID: never merge with another account's saved progress.
            fresh.clone()
        };
        write_json_atomic(&self.codex_path(uid), &merged)?;
        if uid > 0 {
            let _ = write_json_atomic(&self.state_dir.join("star_map.json"), &merged);
        }
        Ok(merged)
    }

    pub fn clear_codex(&self, uid: u64) -> Result<()> {
        for p in [
            self.codex_path(uid),
            self.state_dir.join("star_map.json"),
            self.state_dir.join("codex_objects.json"),
        ] {
            let _ = fs::remove_file(p);
        }
        Ok(())
    }

    pub fn codex_cache_path(&self) -> PathBuf {
        self.state_dir.join("codex_objects.json")
    }

    pub fn omnidex_path(&self, uid: u64) -> PathBuf {
        if uid > 0 {
            self.state_dir.join(format!("omnidex_{uid}.json"))
        } else {
            self.state_dir.join("omnidex.json")
        }
    }

    pub fn load_omnidex(&self, uid: u64) -> OmnidexMap {
        read_json(&self.omnidex_path(uid)).unwrap_or_default()
    }

    pub fn save_and_merge_omnidex(&self, uid: u64, fresh: &OmnidexMap) -> Result<OmnidexMap> {
        let merged = if uid > 0 {
            let existing = self.load_omnidex(uid);
            merge_omnidex_same_uid(&existing, fresh)
        } else {
            fresh.clone()
        };
        write_json_atomic(&self.omnidex_path(uid), &merged)?;
        if uid > 0 {
            let _ = write_json_atomic(&self.state_dir.join("omnidex.json"), &merged);
        }
        Ok(merged)
    }

    pub fn clear_ephemeral_caches(&self) {
        for name in [
            "live-latest.json",
            "discovery.json",
            "pointers.json",
            "codex_objects.json",
            "static_entities.json",
        ] {
            let _ = fs::remove_file(self.state_dir.join(name));
        }
    }
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let data = serde_json::to_vec_pretty(value)?;
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn codex_does_not_leak_across_accounts() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ppmap_core_test_{nanos}"));
        let store = StateStore::from_root(&dir).unwrap();

        let mut a = CodexMap::new();
        a.insert(41001, 2);
        let saved_a = store.save_and_merge_codex(1001, &a).unwrap();
        assert_eq!(saved_a.get(&41001), Some(&2));

        let mut b = CodexMap::new();
        b.insert(41002, 1);
        let saved_b = store.save_and_merge_codex(2002, &b).unwrap();
        assert_eq!(saved_b.get(&41001), None);
        assert_eq!(saved_b.get(&41002), Some(&1));

        // Account A higher star merges safely
        let mut a2 = CodexMap::new();
        a2.insert(41001, 3);
        let saved_a2 = store.save_and_merge_codex(1001, &a2).unwrap();
        assert_eq!(saved_a2.get(&41001), Some(&3));

        // Unknown UID never merges
        let saved_unk = store.save_and_merge_codex(0, &b).unwrap();
        assert_eq!(saved_unk.get(&41001), None);

        let _ = fs::remove_dir_all(&dir);
    }
}
