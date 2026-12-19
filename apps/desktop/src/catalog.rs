use std::collections::{HashMap, HashSet};

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};
use serde::{Deserialize, Serialize};

use crate::routing::checked_segment;

const BUNDLED: &str = include_str!("../../../routing/internal/games/catalog.json");
const WELCOME_HERO_BYTES: &[u8] =
    include_bytes!("../../../docs/design/windows/art/counter-strike-2-1176x608.jpg");
const FLAGG_MARK_PNG: &[u8] =
    include_bytes!("../../../docs/artifacts/design/Flagg-Brand-Kit/icons/flagg-64.png");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LauncherKind {
    Steam,
    Riot,
    Epic,
    BattleNet,
    Ubisoft,
    Standalone,
}

impl LauncherKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Steam => "Steam",
            Self::Riot => "Riot Client",
            Self::Epic => "Epic Games",
            Self::BattleNet => "Battle.net",
            Self::Ubisoft => "Ubisoft Connect",
            Self::Standalone => "Standalone launcher",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameInstallHint {
    pub game_id: &'static str,
    pub publisher: &'static str,
    pub launcher: LauncherKind,
    pub steam_app_id: Option<&'static str>,
    pub riot_product: Option<&'static str>,
    pub epic_app_name: Option<&'static str>,
    pub folder_names: &'static [&'static str],
    pub executable_names: &'static [&'static str],
    pub default_regions: &'static [&'static str],
}

const INSTALL_HINTS: &[GameInstallHint] = &[
    GameInstallHint {
        game_id: "counter-strike-2",
        publisher: "Valve",
        launcher: LauncherKind::Steam,
        steam_app_id: Some("730"),
        riot_product: None,
        epic_app_name: None,
        folder_names: &["Counter-Strike Global Offensive", "Counter-Strike 2"],
        executable_names: &["cs2.exe"],
        default_regions: &["sg", "in"],
    },
    GameInstallHint {
        game_id: "dota-2",
        publisher: "Valve",
        launcher: LauncherKind::Steam,
        steam_app_id: Some("570"),
        riot_product: None,
        epic_app_name: None,
        folder_names: &["dota 2 beta", "Dota 2"],
        executable_names: &["dota2.exe"],
        default_regions: &["sg", "in"],
    },
    GameInstallHint {
        game_id: "valorant",
        publisher: "Riot Games",
        launcher: LauncherKind::Riot,
        steam_app_id: None,
        riot_product: Some("valorant"),
        epic_app_name: None,
        folder_names: &["VALORANT", "Riot Games/VALORANT"],
        executable_names: &["VALORANT.exe", "VALORANT-Win64-Shipping.exe"],
        default_regions: &["in", "sg"],
    },
    GameInstallHint {
        game_id: "league-of-legends",
        publisher: "Riot Games",
        launcher: LauncherKind::Riot,
        steam_app_id: None,
        riot_product: Some("league_of_legends"),
        epic_app_name: None,
        folder_names: &["League of Legends", "Riot Games/League of Legends"],
        executable_names: &["LeagueClient.exe", "League of Legends.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "apex-legends",
        publisher: "Electronic Arts",
        launcher: LauncherKind::Steam,
        steam_app_id: Some("1172470"),
        riot_product: None,
        epic_app_name: None,
        folder_names: &["Apex Legends", "Apex"],
        executable_names: &["r5apex.exe", "r5apex_dx12.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "fortnite",
        publisher: "Epic Games",
        launcher: LauncherKind::Epic,
        steam_app_id: None,
        riot_product: None,
        epic_app_name: Some("Fortnite"),
        folder_names: &["Fortnite", "FortniteGame"],
        executable_names: &["FortniteClient-Win64-Shipping.exe", "FortniteLauncher.exe"],
        default_regions: &["sg", "in"],
    },
    GameInstallHint {
        game_id: "pubg-battlegrounds",
        publisher: "KRAFTON",
        launcher: LauncherKind::Steam,
        steam_app_id: Some("578080"),
        riot_product: None,
        epic_app_name: None,
        folder_names: &["PUBG", "TslGame"],
        executable_names: &["TslGame.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "call-of-duty-warzone",
        publisher: "Activision",
        launcher: LauncherKind::BattleNet,
        steam_app_id: Some("1938090"),
        riot_product: None,
        epic_app_name: None,
        folder_names: &["Call of Duty", "Call of Duty HQ"],
        executable_names: &["cod.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "overwatch",
        publisher: "Blizzard Entertainment",
        launcher: LauncherKind::BattleNet,
        steam_app_id: Some("2357570"),
        riot_product: None,
        epic_app_name: None,
        folder_names: &["Overwatch", "Overwatch 2"],
        executable_names: &["Overwatch.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "marvel-rivals",
        publisher: "NetEase Games",
        launcher: LauncherKind::Steam,
        steam_app_id: Some("2767030"),
        riot_product: None,
        epic_app_name: Some("MarvelRivals"),
        folder_names: &["MarvelRivals", "Marvel Rivals"],
        executable_names: &["MarvelRivals_Launcher.exe", "Marvel-Win64-Shipping.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "rainbow-six-siege",
        publisher: "Ubisoft",
        launcher: LauncherKind::Ubisoft,
        steam_app_id: Some("359550"),
        riot_product: None,
        epic_app_name: None,
        folder_names: &["Tom Clancy's Rainbow Six Siege", "Rainbow Six Siege"],
        executable_names: &["RainbowSix.exe", "RainbowSix_DX11.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "rocket-league",
        publisher: "Psyonix",
        launcher: LauncherKind::Epic,
        steam_app_id: Some("252950"),
        riot_product: None,
        epic_app_name: Some("Sugar"),
        folder_names: &["rocketleague", "Rocket League"],
        executable_names: &["RocketLeague.exe"],
        default_regions: &["sg", "in"],
    },
    GameInstallHint {
        game_id: "the-finals",
        publisher: "Embark Studios",
        launcher: LauncherKind::Steam,
        steam_app_id: Some("2073850"),
        riot_product: None,
        epic_app_name: None,
        folder_names: &["THE FINALS", "Discovery"],
        executable_names: &["Discovery.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "destiny-2",
        publisher: "Bungie",
        launcher: LauncherKind::Steam,
        steam_app_id: Some("1085660"),
        riot_product: None,
        epic_app_name: Some("Destiny2"),
        folder_names: &["Destiny 2"],
        executable_names: &["destiny2.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "warframe",
        publisher: "Digital Extremes",
        launcher: LauncherKind::Steam,
        steam_app_id: Some("230410"),
        riot_product: None,
        epic_app_name: None,
        folder_names: &["Warframe"],
        executable_names: &["Warframe.x64.exe", "Launcher.exe"],
        default_regions: &["sg"],
    },
    GameInstallHint {
        game_id: "roblox",
        publisher: "Roblox Corporation",
        launcher: LauncherKind::Standalone,
        steam_app_id: None,
        riot_product: None,
        epic_app_name: None,
        folder_names: &["Roblox", "Versions"],
        executable_names: &["RobloxPlayerBeta.exe"],
        default_regions: &["sg"],
    },
];

const UNKNOWN_HINT: GameInstallHint = GameInstallHint {
    game_id: "unknown",
    publisher: "Publisher",
    launcher: LauncherKind::Standalone,
    steam_app_id: None,
    riot_product: None,
    epic_app_name: None,
    folder_names: &[],
    executable_names: &[],
    default_regions: &["sg"],
};

/// Returns all static Windows catalog installation hints.
pub fn all_install_hints() -> &'static [GameInstallHint] {
    INSTALL_HINTS
}

/// Returns installation and publisher metadata for a known Windows catalog game ID.
pub fn install_hint(game_id: &str) -> GameInstallHint {
    INSTALL_HINTS
        .iter()
        .find(|hint| hint.game_id == game_id)
        .copied()
        .unwrap_or(UNKNOWN_HINT)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Catalog {
    pub revision: String,
    pub games: Vec<Game>,
    #[serde(default)]
    pub cached_age_secs: Option<u64>,
    #[serde(default)]
    pub fetched_at_label: String,
    #[serde(default)]
    pub is_live: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub name: String,
    pub genre: String,
    pub platforms: Vec<String>,
    #[serde(default)]
    pub routing_status: String,
    #[serde(default)]
    pub publisher: String,
}

impl Catalog {
    /// Loads and validates the bundled offline Windows catalog.
    pub fn bundled() -> Self {
        let games: Vec<Game> =
            serde_json::from_str(BUNDLED).expect("the bundled game catalog must be valid");
        let mut catalog = Self {
            revision: "Bundled catalog".into(),
            games,
            cached_age_secs: Some(0),
            fetched_at_label: "Saved on this PC".into(),
            is_live: false,
        }
        .validate()
        .expect("the bundled Windows catalog must be valid");
        catalog.is_live = false;
        // Mark core titles approved in bundled fallback only as informational; live service decides actual eligibility.
        catalog
    }

    /// Validates catalog structure, enforces Windows-only entries, enriches publisher hints, and sorts by title.
    pub fn validate(mut self) -> Result<Self, &'static str> {
        self.games
            .retain(|game| game.platforms.iter().any(|platform| platform == "windows"));
        let mut ids = HashSet::new();
        if self.games.is_empty()
            || self.revision.trim().is_empty()
            || self.games.iter().any(|game| {
                checked_segment(&game.id).is_err()
                    || game.name.trim().is_empty()
                    || game.genre.trim().is_empty()
                    || !ids.insert(game.id.as_str())
            })
        {
            return Err("The Windows game catalog returned an unexpected response.");
        }
        for game in &mut self.games {
            if game.publisher.trim().is_empty() {
                game.publisher = install_hint(&game.id).publisher.to_owned();
            }
        }
        self.games
            .sort_by_cached_key(|game| game.name.to_lowercase());
        Ok(self)
    }

    /// Marks this catalog as freshly fetched from the routing API.
    pub fn with_live_metadata(mut self, fetched_at_label: impl Into<String>) -> Self {
        self.is_live = true;
        self.cached_age_secs = Some(0);
        self.fetched_at_label = fetched_at_label.into();
        self
    }

    /// Finds a game by ID.
    pub fn find(&self, id: &str) -> Option<&Game> {
        self.games.iter().find(|game| game.id == id)
    }

    /// Returns human-readable freshness text for the catalog header.
    pub fn age_summary(&self) -> String {
        if self.is_live {
            return format!("Live catalog · {}", self.revision);
        }
        match self.cached_age_secs {
            Some(0) | None => {
                if self.fetched_at_label.is_empty() {
                    "Saved on this PC · Offline library".into()
                } else {
                    format!("{} · Offline library", self.fetched_at_label)
                }
            }
            Some(secs) if secs < 60 => format!("Cached {}s ago · Offline library", secs),
            Some(secs) if secs < 3600 => format!("Cached {} min ago · Offline library", secs / 60),
            Some(secs) => format!("Cached {}h ago · Offline library", secs / 3600),
        }
    }
}

impl Game {
    /// Matches a space-separated multi-term query case-insensitively against name, genre, publisher, and ID.
    pub fn matches(&self, query: &str) -> bool {
        let haystack = format!(
            "{} {} {} {}",
            self.name, self.genre, self.publisher, self.id
        )
        .to_lowercase();
        query
            .split_whitespace()
            .all(|word| haystack.contains(&word.to_lowercase()))
    }

    /// Returns whether the live catalog reports an approved Windows routing profile.
    pub fn is_profile_approved(&self) -> bool {
        self.routing_status == "profile_approved"
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArtVariant {
    Cover,
    Hero,
}

/// Decoded RGBA image buffers ready for upload to `egui` textures on the UI thread.
#[derive(Default)]
pub struct DecodedArt {
    pub covers: HashMap<&'static str, ColorImage>,
    pub heroes: HashMap<&'static str, ColorImage>,
    pub welcome_hero: Option<ColorImage>,
    pub flagg_mark: Option<ColorImage>,
}

impl DecodedArt {
    pub fn decode_hero_art() -> Self {
        Self {
            welcome_hero: decode_image(WELCOME_HERO_BYTES, image::ImageFormat::Jpeg, 1176, 608),
            flagg_mark: decode_image(FLAGG_MARK_PNG, image::ImageFormat::Png, 64, 64),
            ..Self::default()
        }
    }

    pub fn decode_banners() -> Self {
        Self {
            heroes: hero_artwork().collect(),
            ..Self::default()
        }
    }

    pub fn decode_game_covers() -> Self {
        Self {
            covers: artwork().collect(),
            ..Self::default()
        }
    }
}

/// Uploaded GPU texture store with graceful fallback support.
#[derive(Default)]
pub struct ArtStore {
    covers: HashMap<&'static str, TextureHandle>,
    heroes: HashMap<&'static str, TextureHandle>,
    welcome_hero: Option<TextureHandle>,
    flagg_mark: Option<TextureHandle>,
}

impl ArtStore {
    /// Uploads decoded off-thread image buffers into `egui` textures.
    pub fn upload(&mut self, context: &egui::Context, decoded: DecodedArt) {
        for (key, img) in decoded.covers {
            self.covers.insert(
                key,
                context.load_texture(format!("cover:{key}"), img, TextureOptions::LINEAR),
            );
        }
        for (key, img) in decoded.heroes {
            self.heroes.insert(
                key,
                context.load_texture(format!("hero:{key}"), img, TextureOptions::LINEAR),
            );
        }
        if let Some(img) = decoded.welcome_hero {
            self.welcome_hero =
                Some(context.load_texture("hero:welcome", img, TextureOptions::LINEAR));
        }
        if let Some(img) = decoded.flagg_mark {
            self.flagg_mark =
                Some(context.load_texture("brand:flagg_mark", img, TextureOptions::LINEAR));
        }
    }

    pub fn cover(&self, game_id: &str) -> Option<&TextureHandle> {
        self.covers.get(game_id)
    }

    pub fn hero(&self, game_id: &str) -> Option<&TextureHandle> {
        self.heroes
            .get(game_id)
            .or_else(|| self.covers.get(game_id))
    }

    pub fn welcome_hero(&self) -> Option<&TextureHandle> {
        self.welcome_hero
            .as_ref()
            .or_else(|| self.hero("counter-strike-2"))
    }

    pub fn flagg_mark(&self) -> Option<&TextureHandle> {
        self.flagg_mark.as_ref()
    }

    pub fn get(&self, game_id: &str, variant: ArtVariant) -> Option<&TextureHandle> {
        match variant {
            ArtVariant::Cover => self.cover(game_id),
            ArtVariant::Hero => self.hero(game_id),
        }
    }
}

fn decode_image(
    bytes: &[u8],
    format: image::ImageFormat,
    max_w: u32,
    max_h: u32,
) -> Option<ColorImage> {
    let decoded = image::load_from_memory_with_format(bytes, format).ok()?;
    let image = if decoded.width() > max_w || decoded.height() > max_h {
        decoded.thumbnail(max_w, max_h)
    } else {
        decoded
    }
    .into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
}

/// Decodes all 16 bundled WebP game cover images.
pub fn artwork() -> impl Iterator<Item = (&'static str, ColorImage)> {
    macro_rules! art {
        ($($id:literal),+ $(,)?) => {
            [$(($id, include_bytes!(concat!("../../../web/public/art/games/", $id, ".webp")).as_slice())),+]
        };
    }
    art!(
        "apex-legends",
        "call-of-duty-warzone",
        "counter-strike-2",
        "destiny-2",
        "dota-2",
        "fortnite",
        "league-of-legends",
        "marvel-rivals",
        "overwatch",
        "pubg-battlegrounds",
        "rainbow-six-siege",
        "roblox",
        "rocket-league",
        "the-finals",
        "valorant",
        "warframe",
    )
    .into_iter()
    .filter_map(|(id, bytes)| {
        decode_image(bytes, image::ImageFormat::WebP, 420, 240).map(|img| (id, img))
    })
}

/// Decodes all 16 cropped JPEG hero banners matching Figma's `1176x212` placements.
pub fn hero_artwork() -> impl Iterator<Item = (&'static str, ColorImage)> {
    macro_rules! hero {
        ($($id:literal),+ $(,)?) => {
            [$(($id, include_bytes!(concat!("../../../docs/design/windows/art/", $id, "-1176x212.jpg")).as_slice())),+]
        };
    }
    hero!(
        "apex-legends",
        "call-of-duty-warzone",
        "counter-strike-2",
        "destiny-2",
        "dota-2",
        "fortnite",
        "league-of-legends",
        "marvel-rivals",
        "overwatch",
        "pubg-battlegrounds",
        "rainbow-six-siege",
        "roblox",
        "rocket-league",
        "the-finals",
        "valorant",
        "warframe",
    )
    .into_iter()
    .filter_map(|(id, bytes)| {
        decode_image(bytes, image::ImageFormat::Jpeg, 1176, 212).map(|img| (id, img))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundles_art_for_every_windows_game_and_filters_other_platforms() {
        let catalog = Catalog::bundled();
        let art: HashSet<_> = artwork().map(|(key, _)| key).collect();
        let heroes: HashSet<_> = hero_artwork().map(|(key, _)| key).collect();
        assert_eq!(catalog.games.len(), 16);
        assert_eq!(art.len(), catalog.games.len());
        assert_eq!(heroes.len(), catalog.games.len());
        assert!(
            catalog
                .games
                .iter()
                .all(|game| art.contains(game.id.as_str()) && heroes.contains(game.id.as_str()))
        );
        assert!(catalog.games.iter().all(|game| game.id != "pubg-mobile"));
        assert!(
            decode_image(WELCOME_HERO_BYTES, image::ImageFormat::Jpeg, 1176, 608).is_some(),
            "welcome hero JPEG must decode cleanly"
        );
        assert!(
            decode_image(FLAGG_MARK_PNG, image::ImageFormat::Png, 64, 64).is_some(),
            "Flagg brand mark PNG must decode cleanly"
        );
    }

    #[test]
    fn search_matches_multiple_terms_case_insensitively() {
        let catalog = Catalog::bundled();
        let matched: Vec<_> = catalog
            .games
            .iter()
            .filter(|game| game.matches("  STRIKE tactical valve "))
            .map(|game| game.id.as_str())
            .collect();
        assert_eq!(matched, ["counter-strike-2"]);
    }

    #[test]
    fn install_hints_cover_all_16_windows_titles() {
        let catalog = Catalog::bundled();
        for game in &catalog.games {
            let hint = install_hint(&game.id);
            assert_ne!(hint.game_id, "unknown", "missing hint for {}", game.id);
            assert!(!hint.executable_names.is_empty());
        }
    }
}
