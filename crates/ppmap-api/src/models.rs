use crate::locale::LocalizedText;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Rarity {
    pub value: Option<u8>,
    pub game: Option<u8>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntityRef {
    pub id: Option<String>,
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecipeMaterial {
    pub qty: Option<u32>,
    pub item: Option<EntityRef>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtraField {
    pub label: Option<LocalizedText>,
    pub value: Option<LocalizedText>,
}

fn deserialize_recipe_materials<'de, D>(deserializer: D) -> Result<Vec<RecipeMaterial>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    // `recipe` uses an array of `{ qty, item }`; `furniture` and `clothing` use `{ game: [...], value: [...] }`.
    Ok(match val {
        serde_json::Value::Array(arr) => arr
            .into_iter()
            .filter_map(|item| serde_json::from_value(item).ok())
            .collect(),
        _ => Vec::new(),
    })
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MiracleEntry {
    pub id: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub kind: String,
    pub catalog_no: Option<u32>,
    #[serde(default)]
    pub name: LocalizedText,
    #[serde(default)]
    pub description: LocalizedText,
    pub game_id: Option<String>,
    pub icon: Option<String>,
    pub category: Option<String>,
    pub rarity: Option<Rarity>,
    pub habitat: Option<String>,
    pub creature_class: Option<LocalizedText>,
    pub output: Option<EntityRef>,
    pub output_qty: Option<u32>,
    #[serde(default, deserialize_with = "deserialize_recipe_materials")]
    pub materials: Vec<RecipeMaterial>,
    #[serde(default)]
    pub extra: Vec<ExtraField>,
    pub spawn: Option<serde_json::Value>,
    pub seasons: Option<Vec<String>>,
    #[serde(default)]
    pub sell_price: Option<serde_json::Value>,
}

impl MiracleEntry {
    /// Extract numeric game config_id from `id` (e.g. "critter.41001") or `gameId` ("critter:41001").
    pub fn config_id(&self) -> Option<u32> {
        if let Some(gid) = &self.game_id
            && let Some(tail) = gid.rsplit(':').next()
            && let Ok(n) = tail.parse::<u32>()
        {
            return Some(n);
        }
        self.id.rsplit('.').next()?.parse::<u32>().ok()
    }

    pub fn rarity_stars(&self) -> Option<u8> {
        self.rarity
            .as_ref()
            .and_then(|r| r.value.or(r.game))
            .filter(|&v| v > 0)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IconEntry {
    pub id: String,
    pub group: String,
    #[serde(default)]
    pub name: String,
    pub url: String,
    pub full: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApiIndex {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub locales: Vec<String>,
    #[serde(default)]
    pub datasets: Vec<String>,
}

/// Wrapper for `/v1/export`, accepting either a map of kind -> entries or `{ data: ... }`.
#[derive(Debug, Clone, Default)]
pub struct ExportBundle {
    pub entries_by_kind: BTreeMap<String, Vec<MiracleEntry>>,
}

impl ExportBundle {
    pub fn from_json_value(v: serde_json::Value) -> Self {
        let mut map = BTreeMap::new();
        let obj_opt = v
            .get("entries")
            .or_else(|| v.get("data"))
            .or_else(|| v.get("kinds"))
            .and_then(|x| x.as_object())
            .or_else(|| v.as_object());

        if let Some(obj) = obj_opt {
            for (k, val) in obj {
                if let Some(arr) = val.as_array() {
                    let parsed: Vec<MiracleEntry> = arr
                        .iter()
                        .filter_map(|item| serde_json::from_value(item.clone()).ok())
                        .collect();
                    if !parsed.is_empty() {
                        map.insert(k.clone(), parsed);
                    }
                }
            }
        }
        Self {
            entries_by_kind: map,
        }
    }

    pub fn total_entries(&self) -> usize {
        self.entries_by_kind.values().map(Vec::len).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_furniture_object_materials_and_recipe_array_materials() {
        let raw = serde_json::json!({
            "furniture": [
                {
                    "id": "furniture.2532",
                    "name": { "eng": "Professional Projector", "kor": "전문 프로젝터" },
                    "icon": "https://cdn.miracleparade.com/icons/2532.webp",
                    "materials": { "game": ["material:glass"], "value": ["material:glass"] }
                }
            ],
            "recipe": [
                {
                    "id": "recipe.111101",
                    "name": { "eng": "Inspo Card: DIY Bench" },
                    "materials": [{ "qty": 5, "item": { "id": "forage.30104", "kind": "forage" } }]
                }
            ]
        });
        let b = ExportBundle::from_json_value(raw);
        assert_eq!(b.entries_by_kind.get("furniture").map(Vec::len), Some(1));
        assert_eq!(b.entries_by_kind.get("recipe").map(Vec::len), Some(1));
        assert_eq!(b.entries_by_kind["recipe"][0].materials.len(), 1);
    }
}
