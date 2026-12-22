use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameProfile {
    #[default]
    Auto,
    Domestic,
    International,
}

impl GameProfile {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Domestic => "domestic",
            Self::International => "international",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntityCategory {
    Mineral,
    Item,
    Tree,
    Flower,
    Bush,
    Crop,
    Grass,
    Mushroom,
    Shell,
    Reef,
    Seaplant,
    Duckweed,
    Building,
    Furniture,
    Gameplay,
    Creature,
    Npc,
    OtherPlayer,
    Scene,
    Mesh,
    Other,
    Unknown,
}

impl EntityCategory {
    pub fn from_asset(asset: &str) -> Self {
        if asset.is_empty() {
            return Self::Unknown;
        }
        // Attached player tools / NPC outfit meshes are not standalone world entities.
        if asset.contains("/98_Tools/") || asset.contains("/NpcOutfits/") {
            return Self::Other;
        }
        if asset.contains("/6_Ore/") || asset.to_ascii_lowercase().contains("tubao") {
            Self::Mineral
        } else if asset.contains("/Item/") {
            Self::Item
        } else if asset.contains("/1_Tree/") {
            Self::Tree
        } else if asset.contains("/3_Flower/") {
            Self::Flower
        } else if asset.contains("/2_Bush/") {
            Self::Bush
        } else if asset.contains("/11_Crop/") {
            Self::Crop
        } else if asset.contains("/4_Grass/") {
            Self::Grass
        } else if asset.contains("/7_Mushroom/") {
            Self::Mushroom
        } else if asset.contains("/8_Shell/") {
            Self::Shell
        } else if asset.contains("/12_Reef/") {
            Self::Reef
        } else if asset.contains("/13_Seaplants/") {
            Self::Seaplant
        } else if asset.contains("/5_DuckWeed/") {
            Self::Duckweed
        } else if asset.contains("/9_Building/") {
            Self::Building
        } else if asset.contains("/Furniture/") {
            Self::Furniture
        } else if asset.contains("/GameplayEntity/") {
            Self::Gameplay
        } else if asset.contains("/Creature/") {
            Self::Creature
        } else if asset.starts_with("Avatar/GoodAvatar") {
            Self::OtherPlayer
        } else if asset.starts_with("Avatar/NPC")
            || asset.starts_with("Avatar/Character")
            || asset.contains("/Avatar/")
            || asset.contains("/Character/")
        {
            Self::Npc
        } else if asset.starts_with("Scene/") {
            Self::Scene
        } else if asset.starts_with("Mesh/") {
            Self::Mesh
        } else {
            Self::Other
        }
    }

    pub fn is_ignored(self) -> bool {
        matches!(self, Self::Seaplant | Self::Scene | Self::Mesh)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mineral => "mineral",
            Self::Item => "item",
            Self::Tree => "tree",
            Self::Flower => "flower",
            Self::Bush => "bush",
            Self::Crop => "crop",
            Self::Grass => "grass",
            Self::Mushroom => "mushroom",
            Self::Shell => "shell",
            Self::Reef => "reef",
            Self::Seaplant => "seaplant",
            Self::Duckweed => "duckweed",
            Self::Building => "building",
            Self::Furniture => "furniture",
            Self::Gameplay => "gameplay",
            Self::Creature => "creature",
            Self::Npc => "npc",
            Self::OtherPlayer => "otherplayer",
            Self::Scene => "scene",
            Self::Mesh => "mesh",
            Self::Other => "other",
            Self::Unknown => "unknown",
        }
    }

    pub const LEGEND_ORDER: &'static [EntityCategory] = &[
        Self::Creature,
        Self::Mineral,
        Self::Tree,
        Self::Flower,
        Self::Bush,
        Self::Crop,
        Self::Grass,
        Self::Mushroom,
        Self::Shell,
        Self::Duckweed,
        Self::Item,
        Self::Reef,
        Self::Building,
        Self::Furniture,
        Self::Gameplay,
        Self::Npc,
        Self::OtherPlayer,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessIdentity {
    pub pid: u32,
    pub image_path: String,
    pub create_time: u64,
}

impl ProcessIdentity {
    pub fn matches(&self, other: &Self) -> bool {
        self.pid == other.pid
            && self.create_time == other.create_time
            && self.image_path.eq_ignore_ascii_case(&other.image_path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawTerrainGrid {
    pub width: u32,
    pub height: u32,
    pub origin_grid: [f32; 2],
    /// Raw 9-byte cells: width * height * 9
    pub tiles: Vec<u8>,
    /// Raw 2-byte vertex nodes: (width + 1) * (height + 1) * 2
    pub heightmap: Vec<u8>,
    /// Optional 16-bit overlay cells: width * height
    pub overlay: Vec<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub guid: String,
    pub serial: u32,
    pub grid_xy: [f32; 2],
    pub world_xyz: [f32; 3],
    pub rotation_xyzw: Option<[f32; 4]>,
    pub asset_path: String,
    pub category: EntityCategory,
    pub config_id: u32,
    pub is_active: bool,
    pub hp: Option<i64>,
    pub count: Option<i64>,
    pub state: Option<i64>,
    pub color_id: u32,
    pub is_fish_king: bool,
    pub level: Option<i64>,
    pub size_scale: Option<f64>,
    pub is_harvested: bool,
}

impl Entity {
    pub fn is_valid(&self) -> bool {
        !self.guid.is_empty()
            && self.grid_xy[0].is_finite()
            && self.grid_xy[1].is_finite()
            && self.world_xyz.iter().all(|v| v.is_finite())
    }

    pub fn sanitize(&mut self) {
        if let Some(s) = self.size_scale
            && !s.is_finite()
        {
            self.size_scale = None;
        }
        if let Some(r) = self.rotation_xyzw
            && !r.iter().all(|v| v.is_finite())
        {
            self.rotation_xyzw = None;
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FishGroup {
    pub shadow_config: u32,
    pub shadow_grid: [f32; 2],
    pub shadow_world: [f32; 3],
    pub shadow_guids: Vec<String>,
    pub shadow_count: u32,
    pub fish_config: Option<u32>,
    pub logical_fish_id: Option<String>,
    pub size_scale: Option<f64>,
    pub star: Option<u8>,
    pub color_id: u32,
    pub rainbow: bool,
    pub is_fish_king: bool,
    pub match_distance: Option<f32>,
    pub matched: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerState {
    pub uid: u64,
    pub nickname: String,
    pub guid: String,
    pub grid_xy: [f32; 2],
    pub world_xyz: [f32; 3],
    pub stamina: Option<f32>,
    pub max_stamina: Option<f32>,
    pub tool_config_id: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CaptureSnapshot {
    pub captured_at: String,
    pub identity: Option<ProcessIdentity>,
    pub world_core: String,
    pub player: PlayerState,
    pub other_players: Vec<PlayerState>,
    pub entities: Vec<Entity>,
    pub fish_groups: Vec<FishGroup>,
    pub terrain: Option<RawTerrainGrid>,
    pub schema_warnings: Vec<String>,
    pub elapsed_ms: u64,
}

impl CaptureSnapshot {
    pub fn sanitize(&mut self) {
        self.entities.retain(|e| e.is_valid());
        for e in &mut self.entities {
            e.sanitize();
        }
        self.fish_groups.retain(|g| {
            g.shadow_grid.iter().all(|v| v.is_finite())
                && g.shadow_world.iter().all(|v| v.is_finite())
        });
        for g in &mut self.fish_groups {
            if let Some(s) = g.size_scale
                && !s.is_finite()
            {
                g.size_scale = None;
            }
        }
    }
}

pub type CodexMap = BTreeMap<u32, u8>;

pub const MAX_CODEX_STARS: u8 = 3;

/// Merge newly captured codex entries into an account's existing codex history.
/// Never pass another account's map here.
pub fn merge_codex_same_uid(existing: &CodexMap, fresh: &CodexMap) -> CodexMap {
    let mut merged = existing.clone();
    for (&cfg_id, &stars) in fresh {
        if stars > MAX_CODEX_STARS {
            continue;
        }
        merged
            .entry(cfg_id)
            .and_modify(|s| {
                if stars > *s {
                    *s = stars;
                }
            })
            .or_insert(stars);
    }
    merged
}

/// Convert fish size scale into star rating using the same thresholds as PPMap.
pub fn fish_star_from_scale(scale: Option<f64>) -> Option<u8> {
    let v = scale?;
    if !v.is_finite() || v <= 0.0 {
        return None;
    }
    if v >= 90.0 {
        Some(3)
    } else if v >= 30.0 {
        Some(2)
    } else {
        Some(1)
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct OmnidexEntry {
    /// Detail case enum from game memory:
    /// 1000=Creatures, 1001=Furniture, 1003=Clothing,
    /// 1004=Cooking, 1005..=1008=Plants, 1009=Miscellaneous.
    pub detail_case: u32,
    pub unlocked: bool,
    pub stars: u8,
    pub obtained: u32,
}

pub type OmnidexMap = BTreeMap<u32, OmnidexEntry>;

pub fn merge_omnidex_same_uid(existing: &OmnidexMap, fresh: &OmnidexMap) -> OmnidexMap {
    let mut merged = existing.clone();
    for (&cfg_id, &entry) in fresh {
        merged
            .entry(cfg_id)
            .and_modify(|cur| {
                cur.detail_case = entry.detail_case;
                cur.unlocked |= entry.unlocked;
                cur.stars = cur.stars.max(entry.stars);
                cur.obtained = cur.obtained.max(entry.obtained);
            })
            .or_insert(entry);
    }
    merged
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodexCaptureResult {
    pub uid: u64,
    pub identity: Option<ProcessIdentity>,
    pub entries: CodexMap,
    #[serde(default)]
    pub omnidex: OmnidexMap,
    pub total_creatures: usize,
    pub object_addresses: Vec<u64>,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: ThemeMode,
    pub locale: String,
    pub profile: GameProfile,
    pub auto_interval_secs: u64,
    pub hide_player_privacy: bool,
    pub show_labels: bool,
    pub bio_icon_scale: f32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            locale: "eng".to_string(),
            profile: GameProfile::Auto,
            auto_interval_secs: 10,
            hide_player_privacy: false,
            show_labels: true,
            bio_icon_scale: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredError {
    pub category: String,
    pub code: Option<i32>,
    pub message: String,
    pub phase: Option<String>,
    pub detail: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("PetitPlanet.exe is not running")]
    GameNotRunning,
    #[error("Multiple PetitPlanet.exe instances found; close extra copies or set PP_PETITPLANET_EXE")]
    MultipleGames,
    #[error("Access denied reading game process (try running as Administrator)")]
    PermissionDenied,
    #[error("Insufficient memory/commit limit for PSS snapshot (WinError {0})")]
    CommitLimit(i32),
    #[error("Capture worker timed out")]
    Timeout,
    #[error("{0}")]
    Worker(String),
    #[error("{0}")]
    Other(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_neighbors_and_excludes_attachments() {
        assert_eq!(
            EntityCategory::from_asset("Avatar/NPC2/Medium/NPC_1008Rebeier"),
            EntityCategory::Npc
        );
        assert_eq!(
            EntityCategory::from_asset("Entity/Character/Player/98_Tools/20003_P_tools_9803diaogan"),
            EntityCategory::Other
        );
        assert_eq!(
            EntityCategory::from_asset(
                "Entity/Character/NPC2/Medium/NpcOutfits/9_Handheld/78072_NpcOrigin"
            ),
            EntityCategory::Other
        );
        assert_eq!(EntityCategory::from_asset(""), EntityCategory::Unknown);
        assert!(!EntityCategory::LEGEND_ORDER.contains(&EntityCategory::Unknown));
    }
}
