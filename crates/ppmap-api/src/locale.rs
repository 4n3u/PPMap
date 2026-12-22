use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// All 15 locales officially reported by https://api.miracleparade.com/v1
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    #[default]
    Eng,
    Chs,
    Cht,
    Fra,
    Deu,
    Spa,
    Por,
    Rus,
    Jpn,
    Kor,
    Tha,
    Vie,
    Ind,
    Tur,
    Ita,
}

impl Locale {
    pub const ALL: &'static [Locale] = &[
        Self::Eng,
        Self::Chs,
        Self::Cht,
        Self::Fra,
        Self::Deu,
        Self::Spa,
        Self::Por,
        Self::Rus,
        Self::Jpn,
        Self::Kor,
        Self::Tha,
        Self::Vie,
        Self::Ind,
        Self::Tur,
        Self::Ita,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Eng => "eng",
            Self::Chs => "chs",
            Self::Cht => "cht",
            Self::Fra => "fra",
            Self::Deu => "deu",
            Self::Spa => "spa",
            Self::Por => "por",
            Self::Rus => "rus",
            Self::Jpn => "jpn",
            Self::Kor => "kor",
            Self::Tha => "tha",
            Self::Vie => "vie",
            Self::Ind => "ind",
            Self::Tur => "tur",
            Self::Ita => "ita",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "chs" | "zh-cn" | "zh" => Self::Chs,
            "cht" | "zh-tw" => Self::Cht,
            "fra" | "fr" => Self::Fra,
            "deu" | "de" => Self::Deu,
            "spa" | "es" => Self::Spa,
            "por" | "pt" => Self::Por,
            "rus" | "ru" => Self::Rus,
            "jpn" | "ja" => Self::Jpn,
            "kor" | "ko" => Self::Kor,
            "tha" | "th" => Self::Tha,
            "vie" | "vi" => Self::Vie,
            "ind" | "id" => Self::Ind,
            "tur" | "tr" => Self::Tur,
            "ita" | "it" => Self::Ita,
            _ => Self::Eng,
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::Eng => "English",
            Self::Chs => "简体中文",
            Self::Cht => "繁體中文",
            Self::Fra => "Français",
            Self::Deu => "Deutsch",
            Self::Spa => "Español",
            Self::Por => "Português",
            Self::Rus => "Русский",
            Self::Jpn => "日本語",
            Self::Kor => "한국어",
            Self::Tha => "ไทย",
            Self::Vie => "Tiếng Việt",
            Self::Ind => "Bahasa Indonesia",
            Self::Tur => "Türkçe",
            Self::Ita => "Italiano",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LocalizedText(pub BTreeMap<String, String>);

impl LocalizedText {
    /// Resolve text for the preferred locale; fall back to `eng` per API specification,
    /// then any available non-empty locale.
    pub fn resolve(&self, locale: Locale) -> &str {
        if let Some(v) = self.0.get(locale.code())
            && !v.trim().is_empty()
        {
            return v.as_str();
        }
        if let Some(v) = self.0.get("eng")
            && !v.trim().is_empty()
        {
            return v.as_str();
        }
        self.0
            .values()
            .find(|v| !v.trim().is_empty())
            .map(String::as_str)
            .unwrap_or("")
    }

    pub fn is_empty(&self) -> bool {
        self.0.values().all(|v| v.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_preferred_then_falls_back_to_eng() {
        let mut map = BTreeMap::new();
        map.insert("eng".to_string(), "Calico Koi".to_string());
        map.insert("kor".to_string(), "삼색 비단잉어".to_string());
        let txt = LocalizedText(map);

        assert_eq!(txt.resolve(Locale::Kor), "삼색 비단잉어");
        assert_eq!(txt.resolve(Locale::Fra), "Calico Koi");
        assert_eq!(txt.resolve(Locale::Eng), "Calico Koi");
    }

    #[test]
    fn supports_all_15_locales() {
        assert_eq!(Locale::ALL.len(), 15);
        for loc in Locale::ALL {
            assert_eq!(Locale::from_code(loc.code()), *loc);
        }
    }
}
