use crate::locale::Locale;
use crate::models::{ExportBundle, IconEntry, MiracleEntry};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct MiracleIndex {
    pub entries_by_id: HashMap<String, MiracleEntry>,
    pub by_kind_config: HashMap<(String, u32), String>,
    pub by_config: HashMap<u32, String>,
    pub critters: Vec<MiracleEntry>,
    pub recipes: Vec<MiracleEntry>,
    pub icons_by_id: HashMap<String, IconEntry>,
}

impl MiracleIndex {
    pub fn from_bundle(bundle: ExportBundle, icons: Vec<IconEntry>) -> Self {
        let mut idx = Self::default();
        for (kind, entries) in bundle.entries_by_kind {
            for mut entry in entries {
                if entry.kind.is_empty() {
                    entry.kind = kind.clone();
                }
                if entry.kind == "critter" {
                    idx.critters.push(entry.clone());
                } else if entry.kind == "recipe" {
                    idx.recipes.push(entry.clone());
                }
                if let Some(cfg) = entry.config_id() {
                    idx.by_kind_config
                        .insert((entry.kind.clone(), cfg), entry.id.clone());
                    idx.by_config.entry(cfg).or_insert_with(|| entry.id.clone());
                }
                idx.entries_by_id.insert(entry.id.clone(), entry);
            }
        }
        idx.critters.sort_by_key(|e| e.catalog_no.unwrap_or(u32::MAX));
        idx.recipes.sort_by_key(|e| e.catalog_no.unwrap_or(u32::MAX));

        for icon in icons {
            idx.icons_by_id.insert(icon.id.clone(), icon);
        }
        idx
    }

    pub fn lookup_by_config(&self, config_id: u32) -> Option<&MiracleEntry> {
        let id = self.by_config.get(&config_id)?;
        self.entries_by_id.get(id)
    }

    pub fn lookup_kind_config(&self, kind: &str, config_id: u32) -> Option<&MiracleEntry> {
        let id = self.by_kind_config.get(&(kind.to_string(), config_id))?;
        self.entries_by_id.get(id)
    }

    pub fn display_name(&self, config_id: u32, locale: Locale) -> Option<&str> {
        self.lookup_by_config(config_id)
            .map(|e| e.name.resolve(locale))
            .filter(|s| !s.is_empty())
    }

    pub fn icon_url(&self, id: &str) -> Option<String> {
        let raw = self
            .entries_by_id
            .get(id)
            .and_then(|e| e.icon.as_deref())
            .or_else(|| self.icons_by_id.get(id).map(|i| i.url.as_str()))?;
        normalize_icon_url(raw)
    }

    pub fn entry_icon_url(entry: &MiracleEntry) -> Option<String> {
        normalize_icon_url(entry.icon.as_deref()?)
    }

    pub fn ui_star_url(&self, filled: bool) -> Option<&str> {
        let key = if filled { "ui.star" } else { "ui.star-empty" };
        self.icons_by_id.get(key).map(|i| i.url.as_str())
    }

    pub fn total_entries(&self) -> usize {
        self.entries_by_id.len()
    }
}

pub fn normalize_icon_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        // Ignore SVG art URLs since image crate decodes raster WebP/PNG only.
        if trimmed.to_ascii_lowercase().ends_with(".svg") {
            return None;
        }
        return Some(trimmed.to_string());
    }
    if trimmed.starts_with('/') {
        if trimmed.to_ascii_lowercase().ends_with(".svg") {
            return None;
        }
        return Some(format!("https://miracleparade.com{trimmed}"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::MiracleEntry;

    #[test]
    fn maps_config_id_and_ui_star() {
        let raw = serde_json::json!({
            "critter": [
                {
                    "id": "critter.41001",
                    "slug": "calico-koi",
                    "gameId": "critter:41001",
                    "name": { "eng": "Calico Koi", "kor": "삼색 비단잉어" },
                    "icon": "https://cdn.miracleparade.com/icons/41001.webp"
                }
            ],
            "recipe": [
                {
                    "id": "recipe.2010027",
                    "slug": "catch-of-the-day-soup",
                    "name": { "eng": "Catch of the Day Soup" },
                    "icon": "https://cdn.miracleparade.com/icons/2010027.webp"
                }
            ]
        });
        let bundle = ExportBundle::from_json_value(raw);
        let icons = vec![IconEntry {
            id: "ui.star".into(),
            group: "ui".into(),
            name: "Rating star".into(),
            url: "https://cdn.miracleparade.com/icons/ui/star.webp".into(),
            full: None,
        }];
        let idx = MiracleIndex::from_bundle(bundle, icons);
        assert_eq!(idx.display_name(41001, Locale::Eng), Some("Calico Koi"));
        assert_eq!(idx.display_name(41001, Locale::Kor), Some("삼색 비단잉어"));
        assert_eq!(
            idx.lookup_kind_config("recipe", 2010027)
                .map(|r: &MiracleEntry| r.name.resolve(Locale::Eng)),
            Some("Catch of the Day Soup")
        );
        assert_eq!(
            idx.ui_star_url(true),
            Some("https://cdn.miracleparade.com/icons/ui/star.webp")
        );
    }
}
