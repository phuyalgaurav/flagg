use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

pub const FREE_ALLOWANCE_SECONDS: u32 = 3600;
pub const LOW_BALANCE_WARNING_SECONDS: u32 = 300;
pub const MAX_DEVICES: u8 = 3;
pub const MAX_OPTIMIZED_SESSIONS: u8 = 1;

pub const WEBSITE_PRICING_URL: &str = "https://flagg.dankey.tech/pricing";
pub const WEBSITE_ACCOUNT_URL: &str = "https://flagg.dankey.tech/account";
pub const WEBSITE_SUPPORT_URL: &str = "https://flagg.dankey.tech/support";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebsitePlan {
    pub id: &'static str,
    pub name: &'static str,
    pub price_label: &'static str,
    pub days: u16,
    pub amount_minor: u32,
}

/// Authoritative website pass catalog from `docs/product/contract.json`.
pub const WEBSITE_PLANS: &[WebsitePlan] = &[
    WebsitePlan {
        id: "weekly",
        name: "Weekly pass",
        price_label: "NPR 149",
        days: 7,
        amount_minor: 14900,
    },
    WebsitePlan {
        id: "monthly",
        name: "Monthly pass",
        price_label: "NPR 299",
        days: 30,
        amount_minor: 29900,
    },
    WebsitePlan {
        id: "half-year",
        name: "180-day pass",
        price_label: "NPR 999",
        days: 180,
        amount_minor: 99900,
    },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Page {
    #[default]
    Home,
    Games,
    Activity,
    Account,
}

pub const COMPACT_WIDTH_BREAKPOINT: f32 = 1040.0;

impl Page {
    pub const ALL: [Self; 4] = [Self::Home, Self::Games, Self::Activity, Self::Account];

    pub fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Games => "Games",
            Self::Activity => "Activity",
            Self::Account => "Account",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AuthFlowState {
    #[default]
    Welcome,
    Consent,
    BrowserAuth {
        returning: bool,
    },
    Verifying,
    AuthCanceled,
    AuthOffline,
    AuthFailure(SignInFailure),
    AuthExpired,
    SignedOut,
    SignedIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignInFailure {
    VerificationUnavailable,
    AccountVerification,
    Browser,
    Canceled,
    TimedOut,
    SiteUnavailable,
    DeviceLimit,
    LocalStorage,
}

impl AuthFlowState {
    pub fn is_signed_in(&self) -> bool {
        matches!(self, Self::SignedIn)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrendDays {
    #[default]
    Days7,
    Days30,
}

impl TrendDays {
    pub fn count(self) -> u16 {
        match self {
            Self::Days7 => 7,
            Self::Days30 => 30,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GamesFilter {
    #[default]
    All,
    Installed,
    Favorites,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum GamesSubPage {
    #[default]
    Library,
    FullCatalog,
    GameDetail,
    RegionPicker,
    RelayPicker,
    MissingInstall,
    LocateGame,
    LocatedVerified,
    RouteWorkflow,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActivityTab {
    #[default]
    Sessions,
    Checks,
    All,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum ActivitySubPage {
    #[default]
    List,
    RouteCheckReport {
        check_id: String,
    },
    SessionReport {
        session_id: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccountSubPage {
    #[default]
    Overview,
    Passes,
    WebAccount,
    WebsiteHandoff,
    RestoreAccess,
    SwitchAccount,
    Devices,
    DeviceLimit,
    RemoveDevice {
        device_id: String,
    },
    DeviceRemoved,
    SessionLimit,
    SignOutConfirm,
    Settings,
    Appearance,
    Accessibility,
    Tray,
    Support,
    ServiceStatus,
    Diagnostics,
    UpdateAndRepair,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ThemeId {
    #[default]
    NightShift,
    Midnight,
    Ember,
    Arcade,
    Custom,
}

impl ThemeId {
    #[cfg(test)]
    pub const ALL: [Self; 5] = [
        Self::NightShift,
        Self::Midnight,
        Self::Ember,
        Self::Arcade,
        Self::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::NightShift => "Night Shift",
            Self::Midnight => "Midnight",
            Self::Ember => "Ember",
            Self::Arcade => "Arcade",
            Self::Custom => "Custom",
        }
    }
}

/// Validates a `#RRGGBB` hex color and ensures readable WCAG 2.1 contrast on dark Flagg surfaces.
pub fn validate_custom_accent_hex(input: &str) -> Result<[u8; 3], &'static str> {
    let trimmed = input.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Use six hexadecimal digits, for example #DEFC6C.");
    }
    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| "Invalid red channel.")?;
    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| "Invalid green channel.")?;
    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| "Invalid blue channel.")?;

    let surface_lum = relative_luminance(0x1A, 0x1D, 0x22);
    let accent_lum = relative_luminance(r, g, b);
    let surface_contrast = contrast_ratio(accent_lum, surface_lum);

    let dark_ink_lum = relative_luminance(0x17, 0x19, 0x1C);
    let light_ink_lum = relative_luminance(0xF3, 0xF5, 0xF7);
    let ink_contrast =
        contrast_ratio(accent_lum, dark_ink_lum).max(contrast_ratio(accent_lum, light_ink_lum));

    if surface_contrast < 4.5 || ink_contrast < 4.5 {
        return Err("Choose an accent color with higher contrast on dark surfaces.");
    }
    Ok([r, g, b])
}

pub fn relative_luminance(r: u8, g: u8, b: u8) -> f32 {
    fn channel(v: u8) -> f32 {
        let s = v as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

pub fn contrast_ratio(lum_a: f32, lum_b: f32) -> f32 {
    let (hi, lo) = if lum_a >= lum_b {
        (lum_a, lum_b)
    } else {
        (lum_b, lum_a)
    };
    (hi + 0.05) / (lo + 0.05)
}

pub fn normalize_hex_string(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelayPreference {
    #[default]
    #[serde(alias = "Singapore")]
    Auto,
    // Keep the serialized value used by earlier previews.
    India,
    Location {
        id: String,
        label: String,
    },
}

impl RelayPreference {
    pub fn wire_value(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::India => "in",
            Self::Location { id, .. } => id,
        }
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Auto => "Automatic",
            Self::India => "India",
            Self::Location { label, .. } => label,
        }
    }
}

pub fn game_region_label(region: &str) -> &'static str {
    match region {
        "" => "Choose a region",
        "auto" => "Automatic region",
        "sg" => "Singapore",
        "in" => "Mumbai",
        _ => "Selected region",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorCode {
    AuthRequired,
    AccessExhausted,
    DeviceLimit,
    SessionConflict,
    ServiceUnavailable,
    ProfileUnsupported,
    RegionUnavailable,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AuthRequired => "AUTH_REQUIRED",
            Self::AccessExhausted => "ACCESS_EXHAUSTED",
            Self::DeviceLimit => "DEVICE_LIMIT",
            Self::SessionConflict => "SESSION_CONFLICT",
            Self::ServiceUnavailable => "SERVICE_UNAVAILABLE",
            Self::ProfileUnsupported => "PROFILE_UNSUPPORTED",
            Self::RegionUnavailable => "REGION_UNAVAILABLE",
        }
    }

    pub fn user_message(self) -> &'static str {
        match self {
            Self::AuthRequired => "Sign in with Google to verify your routing access.",
            Self::AccessExhausted => {
                "Your lifetime free hour has been used. Manage passes on the Flagg website."
            }
            Self::DeviceLimit => {
                "All 3 device slots are in use. Remove a device before registering this PC."
            }
            Self::SessionConflict => {
                "Flagg is already connected on another device. Disconnect there first."
            }
            Self::ServiceUnavailable => {
                "Flagg couldn't reach its Windows routing service. Repair or check status."
            }
            Self::ProfileUnsupported => {
                "This game or destination has no approved Windows routing profile yet."
            }
            Self::RegionUnavailable => {
                "No eligible relay is available for the selected game-server region and relay."
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntitlementState {
    FreeTier {
        remaining_seconds: u32,
        total_seconds: u32,
    },
    PaidPass {
        plan_name: String,
        days_total: u16,
        expires_at_label: String,
        remaining_hours: u32,
    },
    ExpiredPass {
        plan_name: String,
        expired_at_label: String,
        free_remaining_seconds: u32,
    },
}

impl Default for EntitlementState {
    fn default() -> Self {
        Self::FreeTier {
            remaining_seconds: FREE_ALLOWANCE_SECONDS,
            total_seconds: FREE_ALLOWANCE_SECONDS,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredDevice {
    pub id: String,
    pub label: String,
    pub platform: String,
    pub last_active: String,
    pub is_current_pc: bool,
    pub active_session: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AccessCheckState {
    #[default]
    Idle,
    Checking,
    Confirmed {
        at_label: String,
    },
    Offline {
        last_confirmed_at: Option<String>,
        error: String,
    },
    WrongAccount {
        expected_hint: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountSnapshot {
    pub signed_in: bool,
    pub account_id: String,
    pub display_name: String,
    pub entitlement: EntitlementState,
    /// Lifetime free balance tracked independently so active passes leave unused free seconds intact.
    pub free_remaining_seconds: u32,
    pub free_balance_known: bool,
    pub devices: Vec<RegisteredDevice>,
    pub max_devices: u8,
    pub active_sessions_count: u8,
    pub max_sessions: u8,
    pub active_session_device: Option<String>,
    pub access_check: AccessCheckState,
    pub last_confirmed_at: Option<String>,
}

impl Default for AccountSnapshot {
    fn default() -> Self {
        Self {
            signed_in: false,
            account_id: String::new(),
            display_name: "Flagg player".into(),
            entitlement: EntitlementState::default(),
            free_remaining_seconds: FREE_ALLOWANCE_SECONDS,
            free_balance_known: true,
            devices: vec![RegisteredDevice {
                id: "dev-this-pc".into(),
                label: "This PC".into(),
                platform: "Windows".into(),
                last_active: "Active now".into(),
                is_current_pc: true,
                active_session: false,
            }],
            max_devices: MAX_DEVICES,
            active_sessions_count: 0,
            max_sessions: MAX_OPTIMIZED_SESSIONS,
            active_session_device: None,
            access_check: AccessCheckState::Idle,
            last_confirmed_at: None,
        }
    }
}

impl AccountSnapshot {
    pub fn plan_label(&self) -> &str {
        match &self.entitlement {
            EntitlementState::FreeTier { .. } => "Free tier",
            EntitlementState::PaidPass { plan_name, .. } => plan_name.as_str(),
            EntitlementState::ExpiredPass { .. } => "Expired pass",
        }
    }

    pub fn active_pass(&self) -> bool {
        matches!(self.entitlement, EntitlementState::PaidPass { .. })
    }

    /// Highlights paid passes within 72h of expiry; switches to hours below 24h.
    pub fn is_pass_expiring_soon(&self) -> bool {
        matches!(
            self.entitlement,
            EntitlementState::PaidPass {
                remaining_hours,
                ..
            } if remaining_hours <= 72
        )
    }

    pub fn is_low_free_balance(&self) -> bool {
        !self.active_pass()
            && self.free_balance_known
            && self.free_remaining_seconds > 0
            && self.free_remaining_seconds <= LOW_BALANCE_WARNING_SECONDS
    }

    pub fn is_exhausted(&self) -> bool {
        !self.active_pass() && self.free_balance_known && self.free_remaining_seconds == 0
    }

    pub fn has_usable_access(&self) -> bool {
        !self.is_exhausted()
    }

    pub fn remaining_display(&self) -> String {
        match &self.entitlement {
            EntitlementState::PaidPass {
                remaining_hours, ..
            } => {
                if *remaining_hours < 24 {
                    let hrs = (*remaining_hours).max(1);
                    if hrs == 1 {
                        "1 hour remaining".into()
                    } else {
                        format!("{hrs} hours remaining")
                    }
                } else {
                    let days = remaining_hours / 24;
                    if days == 1 {
                        "1 day remaining".into()
                    } else {
                        format!("{days} days remaining")
                    }
                }
            }
            EntitlementState::FreeTier { .. } | EntitlementState::ExpiredPass { .. } => {
                self.free_balance_display()
            }
        }
    }

    pub fn free_balance_display(&self) -> String {
        if self.free_balance_known {
            format_duration_short(self.free_remaining_seconds)
        } else {
            "Balance unavailable".into()
        }
    }

    pub fn progress_fraction(&self) -> f32 {
        if !self.active_pass() && !self.free_balance_known {
            return 0.0;
        }
        match &self.entitlement {
            EntitlementState::PaidPass {
                days_total,
                remaining_hours,
                ..
            } => {
                let total_h = (*days_total as f32 * 24.0).max(1.0);
                (*remaining_hours as f32 / total_h).clamp(0.0, 1.0)
            }
            EntitlementState::FreeTier { total_seconds, .. } => {
                let denom = (*total_seconds).max(1) as f32;
                (self.free_remaining_seconds as f32 / denom).clamp(0.0, 1.0)
            }
            EntitlementState::ExpiredPass { .. } => {
                (self.free_remaining_seconds as f32 / FREE_ALLOWANCE_SECONDS as f32).clamp(0.0, 1.0)
            }
        }
    }

    /// Monotonically decrements free allowance ONLY when not using an active paid pass.
    pub fn consume_free_seconds(&mut self, delta: u32) {
        if self.active_pass() {
            return;
        }
        self.free_remaining_seconds = self.free_remaining_seconds.saturating_sub(delta);
        match &mut self.entitlement {
            EntitlementState::FreeTier {
                remaining_seconds, ..
            } => {
                *remaining_seconds = self.free_remaining_seconds;
            }
            EntitlementState::ExpiredPass {
                free_remaining_seconds,
                ..
            } => {
                *free_remaining_seconds = self.free_remaining_seconds;
            }
            EntitlementState::PaidPass { .. } => {}
        }
    }
}

pub fn format_duration_short(seconds: u32) -> String {
    if seconds == 0 {
        return "0 min".into();
    }
    if seconds < 60 {
        return format!("{seconds}s");
    }
    let mins = seconds / 60;
    let rem_s = seconds % 60;
    if mins >= 60 {
        let hrs = mins / 60;
        let rem_m = mins % 60;
        if rem_m == 0 {
            format!("{hrs}h")
        } else {
            format!("{hrs}h {rem_m}m")
        }
    } else if rem_s == 0 || mins >= 5 {
        format!("{mins} min")
    } else {
        format!("{mins}m {rem_s:02}s")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrendCohort {
    pub game_id: String,
    pub game_name: String,
    pub game_region: String,
    pub relay_label: String,
    pub device_label: String,
    pub policy_revision: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrendPoint {
    pub date_label: String,
    pub pairs: u32,
    pub direct_median_ms: Option<f32>,
    pub flagg_median_ms: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathMetrics {
    pub median_ms: Option<f32>,
    pub p95_ms: Option<f32>,
    pub jitter_ms: Option<f32>,
    pub sent: u32,
    pub on_time_replies: u32,
}

impl PathMetrics {
    pub fn loss_percent(&self) -> Option<f32> {
        if self.sent == 0 {
            return None;
        }
        let lost = self.sent.saturating_sub(self.on_time_replies);
        Some((lost as f32 * 100.0) / self.sent as f32)
    }

    pub fn loss_label(&self) -> String {
        match self.loss_percent() {
            Some(pct) => format!("{pct:.0}% ({}/{})", self.on_time_replies, self.sent),
            None => "Unavailable".into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RouteComparisonSnapshot {
    pub attempt_id: u64,
    pub game_id: String,
    pub game_name: String,
    pub game_region: String,
    pub relay_id: Option<String>,
    pub relay_label: Option<String>,
    pub comparable_target: String,
    pub policy_revision: String,
    pub checked_at_label: String,
    pub direct: PathMetrics,
    pub flagg: Option<PathMetrics>,
    pub paired_diff_ms: Option<f32>,
    pub recommendation_reason: String,
    pub direct_won: bool,
    pub is_sample_data: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HomeAnalytics {
    pub days: TrendDays,
    pub loading: bool,
    pub offline: bool,
    pub is_sample_data: bool,
    pub error: Option<String>,
    pub last_updated: Option<String>,
    pub zone: String,
    pub cohort: Option<TrendCohort>,
    pub points_7d: Vec<TrendPoint>,
    pub points_30d: Vec<TrendPoint>,
    pub latest_check: Option<RouteComparisonSnapshot>,
    pub recent_session_ids: Vec<String>,
}

impl Default for HomeAnalytics {
    fn default() -> Self {
        Self {
            days: TrendDays::Days7,
            loading: false,
            offline: false,
            is_sample_data: false,
            error: None,
            last_updated: None,
            zone: "Asia/Kathmandu".into(),
            cohort: None,
            points_7d: Vec::new(),
            points_30d: Vec::new(),
            latest_check: None,
            recent_session_ids: Vec::new(),
        }
    }
}

impl HomeAnalytics {
    pub fn active_points(&self) -> &[TrendPoint] {
        match self.days {
            TrendDays::Days7 => &self.points_7d,
            TrendDays::Days30 => &self.points_30d,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct RelayLocation {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledGameInfo {
    pub game_id: String,
    pub install_path: String,
    pub launcher: String,
    pub verified_by_user: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameSelection {
    pub game_id: Option<String>,
    pub game_region: String,
    pub relay_preference: RelayPreference,
    pub approved_regions: Vec<String>,
    pub regions_loading: bool,
    pub regions_error: Option<String>,
    pub relay_locations: Option<Vec<RelayLocation>>,
    pub relay_location_request: u64,
    pub unavailable_selected_relay: Option<String>,
    pub installed_games: HashMap<String, InstalledGameInfo>,
}

impl Default for GameSelection {
    fn default() -> Self {
        let mut installed_games = HashMap::new();
        installed_games.insert(
            "counter-strike-2".into(),
            InstalledGameInfo {
                game_id: "counter-strike-2".into(),
                install_path: "Steam\\steamapps\\common\\Counter-Strike Global Offensive".into(),
                launcher: "Steam".into(),
                verified_by_user: false,
            },
        );
        installed_games.insert(
            "valorant".into(),
            InstalledGameInfo {
                game_id: "valorant".into(),
                install_path: "Riot Games\\VALORANT".into(),
                launcher: "Riot Client".into(),
                verified_by_user: false,
            },
        );
        installed_games.insert(
            "apex-legends".into(),
            InstalledGameInfo {
                game_id: "apex-legends".into(),
                install_path: "Steam\\steamapps\\common\\Apex Legends".into(),
                launcher: "Steam".into(),
                verified_by_user: false,
            },
        );
        Self {
            game_id: Some("counter-strike-2".into()),
            game_region: "sg".into(),
            relay_preference: RelayPreference::Auto,
            approved_regions: vec!["sg".into(), "in".into()],
            regions_loading: false,
            regions_error: None,
            relay_locations: None,
            relay_location_request: 0,
            unavailable_selected_relay: None,
            installed_games,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoutingPhase {
    #[default]
    Idle,
    PermissionRequired,
    SetupDeclined,
    InstallingService,
    Preparing,
    Measuring,
    Ready,
    DirectBest,
    NoEvidence,
    Unsupported,
    Starting,
    Connected,
    DuringRecheck,
    DirectSession,
    GameOpened,
    Degraded,
    Reconnecting,
    Stopping,
    ServiceUnavailable,
    LowBalance,
    Exhausted,
    AccessDenied,
}

impl RoutingPhase {
    pub fn is_session_active(self) -> bool {
        matches!(
            self,
            Self::Starting
                | Self::Connected
                | Self::DuringRecheck
                | Self::GameOpened
                | Self::Degraded
                | Self::Reconnecting
                | Self::LowBalance
                | Self::Stopping
        )
    }

    pub fn is_connected_forwarding(self) -> bool {
        matches!(
            self,
            Self::Connected
                | Self::DuringRecheck
                | Self::GameOpened
                | Self::Degraded
                | Self::LowBalance
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "No active session",
            Self::PermissionRequired => "Setup required",
            Self::SetupDeclined => "Setup canceled",
            Self::InstallingService => "Installing setup",
            Self::Preparing => "Preparing check",
            Self::Measuring => "Checking connection",
            Self::Ready => "Flagg is ready",
            Self::DirectBest => "Connection checked",
            Self::NoEvidence => "Not enough route data",
            Self::Unsupported => "Route unavailable",
            Self::Starting => "Starting",
            Self::Connected
            | Self::DuringRecheck
            | Self::GameOpened
            | Self::DirectSession
            | Self::LowBalance => "Connected",
            Self::Degraded => "Connection degraded",
            Self::Reconnecting => "Reconnecting",
            Self::Stopping => "Disconnecting",
            Self::ServiceUnavailable => "Service unavailable",
            Self::Exhausted => "Free time used",
            Self::AccessDenied => "Access denied",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BillingBasis {
    #[default]
    Free,
    PaidPass,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveSessionState {
    pub comparison_session: bool,
    pub session_id: Option<String>,
    pub request_id: String,
    pub game_id: String,
    pub game_name: String,
    pub game_region: String,
    pub relay_id: String,
    pub relay_label: String,
    pub forwarding_confirmed: bool,
    pub elapsed_seconds: u32,
    pub started_at: Option<Instant>,
    pub last_tick_at: Option<Instant>,
    pub billing_basis: BillingBasis,
    pub process_verified: bool,
    pub degraded_reason: Option<String>,
    pub reconnecting_reason: Option<String>,
    pub five_min_warning_shown: bool,
    pub five_min_warning_dismissed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectSessionState {
    pub game_id: String,
    pub game_region: String,
    pub started_at: Instant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelayTrafficDetails {
    pub sent_bytes: u64,
    pub received_bytes: u64,
    pub last_reply_age_ms: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelayTraffic {
    pub sent: u64,
    pub received: u64,
    pub details: Option<RelayTrafficDetails>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelayIssue {
    WindowsServiceUnavailable,
    TunnelMissing,
    WindowsForwardingUnconfirmed,
    AuthorityUnavailable,
    AuthorizationEnded,
    RenewalUnconfirmed,
}

impl RelayIssue {
    pub fn description(self) -> &'static str {
        match self {
            Self::WindowsServiceUnavailable => {
                "The Windows routing service is unavailable or its driver is unhealthy."
            }
            Self::TunnelMissing => "Windows no longer reports this session’s relay tunnel.",
            Self::WindowsForwardingUnconfirmed => {
                "Windows reports the tunnel but could not confirm game forwarding."
            }
            Self::AuthorityUnavailable => {
                "Flagg could not check the relay authorization with its server."
            }
            Self::AuthorizationEnded => {
                "The relay server no longer reports a valid forwarding authorization."
            }
            Self::RenewalUnconfirmed => {
                "Flagg could not confirm renewal of the relay authorization."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionSample {
    ServiceResponse {
        ms: u32,
    },
    ServiceUnreachable,
    Relay {
        traffic: Option<RelayTraffic>,
        issue: Option<RelayIssue>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AfterStop {
    Connect,
    PlayDirect,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoutingState {
    pub phase: RoutingPhase,
    pub attempt_id: u64,
    pub active_request_id: Option<String>,
    pub start_step: u8,
    pub probe_progress: f32,
    pub probes_completed: u32,
    pub probes_total: u32,
    pub comparison: Option<RouteComparisonSnapshot>,
    pub active_session: Option<ActiveSessionState>,
    pub direct_session: Option<DirectSessionState>,
    pub connection_sample: Option<ConnectionSample>,
    pub connection_sample_at: Option<Instant>,
    pub last_relay_traffic: Option<(Instant, RelayTraffic)>,
    next_connection_sample: Option<Instant>,
    connection_sample_pending: bool,
    connect_requested: bool,
    route_replanned: bool,
    eligible_relay: Option<String>,
    after_stop: Option<AfterStop>,
    pub error_code: Option<ErrorCode>,
    pub error_detail: Option<String>,
}

impl RoutingState {
    pub fn advance_attempt(&mut self) -> u64 {
        self.attempt_id = self.attempt_id.wrapping_add(1);
        self.active_request_id = None;
        self.probe_progress = 0.0;
        self.probes_completed = 0;
        self.start_step = 0;
        self.comparison = None;
        self.connection_sample = None;
        self.connection_sample_at = None;
        self.last_relay_traffic = None;
        self.next_connection_sample = None;
        self.connection_sample_pending = false;
        self.connect_requested = false;
        self.route_replanned = false;
        self.eligible_relay = None;
        self.after_stop = None;
        self.error_code = None;
        self.error_detail = None;
        self.attempt_id
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionOutcome {
    Confirmed,
    /// Present for Activity rendering of direct-play sessions; live Flagg records use Confirmed/Interrupted/Provisional.
    #[allow(dead_code)]
    Direct,
    Interrupted,
    Provisional,
}

impl SessionOutcome {
    pub fn label(self) -> &'static str {
        match self {
            Self::Confirmed => "Confirmed forwarding",
            Self::Direct => "Direct play",
            Self::Interrupted => "Interrupted",
            Self::Provisional => "Provisional",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SessionRecord {
    pub id: String,
    pub game_id: String,
    pub game_name: String,
    pub platform: String,
    pub game_region: String,
    pub relay_label: String,
    pub outcome: SessionOutcome,
    pub forwarded_seconds: Option<u32>,
    pub started_label: String,
    pub interval_label: String,
    pub linked_check_id: Option<String>,
    pub comparison: Option<RouteComparisonSnapshot>,
    pub is_sample_data: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckOutcome {
    FlaggReady,
    DirectBest,
    InsufficientEvidence,
    Unavailable,
}

impl CheckOutcome {
    pub fn label(self) -> &'static str {
        match self {
            Self::FlaggReady => "Flagg ready",
            Self::DirectBest => "Direct connection",
            Self::InsufficientEvidence => "No result",
            Self::Unavailable => "Unavailable",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RouteCheckRecord {
    pub id: String,
    pub game_id: String,
    pub game_name: String,
    pub platform: String,
    pub game_region: String,
    pub relay_label: String,
    pub outcome: CheckOutcome,
    pub measured_label: String,
    pub comparison: RouteComparisonSnapshot,
    pub is_sample_data: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActivityFilters {
    pub game_id: Option<String>,
    pub platform: Option<String>,
    pub game_region: Option<String>,
    pub status: Option<String>,
    pub days: TrendDays,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActivityState {
    pub tab: ActivityTab,
    pub filters: ActivityFilters,
    pub sessions: Vec<SessionRecord>,
    pub checks: Vec<RouteCheckRecord>,
    pub is_sample_data: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub favorites: HashSet<String>,
    pub theme: ThemeId,
    pub custom_accent_hex: String,
    pub larger_text: bool,
    pub high_contrast: bool,
    pub reduced_motion: bool,
    pub launch_at_startup: bool,
    pub keep_paid_route_in_tray: bool,
    pub analytics_enabled: bool,
    pub window_size: [f32; 2],
    pub installed_paths: HashMap<String, String>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            favorites: HashSet::new(),
            theme: ThemeId::NightShift,
            custom_accent_hex: "#DEFC6C".into(),
            larger_text: false,
            high_contrast: false,
            reduced_motion: false,
            launch_at_startup: false,
            keep_paid_route_in_tray: false,
            analytics_enabled: true,
            window_size: [1200.0, 800.0],
            installed_paths: HashMap::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum WebsiteHandoffState {
    #[default]
    Idle,
    OpenPrompt {
        target_url: String,
    },
    Returned {
        target_url: String,
    },
    OpenFailed {
        target_url: String,
        error: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum DeviceRemovalState {
    #[default]
    Idle,
    Confirm {
        device_id: String,
    },
    Pending {
        device_id: String,
    },
    Available {
        removed_label: String,
        slots_used: u8,
    },
    Failed {
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagnosticsExportOutcome {
    Saved { path_display: String },
    Canceled,
    WriteFailed { reason: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum UpdatePhase {
    #[default]
    Idle,
    ConfirmInstall,
    Installing {
        step: u8,
    },
    BlockedActiveSession,
    Failed {
        message: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum RepairPhase {
    #[default]
    Idle,
    Running,
    Ready,
    Failed {
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelayStatusItem {
    pub id: String,
    pub region: String,
    pub label: String,
    pub location_label: Option<String>,
    pub agent_reporting: bool,
    pub forwarding_ready: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceSnapshot {
    pub installed: bool,
    pub running: bool,
    pub driver_healthy: bool,
    pub service_epoch: u64,
    pub last_sequence: u64,
    pub app_version: String,
    pub os_label: String,
    pub relays: Vec<RelayStatusItem>,
    pub relays_loading: bool,
    pub relays_stale: bool,
    pub relays_error: Option<String>,
    pub last_error: Option<ErrorCode>,
    pub last_error_detail: Option<String>,
    pub needs_reconcile: bool,
}

impl Default for ServiceSnapshot {
    fn default() -> Self {
        Self {
            installed: true,
            running: true,
            driver_healthy: true,
            service_epoch: 1,
            last_sequence: 0,
            app_version: "Flagg 0.1.0".into(),
            os_label: "Windows 11".into(),
            relays: vec![RelayStatusItem {
                id: "in-blr-01".into(),
                region: "in".into(),
                label: "India".into(),
                location_label: None,
                agent_reporting: true,
                forwarding_ready: true,
            }],
            relays_loading: false,
            relays_stale: false,
            relays_error: None,
            last_error: None,
            last_error_detail: None,
            needs_reconcile: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeEditorState {
    pub preview_theme: ThemeId,
    pub custom_hex_input: String,
    pub custom_hex_error: Option<String>,
    pub saved_notice: bool,
}

impl Default for ThemeEditorState {
    fn default() -> Self {
        Self {
            preview_theme: ThemeId::NightShift,
            custom_hex_input: "#DEFC6C".into(),
            custom_hex_error: None,
            saved_notice: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticsState {
    pub opt_in_confirmed: bool,
    pub correlation_id: String,
    pub preview_text: String,
    pub export_outcome: Option<DiagnosticsExportOutcome>,
}

impl Default for DiagnosticsState {
    fn default() -> Self {
        Self {
            opt_in_confirmed: true,
            correlation_id: "flg-diag-8421".into(),
            preview_text: "App: Flagg 0.1.0\nOS: Windows 11\nService epoch: 1\nRouting phase: Idle\nSensitive tokens, emails, raw IPs, and user paths are redacted.".into(),
            export_outcome: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateState {
    pub available_version: Option<String>,
    pub release_notes: String,
    pub phase: UpdatePhase,
    pub repair_phase: RepairPhase,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            available_version: Some("1.1.0".into()),
            release_notes: "Includes fixes for reconnect recovery and route reporting.".into(),
            phase: UpdatePhase::Idle,
            repair_phase: RepairPhase::Idle,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransientUi {
    pub page: Page,
    pub games_subpage: GamesSubPage,
    pub activity_subpage: ActivitySubPage,
    pub account_subpage: AccountSubPage,
    pub games_filter: GamesFilter,
    pub search_query: String,
    pub catalog_offline: bool,
    pub catalog_loading: bool,
    pub catalog_error: Option<String>,
    pub home_loading: bool,
    pub home_offline: bool,
    pub locate_game_id: Option<String>,
    pub locate_path_input: String,
    pub locate_error: Option<String>,
    pub website_handoff: WebsiteHandoffState,
    pub device_removal: DeviceRemovalState,
    pub theme_editor: ThemeEditorState,
    pub diagnostics: DiagnosticsState,
    pub update: UpdateState,
    pub tray_consent_pending: bool,
    pub quit_confirm_open: bool,
    pub quit_disconnect_pending: bool,
    pub minimized: bool,
    pub compact_layout: bool,
    pub notice_banner: Option<String>,
}

/// Unified root application state separating server snapshot, service state, selection, routing, and UI.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppState {
    pub auth_flow: AuthFlowState,
    pub account: AccountSnapshot,
    pub analytics: HomeAnalytics,
    pub selection: GameSelection,
    pub routing: RoutingState,
    pub activity: ActivityState,
    pub service: ServiceSnapshot,
    pub preferences: Preferences,
    pub ui: TransientUi,
}

/// UI action bus; larger payload variants stay unboxed for ergonomic event emission.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    // Auth & Entry
    OpenConsent,
    BackToWelcome,
    StartGoogleSignIn {
        returning: bool,
    },
    CancelSignIn,
    SignInCompleted {
        account: AccountSnapshot,
    },
    SignInFailed(SignInFailure),
    RetryVerification,
    SessionExpired,
    ConfirmSignOut,
    CancelSignOut,
    OpenSignOutConfirm,

    // Top-level Navigation & Shell
    Navigate(Page),
    ToggleCompact(bool),
    SetMinimized(bool),
    RequestCloseWindow,
    ConfirmQuitAndDisconnect,
    CancelQuitConfirm,
    MinimizeToTray,
    DismissNotice,

    // Home & Analytics
    SetTrendDays(TrendDays),
    RetryHomeLoad,
    Connect,
    OpenCurrentSession,
    OpenSessionReport(String),
    OpenRouteCheckReport(String),

    // Games & Discovery
    SetGamesFilter(GamesFilter),
    SetSearchQuery(String),
    OpenFullCatalog,
    BackToGamesLibrary,
    SelectGame(String),
    ToggleFavorite(String),
    OpenRegionPicker,
    OpenRelayPicker,
    SelectGameRegion(String),
    SelectRelayPreference(RelayPreference),
    BackToGameDetail,
    OpenLocateGame(Option<String>),
    SetLocatePathInput(String),
    VerifyLocatePath,
    LocateVerificationResult {
        game_id: String,
        result: Result<InstalledGameInfo, String>,
    },
    RefreshCatalog,

    // Route Measurement & Session Machine
    CheckRoute,
    CancelRouteCheck,
    MeasurementFinished {
        attempt_id: u64,
        comparison: RouteComparisonSnapshot,
        phase: RoutingPhase,
    },
    RelayAvailable {
        attempt_id: u64,
        relay_id: String,
    },
    TunnelPrepared {
        attempt_id: u64,
    },
    EnableFlaggRoute,
    CancelStartRoute,
    SessionConfirmed {
        attempt_id: u64,
        session: ActiveSessionState,
    },
    PlayDirect,
    EndDirectSession,
    RetryRelay,
    RelayServiceReady {
        attempt_id: u64,
    },
    RecheckActiveRoute,
    OpenGameWindow,
    OpenReconnectPrompt,
    ReconnectFlaggRoute,
    EndRoutingSession,
    SessionStopped {
        record: Option<SessionRecord>,
    },
    SessionStopFailed {
        attempt_id: u64,
    },
    ConnectionSampled {
        attempt_id: u64,
        observed_at: Instant,
        sample: ConnectionSample,
    },
    GameLaunchFailed {
        attempt_id: u64,
        message: String,
    },
    DismissLowBalanceWarning,
    StartWindowsSetup,
    DeclineWindowsSetup,
    RoutePlanStale {
        attempt_id: u64,
    },
    RouteFailure {
        attempt_id: u64,
        phase: RoutingPhase,
        code: ErrorCode,
        detail: String,
    },

    // Activity & Filters
    SetActivityTab(ActivityTab),
    SetActivityFilters(ActivityFilters),
    BackToActivityList,

    // Account, Website Handoff & Devices
    OpenAccountSubPage(AccountSubPage),
    OpenWebsiteUrl {
        url: String,
        for_passes: bool,
    },
    WebsiteOpenResult {
        url: String,
        opened: bool,
        error: Option<String>,
    },
    MarkWebsiteReturned,
    RecheckAccess,
    AccessRefreshed(Result<AccountSnapshot, (ErrorCode, String)>),
    SwitchAccount,
    PromptRemoveDevice(String),
    ConfirmRemoveDevice(String),
    CancelRemoveDevice,
    DeviceRemovalFinished(Result<(String, u8), String>),

    // Settings, Appearance, Accessibility, Tray, Support, Diagnostics, Update/Repair
    PreviewTheme(ThemeId),
    SetCustomThemeHex(String),
    ApplyTheme,
    SetLargerText(bool),
    SetHighContrast(bool),
    SetReducedMotion(bool),
    SetLaunchAtStartup(bool),
    RequestTrayPaidRoute(bool),
    ConfirmTrayConsent,
    CancelTrayConsent,
    SetAnalyticsEnabled(bool),
    RefreshServiceStatus,
    BuildDiagnosticsPreview,
    SetDiagnosticsOptIn(bool),
    ExportDiagnostics,
    DiagnosticsExported(DiagnosticsExportOutcome),
    RequestInstallUpdate,
    ConfirmInstallUpdate,
    CancelInstallUpdate,
    UpdateFinished(Result<String, String>),
    BeginServiceRepair,
    RepairFinished(Result<(), String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SideEffect {
    LaunchGoogleOAuth {
        returning: bool,
    },
    CancelGoogleOAuth,
    VerifyPendingSignIn,
    ClearLocalCredentials,
    RefreshHomeAnalytics {
        days: TrendDays,
    },
    RefreshCatalog,
    FetchGameRegions {
        game_id: String,
    },
    FetchRelayLocations {
        request: u64,
        game_id: String,
        game_region: String,
    },
    VerifyGameFolder {
        game_id: String,
        path: String,
    },
    RunRouteCheck {
        for_connect: bool,
        attempt_id: u64,
        game_id: String,
        game_region: String,
        relay_preference: RelayPreference,
    },
    CancelRouteCheck {
        attempt_id: u64,
    },
    StartRoutingSession {
        attempt_id: u64,
        request_id: String,
        game_id: String,
        game_region: String,
        relay_id: String,
    },
    SampleConnection {
        attempt_id: u64,
        session_id: Option<String>,
    },
    StopRoutingSession {
        request_id: String,
        session_id: Option<String>,
    },
    RepairWindowsService,
    CheckServiceStatus,
    OpenExternalBrowser {
        url: String,
    },
    RefreshAccountAccess,
    RemoveRegisteredDevice {
        device_id: String,
    },
    BuildDiagnostics,
    SaveDiagnosticsToFile {
        payload: String,
    },
    ApplyAppUpdate,
    PersistPreferences,
    ApplyStartupPreference(bool),
    OpenGameLauncher {
        game_id: String,
    },
    MinimizeWindowToTray,
    ExitProcess,
}

impl AppState {
    /// Lists all 146 canonical Figma frame keys from `docs/design/windows/SCREENS.md`.
    #[cfg(test)]
    pub fn all_figma_frame_keys() -> &'static [&'static str] {
        ALL_FIGMA_FRAME_KEYS
    }

    /// Initializes startup state, respecting `FLAGG_FRAME` when provided for design/QA verification.
    pub fn startup_from_env() -> Self {
        if let Ok(key) = std::env::var("FLAGG_FRAME") {
            let trimmed = key.trim();
            if !trimmed.is_empty()
                && let Some(state) = Self::from_frame_key(trimmed)
            {
                return state;
            }
        }
        Self::default()
    }

    pub fn is_compact(&self) -> bool {
        self.ui.compact_layout || self.preferences.window_size[0] < COMPACT_WIDTH_BREAKPOINT
    }

    /// Ticks monotonic session duration and free-time countdown presentation.
    pub fn tick(&mut self, now: Instant) -> Vec<SideEffect> {
        let mut effects = Vec::new();
        let phase = self.routing.phase;
        let relay_session_id = self
            .routing
            .active_session
            .as_ref()
            .and_then(|session| session.session_id.clone());
        let direct_active =
            phase == RoutingPhase::DirectSession && self.routing.direct_session.is_some();
        let relay_active = phase.is_connected_forwarding() && relay_session_id.is_some();
        if (direct_active || relay_active)
            && !self.routing.connection_sample_pending
            && self
                .routing
                .next_connection_sample
                .is_none_or(|next| now >= next)
        {
            self.routing.connection_sample_pending = true;
            self.routing.next_connection_sample =
                Some(now + Duration::from_secs(if relay_active { 2 } else { 10 }));
            effects.push(SideEffect::SampleConnection {
                attempt_id: self.routing.attempt_id,
                session_id: if relay_active { relay_session_id } else { None },
            });
        }
        if !phase.is_connected_forwarding()
            || phase == RoutingPhase::Degraded
            || (phase == RoutingPhase::DuringRecheck
                && matches!(
                    self.routing.connection_sample,
                    Some(ConnectionSample::Relay { issue: Some(_), .. })
                ))
        {
            return effects;
        }
        let Some(session) = self.routing.active_session.as_mut() else {
            return effects;
        };
        let last = session.last_tick_at.unwrap_or(now);
        let delta_secs = now.saturating_duration_since(last).as_secs() as u32;
        if delta_secs == 0 {
            return effects;
        }
        session.last_tick_at = Some(now);
        session.elapsed_seconds = session.elapsed_seconds.saturating_add(delta_secs);
        if session.billing_basis == BillingBasis::Free && self.account.free_balance_known {
            self.account.consume_free_seconds(delta_secs);
            if self.account.free_remaining_seconds == 0 {
                let req_id = format!("stop-{}", self.routing.attempt_id);
                let sid = session.session_id.clone();
                self.routing.phase = RoutingPhase::Exhausted;
                self.routing.active_session = None;
                self.routing.error_code = Some(ErrorCode::AccessExhausted);
                effects.push(SideEffect::StopRoutingSession {
                    request_id: req_id,
                    session_id: sid,
                });
            } else if self.account.free_remaining_seconds <= LOW_BALANCE_WARNING_SECONDS
                && !session.five_min_warning_dismissed
            {
                session.five_min_warning_shown = true;
                if self.routing.phase == RoutingPhase::Connected {
                    self.routing.phase = RoutingPhase::LowBalance;
                }
            }
        }
        effects
    }

    /// Pure typed event reducer separating UI events from async side effects (`W03`).
    pub fn apply(&mut self, action: Action) -> Vec<SideEffect> {
        let mut effects = Vec::new();
        match action {
            Action::OpenConsent => {
                self.auth_flow = AuthFlowState::Consent;
            }
            Action::BackToWelcome => {
                self.auth_flow = AuthFlowState::Welcome;
            }
            Action::StartGoogleSignIn { returning } => {
                self.auth_flow = AuthFlowState::BrowserAuth { returning };
                effects.push(SideEffect::LaunchGoogleOAuth { returning });
            }
            Action::RetryVerification => {
                if self.auth_flow
                    == AuthFlowState::AuthFailure(SignInFailure::VerificationUnavailable)
                {
                    self.auth_flow = AuthFlowState::Verifying;
                    effects.push(SideEffect::VerifyPendingSignIn);
                }
            }
            Action::CancelSignIn => {
                self.auth_flow = AuthFlowState::AuthCanceled;
                effects.push(SideEffect::CancelGoogleOAuth);
            }
            Action::SignInCompleted { account } => {
                if self.account.account_id != account.account_id {
                    self.analytics = HomeAnalytics::default();
                    self.activity = ActivityState::default();
                }
                self.account = account;
                self.account.signed_in = true;
                self.auth_flow = AuthFlowState::SignedIn;
                self.ui.page = Page::Home;
                self.ui.home_loading = true;
                self.ui.home_offline = false;
                effects.push(SideEffect::RefreshHomeAnalytics {
                    days: self.analytics.days,
                });
                if self.account.last_confirmed_at.is_none() {
                    effects.push(SideEffect::RefreshAccountAccess);
                }
                effects.push(SideEffect::RefreshCatalog);
                effects.push(SideEffect::CheckServiceStatus);
            }
            Action::SignInFailed(reason) => {
                self.auth_flow = AuthFlowState::AuthFailure(reason);
            }
            Action::SessionExpired => {
                self.auth_flow = AuthFlowState::AuthExpired;
                if self.routing.phase.is_session_active()
                    || self.routing.phase == RoutingPhase::DirectSession
                    || self.routing.connect_requested
                {
                    let sid = self
                        .routing
                        .active_session
                        .as_ref()
                        .and_then(|s| s.session_id.clone());
                    let req = format!("stop-expired-{}", self.routing.attempt_id);
                    effects.push(SideEffect::CancelRouteCheck {
                        attempt_id: self.routing.attempt_id,
                    });
                    self.routing.advance_attempt();
                    self.routing.phase = RoutingPhase::Idle;
                    self.routing.direct_session = None;
                    if self.routing.active_session.take().is_some() {
                        effects.push(SideEffect::StopRoutingSession {
                            request_id: req,
                            session_id: sid,
                        });
                    }
                }
            }
            Action::OpenSignOutConfirm => {
                self.ui.page = Page::Account;
                self.ui.account_subpage = AccountSubPage::SignOutConfirm;
            }
            Action::CancelSignOut => {
                self.ui.account_subpage = AccountSubPage::Overview;
            }
            Action::ConfirmSignOut => {
                effects.push(SideEffect::CancelRouteCheck {
                    attempt_id: self.routing.attempt_id,
                });
                if self.routing.phase.is_session_active() {
                    let sid = self
                        .routing
                        .active_session
                        .as_ref()
                        .and_then(|s| s.session_id.clone());
                    effects.push(SideEffect::StopRoutingSession {
                        request_id: format!("stop-signout-{}", self.routing.attempt_id),
                        session_id: sid,
                    });
                }
                self.routing = RoutingState {
                    attempt_id: self.routing.attempt_id.wrapping_add(1),
                    ..Default::default()
                };
                self.account = AccountSnapshot::default();
                self.analytics = HomeAnalytics::default();
                self.activity = ActivityState::default();
                self.auth_flow = AuthFlowState::SignedOut;
                self.ui.page = Page::Home;
                self.ui.account_subpage = AccountSubPage::Overview;
                effects.push(SideEffect::ClearLocalCredentials);
            }

            Action::Navigate(page) => {
                if !self.auth_flow.is_signed_in() {
                    return effects;
                }
                self.ui.page = page;
                match page {
                    Page::Home => {}
                    Page::Games => {
                        if self.ui.games_subpage == GamesSubPage::FullCatalog
                            || self.ui.games_subpage == GamesSubPage::LocateGame
                            || self.ui.games_subpage == GamesSubPage::LocatedVerified
                        {
                            self.ui.games_subpage = GamesSubPage::Library;
                        }
                    }
                    Page::Activity => {
                        self.ui.activity_subpage = ActivitySubPage::List;
                    }
                    Page::Account => {
                        self.ui.account_subpage = AccountSubPage::Overview;
                    }
                }
            }
            Action::ToggleCompact(compact) => {
                self.ui.compact_layout = compact;
            }
            Action::SetMinimized(minimized) => {
                self.ui.minimized = minimized;
            }
            Action::RequestCloseWindow => {
                match crate::platform::close_window_behavior(
                    &self.preferences,
                    self.routing.phase.is_session_active(),
                    self.account.active_pass(),
                ) {
                    crate::platform::CloseWindowBehavior::MinimizePaidRouteToTray => {
                        effects.push(SideEffect::MinimizeWindowToTray);
                    }
                    crate::platform::CloseWindowBehavior::PromptDisconnectBeforeExit => {
                        self.ui.quit_confirm_open = true;
                    }
                    crate::platform::CloseWindowBehavior::ExitImmediately => {
                        effects.push(SideEffect::ExitProcess);
                    }
                }
            }
            Action::CancelQuitConfirm => {
                self.ui.quit_confirm_open = false;
            }
            Action::ConfirmQuitAndDisconnect => {
                self.ui.quit_confirm_open = false;
                if self.routing.phase.is_session_active() {
                    self.ui.quit_disconnect_pending = true;
                    self.routing.phase = RoutingPhase::Stopping;
                    let sid = self
                        .routing
                        .active_session
                        .as_ref()
                        .and_then(|s| s.session_id.clone());
                    effects.push(SideEffect::StopRoutingSession {
                        request_id: format!("stop-quit-{}", self.routing.attempt_id),
                        session_id: sid,
                    });
                } else {
                    effects.push(SideEffect::ExitProcess);
                }
            }
            Action::MinimizeToTray => {
                effects.push(SideEffect::MinimizeWindowToTray);
            }
            Action::DismissNotice => {
                self.ui.notice_banner = None;
            }

            Action::SetTrendDays(days) => {
                self.analytics.days = days;
                effects.push(SideEffect::RefreshHomeAnalytics { days });
            }
            Action::RetryHomeLoad => {
                self.ui.home_loading = true;
                self.ui.home_offline = false;
                self.analytics.loading = true;
                self.analytics.offline = false;
                self.analytics.error = None;
                effects.push(SideEffect::RefreshHomeAnalytics {
                    days: self.analytics.days,
                });
                effects.push(SideEffect::RefreshAccountAccess);
            }
            Action::OpenCurrentSession | Action::Connect
                if self.routing.phase.is_session_active()
                    || self.routing.phase == RoutingPhase::DirectSession
                    || self.routing.phase == RoutingPhase::Measuring =>
            {
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::RouteWorkflow;
            }
            Action::OpenCurrentSession => {}
            Action::Connect => {
                if self.selection.game_id.is_none() {
                    self.selection.game_id = Some("counter-strike-2".into());
                }
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::RouteWorkflow;
                // The startup service snapshot may still be loading, or the
                // player may have started the service since the last check.
                if self.account.has_usable_access() && !self.selection.game_region.is_empty() {
                    effects.extend(self.start_route_check_internal(true));
                } else {
                    let reason = if !self.account.has_usable_access() {
                        "Check your Flagg play time before connecting."
                    } else {
                        "Choose a game server region before connecting."
                    };
                    effects.extend(self.apply(Action::PlayDirect));
                    self.routing.error_detail = Some(reason.into());
                }
            }
            Action::OpenSessionReport(session_id) => {
                self.ui.page = Page::Activity;
                self.ui.activity_subpage = ActivitySubPage::SessionReport { session_id };
            }
            Action::OpenRouteCheckReport(check_id) => {
                self.ui.page = Page::Activity;
                self.ui.activity_subpage = ActivitySubPage::RouteCheckReport { check_id };
            }

            Action::SetGamesFilter(filter) => {
                self.ui.games_filter = filter;
                self.ui.games_subpage = GamesSubPage::Library;
            }
            Action::SetSearchQuery(query) => {
                self.ui.search_query = query;
                self.ui.games_subpage = GamesSubPage::Library;
            }
            Action::OpenFullCatalog => {
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::FullCatalog;
            }
            Action::BackToGamesLibrary => {
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::Library;
            }
            Action::SelectGame(game_id) => {
                let changed = self.selection.game_id.as_deref() != Some(game_id.as_str());
                self.selection.game_id = Some(game_id.clone());
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::GameDetail;
                if changed
                    && !self.routing.phase.is_session_active()
                    && self.routing.phase != RoutingPhase::DirectSession
                {
                    if self.routing.phase == RoutingPhase::Measuring {
                        effects.push(SideEffect::CancelRouteCheck {
                            attempt_id: self.routing.attempt_id,
                        });
                    }
                    self.routing.advance_attempt();
                    self.routing.phase = RoutingPhase::Idle;
                    self.selection.unavailable_selected_relay = None;
                }
                effects.push(SideEffect::FetchGameRegions { game_id });
            }
            Action::ToggleFavorite(game_id) => {
                if !self.preferences.favorites.remove(&game_id) {
                    self.preferences.favorites.insert(game_id);
                }
                effects.push(SideEffect::PersistPreferences);
            }
            Action::OpenRegionPicker => {
                if !self.routing.phase.is_session_active()
                    && self.routing.phase != RoutingPhase::DirectSession
                    && !self.routing.connect_requested
                {
                    self.ui.page = Page::Games;
                    self.ui.games_subpage = GamesSubPage::RegionPicker;
                }
            }
            Action::OpenRelayPicker => {
                if !self.routing.phase.is_session_active()
                    && self.routing.phase != RoutingPhase::DirectSession
                    && !self.routing.connect_requested
                {
                    self.ui.page = Page::Games;
                    self.ui.games_subpage = GamesSubPage::RelayPicker;
                    effects.extend(self.apply(Action::RefreshServiceStatus));
                    self.selection.relay_locations = None;
                    self.selection.relay_location_request =
                        self.selection.relay_location_request.wrapping_add(1);
                    if let Some(game_id) = &self.selection.game_id
                        && !self.selection.game_region.is_empty()
                    {
                        effects.push(SideEffect::FetchRelayLocations {
                            request: self.selection.relay_location_request,
                            game_id: game_id.clone(),
                            game_region: self.selection.game_region.clone(),
                        });
                    }
                }
            }
            Action::SelectGameRegion(region) => {
                if !self.routing.phase.is_session_active()
                    && self.routing.phase != RoutingPhase::DirectSession
                    && !self.routing.connect_requested
                {
                    if self.selection.game_region != region {
                        self.selection.game_region = region;
                        self.routing.advance_attempt();
                        self.routing.phase = RoutingPhase::Idle;
                        self.selection.unavailable_selected_relay = None;
                    }
                    self.ui.games_subpage = GamesSubPage::GameDetail;
                }
            }
            Action::SelectRelayPreference(relay) => {
                if !self.routing.phase.is_session_active()
                    && self.routing.phase != RoutingPhase::DirectSession
                    && !self.routing.connect_requested
                {
                    if self.selection.relay_preference != relay {
                        self.selection.relay_preference = relay;
                        self.routing.advance_attempt();
                        self.routing.phase = RoutingPhase::Idle;
                        self.selection.unavailable_selected_relay = None;
                    }
                    self.ui.games_subpage = GamesSubPage::GameDetail;
                }
            }
            Action::BackToGameDetail => {
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::GameDetail;
                if !self.routing.phase.is_session_active()
                    && self.routing.phase != RoutingPhase::DirectSession
                    && !self.routing.connect_requested
                {
                    self.routing.phase = RoutingPhase::Idle;
                }
            }
            Action::OpenLocateGame(game_id) => {
                let target = game_id.or_else(|| self.selection.game_id.clone());
                self.ui.locate_game_id = target;
                self.ui.locate_error = None;
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::LocateGame;
            }
            Action::SetLocatePathInput(path) => {
                self.ui.locate_path_input = path;
                self.ui.locate_error = None;
            }
            Action::VerifyLocatePath => {
                let game_id = self
                    .ui
                    .locate_game_id
                    .clone()
                    .or_else(|| self.selection.game_id.clone())
                    .unwrap_or_else(|| "counter-strike-2".into());
                let path = self.ui.locate_path_input.trim().to_owned();
                if path.is_empty() {
                    self.ui.locate_error =
                        Some("Enter or choose the installed game folder path.".into());
                } else {
                    effects.push(SideEffect::VerifyGameFolder { game_id, path });
                }
            }
            Action::LocateVerificationResult { game_id, result } => match result {
                Ok(info) => {
                    self.preferences
                        .installed_paths
                        .insert(game_id.clone(), info.install_path.clone());
                    self.selection.installed_games.insert(game_id, info);
                    self.ui.locate_error = None;
                    self.ui.games_subpage = GamesSubPage::LocatedVerified;
                    effects.push(SideEffect::PersistPreferences);
                }
                Err(err) => {
                    self.ui.locate_error = Some(err);
                }
            },
            Action::RefreshCatalog => {
                self.ui.catalog_loading = true;
                self.ui.catalog_error = None;
                effects.push(SideEffect::RefreshCatalog);
            }

            Action::CheckRoute => {
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::RouteWorkflow;
                if !self.routing.phase.is_session_active()
                    && self.routing.phase != RoutingPhase::DirectSession
                {
                    effects.extend(self.start_route_check_internal(false));
                }
            }
            Action::CancelRouteCheck => {
                let canceled_attempt = self.routing.attempt_id;
                self.routing.advance_attempt();
                self.routing.phase = RoutingPhase::Idle;
                self.ui.games_subpage = GamesSubPage::GameDetail;
                effects.push(SideEffect::CancelRouteCheck {
                    attempt_id: canceled_attempt,
                });
            }
            Action::MeasurementFinished {
                attempt_id,
                comparison,
                phase,
            } => {
                if self.routing.attempt_id != attempt_id {
                    return effects;
                }
                if self.routing.phase != RoutingPhase::Measuring {
                    return effects;
                }
                self.routing.probe_progress = 1.0;
                self.routing.comparison = Some(comparison.clone());
                self.routing.phase = phase;
                self.ui.games_subpage = GamesSubPage::RouteWorkflow;
                let outcome = match phase {
                    RoutingPhase::Ready => Some(CheckOutcome::FlaggReady),
                    RoutingPhase::DirectBest => Some(CheckOutcome::DirectBest),
                    RoutingPhase::NoEvidence => Some(CheckOutcome::InsufficientEvidence),
                    RoutingPhase::Unsupported => Some(CheckOutcome::Unavailable),
                    _ => None,
                };
                if let Some(outcome) = outcome {
                    self.activity.checks.insert(
                        0,
                        RouteCheckRecord {
                            id: format!("chk-{attempt_id}"),
                            game_id: comparison.game_id.clone(),
                            game_name: comparison.game_name.clone(),
                            platform: "Windows".into(),
                            game_region: game_region_label(&comparison.game_region).into(),
                            relay_label: comparison
                                .relay_label
                                .clone()
                                .unwrap_or_else(|| "Direct".into()),
                            outcome,
                            measured_label: comparison.checked_at_label.clone(),
                            comparison,
                            is_sample_data: false,
                        },
                    );
                }
                if self.routing.connect_requested {
                    if phase == RoutingPhase::Ready {
                        effects.extend(self.apply(Action::EnableFlaggRoute));
                    } else {
                        effects.extend(self.apply(Action::PlayDirect));
                    }
                }
            }
            Action::RelayAvailable {
                attempt_id,
                relay_id,
            } => {
                if attempt_id == self.routing.attempt_id
                    && self.routing.connect_requested
                    && self.routing.phase == RoutingPhase::Measuring
                {
                    self.routing.eligible_relay = Some(relay_id);
                    effects.extend(self.apply(Action::EnableFlaggRoute));
                }
            }
            Action::TunnelPrepared { attempt_id } => {
                if attempt_id == self.routing.attempt_id
                    && self.routing.phase == RoutingPhase::Starting
                {
                    self.routing.start_step = 2;
                }
            }
            Action::EnableFlaggRoute => {
                if !self.service.installed || !self.service.running || !self.service.driver_healthy
                {
                    if self.routing.connect_requested {
                        return self.apply(Action::PlayDirect);
                    }
                    self.routing.phase = if !self.service.installed {
                        RoutingPhase::PermissionRequired
                    } else {
                        RoutingPhase::ServiceUnavailable
                    };
                    self.ui.games_subpage = GamesSubPage::RouteWorkflow;
                    return effects;
                }
                if !self.account.has_usable_access() {
                    if self.routing.connect_requested {
                        return self.apply(Action::PlayDirect);
                    }
                    self.routing.phase = RoutingPhase::Exhausted;
                    self.routing.error_code = Some(ErrorCode::AccessExhausted);
                    self.ui.games_subpage = GamesSubPage::RouteWorkflow;
                    return effects;
                }
                let measured = self.routing.comparison.as_ref().and_then(|comparison| {
                    (self.selection.game_id.as_deref() == Some(comparison.game_id.as_str())
                        && self.selection.game_region == comparison.game_region
                        && !comparison.direct_won)
                        .then(|| comparison.relay_id.clone())
                        .flatten()
                });
                let Some(relay_id) = self.routing.eligible_relay.take().or(measured) else {
                    if self.routing.connect_requested {
                        effects.extend(self.apply(Action::PlayDirect));
                    } else {
                        self.routing.phase = RoutingPhase::NoEvidence;
                    }
                    return effects;
                };
                let attempt_id = self.routing.attempt_id;
                let req_id = format!("start-{attempt_id}");
                self.routing.active_request_id = Some(req_id.clone());
                self.routing.phase = RoutingPhase::Starting;
                self.routing.start_step = 1;
                self.ui.games_subpage = GamesSubPage::RouteWorkflow;
                let game_id = self
                    .selection
                    .game_id
                    .clone()
                    .unwrap_or_else(|| "counter-strike-2".into());
                effects.push(SideEffect::StartRoutingSession {
                    attempt_id,
                    request_id: req_id,
                    game_id,
                    game_region: self.selection.game_region.clone(),
                    relay_id,
                });
            }
            Action::CancelStartRoute => {
                let sid = self
                    .routing
                    .active_session
                    .as_ref()
                    .and_then(|s| s.session_id.clone());
                let req_id = self
                    .routing
                    .active_request_id
                    .clone()
                    .unwrap_or_else(|| format!("stop-cancel-{}", self.routing.attempt_id));
                effects.push(SideEffect::CancelRouteCheck {
                    attempt_id: self.routing.attempt_id,
                });
                self.routing.advance_attempt();
                self.routing.phase = RoutingPhase::Idle;
                self.routing.active_session = None;
                self.ui.games_subpage = GamesSubPage::GameDetail;
                effects.push(SideEffect::StopRoutingSession {
                    request_id: req_id,
                    session_id: sid,
                });
            }
            Action::SessionConfirmed {
                attempt_id,
                mut session,
            } => {
                if self.routing.attempt_id != attempt_id {
                    return effects;
                }
                if !session.forwarding_confirmed {
                    // W03/W06: Never present Connected until forwarding + data-plane validation succeed.
                    self.routing.phase = RoutingPhase::Starting;
                    return effects;
                }
                self.routing.connect_requested = false;
                self.routing.connection_sample = Some(ConnectionSample::Relay {
                    traffic: None,
                    issue: None,
                });
                self.routing.last_relay_traffic = None;
                let now = Instant::now();
                self.routing.connection_sample_at = Some(now);
                session.started_at.get_or_insert(now);
                session.last_tick_at = Some(now);
                self.routing.active_session = Some(session);
                self.routing.phase = if self.account.is_low_free_balance() {
                    RoutingPhase::LowBalance
                } else {
                    RoutingPhase::Connected
                };
                self.account.active_sessions_count = 1;
                self.ui.games_subpage = GamesSubPage::RouteWorkflow;
            }
            Action::PlayDirect => {
                if self.routing.phase == RoutingPhase::DirectSession {
                    return effects;
                }
                if matches!(
                    self.routing.phase,
                    RoutingPhase::Measuring | RoutingPhase::Starting
                ) {
                    effects.push(SideEffect::CancelRouteCheck {
                        attempt_id: self.routing.attempt_id,
                    });
                }
                if let Some(session) = self.routing.active_session.as_ref() {
                    self.selection.game_id = Some(session.game_id.clone());
                    self.selection.game_region = session.game_region.clone();
                    self.routing.after_stop = Some(AfterStop::PlayDirect);
                    return self.apply(Action::EndRoutingSession);
                }
                self.routing.advance_attempt();
                self.routing.direct_session = Some(DirectSessionState {
                    game_id: self
                        .selection
                        .game_id
                        .clone()
                        .unwrap_or_else(|| "counter-strike-2".into()),
                    game_region: self.selection.game_region.clone(),
                    started_at: Instant::now(),
                });
                self.routing.phase = RoutingPhase::DirectSession;
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::RouteWorkflow;
            }
            Action::RetryRelay => {
                if self.routing.phase == RoutingPhase::DirectSession
                    && let Some(direct) = self.routing.direct_session.take()
                {
                    self.selection.game_id = Some(direct.game_id);
                    self.selection.game_region = direct.game_region;
                    self.routing.phase = RoutingPhase::Idle;
                    return self.apply(Action::Connect);
                }
            }
            Action::RelayServiceReady { attempt_id } => {
                if self.routing.attempt_id == attempt_id
                    && self.routing.phase == RoutingPhase::Measuring
                {
                    self.service.installed = true;
                    self.service.running = true;
                    self.service.driver_healthy = true;
                }
            }
            Action::EndDirectSession => {
                self.routing.advance_attempt();
                self.routing.direct_session = None;
                self.routing.phase = RoutingPhase::Idle;
                self.ui.games_subpage = GamesSubPage::GameDetail;
            }
            Action::RecheckActiveRoute => {
                if self.routing.phase.is_connected_forwarding()
                    && self
                        .routing
                        .active_session
                        .as_ref()
                        .and_then(|s| s.session_id.as_ref())
                        .is_some()
                {
                    self.routing.phase = RoutingPhase::DuringRecheck;
                    self.routing.next_connection_sample = None;
                    effects.extend(self.tick(Instant::now()));
                }
            }
            Action::OpenGameWindow => {
                let game_id = if let Some(session) = &self.routing.active_session {
                    Some(session.game_id.clone())
                } else if let Some(session) = &self.routing.direct_session {
                    Some(session.game_id.clone())
                } else {
                    self.selection.game_id.clone()
                };
                if let Some(game_id) = game_id {
                    effects.push(SideEffect::OpenGameLauncher { game_id });
                }
            }
            Action::OpenReconnectPrompt => {
                if self.routing.active_session.is_some() && self.routing.phase.is_session_active() {
                    self.routing.phase = RoutingPhase::Reconnecting;
                    self.ui.page = Page::Games;
                    self.ui.games_subpage = GamesSubPage::RouteWorkflow;
                }
            }
            Action::ReconnectFlaggRoute => {
                if let Some(session) = self.routing.active_session.as_ref() {
                    self.selection.game_id = Some(session.game_id.clone());
                    self.selection.game_region = session.game_region.clone();
                    self.routing.after_stop = Some(AfterStop::Connect);
                    return self.apply(Action::EndRoutingSession);
                }
            }
            Action::EndRoutingSession => {
                effects.push(SideEffect::CancelRouteCheck {
                    attempt_id: self.routing.attempt_id,
                });
                self.routing.phase = RoutingPhase::Stopping;
                let sid = self
                    .routing
                    .active_session
                    .as_ref()
                    .and_then(|s| s.session_id.clone());
                let req = format!("stop-{}", self.routing.attempt_id);
                effects.push(SideEffect::StopRoutingSession {
                    request_id: req,
                    session_id: sid,
                });
            }
            Action::SessionStopped { record } => {
                self.routing.active_session = None;
                self.account.active_sessions_count = 0;
                if self.ui.quit_disconnect_pending {
                    self.ui.quit_disconnect_pending = false;
                    effects.push(SideEffect::ExitProcess);
                    return effects;
                }
                if let Some(next) = self.routing.after_stop.take() {
                    if let Some(record) = record {
                        self.activity.sessions.insert(0, record);
                    }
                    self.routing.phase = RoutingPhase::Idle;
                    return self.apply(match next {
                        AfterStop::Connect => Action::Connect,
                        AfterStop::PlayDirect => Action::PlayDirect,
                    });
                }
                if matches!(
                    self.routing.phase,
                    RoutingPhase::DirectSession | RoutingPhase::Starting | RoutingPhase::Exhausted
                ) {
                    if let Some(record) = record {
                        self.activity.sessions.insert(0, record);
                    }
                    return effects;
                }
                self.routing.phase = RoutingPhase::Idle;
                if let Some(record) = record {
                    let id = record.id.clone();
                    self.activity.sessions.insert(0, record);
                    self.ui.page = Page::Activity;
                    self.ui.activity_subpage = ActivitySubPage::SessionReport { session_id: id };
                } else {
                    self.ui.games_subpage = GamesSubPage::GameDetail;
                }
            }
            Action::SessionStopFailed { attempt_id } => {
                if self.routing.attempt_id == attempt_id
                    && self.routing.phase == RoutingPhase::Stopping
                {
                    self.routing.after_stop = None;
                    self.routing.phase = RoutingPhase::Degraded;
                    self.ui.quit_disconnect_pending = false;
                    self.ui.notice_banner =
                        Some("Could not confirm disconnect. Try again from the session.".into());
                }
            }
            Action::ConnectionSampled {
                attempt_id,
                observed_at,
                sample,
            } => {
                if self.routing.attempt_id != attempt_id {
                    return effects;
                }
                self.routing.connection_sample_pending = false;
                let phase = self.routing.phase;
                match sample {
                    ConnectionSample::ServiceResponse { .. }
                    | ConnectionSample::ServiceUnreachable
                        if phase == RoutingPhase::DirectSession =>
                    {
                        self.routing.connection_sample = Some(sample);
                        self.routing.connection_sample_at = Some(observed_at);
                    }
                    ConnectionSample::Relay { traffic, issue }
                        if phase.is_connected_forwarding()
                            && self.routing.active_session.is_some() =>
                    {
                        let previous = self.routing.connection_sample;
                        self.routing.connection_sample = Some(sample);
                        self.routing.connection_sample_at = Some(observed_at);
                        if let Some(traffic) = traffic {
                            self.routing.last_relay_traffic = Some((observed_at, traffic));
                        }
                        let session = self.routing.active_session.as_mut().unwrap();
                        if let Some(issue) = issue {
                            self.routing.phase = RoutingPhase::Degraded;
                            session.last_tick_at = Some(Instant::now());
                            session.degraded_reason = Some(issue.description().into());
                        } else if matches!(
                            phase,
                            RoutingPhase::Degraded | RoutingPhase::DuringRecheck
                        ) {
                            if phase == RoutingPhase::Degraded
                                || matches!(
                                    previous,
                                    Some(ConnectionSample::Relay { issue: Some(_), .. })
                                )
                            {
                                session.last_tick_at = Some(Instant::now());
                            }
                            session.degraded_reason = None;
                            self.routing.phase = if self.account.is_low_free_balance()
                                && !session.five_min_warning_dismissed
                            {
                                RoutingPhase::LowBalance
                            } else {
                                RoutingPhase::Connected
                            };
                        }
                    }
                    _ => {}
                }
            }
            Action::GameLaunchFailed {
                attempt_id,
                message,
            } => {
                if self.routing.attempt_id == attempt_id && self.routing.phase != RoutingPhase::Idle
                {
                    self.ui.notice_banner = Some(message);
                }
            }
            Action::DismissLowBalanceWarning => {
                if let Some(session) = self.routing.active_session.as_mut() {
                    session.five_min_warning_dismissed = true;
                }
                if self.routing.phase == RoutingPhase::LowBalance {
                    self.routing.phase = RoutingPhase::Connected;
                }
            }
            Action::StartWindowsSetup => {
                if self.routing.phase.is_session_active()
                    || self.routing.phase == RoutingPhase::DirectSession
                    || self.routing.connect_requested
                {
                    return effects;
                }
                self.routing.phase = RoutingPhase::InstallingService;
                self.ui.page = Page::Games;
                self.ui.games_subpage = GamesSubPage::RouteWorkflow;
                effects.extend(self.apply(Action::RefreshServiceStatus));
            }
            Action::DeclineWindowsSetup => {
                self.routing.phase = RoutingPhase::SetupDeclined;
                self.ui.games_subpage = GamesSubPage::RouteWorkflow;
            }
            Action::RoutePlanStale { attempt_id } => {
                if self.routing.attempt_id != attempt_id
                    || self.routing.phase != RoutingPhase::Starting
                {
                    return effects;
                }
                if self.routing.route_replanned {
                    if self.routing.connect_requested {
                        return self.apply(Action::PlayDirect);
                    }
                    self.routing.phase = RoutingPhase::NoEvidence;
                } else {
                    let for_connect = self.routing.connect_requested;
                    effects.extend(self.start_route_check_internal(for_connect));
                    self.routing.route_replanned = true;
                }
            }
            Action::RouteFailure {
                attempt_id,
                phase,
                code,
                detail,
            } => {
                if self.routing.attempt_id != attempt_id {
                    return effects;
                }
                if self.routing.connect_requested {
                    let effects = self.apply(Action::PlayDirect);
                    self.routing.error_detail = Some(detail);
                    self.routing.error_code = Some(code);
                    return effects;
                }
                self.routing.phase = phase;
                self.routing.error_code = Some(code);
                self.routing.error_detail = Some(detail);
                self.service.last_error = Some(code);
                if code == ErrorCode::AuthRequired {
                    self.auth_flow = AuthFlowState::AuthExpired;
                } else if code == ErrorCode::DeviceLimit {
                    self.ui.page = Page::Account;
                    self.ui.account_subpage = AccountSubPage::DeviceLimit;
                } else if code == ErrorCode::SessionConflict {
                    self.ui.page = Page::Account;
                    self.ui.account_subpage = AccountSubPage::SessionLimit;
                }
            }

            Action::SetActivityTab(tab) => {
                self.activity.tab = tab;
                self.ui.activity_subpage = ActivitySubPage::List;
            }
            Action::SetActivityFilters(filters) => {
                self.activity.filters = filters;
            }
            Action::BackToActivityList => {
                self.ui.page = Page::Activity;
                self.ui.activity_subpage = ActivitySubPage::List;
            }

            Action::OpenAccountSubPage(sub) => {
                self.ui.page = Page::Account;
                self.ui.account_subpage = sub;
            }
            Action::OpenWebsiteUrl { url, for_passes } => {
                if for_passes {
                    self.ui.page = Page::Account;
                    self.ui.account_subpage = AccountSubPage::WebsiteHandoff;
                    self.ui.website_handoff = WebsiteHandoffState::OpenPrompt {
                        target_url: url.clone(),
                    };
                }
                effects.push(SideEffect::OpenExternalBrowser { url });
            }
            Action::WebsiteOpenResult { url, opened, error } => {
                if opened {
                    self.ui.website_handoff = WebsiteHandoffState::Returned { target_url: url };
                } else {
                    self.ui.website_handoff = WebsiteHandoffState::OpenFailed {
                        target_url: url,
                        error: error.unwrap_or_else(|| "Could not open browser.".into()),
                    };
                }
            }
            Action::MarkWebsiteReturned => {
                let target_url = match &self.ui.website_handoff {
                    WebsiteHandoffState::OpenPrompt { target_url }
                    | WebsiteHandoffState::Returned { target_url }
                    | WebsiteHandoffState::OpenFailed { target_url, .. } => target_url.clone(),
                    WebsiteHandoffState::Idle => WEBSITE_PRICING_URL.into(),
                };
                self.ui.website_handoff = WebsiteHandoffState::Returned { target_url };
            }
            Action::RecheckAccess => {
                self.ui.page = Page::Account;
                self.ui.account_subpage = AccountSubPage::RestoreAccess;
                self.account.access_check = AccessCheckState::Checking;
                effects.push(SideEffect::RefreshAccountAccess);
            }
            Action::AccessRefreshed(_) if !self.auth_flow.is_signed_in() => {}
            Action::AccessRefreshed(result) => match result {
                Ok(mut refreshed) => {
                    if refreshed.account_id != self.account.account_id {
                        return effects;
                    }
                    let confirmed_at = refreshed
                        .last_confirmed_at
                        .clone()
                        .unwrap_or_else(|| "Just now".into());
                    refreshed.access_check = AccessCheckState::Confirmed {
                        at_label: confirmed_at.clone(),
                    };
                    refreshed.last_confirmed_at = Some(confirmed_at);
                    self.account = refreshed;
                }
                Err((ErrorCode::AuthRequired, msg)) => {
                    if self.account.last_confirmed_at.is_none() {
                        self.account.signed_in = false;
                        self.auth_flow = AuthFlowState::AuthExpired;
                    } else {
                        self.account.access_check =
                            AccessCheckState::WrongAccount { expected_hint: msg };
                    }
                }
                Err((_, msg)) => {
                    // W07: Preserve prior verified entitlement on offline/failure!
                    self.account.access_check = AccessCheckState::Offline {
                        last_confirmed_at: self.account.last_confirmed_at.clone(),
                        error: msg,
                    };
                }
            },
            Action::SwitchAccount => {
                if self.routing.phase.is_session_active() {
                    let sid = self
                        .routing
                        .active_session
                        .as_ref()
                        .and_then(|s| s.session_id.clone());
                    effects.push(SideEffect::StopRoutingSession {
                        request_id: format!("stop-switch-{}", self.routing.attempt_id),
                        session_id: sid,
                    });
                }
                effects.push(SideEffect::CancelRouteCheck {
                    attempt_id: self.routing.attempt_id,
                });
                self.routing = RoutingState {
                    attempt_id: self.routing.attempt_id.wrapping_add(1),
                    ..Default::default()
                };
                self.account = AccountSnapshot::default();
                self.analytics = HomeAnalytics::default();
                self.activity = ActivityState::default();
                self.auth_flow = AuthFlowState::BrowserAuth { returning: true };
                effects.push(SideEffect::ClearLocalCredentials);
                effects.push(SideEffect::LaunchGoogleOAuth { returning: true });
            }
            Action::PromptRemoveDevice(device_id) => {
                self.ui.page = Page::Account;
                self.ui.account_subpage = AccountSubPage::RemoveDevice {
                    device_id: device_id.clone(),
                };
                self.ui.device_removal = DeviceRemovalState::Confirm { device_id };
            }
            Action::ConfirmRemoveDevice(device_id) => {
                self.ui.device_removal = DeviceRemovalState::Pending {
                    device_id: device_id.clone(),
                };
                effects.push(SideEffect::RemoveRegisteredDevice { device_id });
            }
            Action::CancelRemoveDevice => {
                self.ui.device_removal = DeviceRemovalState::Idle;
                self.ui.account_subpage = AccountSubPage::Devices;
            }
            Action::DeviceRemovalFinished(result) => match result {
                Ok((removed_id, slots_used)) => {
                    let label = self
                        .account
                        .devices
                        .iter()
                        .find(|d| d.id == removed_id)
                        .map(|d| d.label.clone())
                        .unwrap_or_else(|| "Device".into());
                    self.account.devices.retain(|d| d.id != removed_id);
                    self.ui.device_removal = DeviceRemovalState::Available {
                        removed_label: label,
                        slots_used,
                    };
                    self.ui.account_subpage = AccountSubPage::DeviceRemoved;
                }
                Err(message) => {
                    self.ui.device_removal = DeviceRemovalState::Failed { message };
                }
            },

            Action::PreviewTheme(theme) => {
                self.ui.theme_editor.preview_theme = theme;
                self.ui.theme_editor.custom_hex_error = None;
                self.ui.theme_editor.saved_notice = false;
            }
            Action::SetCustomThemeHex(hex) => {
                self.ui.theme_editor.preview_theme = ThemeId::Custom;
                self.ui.theme_editor.custom_hex_input = hex;
                self.ui.theme_editor.custom_hex_error = None;
                self.ui.theme_editor.saved_notice = false;
            }
            Action::ApplyTheme => {
                let preview = self.ui.theme_editor.preview_theme;
                if preview == ThemeId::Custom {
                    match validate_custom_accent_hex(&self.ui.theme_editor.custom_hex_input) {
                        Ok(rgb) => {
                            let normalized = normalize_hex_string(rgb);
                            self.preferences.theme = ThemeId::Custom;
                            self.preferences.custom_accent_hex = normalized.clone();
                            self.ui.theme_editor.custom_hex_input = normalized;
                            self.ui.theme_editor.custom_hex_error = None;
                            self.ui.theme_editor.saved_notice = true;
                            effects.push(SideEffect::PersistPreferences);
                        }
                        Err(err) => {
                            self.ui.theme_editor.custom_hex_error = Some(err.into());
                            self.ui.theme_editor.saved_notice = false;
                        }
                    }
                } else {
                    self.preferences.theme = preview;
                    self.ui.theme_editor.custom_hex_error = None;
                    self.ui.theme_editor.saved_notice = true;
                    effects.push(SideEffect::PersistPreferences);
                }
            }
            Action::SetLargerText(enabled) => {
                self.preferences.larger_text = enabled;
                effects.push(SideEffect::PersistPreferences);
            }
            Action::SetHighContrast(enabled) => {
                self.preferences.high_contrast = enabled;
                effects.push(SideEffect::PersistPreferences);
            }
            Action::SetReducedMotion(enabled) => {
                self.preferences.reduced_motion = enabled;
                effects.push(SideEffect::PersistPreferences);
            }
            Action::SetLaunchAtStartup(enabled) => {
                self.preferences.launch_at_startup = enabled;
                effects.push(SideEffect::ApplyStartupPreference(enabled));
                effects.push(SideEffect::PersistPreferences);
            }
            Action::RequestTrayPaidRoute(enabled) => {
                if enabled && !self.preferences.keep_paid_route_in_tray {
                    self.ui.tray_consent_pending = true;
                } else {
                    self.preferences.keep_paid_route_in_tray = false;
                    self.ui.tray_consent_pending = false;
                    effects.push(SideEffect::PersistPreferences);
                }
            }
            Action::ConfirmTrayConsent => {
                self.preferences.keep_paid_route_in_tray = true;
                self.ui.tray_consent_pending = false;
                effects.push(SideEffect::PersistPreferences);
            }
            Action::CancelTrayConsent => {
                self.ui.tray_consent_pending = false;
            }
            Action::SetAnalyticsEnabled(enabled) => {
                self.preferences.analytics_enabled = enabled;
                effects.push(SideEffect::PersistPreferences);
            }
            Action::RefreshServiceStatus => {
                self.service.relays_loading = true;
                effects.push(SideEffect::CheckServiceStatus);
            }
            Action::BuildDiagnosticsPreview => {
                self.ui.diagnostics.export_outcome = None;
                effects.push(SideEffect::BuildDiagnostics);
            }
            Action::SetDiagnosticsOptIn(opt_in) => {
                self.ui.diagnostics.opt_in_confirmed = opt_in;
            }
            Action::ExportDiagnostics => {
                if self.ui.diagnostics.opt_in_confirmed {
                    effects.push(SideEffect::SaveDiagnosticsToFile {
                        payload: self.ui.diagnostics.preview_text.clone(),
                    });
                }
            }
            Action::DiagnosticsExported(outcome) => {
                self.ui.diagnostics.export_outcome = Some(outcome);
            }
            Action::RequestInstallUpdate => {
                if self.routing.phase.is_session_active() {
                    self.ui.update.phase = UpdatePhase::BlockedActiveSession;
                } else {
                    self.ui.update.phase = UpdatePhase::ConfirmInstall;
                }
            }
            Action::ConfirmInstallUpdate => {
                if self.routing.phase.is_session_active() {
                    self.ui.update.phase = UpdatePhase::BlockedActiveSession;
                } else {
                    self.ui.update.phase = UpdatePhase::Installing { step: 1 };
                    effects.push(SideEffect::ApplyAppUpdate);
                }
            }
            Action::CancelInstallUpdate => {
                self.ui.update.phase = UpdatePhase::Idle;
            }
            Action::UpdateFinished(result) => match result {
                Ok(_version) => {
                    self.ui.update.phase = UpdatePhase::Idle;
                    self.ui.update.available_version = None;
                    self.ui.update.repair_phase = RepairPhase::Ready;
                }
                Err(message) => {
                    self.ui.update.phase = UpdatePhase::Failed { message };
                }
            },
            Action::BeginServiceRepair => {
                self.ui.page = Page::Account;
                self.ui.account_subpage = AccountSubPage::UpdateAndRepair;
                self.ui.update.repair_phase = RepairPhase::Running;
                effects.push(SideEffect::RepairWindowsService);
            }
            Action::RepairFinished(result) => match result {
                Ok(()) => {
                    self.service.installed = true;
                    self.service.running = true;
                    self.service.driver_healthy = true;
                    self.ui.update.repair_phase = RepairPhase::Ready;
                }
                Err(message) => {
                    self.ui.update.repair_phase = RepairPhase::Failed { message };
                }
            },
        }
        effects
    }

    fn start_route_check_internal(&mut self, for_connect: bool) -> Vec<SideEffect> {
        if !for_connect && !self.service.installed {
            self.routing.phase = RoutingPhase::PermissionRequired;
            return Vec::new();
        }
        if !for_connect && (!self.service.running || !self.service.driver_healthy) {
            self.routing.phase = RoutingPhase::ServiceUnavailable;
            self.routing.error_code = Some(ErrorCode::ServiceUnavailable);
            return Vec::new();
        }
        let attempt_id = self.routing.advance_attempt();
        self.routing.connect_requested = for_connect;
        self.routing.phase = RoutingPhase::Measuring;
        self.routing.probes_total = 20;
        let game_id = self
            .selection
            .game_id
            .clone()
            .unwrap_or_else(|| "counter-strike-2".into());
        vec![SideEffect::RunRouteCheck {
            for_connect,
            attempt_id,
            game_id,
            game_region: self.selection.game_region.clone(),
            relay_preference: self.selection.relay_preference.clone(),
        }]
    }

    /// Resolves any of the 146 Windows Figma frame keys (`docs/design/windows/SCREENS.md`) into a populated `AppState`.
    pub fn from_frame_key(key: &str) -> Option<Self> {
        let mut s = Self::sample_signed_in();
        match key {
            // Section 01 · Entry and Home (17)
            "welcome" => {
                s = Self::default();
                s.auth_flow = AuthFlowState::Welcome;
            }
            "consent" => {
                s = Self::default();
                s.auth_flow = AuthFlowState::Consent;
            }
            "browserAuth" => {
                s = Self::default();
                s.auth_flow = AuthFlowState::BrowserAuth { returning: false };
            }
            "browserExisting" => {
                s.auth_flow = AuthFlowState::BrowserAuth { returning: true };
            }
            "authCancel" => {
                s = Self::default();
                s.auth_flow = AuthFlowState::AuthCanceled;
            }
            "authOffline" => {
                s = Self::default();
                s.auth_flow = AuthFlowState::AuthOffline;
            }
            "authExpired" => {
                s.auth_flow = AuthFlowState::AuthExpired;
            }
            "homeLoading" => {
                s.ui.page = Page::Home;
                s.ui.home_loading = true;
                s.analytics.loading = true;
            }
            "fresh" => {
                s.ui.page = Page::Home;
                s.account.entitlement = EntitlementState::FreeTier {
                    remaining_seconds: FREE_ALLOWANCE_SECONDS,
                    total_seconds: FREE_ALLOWANCE_SECONDS,
                };
                s.account.free_remaining_seconds = FREE_ALLOWANCE_SECONDS;
                s.analytics.points_7d.clear();
                s.analytics.points_30d.clear();
                s.analytics.latest_check = None;
                s.analytics.cohort = None;
                s.analytics.is_sample_data = false;
                s.activity.sessions.clear();
                s.activity.checks.clear();
            }
            "home" => {
                s.ui.page = Page::Home;
                s.analytics.days = TrendDays::Days7;
            }
            "home30" => {
                s.ui.page = Page::Home;
                s.analytics.days = TrendDays::Days30;
            }
            "homeOffline" => {
                s.ui.page = Page::Home;
                s.ui.home_offline = true;
                s.analytics.offline = true;
                s.analytics.error =
                    Some("Connection unavailable · Showing last verified access.".into());
            }
            "paid" => {
                s.ui.page = Page::Home;
                s.account.entitlement = EntitlementState::PaidPass {
                    plan_name: "30-day pass".into(),
                    days_total: 30,
                    expires_at_label: "12 Dec 2026, 23:59 NPT".into(),
                    remaining_hours: 18 * 24,
                };
            }
            "soon" => {
                s.ui.page = Page::Home;
                s.account.entitlement = EntitlementState::PaidPass {
                    plan_name: "30-day pass".into(),
                    days_total: 30,
                    expires_at_label: "26 Nov 2026, 23:59 NPT".into(),
                    remaining_hours: 24,
                };
            }
            "expired" => {
                s.ui.page = Page::Home;
                s.account.entitlement = EntitlementState::ExpiredPass {
                    plan_name: "30-day pass".into(),
                    expired_at_label: "23 Nov 2026".into(),
                    free_remaining_seconds: 18 * 60,
                };
                s.account.free_remaining_seconds = 18 * 60;
            }
            "used" => {
                s.ui.page = Page::Home;
                s.account.entitlement = EntitlementState::FreeTier {
                    remaining_seconds: 0,
                    total_seconds: FREE_ALLOWANCE_SECONDS,
                };
                s.account.free_remaining_seconds = 0;
            }
            "signedOut" => {
                s = Self::default();
                s.auth_flow = AuthFlowState::SignedOut;
            }

            // Section 02 · Games and catalog (30)
            "games" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::Library;
                s.ui.games_filter = GamesFilter::All;
            }
            "installed" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::Library;
                s.ui.games_filter = GamesFilter::Installed;
            }
            "favorites" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::Library;
                s.ui.games_filter = GamesFilter::Favorites;
                s.preferences.favorites.insert("counter-strike-2".into());
                s.preferences.favorites.insert("apex-legends".into());
            }
            "search" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::Library;
                s.ui.search_query = "counter".into();
            }
            "emptySearch" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::Library;
                s.ui.search_query = "left 5 dead".into();
            }
            "gamesOffline" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::Library;
                s.ui.catalog_offline = true;
            }
            "fullCatalog" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::FullCatalog;
            }
            "game" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::GameDetail;
                s.selection.game_id = Some("counter-strike-2".into());
                s.selection.game_region = "sg".into();
                s.selection.relay_preference = RelayPreference::Auto;
            }
            "gameMumbai" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::GameDetail;
                s.selection.game_id = Some("counter-strike-2".into());
                s.selection.game_region = "in".into();
                s.selection.relay_preference = RelayPreference::Auto;
            }
            "gameManual" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::GameDetail;
                s.selection.game_id = Some("counter-strike-2".into());
                s.selection.game_region = "sg".into();
                s.selection.relay_preference = RelayPreference::India;
            }
            "region" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::RegionPicker;
                s.selection.game_id = Some("counter-strike-2".into());
            }
            "relay" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::RelayPicker;
                s.selection.game_id = Some("counter-strike-2".into());
            }
            "missingInstall" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::MissingInstall;
                s.selection.game_id = Some("dota-2".into());
                s.selection.installed_games.remove("dota-2");
            }
            "locate" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::LocateGame;
                s.ui.locate_game_id = Some("counter-strike-2".into());
                s.selection.game_id = Some("counter-strike-2".into());
            }
            "located" => {
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::LocatedVerified;
                s.selection.game_id = Some("counter-strike-2".into());
            }
            "dota" => s.select_catalog_frame("dota-2"),
            "valorant" => s.select_catalog_frame("valorant"),
            "apex" => s.select_catalog_frame("apex-legends"),
            "league" => s.select_catalog_frame("league-of-legends"),
            "fortnite" => s.select_catalog_frame("fortnite"),
            "rocket" => s.select_catalog_frame("rocket-league"),
            "marvel" => s.select_catalog_frame("marvel-rivals"),
            "siege" => s.select_catalog_frame("rainbow-six-siege"),
            "destiny-2" => s.select_catalog_frame("destiny-2"),
            "pubg-battlegrounds" => s.select_catalog_frame("pubg-battlegrounds"),
            "call-of-duty-warzone" => s.select_catalog_frame("call-of-duty-warzone"),
            "overwatch" => s.select_catalog_frame("overwatch"),
            "the-finals" => s.select_catalog_frame("the-finals"),
            "warframe" => s.select_catalog_frame("warframe"),
            "roblox" => s.select_catalog_frame("roblox"),

            // Section 03 · Route and session states (33)
            "setup" => {
                s.set_route_frame(
                    "sg",
                    RelayPreference::Auto,
                    RoutingPhase::PermissionRequired,
                );
                s.service.installed = false;
            }
            "setupDeclined" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::SetupDeclined);
                s.service.installed = false;
            }
            "installing" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::InstallingService);
            }
            "checking" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Measuring);
                s.routing.probe_progress = 0.6;
                s.routing.probes_completed = 12;
                s.routing.probes_total = 20;
            }
            "ready" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Ready);
                s.routing.comparison = Some(sample_flagg_ready_comparison("sg", "India"));
            }
            "directResult" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::DirectBest);
                let mut comparison = sample_direct_best_comparison();
                comparison.game_id = "counter-strike-2".into();
                comparison.game_name = "Counter-Strike 2".into();
                comparison.game_region = "sg".into();
                comparison.comparable_target = "cs2-sg-target".into();
                s.routing.comparison = Some(comparison);
            }
            "insufficient" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::NoEvidence);
                let mut comparison = sample_insufficient_comparison();
                comparison.game_id = "counter-strike-2".into();
                comparison.game_name = "Counter-Strike 2".into();
                comparison.game_region = "sg".into();
                comparison.comparable_target = "cs2-sg-target".into();
                s.routing.comparison = Some(comparison);
            }
            "unsupported" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Unsupported);
                s.routing.error_code = Some(ErrorCode::ProfileUnsupported);
            }
            "startingRoute" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Starting);
                s.routing.start_step = 2;
                s.routing.comparison = Some(sample_flagg_ready_comparison("sg", "India"));
            }
            "live" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Connected);
                s.routing.active_session = Some(sample_active_session("sg", "India"));
                s.apply(Action::ConnectionSampled {
                    attempt_id: s.routing.attempt_id,
                    observed_at: Instant::now(),
                    sample: ConnectionSample::Relay {
                        issue: None,
                        traffic: Some(RelayTraffic {
                            sent: 142,
                            received: 138,
                            details: Some(RelayTrafficDetails {
                                sent_bytes: 76_398,
                                received_bytes: 156_888,
                                last_reply_age_ms: Some(400),
                            }),
                        }),
                    },
                });
            }
            "duringRecheck" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::DuringRecheck);
                s.routing.active_session = Some(sample_active_session("sg", "India"));
            }
            "directSession" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Idle);
                s.apply(Action::PlayDirect);
            }
            "gameOpened" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::GameOpened);
                s.routing.active_session = Some(sample_active_session("sg", "India"));
            }
            "degraded" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Degraded);
                let mut sess = sample_active_session("sg", "India");
                sess.degraded_reason =
                    Some("Current route checks show delayed or missing replies.".into());
                s.routing.active_session = Some(sess);
            }
            "reconnect" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Reconnecting);
                let mut sess = sample_active_session("sg", "India");
                sess.reconnecting_reason =
                    Some("Your connection changed while routing was active.".into());
                s.routing.active_session = Some(sess);
            }
            "stopping" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Stopping);
                s.routing.active_session = Some(sample_active_session("sg", "India"));
            }
            "serviceError" => {
                s.set_route_frame(
                    "sg",
                    RelayPreference::Auto,
                    RoutingPhase::ServiceUnavailable,
                );
                s.service.running = false;
                s.routing.error_code = Some(ErrorCode::ServiceUnavailable);
            }
            "lowBalance" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::LowBalance);
                s.account.free_remaining_seconds = 300;
                s.account.entitlement = EntitlementState::FreeTier {
                    remaining_seconds: 300,
                    total_seconds: FREE_ALLOWANCE_SECONDS,
                };
                let mut sess = sample_active_session("sg", "India");
                sess.five_min_warning_shown = true;
                s.routing.active_session = Some(sess);
            }
            "exhausted" => {
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Exhausted);
                s.account.free_remaining_seconds = 0;
                s.account.entitlement = EntitlementState::FreeTier {
                    remaining_seconds: 0,
                    total_seconds: FREE_ALLOWANCE_SECONDS,
                };
                s.routing.error_code = Some(ErrorCode::AccessExhausted);
            }
            "gameMumbaiCheck" => {
                s.set_route_frame("in", RelayPreference::Auto, RoutingPhase::Measuring);
                s.routing.probe_progress = 0.6;
                s.routing.probes_completed = 12;
                s.routing.probes_total = 20;
            }
            "gameMumbaiCheckResult" => {
                s.set_route_frame("in", RelayPreference::Auto, RoutingPhase::Ready);
                s.routing.comparison = Some(sample_flagg_ready_comparison("in", "India"));
            }
            "gameMumbaiCheckStart" => {
                s.set_route_frame("in", RelayPreference::Auto, RoutingPhase::Starting);
                s.routing.start_step = 2;
                s.routing.comparison = Some(sample_flagg_ready_comparison("in", "India"));
            }
            "gameMumbaiCheckLive" => {
                s.set_route_frame("in", RelayPreference::Auto, RoutingPhase::Connected);
                s.routing.active_session = Some(sample_active_session("in", "India"));
            }
            "gameMumbaiCheckRecheck" => {
                s.set_route_frame("in", RelayPreference::Auto, RoutingPhase::DuringRecheck);
                s.routing.active_session = Some(sample_active_session("in", "India"));
            }
            "gameMumbaiCheckStop" => {
                s.set_route_frame("in", RelayPreference::Auto, RoutingPhase::Stopping);
                s.routing.active_session = Some(sample_active_session("in", "India"));
            }
            "gameMumbaiCheckReport" => {
                s.selection.game_region = "in".into();
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::SessionReport {
                    session_id: "sess-cs2-mumbai".into(),
                };
            }
            "gameManualCheck" => {
                s.set_route_frame("sg", RelayPreference::India, RoutingPhase::Measuring);
                s.routing.probe_progress = 0.6;
                s.routing.probes_completed = 12;
                s.routing.probes_total = 20;
            }
            "gameManualCheckResult" => {
                s.set_route_frame("sg", RelayPreference::India, RoutingPhase::Ready);
                s.routing.comparison = Some(sample_flagg_ready_comparison("sg", "India"));
            }
            "gameManualCheckStart" => {
                s.set_route_frame("sg", RelayPreference::India, RoutingPhase::Starting);
                s.routing.start_step = 2;
                s.routing.comparison = Some(sample_flagg_ready_comparison("sg", "India"));
            }
            "gameManualCheckLive" => {
                s.set_route_frame("sg", RelayPreference::India, RoutingPhase::Connected);
                s.routing.active_session = Some(sample_active_session("sg", "India"));
            }
            "gameManualCheckRecheck" => {
                s.set_route_frame("sg", RelayPreference::India, RoutingPhase::DuringRecheck);
                s.routing.active_session = Some(sample_active_session("sg", "India"));
            }
            "gameManualCheckStop" => {
                s.set_route_frame("sg", RelayPreference::India, RoutingPhase::Stopping);
                s.routing.active_session = Some(sample_active_session("sg", "India"));
            }
            "gameManualCheckReport" => {
                s.selection.relay_preference = RelayPreference::India;
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::SessionReport {
                    session_id: "sess-cs2-sg".into(),
                };
            }

            // Section 04 · Activity and reports (8)
            "activity" => {
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::List;
                s.activity.tab = ActivityTab::Sessions;
            }
            "activityEmpty" => {
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::List;
                s.activity.tab = ActivityTab::Sessions;
                s.activity.sessions.clear();
                s.activity.checks.clear();
                s.activity.is_sample_data = false;
            }
            "checks" => {
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::List;
                s.activity.tab = ActivityTab::Checks;
            }
            "routeReport" => {
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::RouteCheckReport {
                    check_id: "chk-cs2-sg".into(),
                };
            }
            "directReport" => {
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::RouteCheckReport {
                    check_id: "chk-val-in".into(),
                };
            }
            "sessionReport" => {
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::SessionReport {
                    session_id: "sess-cs2-sg".into(),
                };
            }
            "earlierSession" => {
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::SessionReport {
                    session_id: "sess-val-in".into(),
                };
            }
            "apexReport" => {
                s.ui.page = Page::Activity;
                s.ui.activity_subpage = ActivitySubPage::SessionReport {
                    session_id: "sess-apex-sg".into(),
                };
            }

            // Section 05 · Account and routing access (24)
            "account" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Overview;
            }
            "passes" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Passes;
            }
            "passesPaid" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Passes;
                s.account.entitlement = EntitlementState::PaidPass {
                    plan_name: "30-day pass".into(),
                    days_total: 30,
                    expires_at_label: "12 Dec 2026, 23:59 NPT".into(),
                    remaining_hours: 18 * 24,
                };
            }
            "passesSoon" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Passes;
                s.account.entitlement = EntitlementState::PaidPass {
                    plan_name: "30-day pass".into(),
                    days_total: 30,
                    expires_at_label: "26 Nov 2026, 23:59 NPT".into(),
                    remaining_hours: 24,
                };
            }
            "passesLow" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Passes;
                s.account.free_remaining_seconds = 300;
                s.account.entitlement = EntitlementState::FreeTier {
                    remaining_seconds: 300,
                    total_seconds: FREE_ALLOWANCE_SECONDS,
                };
                s.routing.phase = RoutingPhase::LowBalance;
                s.routing.active_session = Some(sample_active_session("sg", "India"));
            }
            "passesUsed" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Passes;
                s.account.free_remaining_seconds = 0;
                s.account.entitlement = EntitlementState::FreeTier {
                    remaining_seconds: 0,
                    total_seconds: FREE_ALLOWANCE_SECONDS,
                };
            }
            "passesExpired" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Passes;
                s.account.free_remaining_seconds = 0;
                s.account.entitlement = EntitlementState::ExpiredPass {
                    plan_name: "30-day pass".into(),
                    expired_at_label: "23 Nov 2026".into(),
                    free_remaining_seconds: 0,
                };
            }
            "webAccount" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::WebAccount;
            }
            "website" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::WebsiteHandoff;
                s.ui.website_handoff = WebsiteHandoffState::OpenPrompt {
                    target_url: WEBSITE_PRICING_URL.into(),
                };
            }
            "websiteReturned" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::WebsiteHandoff;
                s.ui.website_handoff = WebsiteHandoffState::Returned {
                    target_url: WEBSITE_PRICING_URL.into(),
                };
            }
            "websiteUnavailable" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::WebsiteHandoff;
                s.ui.website_handoff = WebsiteHandoffState::OpenFailed {
                    target_url: WEBSITE_PRICING_URL.into(),
                    error: "Browser handoff failed to launch.".into(),
                };
            }
            "restore" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::RestoreAccess;
                s.account.access_check = AccessCheckState::Checking;
            }
            "accessOk" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::RestoreAccess;
                s.account.access_check = AccessCheckState::Confirmed {
                    at_label: "Today, 19:24".into(),
                };
            }
            "accessOffline" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::RestoreAccess;
                s.account.access_check = AccessCheckState::Offline {
                    last_confirmed_at: Some("Today, 19:18".into()),
                    error: "Could not reach Flagg access service.".into(),
                };
            }
            "wrongAccount" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::RestoreAccess;
                s.account.access_check = AccessCheckState::WrongAccount {
                    expected_hint: "The browser signed into a different Google account.".into(),
                };
            }
            "switchAccount" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::SwitchAccount;
            }
            "devices" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Devices;
            }
            "deviceLimit" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::DeviceLimit;
                s.account.devices = sample_three_devices();
            }
            "removeConfirm" => {
                s.ui.page = Page::Account;
                s.account.devices = sample_three_devices();
                s.ui.account_subpage = AccountSubPage::RemoveDevice {
                    device_id: "dev-living-room".into(),
                };
                s.ui.device_removal = DeviceRemovalState::Confirm {
                    device_id: "dev-living-room".into(),
                };
            }
            "removeAndroid" => {
                s.ui.page = Page::Account;
                s.account.devices = sample_three_devices();
                s.ui.account_subpage = AccountSubPage::RemoveDevice {
                    device_id: "dev-galaxy-s24".into(),
                };
                s.ui.device_removal = DeviceRemovalState::Confirm {
                    device_id: "dev-galaxy-s24".into(),
                };
            }
            "removeIos" => {
                s.ui.page = Page::Account;
                s.account.devices = sample_three_devices();
                s.ui.account_subpage = AccountSubPage::RemoveDevice {
                    device_id: "dev-iphone-15".into(),
                };
                s.ui.device_removal = DeviceRemovalState::Confirm {
                    device_id: "dev-iphone-15".into(),
                };
            }
            "deviceAvailable" => {
                s.ui.page = Page::Account;
                s.account.devices = sample_three_devices().into_iter().skip(1).collect();
                s.ui.account_subpage = AccountSubPage::DeviceRemoved;
                s.ui.device_removal = DeviceRemovalState::Available {
                    removed_label: "Living-room PC".into(),
                    slots_used: 2,
                };
            }
            "sessionLimit" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::SessionLimit;
                s.account.active_sessions_count = 1;
                s.account.active_session_device = Some("Living-room PC".into());
            }
            "signOutConfirm" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::SignOutConfirm;
            }

            // Section 06 · Preferences and support (28)
            "settings" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Settings;
            }
            "appearance" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Appearance;
                s.ui.theme_editor.preview_theme = ThemeId::NightShift;
            }
            "themeMidnight" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Appearance;
                s.ui.theme_editor.preview_theme = ThemeId::Midnight;
                s.preferences.theme = ThemeId::Midnight;
            }
            "themeEmber" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Appearance;
                s.ui.theme_editor.preview_theme = ThemeId::Ember;
                s.preferences.theme = ThemeId::Ember;
            }
            "themeArcade" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Appearance;
                s.ui.theme_editor.preview_theme = ThemeId::Arcade;
                s.preferences.theme = ThemeId::Arcade;
            }
            "customTheme" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Appearance;
                s.ui.theme_editor.preview_theme = ThemeId::Custom;
                s.ui.theme_editor.custom_hex_input = "#DEFC6C".into();
                s.preferences.theme = ThemeId::Custom;
            }
            "customInvalid" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Appearance;
                s.ui.theme_editor.preview_theme = ThemeId::Custom;
                s.ui.theme_editor.custom_hex_input = "#12G86B".into();
                s.ui.theme_editor.custom_hex_error =
                    Some("Use six hexadecimal digits, for example #DEFC6C.".into());
            }
            "themeSaved" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Appearance;
                s.ui.theme_editor.saved_notice = true;
            }
            "accessibility" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Accessibility;
            }
            "largeText" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Accessibility;
                s.preferences.larger_text = false;
            }
            "largeTextOn" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Accessibility;
                s.preferences.larger_text = true;
            }
            "highContrast" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Accessibility;
                s.preferences.high_contrast = false;
            }
            "highContrastOn" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Accessibility;
                s.preferences.high_contrast = true;
            }
            "reducedMotion" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Accessibility;
                s.preferences.reduced_motion = false;
            }
            "reducedMotionOn" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Accessibility;
                s.preferences.reduced_motion = true;
            }
            "tray" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Tray;
                s.preferences.launch_at_startup = false;
                s.preferences.keep_paid_route_in_tray = false;
            }
            "trayLaunchOn" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Tray;
                s.preferences.launch_at_startup = true;
            }
            "trayConsent" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Tray;
                s.ui.tray_consent_pending = true;
            }
            "trayAllowed" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Tray;
                s.preferences.keep_paid_route_in_tray = true;
            }
            "support" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Support;
            }
            "serviceStatus" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::ServiceStatus;
            }
            "diagnostics" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Diagnostics;
                s.ui.diagnostics.export_outcome = None;
            }
            "diagnosticsSaved" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Diagnostics;
                s.ui.diagnostics.export_outcome = Some(DiagnosticsExportOutcome::Saved {
                    path_display: "Documents\\flagg-diagnostics.json".into(),
                });
            }
            "update" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::UpdateAndRepair;
                s.ui.update.phase = UpdatePhase::Idle;
            }
            "updateConfirm" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::UpdateAndRepair;
                s.ui.update.phase = UpdatePhase::ConfirmInstall;
            }
            "updating" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::UpdateAndRepair;
                s.ui.update.phase = UpdatePhase::Installing { step: 2 };
            }
            "repairing" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::UpdateAndRepair;
                s.ui.update.repair_phase = RepairPhase::Running;
            }
            "repairResult" => {
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::UpdateAndRepair;
                s.ui.update.repair_phase = RepairPhase::Ready;
            }

            // Section 07 · Minimum window · 960 x 680 (6)
            "compactHome" => {
                s.set_compact_window();
                s.ui.page = Page::Home;
                s.analytics.days = TrendDays::Days7;
            }
            "compactHome30" => {
                s.set_compact_window();
                s.ui.page = Page::Home;
                s.analytics.days = TrendDays::Days30;
            }
            "compactGames" => {
                s.set_compact_window();
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::Library;
            }
            "compactGame" => {
                s.set_compact_window();
                s.ui.page = Page::Games;
                s.ui.games_subpage = GamesSubPage::GameDetail;
                s.selection.game_id = Some("counter-strike-2".into());
            }
            "compactReady" => {
                s.set_compact_window();
                s.set_route_frame("sg", RelayPreference::Auto, RoutingPhase::Ready);
                s.routing.comparison = Some(sample_flagg_ready_comparison("sg", "India"));
            }
            "compactAccount" => {
                s.set_compact_window();
                s.ui.page = Page::Account;
                s.ui.account_subpage = AccountSubPage::Overview;
            }

            _ => return None,
        }
        Some(s)
    }

    fn select_catalog_frame(&mut self, game_id: &str) {
        self.ui.page = Page::Games;
        self.ui.games_subpage = GamesSubPage::GameDetail;
        self.selection.game_id = Some(game_id.into());
    }

    fn set_route_frame(&mut self, region: &str, relay: RelayPreference, phase: RoutingPhase) {
        self.ui.page = Page::Games;
        self.ui.games_subpage = GamesSubPage::RouteWorkflow;
        self.selection.game_id = Some("counter-strike-2".into());
        self.selection.game_region = region.into();
        self.selection.relay_preference = relay;
        self.routing.phase = phase;
    }

    fn set_compact_window(&mut self) {
        self.ui.compact_layout = true;
        self.preferences.window_size = [960.0, 680.0];
    }

    /// Populates realistic fixture state matching Figma design previews (`is_sample_data: true`).
    pub fn sample_signed_in() -> Self {
        Self {
            auth_flow: AuthFlowState::SignedIn,
            account: AccountSnapshot {
                signed_in: true,
                account_id: "00000000-0000-4000-8000-000000000001".into(),
                display_name: "Flagg player".into(),
                entitlement: EntitlementState::FreeTier {
                    remaining_seconds: 42 * 60,
                    total_seconds: FREE_ALLOWANCE_SECONDS,
                },
                free_remaining_seconds: 42 * 60,
                free_balance_known: true,
                devices: vec![RegisteredDevice {
                    id: "dev-this-pc".into(),
                    label: "This PC".into(),
                    platform: "Windows".into(),
                    last_active: "Active now".into(),
                    is_current_pc: true,
                    active_session: false,
                }],
                max_devices: MAX_DEVICES,
                active_sessions_count: 0,
                max_sessions: MAX_OPTIMIZED_SESSIONS,
                active_session_device: None,
                access_check: AccessCheckState::Confirmed {
                    at_label: "Today, 19:18".into(),
                },
                last_confirmed_at: Some("Today, 19:18".into()),
            },
            analytics: sample_home_analytics(),
            activity: sample_activity_state(),
            ui: TransientUi {
                page: Page::Home,
                ..Default::default()
            },
            ..Self::default()
        }
    }
}

fn sample_three_devices() -> Vec<RegisteredDevice> {
    vec![
        RegisteredDevice {
            id: "dev-living-room".into(),
            label: "Living-room PC".into(),
            platform: "Windows".into(),
            last_active: "Last active today".into(),
            is_current_pc: false,
            active_session: true,
        },
        RegisteredDevice {
            id: "dev-galaxy-s24".into(),
            label: "Galaxy S24".into(),
            platform: "Android".into(),
            last_active: "Yesterday".into(),
            is_current_pc: false,
            active_session: false,
        },
        RegisteredDevice {
            id: "dev-iphone-15".into(),
            label: "iPhone 15".into(),
            platform: "iOS".into(),
            last_active: "22 Nov".into(),
            is_current_pc: false,
            active_session: false,
        },
    ]
}

fn sample_flagg_ready_comparison(region: &str, relay_label: &str) -> RouteComparisonSnapshot {
    RouteComparisonSnapshot {
        attempt_id: 1,
        game_id: "counter-strike-2".into(),
        game_name: "Counter-Strike 2".into(),
        game_region: region.into(),
        relay_id: Some("in-blr-01".into()),
        relay_label: Some(relay_label.into()),
        comparable_target: "cs2-relay-echo".into(),
        policy_revision: "v4.1".into(),
        checked_at_label: "Checked just now".into(),
        direct: PathMetrics {
            median_ms: Some(81.0),
            p95_ms: Some(106.0),
            jitter_ms: Some(7.0),
            sent: 24,
            on_time_replies: 24,
        },
        flagg: Some(PathMetrics {
            median_ms: Some(49.0),
            p95_ms: Some(71.0),
            jitter_ms: Some(4.0),
            sent: 24,
            on_time_replies: 24,
        }),
        paired_diff_ms: Some(32.0),
        recommendation_reason: "Flagg was 32 ms faster in this check".into(),
        direct_won: false,
        is_sample_data: true,
    }
}

fn sample_direct_best_comparison() -> RouteComparisonSnapshot {
    RouteComparisonSnapshot {
        attempt_id: 1,
        game_id: "valorant".into(),
        game_name: "VALORANT".into(),
        game_region: "in".into(),
        relay_id: Some("in-blr-01".into()),
        relay_label: Some("India".into()),
        comparable_target: "val-mumbai-target".into(),
        policy_revision: "v4.1".into(),
        checked_at_label: "Checked just now".into(),
        direct: PathMetrics {
            median_ms: Some(42.0),
            p95_ms: Some(54.0),
            jitter_ms: Some(3.0),
            sent: 24,
            on_time_replies: 24,
        },
        flagg: Some(PathMetrics {
            median_ms: Some(56.0),
            p95_ms: Some(70.0),
            jitter_ms: Some(5.0),
            sent: 24,
            on_time_replies: 24,
        }),
        paired_diff_ms: Some(-14.0),
        recommendation_reason: "Direct path was 14 ms faster in this check".into(),
        direct_won: true,
        is_sample_data: true,
    }
}

fn sample_insufficient_comparison() -> RouteComparisonSnapshot {
    RouteComparisonSnapshot {
        attempt_id: 1,
        game_id: "apex-legends".into(),
        game_name: "Apex Legends".into(),
        game_region: "sg".into(),
        relay_id: Some("in-blr-01".into()),
        relay_label: Some("India".into()),
        comparable_target: "apex-sg-target".into(),
        policy_revision: "v4.1".into(),
        checked_at_label: "20 Nov, 20:05".into(),
        direct: PathMetrics {
            median_ms: None,
            p95_ms: None,
            jitter_ms: None,
            sent: 20,
            on_time_replies: 12,
        },
        flagg: Some(PathMetrics {
            median_ms: None,
            p95_ms: None,
            jitter_ms: None,
            sent: 20,
            on_time_replies: 11,
        }),
        paired_diff_ms: None,
        recommendation_reason:
            "12 of 20 valid replies. At least 15 replies per path are needed for a recommendation."
                .into(),
        direct_won: true,
        is_sample_data: true,
    }
}

fn sample_active_session(region: &str, relay_label: &str) -> ActiveSessionState {
    ActiveSessionState {
        comparison_session: false,
        session_id: Some("11111111-1111-4111-8111-111111111111".into()),
        request_id: "req-live-1".into(),
        game_id: "counter-strike-2".into(),
        game_name: "Counter-Strike 2".into(),
        game_region: region.into(),
        relay_id: "in-blr-01".into(),
        relay_label: relay_label.into(),
        forwarding_confirmed: true,
        elapsed_seconds: 12 * 60 + 18,
        started_at: None,
        last_tick_at: None,
        billing_basis: BillingBasis::Free,
        process_verified: true,
        degraded_reason: None,
        reconnecting_reason: None,
        five_min_warning_shown: false,
        five_min_warning_dismissed: false,
    }
}

fn sample_home_analytics() -> HomeAnalytics {
    let points_7d = vec![
        TrendPoint {
            date_label: "18 Nov".into(),
            pairs: 2,
            direct_median_ms: Some(75.0),
            flagg_median_ms: Some(50.0),
        },
        TrendPoint {
            date_label: "19 Nov".into(),
            pairs: 1,
            direct_median_ms: Some(78.0),
            flagg_median_ms: Some(51.0),
        },
        TrendPoint {
            date_label: "20 Nov".into(),
            pairs: 3,
            direct_median_ms: Some(72.0),
            flagg_median_ms: Some(48.0),
        },
        TrendPoint {
            date_label: "21 Nov".into(),
            pairs: 0,
            direct_median_ms: None,
            flagg_median_ms: None,
        },
        TrendPoint {
            date_label: "22 Nov".into(),
            pairs: 2,
            direct_median_ms: Some(79.0),
            flagg_median_ms: Some(52.0),
        },
        TrendPoint {
            date_label: "23 Nov".into(),
            pairs: 2,
            direct_median_ms: Some(82.0),
            flagg_median_ms: Some(54.0),
        },
        TrendPoint {
            date_label: "24 Nov".into(),
            pairs: 2,
            direct_median_ms: Some(80.0),
            flagg_median_ms: Some(47.0),
        },
    ];
    let mut points_30d = Vec::with_capacity(30);
    for day in 1..=30 {
        let missing = day % 6 == 0;
        points_30d.push(TrendPoint {
            date_label: if day <= 6 {
                format!("{} Oct", day + 25)
            } else {
                format!("{} Nov", day - 6)
            },
            pairs: if missing { 0 } else { 2 },
            direct_median_ms: if missing {
                None
            } else {
                Some(76.0 + (day % 7) as f32)
            },
            flagg_median_ms: if missing {
                None
            } else {
                Some(47.0 + (day % 5) as f32)
            },
        });
    }
    HomeAnalytics {
        days: TrendDays::Days7,
        loading: false,
        offline: false,
        is_sample_data: true,
        error: None,
        last_updated: Some("Today, 19:18".into()),
        zone: "Asia/Kathmandu".into(),
        cohort: Some(TrendCohort {
            game_id: "counter-strike-2".into(),
            game_name: "Counter-Strike 2".into(),
            game_region: "Singapore".into(),
            relay_label: "India".into(),
            device_label: "This PC".into(),
            policy_revision: "v4.1".into(),
        }),
        points_7d,
        points_30d,
        latest_check: Some(sample_flagg_ready_comparison("sg", "India")),
        recent_session_ids: vec!["sess-cs2-sg".into(), "sess-val-in".into()],
    }
}

fn sample_activity_state() -> ActivityState {
    let cs2_comp = sample_flagg_ready_comparison("sg", "India");
    let cs2_mumbai_comp = sample_flagg_ready_comparison("in", "India");
    let val_comp = sample_direct_best_comparison();
    let apex_comp = sample_insufficient_comparison();

    let sessions = vec![
        SessionRecord {
            id: "sess-cs2-sg".into(),
            game_id: "counter-strike-2".into(),
            game_name: "Counter-Strike 2".into(),
            platform: "Windows".into(),
            game_region: "Singapore".into(),
            relay_label: "India".into(),
            outcome: SessionOutcome::Confirmed,
            forwarded_seconds: Some(27 * 60),
            started_label: "Today, 19:18".into(),
            interval_label: "24 November · 19:18–19:45 Nepal time".into(),
            linked_check_id: Some("chk-cs2-sg".into()),
            comparison: Some(cs2_comp.clone()),
            is_sample_data: true,
        },
        SessionRecord {
            id: "sess-cs2-mumbai".into(),
            game_id: "counter-strike-2".into(),
            game_name: "Counter-Strike 2".into(),
            platform: "Windows".into(),
            game_region: "Mumbai".into(),
            relay_label: "India".into(),
            outcome: SessionOutcome::Confirmed,
            forwarded_seconds: Some(27 * 60),
            started_label: "Today, 18:10".into(),
            interval_label: "24 November · 18:10–18:37 Nepal time".into(),
            linked_check_id: Some("chk-cs2-in".into()),
            comparison: Some(cs2_mumbai_comp.clone()),
            is_sample_data: true,
        },
        SessionRecord {
            id: "sess-val-in".into(),
            game_id: "valorant".into(),
            game_name: "VALORANT".into(),
            platform: "Windows".into(),
            game_region: "Mumbai".into(),
            relay_label: "India".into(),
            outcome: SessionOutcome::Confirmed,
            forwarded_seconds: Some(18 * 60),
            started_label: "Yesterday, 21:42".into(),
            interval_label: "23 November · 21:42–22:00 Nepal time".into(),
            linked_check_id: Some("chk-val-in".into()),
            comparison: Some(val_comp.clone()),
            is_sample_data: true,
        },
        SessionRecord {
            id: "sess-apex-sg".into(),
            game_id: "apex-legends".into(),
            game_name: "Apex Legends".into(),
            platform: "Windows".into(),
            game_region: "Singapore".into(),
            relay_label: "India".into(),
            outcome: SessionOutcome::Confirmed,
            forwarded_seconds: Some(34 * 60),
            started_label: "20 Nov, 20:05".into(),
            interval_label: "20 November · 20:05–20:39 Nepal time".into(),
            linked_check_id: Some("chk-apex-sg".into()),
            comparison: Some(apex_comp.clone()),
            is_sample_data: true,
        },
    ];

    let checks = vec![
        RouteCheckRecord {
            id: "chk-cs2-sg".into(),
            game_id: "counter-strike-2".into(),
            game_name: "Counter-Strike 2".into(),
            platform: "Windows".into(),
            game_region: "Singapore".into(),
            relay_label: "India".into(),
            outcome: CheckOutcome::FlaggReady,
            measured_label: "Today, 19:18".into(),
            comparison: cs2_comp,
            is_sample_data: true,
        },
        RouteCheckRecord {
            id: "chk-cs2-in".into(),
            game_id: "counter-strike-2".into(),
            game_name: "Counter-Strike 2".into(),
            platform: "Windows".into(),
            game_region: "Mumbai".into(),
            relay_label: "India".into(),
            outcome: CheckOutcome::FlaggReady,
            measured_label: "Today, 18:05".into(),
            comparison: cs2_mumbai_comp,
            is_sample_data: true,
        },
        RouteCheckRecord {
            id: "chk-val-in".into(),
            game_id: "valorant".into(),
            game_name: "VALORANT".into(),
            platform: "Windows".into(),
            game_region: "Mumbai".into(),
            relay_label: "Direct".into(),
            outcome: CheckOutcome::DirectBest,
            measured_label: "Yesterday, 21:42".into(),
            comparison: val_comp,
            is_sample_data: true,
        },
        RouteCheckRecord {
            id: "chk-apex-sg".into(),
            game_id: "apex-legends".into(),
            game_name: "Apex Legends".into(),
            platform: "Windows".into(),
            game_region: "Singapore".into(),
            relay_label: "India".into(),
            outcome: CheckOutcome::InsufficientEvidence,
            measured_label: "20 Nov, 20:05".into(),
            comparison: apex_comp,
            is_sample_data: true,
        },
    ];

    ActivityState {
        tab: ActivityTab::Sessions,
        filters: ActivityFilters::default(),
        sessions,
        checks,
        is_sample_data: true,
    }
}

#[cfg(test)]
pub const ALL_FIGMA_FRAME_KEYS: &[&str] = &[
    // Section 01 (17)
    "welcome",
    "consent",
    "browserAuth",
    "browserExisting",
    "authCancel",
    "authOffline",
    "authExpired",
    "homeLoading",
    "fresh",
    "home",
    "home30",
    "homeOffline",
    "paid",
    "soon",
    "expired",
    "used",
    "signedOut",
    // Section 02 (30)
    "games",
    "installed",
    "favorites",
    "search",
    "emptySearch",
    "gamesOffline",
    "fullCatalog",
    "game",
    "gameMumbai",
    "gameManual",
    "region",
    "relay",
    "missingInstall",
    "locate",
    "located",
    "dota",
    "valorant",
    "apex",
    "league",
    "fortnite",
    "rocket",
    "marvel",
    "siege",
    "destiny-2",
    "pubg-battlegrounds",
    "call-of-duty-warzone",
    "overwatch",
    "the-finals",
    "warframe",
    "roblox",
    // Section 03 (33)
    "setup",
    "setupDeclined",
    "installing",
    "checking",
    "ready",
    "directResult",
    "insufficient",
    "unsupported",
    "startingRoute",
    "live",
    "duringRecheck",
    "directSession",
    "gameOpened",
    "degraded",
    "reconnect",
    "stopping",
    "serviceError",
    "lowBalance",
    "exhausted",
    "gameMumbaiCheck",
    "gameMumbaiCheckResult",
    "gameMumbaiCheckStart",
    "gameMumbaiCheckLive",
    "gameMumbaiCheckRecheck",
    "gameMumbaiCheckStop",
    "gameMumbaiCheckReport",
    "gameManualCheck",
    "gameManualCheckResult",
    "gameManualCheckStart",
    "gameManualCheckLive",
    "gameManualCheckRecheck",
    "gameManualCheckStop",
    "gameManualCheckReport",
    // Section 04 (8)
    "activity",
    "activityEmpty",
    "checks",
    "routeReport",
    "directReport",
    "sessionReport",
    "earlierSession",
    "apexReport",
    // Section 05 (24)
    "account",
    "passes",
    "passesPaid",
    "passesSoon",
    "passesLow",
    "passesUsed",
    "passesExpired",
    "webAccount",
    "website",
    "websiteReturned",
    "websiteUnavailable",
    "restore",
    "accessOk",
    "accessOffline",
    "wrongAccount",
    "switchAccount",
    "devices",
    "deviceLimit",
    "removeConfirm",
    "removeAndroid",
    "removeIos",
    "deviceAvailable",
    "sessionLimit",
    "signOutConfirm",
    // Section 06 (28)
    "settings",
    "appearance",
    "themeMidnight",
    "themeEmber",
    "themeArcade",
    "customTheme",
    "customInvalid",
    "themeSaved",
    "accessibility",
    "largeText",
    "largeTextOn",
    "highContrast",
    "highContrastOn",
    "reducedMotion",
    "reducedMotionOn",
    "tray",
    "trayLaunchOn",
    "trayConsent",
    "trayAllowed",
    "support",
    "serviceStatus",
    "diagnostics",
    "diagnosticsSaved",
    "update",
    "updateConfirm",
    "updating",
    "repairing",
    "repairResult",
    // Section 07 (6)
    "compactHome",
    "compactHome30",
    "compactGames",
    "compactGame",
    "compactReady",
    "compactAccount",
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn resolves_all_146_figma_frame_keys() {
        let unique: HashSet<_> = ALL_FIGMA_FRAME_KEYS.iter().copied().collect();
        assert_eq!(unique.len(), 146, "must list all 146 unique frame keys");
        for key in unique {
            assert!(
                AppState::from_frame_key(key).is_some(),
                "AppState::from_frame_key({key:?}) must resolve"
            );
        }
        assert!(AppState::from_frame_key("nonexistentFrame").is_none());
    }

    #[test]
    fn preserves_independent_selections_across_navigation_cancel_and_chart_range() {
        let mut state = AppState::sample_signed_in();
        state.apply(Action::SelectGame("dota-2".into()));
        state.apply(Action::SelectGameRegion("sg".into()));
        state.apply(Action::SelectRelayPreference(RelayPreference::India));
        state.apply(Action::CheckRoute);
        let first_attempt = state.routing.attempt_id;

        state.apply(Action::CancelRouteCheck);
        assert_eq!(state.selection.game_id.as_deref(), Some("dota-2"));
        assert_eq!(state.selection.game_region, "sg");
        assert_eq!(state.selection.relay_preference, RelayPreference::India);
        assert_ne!(state.routing.attempt_id, first_attempt);

        state.apply(Action::Navigate(Page::Home));
        state.apply(Action::SetTrendDays(TrendDays::Days30));
        assert!(state.account.signed_in);
        assert_eq!(state.selection.game_id.as_deref(), Some("dota-2"));
        assert_eq!(state.selection.game_region, "sg");
        assert_eq!(state.selection.relay_preference, RelayPreference::India);
    }

    fn connect_without_service(state: &mut AppState) {
        state.service.installed = false;
        assert!(matches!(
            state.apply(Action::Connect).as_slice(),
            [SideEffect::RunRouteCheck {
                for_connect: true,
                ..
            }]
        ));
        state.apply(Action::RouteFailure {
            attempt_id: state.routing.attempt_id,
            phase: RoutingPhase::ServiceUnavailable,
            code: ErrorCode::ServiceUnavailable,
            detail: "Service unavailable".into(),
        });
    }

    #[test]
    fn connect_rechecks_an_unavailable_startup_service_before_falling_back() {
        let mut state = AppState::sample_signed_in();
        state.service.installed = false;
        state.service.running = false;
        state.service.driver_healthy = false;
        assert!(matches!(
            state.apply(Action::Connect).as_slice(),
            [SideEffect::RunRouteCheck {
                for_connect: true,
                ..
            }]
        ));
        let attempt_id = state.routing.attempt_id;
        state.apply(Action::RelayServiceReady { attempt_id });
        let effects = state.apply(Action::RelayAvailable {
            attempt_id,
            relay_id: "in-blr-01".into(),
        });
        assert!(matches!(
            effects.as_slice(),
            [SideEffect::StartRoutingSession { .. }]
        ));
    }

    #[test]
    fn connect_uses_direct_and_keeps_the_session_when_the_windows_service_is_missing() {
        let mut state = AppState::sample_signed_in();
        let free_time = state.account.free_remaining_seconds;
        connect_without_service(&mut state);
        assert_eq!(state.routing.phase, RoutingPhase::DirectSession);
        assert_eq!(state.routing.phase.label(), "Connected");
        let attempt_id = state.routing.attempt_id;
        let now = Instant::now();
        assert_eq!(
            state.tick(now),
            vec![SideEffect::SampleConnection {
                attempt_id,
                session_id: None
            }]
        );
        assert!(state.tick(now + Duration::from_secs(5)).is_empty());
        let sample = ConnectionSample::ServiceResponse { ms: 35 };
        state.apply(Action::ConnectionSampled {
            attempt_id,
            observed_at: Instant::now(),
            sample,
        });
        assert_eq!(state.routing.connection_sample, Some(sample));

        state.apply(Action::SelectGame("dota-2".into()));
        state.apply(Action::Connect);
        assert_eq!(state.ui.games_subpage, GamesSubPage::RouteWorkflow);
        assert_eq!(
            state.routing.direct_session.as_ref().unwrap().game_id,
            "counter-strike-2"
        );
        assert_eq!(state.account.free_remaining_seconds, free_time);
        assert_eq!(state.account.active_sessions_count, 0);

        state.apply(Action::EndDirectSession);
        state.apply(Action::ConnectionSampled {
            attempt_id,
            observed_at: Instant::now(),
            sample,
        });
        assert_eq!(state.routing.phase, RoutingPhase::Idle);
        assert!(state.routing.connection_sample.is_none());
    }

    #[test]
    fn retry_checks_the_original_game_and_ignores_stale_service_results() {
        let mut state = AppState::sample_signed_in();
        connect_without_service(&mut state);
        assert!(state.routing.error_detail.is_some());
        let stale = state.routing.attempt_id;
        state.apply(Action::SelectGame("dota-2".into()));
        let effects = state.apply(Action::RetryRelay);
        assert!(
            matches!(&effects[..], [SideEffect::RunRouteCheck {game_id, for_connect: true, ..}] if game_id == "counter-strike-2")
        );
        state.apply(Action::RelayServiceReady { attempt_id: stale });
        assert!(!state.service.installed);
        let attempt_id = state.routing.attempt_id;
        state.apply(Action::RelayServiceReady { attempt_id });
        assert!(state.service.installed);
        state.apply(Action::RouteFailure {
            attempt_id,
            phase: RoutingPhase::ServiceUnavailable,
            code: ErrorCode::ServiceUnavailable,
            detail: "Relay unavailable".into(),
        });
        assert_eq!(state.routing.phase, RoutingPhase::DirectSession);
        assert_eq!(
            state.routing.error_detail.as_deref(),
            Some("Relay unavailable")
        );
    }

    #[test]
    fn relay_samples_keep_local_traffic_during_authority_failure_and_recheck() {
        let mut state = AppState::from_frame_key("live").unwrap();
        let attempt_id = state.routing.attempt_id;
        let now = Instant::now();
        let first = state.routing.last_relay_traffic.unwrap();
        let traffic = RelayTraffic {
            sent: first.1.sent + 6,
            ..first.1
        };

        state.apply(Action::ConnectionSampled {
            attempt_id,
            observed_at: now,
            sample: ConnectionSample::Relay {
                traffic: Some(traffic),
                issue: Some(RelayIssue::AuthorityUnavailable),
            },
        });
        assert_eq!(state.routing.phase, RoutingPhase::Degraded);
        assert_eq!(state.routing.last_relay_traffic, Some((now, traffic)));

        assert!(matches!(
            state.apply(Action::RecheckActiveRoute).as_slice(),
            [SideEffect::SampleConnection {
                session_id: Some(_),
                ..
            }]
        ));
        assert_eq!(state.routing.phase, RoutingPhase::DuringRecheck);
        assert!(state.tick(now + Duration::from_secs(10)).is_empty());

        state.apply(Action::ConnectionSampled {
            attempt_id,
            observed_at: now + Duration::from_secs(1),
            sample: ConnectionSample::Relay {
                traffic: None,
                issue: Some(RelayIssue::WindowsServiceUnavailable),
            },
        });
        assert_eq!(state.routing.phase, RoutingPhase::Degraded);
        assert_eq!(state.routing.last_relay_traffic, Some((now, traffic)));

        state.apply(Action::ConnectionSampled {
            attempt_id,
            observed_at: now + Duration::from_secs(2),
            sample: ConnectionSample::Relay {
                traffic: Some(traffic),
                issue: None,
            },
        });
        assert_eq!(state.routing.phase, RoutingPhase::Connected);
        assert!(
            state
                .routing
                .active_session
                .as_ref()
                .unwrap()
                .degraded_reason
                .is_none()
        );
    }

    #[test]
    fn connect_arms_an_approved_relay_and_waits_for_game_traffic() {
        let mut state = AppState::sample_signed_in();
        assert!(matches!(
            state.apply(Action::Connect).as_slice(),
            [SideEffect::RunRouteCheck {
                for_connect: true,
                ..
            }]
        ));
        let attempt_id = state.routing.attempt_id;
        assert!(
            state
                .apply(Action::RelayAvailable {
                    attempt_id: attempt_id.wrapping_sub(1),
                    relay_id: "in-blr-01".into(),
                })
                .is_empty()
        );
        let start = state.apply(Action::RelayAvailable {
            attempt_id,
            relay_id: "in-blr-01".into(),
        });
        assert!(matches!(
            start.as_slice(),
            [SideEffect::StartRoutingSession { relay_id, .. }] if relay_id == "in-blr-01"
        ));
        state.apply(Action::TunnelPrepared { attempt_id });
        assert_eq!(state.routing.phase, RoutingPhase::Starting);
        assert_eq!(state.routing.start_step, 2);
        assert!(state.routing.active_session.is_none());
    }

    #[test]
    fn a_stale_v2_decision_checks_the_same_location_once_then_uses_direct() {
        let mut state = AppState::from_frame_key("game").unwrap();
        state.selection.game_id = Some("counter-strike-2".into());
        state.selection.game_region = "sg".into();
        state.selection.relay_preference = RelayPreference::Location {
            id: "np".into(),
            label: "Nepal".into(),
        };
        state.routing.phase = RoutingPhase::Starting;
        state.routing.connect_requested = true;
        let attempt = state.routing.attempt_id;
        let retries = state.apply(Action::RoutePlanStale {
            attempt_id: attempt,
        });
        assert!(retries.iter().any(|effect| matches!(
            effect,
            SideEffect::RunRouteCheck { for_connect: true, game_region, relay_preference, .. }
                if game_region == "sg" && relay_preference.wire_value() == "np"
        )));
        let next_attempt = state.routing.attempt_id;
        assert_ne!(next_attempt, attempt);
        state.routing.phase = RoutingPhase::Starting;
        assert!(
            state
                .apply(Action::RoutePlanStale {
                    attempt_id: attempt
                })
                .is_empty()
        );
        state.apply(Action::RoutePlanStale {
            attempt_id: next_attempt,
        });
        assert_eq!(state.routing.phase, RoutingPhase::DirectSession);
    }

    #[test]
    fn connect_starts_only_the_measured_relay_and_falls_back_on_failure() {
        let mut state = AppState::sample_signed_in();
        let effects = state.apply(Action::Connect);
        assert!(matches!(
            effects.as_slice(),
            [SideEffect::RunRouteCheck { .. }]
        ));
        let attempt_id = state.routing.attempt_id;
        let effects = state.apply(Action::MeasurementFinished {
            attempt_id,
            comparison: sample_flagg_ready_comparison("sg", "India"),
            phase: RoutingPhase::Ready,
        });
        assert!(matches!(
            effects.as_slice(),
            [SideEffect::StartRoutingSession { relay_id, .. }] if relay_id == "in-blr-01"
        ));
        assert_eq!(state.routing.phase, RoutingPhase::Starting);
        assert!(state.apply(Action::Connect).is_empty());

        state.apply(Action::RouteFailure {
            attempt_id,
            phase: RoutingPhase::ServiceUnavailable,
            code: ErrorCode::ServiceUnavailable,
            detail: "Windows service unavailable.".into(),
        });
        assert_eq!(state.routing.phase, RoutingPhase::DirectSession);
        assert!(state.routing.active_session.is_none());
    }

    #[test]
    fn late_measurement_from_old_attempt_id_is_ignored() {
        let mut state = AppState::sample_signed_in();
        state.apply(Action::CheckRoute);
        let stale_attempt = state.routing.attempt_id;
        state.apply(Action::SelectGame("valorant".into()));
        assert_ne!(state.routing.attempt_id, stale_attempt);

        state.apply(Action::MeasurementFinished {
            attempt_id: stale_attempt,
            comparison: sample_flagg_ready_comparison("sg", "India"),
            phase: RoutingPhase::Ready,
        });
        assert!(state.routing.comparison.is_none());
        assert_eq!(state.routing.phase, RoutingPhase::Idle);
    }

    #[test]
    fn monotonic_countdown_triggers_5m_warning_and_0s_exhaustion_on_free_tier_only() {
        let mut state = AppState::from_frame_key("live").unwrap();
        let t0 = Instant::now();
        state.account.free_remaining_seconds = 305;
        state.account.entitlement = EntitlementState::FreeTier {
            remaining_seconds: 305,
            total_seconds: FREE_ALLOWANCE_SECONDS,
        };
        if let Some(sess) = state.routing.active_session.as_mut() {
            sess.last_tick_at = Some(t0);
        }
        state.tick(t0 + Duration::from_secs(6));
        assert_eq!(state.account.free_remaining_seconds, 299);
        assert_eq!(state.routing.phase, RoutingPhase::LowBalance);

        let effects = state.tick(t0 + Duration::from_secs(306));
        assert_eq!(state.account.free_remaining_seconds, 0);
        assert_eq!(state.routing.phase, RoutingPhase::Exhausted);
        assert!(!state.account.has_usable_access());
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, SideEffect::StopRoutingSession { .. }))
        );

        // Paid pass preserves unused free balance.
        let mut paid = AppState::from_frame_key("paid").unwrap();
        paid.account.free_remaining_seconds = 1234;
        paid.routing.phase = RoutingPhase::Connected;
        let mut sess = sample_active_session("sg", "India");
        sess.billing_basis = BillingBasis::PaidPass;
        sess.last_tick_at = Some(t0);
        paid.routing.active_session = Some(sess);
        paid.tick(t0 + Duration::from_secs(120));
        assert_eq!(paid.account.free_remaining_seconds, 1234);
    }

    #[test]
    fn custom_theme_validates_hex_and_contrast_and_update_blocked_mid_session() {
        let mut state = AppState::sample_signed_in();
        state.apply(Action::SetCustomThemeHex("#12G86B".into()));
        state.apply(Action::ApplyTheme);
        assert!(state.ui.theme_editor.custom_hex_error.is_some());

        state.apply(Action::SetCustomThemeHex("#1F2227".into()));
        state.apply(Action::ApplyTheme);
        assert!(state.ui.theme_editor.custom_hex_error.is_some());

        state.apply(Action::SetCustomThemeHex("#4CE0B3".into()));
        state.apply(Action::ApplyTheme);
        assert!(state.ui.theme_editor.custom_hex_error.is_none());
        assert_eq!(state.preferences.theme, ThemeId::Custom);
        assert_eq!(state.preferences.custom_accent_hex, "#4CE0B3");

        let mut live = AppState::from_frame_key("live").unwrap();
        live.apply(Action::RequestInstallUpdate);
        assert_eq!(live.ui.update.phase, UpdatePhase::BlockedActiveSession);
    }

    #[test]
    fn degraded_reconnect_prompt_and_direct_switch_stop_active_session_cleanly() {
        let mut state = AppState::from_frame_key("degraded").unwrap();
        state.apply(Action::OpenReconnectPrompt);
        assert_eq!(state.routing.phase, RoutingPhase::Reconnecting);

        let effects = state.apply(Action::PlayDirect);
        assert_eq!(state.routing.phase, RoutingPhase::Stopping);
        assert!(state.routing.active_session.is_some());
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, SideEffect::StopRoutingSession { .. }))
        );

        state.apply(Action::SessionStopped { record: None });
        assert_eq!(state.routing.phase, RoutingPhase::DirectSession);
        assert!(state.routing.active_session.is_none());
        assert_eq!(state.account.active_sessions_count, 0);
    }

    #[test]
    fn reconnect_waits_for_stop_before_checking_the_active_game_again() {
        let mut state = AppState::from_frame_key("reconnect").unwrap();
        let old_attempt = state.routing.attempt_id;

        let effects = state.apply(Action::ReconnectFlaggRoute);
        assert_eq!(state.routing.phase, RoutingPhase::Stopping);
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, SideEffect::StopRoutingSession { .. }))
        );
        assert!(
            !effects
                .iter()
                .any(|effect| matches!(effect, SideEffect::StartRoutingSession { .. }))
        );

        let effects = state.apply(Action::SessionStopped { record: None });
        assert_ne!(state.routing.attempt_id, old_attempt);
        assert_eq!(state.routing.phase, RoutingPhase::Measuring);
        assert!(
            effects
                .iter()
                .any(|effect| matches!(effect, SideEffect::RunRouteCheck { .. }))
        );
    }
}
