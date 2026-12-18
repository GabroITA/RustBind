//! Registro condiviso delle lingue supportate da UI, daemon e tray.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    English,
    Italian,
    French,
    German,
    Spanish,
}

impl Language {
    pub const ALL: &'static [Language] = &[
        Language::English,
        Language::Italian,
        Language::French,
        Language::German,
        Language::Spanish,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Italian => "it",
            Self::French => "fr",
            Self::German => "de",
            Self::Spanish => "es",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "en" | "english" => Some(Self::English),
            "it" | "italiano" => Some(Self::Italian),
            "fr" | "français" | "francais" => Some(Self::French),
            "de" | "deutsch" => Some(Self::German),
            "es" | "español" | "espanol" => Some(Self::Spanish),
            _ => None,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Italian => "Italiano",
            Self::French => "Français",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
        }
    }
}
