#[cfg(any(unix, test))]
use std::io::Read;
use std::{
    collections::{BTreeMap, HashMap},
    fmt,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(test)]
use std::net::{SocketAddr, UdpSocket};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use ureq::{
    http::Uri,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

use crate::catalog::Catalog;

pub const PRODUCTION_ORIGIN: &str = "https://backend.flagg.dankey.tech/routing";
pub const LOCAL_ORIGIN: &str = "http://127.0.0.1:8081";
pub const PRODUCTION_BACKEND_ORIGIN: &str = "https://backend.flagg.dankey.tech";
pub const LOCAL_BACKEND_ORIGIN: &str = "http://127.0.0.1:8000";

#[cfg(test)]
const MIN_PROBES: usize = 20;
#[cfg(test)]
const MAX_PROBES: usize = 160;
#[cfg(test)]
const MIN_REPLIES: usize = 15;
#[cfg(test)]
const MAX_MEASURED_RELAYS: usize = 16;
#[cfg(test)]
const MIN_WINDOW_MS: u32 = 5000;
#[cfg(test)]
const MAX_WINDOW_MS: u32 = 30_000;
pub const MAX_DEADLINE_MS: u16 = 2000;
#[cfg(test)]
const MAX_PAYLOAD_BYTES: u16 = 1400;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_CATALOG_BYTES: u64 = 64 * 1024;
const MAX_ROUTES_BYTES: u64 = 64 * 1024;
const MAX_ANALYTICS_BYTES: u64 = 64 * 1024;
const MAX_SMALL_JSON_BYTES: u64 = 32 * 1024;
const MAX_ERROR_BODY_BYTES: u64 = 4 * 1024;
const MAX_OAUTH_CALLBACK_BYTES: usize = 8 * 1024;
#[cfg(test)]
const PROBE_MAGIC: [u8; 4] = *b"FLGP";

/// Secret-redacted device bearer credential (`frt1_...`).
#[derive(Clone, PartialEq, Eq)]
pub struct DeviceCredential(String);

impl DeviceCredential {
    /// Validates and wraps a `frt1_` device bearer token.
    pub fn new(token: impl Into<String>) -> Result<Self, &'static str> {
        let token = token.into();
        if !is_valid_device_token(&token) {
            return Err("Invalid device routing credential format.");
        }
        Ok(Self(token))
    }

    /// Returns the raw bearer token for Authorization headers only.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for DeviceCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceCredential(frt1_[REDACTED])")
    }
}

impl fmt::Display for DeviceCredential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("frt1_[REDACTED]")
    }
}

/// Secret-redacted bearer or session cookie token.
#[cfg(test)]
#[derive(Clone, PartialEq, Eq)]
pub struct SecretToken(String);

#[cfg(test)]
impl SecretToken {
    /// Validates that a secret token is non-empty, bounded, and free of control characters.
    pub fn new(token: impl Into<String>) -> Result<Self, &'static str> {
        let token = token.into();
        if token.is_empty() || token.len() > 8192 || token.bytes().any(|b| b.is_ascii_control()) {
            return Err("Invalid authentication token.");
        }
        Ok(Self(token))
    }

    /// Returns the raw token for request headers only.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
impl fmt::Debug for SecretToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretToken([REDACTED])")
    }
}

#[cfg(test)]
impl fmt::Display for SecretToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}

/// Actionable error classifications aligned with W08 and Go/Django APIs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiErrorCode {
    AuthRequired,
    AccessExhausted,
    DeviceLimit,
    DeviceAlreadyRegistered,
    SessionConflict,
    ServiceUnavailable,
    ProfileUnsupported,
    RegionUnavailable,
    CatalogRevisionChanged,
    SessionNotFound,
    InvalidRequest,
    TimedOut,
    #[allow(dead_code)]
    Cancelled,
    UnexpectedResponse,
}

impl ApiErrorCode {
    /// Maps the error to the W08 support diagnostics error code string.
    pub fn as_w08_code(self) -> &'static str {
        match self {
            Self::AuthRequired => "AUTH_REQUIRED",
            Self::AccessExhausted => "ACCESS_EXHAUSTED",
            Self::DeviceLimit | Self::DeviceAlreadyRegistered => "DEVICE_LIMIT",
            Self::SessionConflict => "SESSION_CONFLICT",
            Self::ServiceUnavailable | Self::TimedOut | Self::UnexpectedResponse => {
                "SERVICE_UNAVAILABLE"
            }
            Self::ProfileUnsupported => "PROFILE_UNSUPPORTED",
            Self::RegionUnavailable => "REGION_UNAVAILABLE",
            Self::CatalogRevisionChanged => "CATALOG_REVISION_CHANGED",
            Self::SessionNotFound => "SESSION_NOT_FOUND",
            Self::InvalidRequest => "INVALID_REQUEST",
            Self::Cancelled => "CANCELLED",
        }
    }
}

/// Redacted API error returned by routing and backend clients.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiError {
    pub code: ApiErrorCode,
    pub message: &'static str,
    pub status: Option<u16>,
    pub server_code: Option<String>,
    pub revision: Option<String>,
}

impl ApiError {
    fn new(code: ApiErrorCode, message: &'static str) -> Self {
        Self {
            code,
            message,
            status: None,
            server_code: None,
            revision: None,
        }
    }

    /// Returns user-safe copy without URLs or credentials.
    #[allow(dead_code)]
    pub fn user_message(&self) -> &'static str {
        self.message
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_w08_code(), self.message)
    }
}

impl std::error::Error for ApiError {}

/// Cancellation handle backed by an `AtomicBool` for attempt-scoped operations.
#[derive(Clone, Debug, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    /// Creates a new uncancelled token.
    pub fn new() -> Self {
        Self::default()
    }

    /// Wraps an existing `Arc<AtomicBool>`.
    #[allow(dead_code)]
    pub fn from_arc(cancelled: Arc<AtomicBool>) -> Self {
        Self { cancelled }
    }

    /// Marks the associated attempt as cancelled.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    /// Returns whether cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

/// Public routing discovery client for Go's `/v1/*` endpoints.
#[derive(Clone)]
pub struct RoutingClient {
    origin: String,
    allow_http: bool,
    agent: ureq::Agent,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct RelayDirectory {
    pub nodes: Vec<Relay>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Relay {
    pub id: String,
    #[serde(default)]
    pub region: String,
    pub label: String,
    #[serde(default)]
    pub location_label: Option<String>,
    #[serde(default)]
    pub probe_url: Option<String>,
    pub agent_reporting: bool,
    pub forwarding_ready: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameDetails {
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub game: Option<GameInfo>,
    #[serde(default)]
    pub routing_scopes: BTreeMap<String, String>,
    #[serde(default)]
    pub approved_game_regions: Vec<ApprovedRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameInfo {
    pub id: String,
    pub name: String,
    pub genre: String,
    pub platforms: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ApprovedRegion {
    pub platform: String,
    pub game_region: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AvailableRoutes {
    #[serde(default)]
    pub revision: String,
    pub game_id: String,
    pub platform: String,
    pub game_region: String,
    #[serde(default)]
    pub routing_scope: String,
    pub candidates: Vec<Candidate>,
    #[serde(default = "default_true")]
    pub direct_available: bool,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub relay_id: String,
    pub relay_region: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub relay_label: String,
    #[serde(default)]
    pub profile_id: String,
    #[serde(default)]
    pub policy_sha256: String,
    #[serde(default)]
    pub comparable_target: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub traffic_scope: String,
}

impl Candidate {
    pub fn display_relay(&self) -> &str {
        if self.relay_label.is_empty() {
            region_label(&self.relay_region)
        } else {
            &self.relay_label
        }
    }
}

#[cfg(test)]
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RoutePlanRequest {
    pub platform: String,
    pub game_region: String,
    pub relay_preference: String,
    pub revision: String,
    pub measurement: PairedMeasurement,
}

#[cfg(test)]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RoutePlanDecision {
    pub mode: String,
    pub reason: String,
    #[serde(default)]
    pub candidate: Option<Candidate>,
}

const fn default_true() -> bool {
    true
}

impl RoutingClient {
    /// Builds a client from `FLAGG_ROUTING_ORIGIN`, defaulting to localhost in debug or HTTPS in release.
    pub fn configured() -> Result<Self, &'static str> {
        let origin = std::env::var("FLAGG_ROUTING_ORIGIN").ok();
        let fallback = if cfg!(debug_assertions) {
            LOCAL_ORIGIN
        } else {
            PRODUCTION_ORIGIN
        };
        Self::new(
            origin
                .as_deref()
                .filter(|value| !value.is_empty())
                .unwrap_or(fallback),
            cfg!(debug_assertions),
        )
    }

    /// Builds a client for an explicit origin, enforcing HTTPS in release builds.
    #[allow(dead_code)]
    pub fn with_origin(origin: &str) -> Result<Self, &'static str> {
        Self::new(origin, cfg!(debug_assertions))
    }

    fn new(origin: &str, debug: bool) -> Result<Self, &'static str> {
        let normalized =
            validate_origin(origin, debug).map_err(|_| "Set a valid HTTPS routing service URL.")?;
        Ok(Self {
            origin: normalized,
            allow_http: debug,
            agent: build_http_agent(),
        })
    }

    /// Fetches the live Windows game catalog with structured error detail.
    pub fn catalog_detailed(&self) -> Result<Catalog, ApiError> {
        let catalog: Catalog = self.get_json("/v1/games?platform=windows", MAX_CATALOG_BYTES)?;
        catalog
            .validate()
            .map(|valid| valid.with_live_metadata("Just now"))
            .map_err(|message| ApiError::new(ApiErrorCode::UnexpectedResponse, message))
    }

    /// Fetches the public regional relay directory with structured error detail.
    pub fn relays_detailed(&self) -> Result<RelayDirectory, ApiError> {
        let directory: RelayDirectory = self.get_json("/v1/regions", MAX_SMALL_JSON_BYTES)?;
        for node in &directory.nodes {
            if checked_segment(&node.id).is_err() {
                return Err(ApiError::new(
                    ApiErrorCode::UnexpectedResponse,
                    "The routing service returned an invalid relay identifier.",
                ));
            }
            if !node.region.is_empty() && checked_segment(&node.region).is_err() {
                return Err(ApiError::new(
                    ApiErrorCode::UnexpectedResponse,
                    "The routing service returned an invalid relay region.",
                ));
            }
            if let Some(probe_url) = node.probe_url.as_deref().filter(|url| !url.is_empty())
                && validate_origin(probe_url, self.allow_http).is_err()
            {
                return Err(ApiError::new(
                    ApiErrorCode::UnexpectedResponse,
                    "The routing service returned an unsafe relay probe URL.",
                ));
            }
        }
        Ok(directory)
    }

    /// Measures a fresh HTTPS health response for Flagg's control service.
    pub fn control_response_ms(&self) -> Result<u32, ApiError> {
        #[derive(Deserialize)]
        struct Health {
            status: String,
        }

        let started = Instant::now();
        let response: Health = self.get_json("/healthz", MAX_SMALL_JSON_BYTES)?;
        if response.status != "ok" {
            return Err(ApiError::new(
                ApiErrorCode::UnexpectedResponse,
                "Flagg did not return a healthy control response.",
            ));
        }
        Ok(started.elapsed().as_millis().clamp(1, u128::from(u32::MAX)) as u32)
    }

    /// Fetches approved Windows regions, scopes, and catalog revision for a game.
    #[allow(dead_code)]
    pub fn game(&self, game: &str) -> Result<GameDetails, &'static str> {
        self.game_detailed(game).map_err(|error| error.message)
    }

    /// Fetches game details with structured error detail.
    pub fn game_detailed(&self, game: &str) -> Result<GameDetails, ApiError> {
        let game = checked_segment(game)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let mut details: GameDetails =
            self.get_json(&format!("/v1/games/{game}"), MAX_SMALL_JSON_BYTES)?;
        details.approved_game_regions.retain(|region| {
            region.platform == "windows" && checked_segment(&region.game_region).is_ok()
        });
        details
            .approved_game_regions
            .sort_by(|a, b| a.game_region.cmp(&b.game_region));
        details
            .approved_game_regions
            .dedup_by(|a, b| a.game_region == b.game_region);
        Ok(details)
    }

    /// Fetches available route candidates for a specific game, game-server region, and relay preference.
    #[allow(dead_code)]
    pub fn routes(
        &self,
        game: &str,
        region: &str,
        relay: &str,
    ) -> Result<AvailableRoutes, &'static str> {
        self.routes_detailed(game, region, relay)
            .map_err(|error| error.message)
    }

    /// Fetches available route candidates with structured error detail.
    pub fn routes_detailed(
        &self,
        game: &str,
        region: &str,
        relay: &str,
    ) -> Result<AvailableRoutes, ApiError> {
        let game = checked_segment(game)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let region = checked_segment(region)
            .map_err(|msg| ApiError::new(ApiErrorCode::RegionUnavailable, msg))?;
        let relay = checked_segment(relay)
            .map_err(|msg| ApiError::new(ApiErrorCode::RegionUnavailable, msg))?;
        let routes: AvailableRoutes = self.get_json(
            &format!(
                "/v1/games/{game}/routes?platform=windows&gameRegion={region}&relayPreference={relay}"
            ),
            MAX_ROUTES_BYTES,
        )?;
        if routes.game_id != game || routes.platform != "windows" || routes.game_region != region {
            return Err(ApiError::new(
                ApiErrorCode::UnexpectedResponse,
                "The routing service returned a different game or server region.",
            ));
        }
        for candidate in &routes.candidates {
            if checked_segment(&candidate.relay_id).is_err()
                || checked_segment(&candidate.relay_region).is_err()
            {
                return Err(ApiError::new(
                    ApiErrorCode::UnexpectedResponse,
                    "The routing service returned an invalid candidate relay.",
                ));
            }
        }
        Ok(routes)
    }

    /// Submits paired target measurements to `POST /v1/games/{id}/route-plan`.
    #[cfg(test)]
    pub fn route_plan(
        &self,
        game: &str,
        request: &RoutePlanRequest,
    ) -> Result<RoutePlanDecision, ApiError> {
        let game = checked_segment(game)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        if request.platform != "windows" {
            return Err(ApiError::new(
                ApiErrorCode::ProfileUnsupported,
                "Only Windows route plans are supported by this client.",
            ));
        }
        let _ = checked_segment(&request.game_region)
            .map_err(|msg| ApiError::new(ApiErrorCode::RegionUnavailable, msg))?;
        if !request.relay_preference.is_empty() && request.relay_preference != "auto" {
            let _ = checked_segment(&request.relay_preference)
                .map_err(|msg| ApiError::new(ApiErrorCode::RegionUnavailable, msg))?;
        }
        if request.revision.trim().is_empty() {
            return Err(ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Catalog revision is required for route plan evaluation.",
            ));
        }
        validate_measurement_shape(&request.measurement)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;

        let body = serde_json::to_vec(request).map_err(|_| {
            ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Could not encode route plan measurement.",
            )
        })?;
        let url = format!("{}/v1/games/{game}/route-plan", self.origin);
        call_json_url(
            &self.agent,
            "POST",
            &url,
            Some(&body),
            &[],
            MAX_SMALL_JSON_BYTES,
        )
    }

    fn get_json<T: DeserializeOwned>(&self, path: &str, limit: u64) -> Result<T, ApiError> {
        let url = format!("{}{path}", self.origin);
        call_json_url(&self.agent, "GET", &url, None, &[], limit)
    }
}

/// Paired probe RTT vector (`0` means missed deadline / timeout).
#[cfg(test)]
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PathSamples {
    pub rtt_ms: Vec<u16>,
}

/// Complete paired measurement matching `routing/internal/games/choice.go`.
#[cfg(test)]
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PairedMeasurement {
    pub comparable_target: String,
    pub measured_at: String,
    pub window_ms: u32,
    pub deadline_ms: u16,
    pub payload_bytes: u16,
    pub direct: PathSamples,
    pub relays: BTreeMap<String, PathSamples>,
}

/// Deterministic path summary computed from paired probes (`W06`, `A02`).
#[derive(Clone, Debug, PartialEq)]
pub struct PathMetrics {
    pub sent: u32,
    pub on_time_replies: u32,
    pub lost: u32,
    pub loss_percent: Option<f64>,
    pub median_ms: Option<f64>,
    pub p95_ms: Option<u16>,
    pub jitter_ms: Option<f64>,
}

/// Comparison between direct path and one relay candidate for the same attempt.
#[cfg(test)]
#[derive(Clone, Debug, PartialEq)]
pub struct PairedPathComparison {
    pub relay_id: String,
    pub metrics: PathMetrics,
    /// Signed `direct_median - flagg_median` in milliseconds (positive means Flagg is faster).
    pub paired_median_diff_ms: Option<f64>,
    pub meets_threshold: bool,
    pub loss_regressed: bool,
    pub p95_regressed: bool,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdvisoryVerdict {
    RelayRecommended,
    DirectBest,
    InsufficientEvidence,
    NoComparableRelay,
}

/// Local deterministic advisory evaluation matching `routing/internal/games/choice.go`.
#[cfg(test)]
#[derive(Clone, Debug, PartialEq)]
pub struct LocalAdvisoryEvaluation {
    pub verdict: AdvisoryVerdict,
    pub mode: String,
    pub reason: String,
    pub go_compatible_reason: String,
    pub selected_candidate: Option<Candidate>,
    pub direct: PathMetrics,
    pub comparisons: BTreeMap<String, PairedPathComparison>,
    pub best_compared_relay: Option<PairedPathComparison>,
    pub paired_median_diff_ms: Option<f64>,
}

/// Computes exact median RTT, nearest-rank p95 (`ceil(0.95 * n)`), adjacent-pair jitter, and loss `%`.
///
/// Sample values of `0` mark missed-deadline timeouts and reset jitter adjacency.
pub fn compute_path_metrics(
    samples: &[u16],
    deadline_ms: u16,
) -> Result<PathMetrics, &'static str> {
    if deadline_ms == 0 || deadline_ms > MAX_DEADLINE_MS {
        return Err("Probe deadline must be between 1 and 2000 ms.");
    }
    let sent = samples.len();
    let mut replies = Vec::with_capacity(sent);
    for &rtt in samples {
        if rtt > deadline_ms {
            return Err("Sample RTT exceeded the shared response deadline.");
        }
        if rtt > 0 {
            replies.push(rtt);
        }
    }

    let on_time_replies = replies.len();
    let lost = sent - on_time_replies;
    let loss_percent = if sent == 0 {
        None
    } else {
        Some((lost as f64) * 100.0 / (sent as f64))
    };

    replies.sort_unstable();
    let (median_ms, p95_ms) = if replies.is_empty() {
        (None, None)
    } else {
        let n = replies.len();
        let median = (f64::from(replies[(n - 1) / 2]) + f64::from(replies[n / 2])) / 2.0;
        let p95_index = (95 * n).div_ceil(100) - 1;
        (Some(median), Some(replies[p95_index]))
    };

    // Adjacent valid pairs only; a gap (`0`) resets adjacency per A02/W06.
    let mut adjacent_diffs: Vec<u16> = samples
        .windows(2)
        .filter_map(|pair| {
            if pair[0] > 0 && pair[1] > 0 {
                Some(pair[0].abs_diff(pair[1]))
            } else {
                None
            }
        })
        .collect();
    let jitter_ms = if adjacent_diffs.is_empty() {
        None
    } else {
        adjacent_diffs.sort_unstable();
        let m = adjacent_diffs.len();
        Some((f64::from(adjacent_diffs[(m - 1) / 2]) + f64::from(adjacent_diffs[m / 2])) / 2.0)
    };

    Ok(PathMetrics {
        sent: sent as u32,
        on_time_replies: on_time_replies as u32,
        lost: lost as u32,
        loss_percent,
        median_ms,
        p95_ms,
        jitter_ms,
    })
}

#[cfg(test)]
fn validate_measurement_shape(measurement: &PairedMeasurement) -> Result<(), &'static str> {
    if checked_segment(&measurement.comparable_target).is_err() {
        return Err("Provide a valid comparable target identifier.");
    }
    if measurement.window_ms < MIN_WINDOW_MS || measurement.window_ms > MAX_WINDOW_MS {
        return Err("Measurement window must be between 5000 and 30000 ms.");
    }
    if measurement.deadline_ms == 0 || measurement.deadline_ms > MAX_DEADLINE_MS {
        return Err("Probe deadline must be between 1 and 2000 ms.");
    }
    if measurement.payload_bytes == 0 || measurement.payload_bytes > MAX_PAYLOAD_BYTES {
        return Err("Probe payload must be between 1 and 1400 bytes.");
    }
    if measurement.relays.len() > MAX_MEASURED_RELAYS {
        return Err("Measurement includes too many relays.");
    }
    let direct_sent = measurement.direct.rtt_ms.len();
    if !(MIN_PROBES..=MAX_PROBES).contains(&direct_sent) {
        return Err("Each path needs 20 to 160 probes.");
    }
    let _ = compute_path_metrics(&measurement.direct.rtt_ms, measurement.deadline_ms)?;
    for (relay_id, samples) in &measurement.relays {
        if checked_segment(relay_id).is_err() {
            return Err("Invalid measured relay identifier.");
        }
        if samples.rtt_ms.len() != direct_sent {
            return Err("Measure the same number of probes for each path.");
        }
        let _ = compute_path_metrics(&samples.rtt_ms, measurement.deadline_ms)?;
    }
    Ok(())
}

/// Evaluates paired route measurements locally against `now` (`choice.go` parity).
#[cfg(test)]
pub fn evaluate_advisory_route_at(
    now: SystemTime,
    candidates: &[Candidate],
    measurement: &PairedMeasurement,
) -> Result<LocalAdvisoryEvaluation, &'static str> {
    validate_measurement_shape(measurement)?;
    let measured_at =
        parse_rfc3339_utc(&measurement.measured_at).ok_or("Measurement timestamp is invalid.")?;
    let max_future = now + Duration::from_secs(2);
    let min_past = now
        .checked_sub(Duration::from_secs(60))
        .unwrap_or(UNIX_EPOCH);
    if measured_at > max_future || measured_at < min_past {
        return Err("Measurement sample is stale or outside the valid clock window.");
    }

    let direct = compute_path_metrics(&measurement.direct.rtt_ms, measurement.deadline_ms)?;
    let mut relay_metrics = BTreeMap::new();
    for (relay_id, samples) in &measurement.relays {
        let summary = compute_path_metrics(&samples.rtt_ms, measurement.deadline_ms)?;
        relay_metrics.insert(relay_id.clone(), summary);
    }

    if (direct.on_time_replies as usize) < MIN_REPLIES {
        return Ok(LocalAdvisoryEvaluation {
            verdict: AdvisoryVerdict::InsufficientEvidence,
            mode: "direct".into(),
            reason: "INSUFFICIENT_EVIDENCE".into(),
            go_compatible_reason: "INSUFFICIENT_DIRECT_EVIDENCE".into(),
            selected_candidate: None,
            direct,
            comparisons: BTreeMap::new(),
            best_compared_relay: None,
            paired_median_diff_ms: None,
        });
    }

    let direct_median = direct.median_ms.unwrap_or(0.0);
    let direct_p95 = direct.p95_ms.unwrap_or(u16::MAX);
    let improvement_floor = (direct_median * 0.10).max(8.0);

    let mut comparisons = BTreeMap::new();
    let mut saw_matching_measurement = false;
    let mut saw_sufficient_relay = false;
    let mut best_qualifying: Option<(&Candidate, PairedPathComparison)> = None;
    let mut best_overall: Option<PairedPathComparison> = None;

    for candidate in candidates {
        if candidate.comparable_target != measurement.comparable_target {
            continue;
        }
        let Some(metrics) = relay_metrics.get(&candidate.relay_id) else {
            continue;
        };
        saw_matching_measurement = true;

        let paired_diff = metrics
            .median_ms
            .map(|relay_median| direct_median - relay_median);
        let loss_regressed = metrics.lost > direct.lost;
        let p95_regressed = metrics
            .p95_ms
            .is_some_and(|relay_p95| relay_p95 > direct_p95);
        let sufficient = (metrics.on_time_replies as usize) >= MIN_REPLIES;
        if sufficient {
            saw_sufficient_relay = true;
        }
        let meets_threshold = sufficient
            && !loss_regressed
            && !p95_regressed
            && paired_diff.is_some_and(|diff| diff >= improvement_floor);

        let comparison = PairedPathComparison {
            relay_id: candidate.relay_id.clone(),
            metrics: metrics.clone(),
            paired_median_diff_ms: paired_diff,
            meets_threshold,
            loss_regressed,
            p95_regressed,
        };
        comparisons.insert(candidate.relay_id.clone(), comparison.clone());

        if sufficient {
            if best_overall
                .as_ref()
                .is_none_or(|current| is_better_comparison(&comparison, current))
            {
                best_overall = Some(comparison.clone());
            }
            if meets_threshold
                && best_qualifying
                    .as_ref()
                    .is_none_or(|(_, current)| is_better_comparison(&comparison, current))
            {
                best_qualifying = Some((candidate, comparison));
            }
        }
    }

    if let Some((winner, comparison)) = best_qualifying {
        return Ok(LocalAdvisoryEvaluation {
            verdict: AdvisoryVerdict::RelayRecommended,
            mode: "relay".into(),
            reason: "MEASURED_IMPROVEMENT".into(),
            go_compatible_reason: "MEASURED_IMPROVEMENT".into(),
            selected_candidate: Some(winner.clone()),
            direct,
            comparisons,
            paired_median_diff_ms: comparison.paired_median_diff_ms,
            best_compared_relay: Some(comparison),
        });
    }

    if saw_sufficient_relay {
        let diff = best_overall.as_ref().and_then(|c| c.paired_median_diff_ms);
        return Ok(LocalAdvisoryEvaluation {
            verdict: AdvisoryVerdict::DirectBest,
            mode: "direct".into(),
            reason: "NO_MEASURED_IMPROVEMENT".into(),
            go_compatible_reason: "NO_MEASURED_IMPROVEMENT".into(),
            selected_candidate: None,
            direct,
            comparisons,
            best_compared_relay: best_overall,
            paired_median_diff_ms: diff,
        });
    }

    if saw_matching_measurement {
        return Ok(LocalAdvisoryEvaluation {
            verdict: AdvisoryVerdict::InsufficientEvidence,
            mode: "direct".into(),
            reason: "INSUFFICIENT_EVIDENCE".into(),
            go_compatible_reason: "NO_COMPARABLE_RELAY".into(),
            selected_candidate: None,
            direct,
            comparisons,
            best_compared_relay: None,
            paired_median_diff_ms: None,
        });
    }

    Ok(LocalAdvisoryEvaluation {
        verdict: AdvisoryVerdict::NoComparableRelay,
        mode: "direct".into(),
        reason: "NO_COMPARABLE_RELAY".into(),
        go_compatible_reason: "NO_COMPARABLE_RELAY".into(),
        selected_candidate: None,
        direct,
        comparisons,
        best_compared_relay: None,
        paired_median_diff_ms: None,
    })
}

#[cfg(test)]
fn is_better_comparison(left: &PairedPathComparison, right: &PairedPathComparison) -> bool {
    if left.metrics.lost != right.metrics.lost {
        return left.metrics.lost < right.metrics.lost;
    }
    let left_p95 = left.metrics.p95_ms.unwrap_or(u16::MAX);
    let right_p95 = right.metrics.p95_ms.unwrap_or(u16::MAX);
    if left_p95 != right_p95 {
        return left_p95 < right_p95;
    }
    let left_jitter = left.metrics.jitter_ms.unwrap_or(f64::INFINITY);
    let right_jitter = right.metrics.jitter_ms.unwrap_or(f64::INFINITY);
    if left_jitter != right_jitter {
        return left_jitter < right_jitter;
    }
    let left_med = left.metrics.median_ms.unwrap_or(f64::INFINITY);
    let right_med = right.metrics.median_ms.unwrap_or(f64::INFINITY);
    if (left_med - right_med).abs() > f64::EPSILON {
        return left_med < right_med;
    }
    left.relay_id < right.relay_id
}

/// Configuration for running a paired non-ICMP probe check.
#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedProbeConfig {
    pub comparable_target: String,
    pub probe_count: usize,
    pub window_ms: u32,
    pub deadline_ms: u16,
    pub payload_bytes: u16,
}

#[cfg(test)]
impl PairedProbeConfig {
    /// Default W06 policy (`20` probes, `5000ms` window, `225ms` deadline, `48B` payload).
    pub fn default_for_target(comparable_target: impl Into<String>) -> Self {
        Self {
            comparable_target: comparable_target.into(),
            probe_count: MIN_PROBES,
            window_ms: MIN_WINDOW_MS,
            deadline_ms: 225,
            payload_bytes: 48,
        }
    }

    fn validate(&self) -> Result<(), &'static str> {
        let _ = checked_segment(&self.comparable_target)?;
        if !(MIN_PROBES..=MAX_PROBES).contains(&self.probe_count) {
            return Err("Probe count must be between 20 and 160.");
        }
        if self.window_ms < MIN_WINDOW_MS || self.window_ms > MAX_WINDOW_MS {
            return Err("Measurement window must be between 5000 and 30000 ms.");
        }
        if self.deadline_ms == 0 || self.deadline_ms > MAX_DEADLINE_MS {
            return Err("Probe deadline must be between 1 and 2000 ms.");
        }
        if self.payload_bytes == 0 || self.payload_bytes > MAX_PAYLOAD_BYTES {
            return Err("Probe payload must be between 1 and 1400 bytes.");
        }
        Ok(())
    }
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbePath<'a> {
    Direct { target: &'a str },
    Relay { relay_id: &'a str, target: &'a str },
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProbeProgress {
    pub attempt_id: u64,
    pub completed_rounds: usize,
    pub total_rounds: usize,
}

#[cfg(test)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeError {
    InvalidConfig(&'static str),
    Cancelled,
    Transport(&'static str),
}

#[cfg(test)]
impl fmt::Display for ProbeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfig(msg) | Self::Transport(msg) => f.write_str(msg),
            Self::Cancelled => f.write_str("Route check was cancelled."),
        }
    }
}

#[cfg(test)]
impl std::error::Error for ProbeError {}

/// Non-ICMP probe transport interface (UDP echo, TCP connect, or Windows service helper).
#[cfg(test)]
pub trait ProbeTransport {
    /// Sends one bounded probe over `path` and returns `Some(rtt_ms)` if replied before `deadline`,
    /// `None` on timeout/late reply, or `Err(ProbeError::Cancelled)` if cancelled.
    fn probe_once(
        &mut self,
        path: ProbePath<'_>,
        seq: usize,
        payload_bytes: u16,
        deadline: Duration,
        cancel: &AtomicBool,
    ) -> Result<Option<u16>, ProbeError>;
}

/// Clock abstraction enabling deterministic pacing tests and real-time measurement.
#[cfg(test)]
pub trait ProbeClock {
    fn elapsed(&self) -> Duration;
    fn system_now(&self) -> SystemTime;
    fn sleep_or_cancel(&mut self, duration: Duration, cancel: &AtomicBool) -> bool;
}

/// Non-ICMP UDP echo probe transport with nonce verification and duplicate suppression.
#[cfg(test)]
pub struct UdpProbeTransport {
    direct_addr: SocketAddr,
    relay_addrs: HashMap<String, SocketAddr>,
}

#[cfg(test)]
impl UdpProbeTransport {
    pub fn new(direct_addr: SocketAddr, relay_addrs: HashMap<String, SocketAddr>) -> Self {
        Self {
            direct_addr,
            relay_addrs,
        }
    }
}

#[cfg(test)]
impl ProbeTransport for UdpProbeTransport {
    fn probe_once(
        &mut self,
        path: ProbePath<'_>,
        seq: usize,
        payload_bytes: u16,
        deadline: Duration,
        cancel: &AtomicBool,
    ) -> Result<Option<u16>, ProbeError> {
        if cancel.load(Ordering::Acquire) {
            return Err(ProbeError::Cancelled);
        }
        let target_addr = match path {
            ProbePath::Direct { .. } => self.direct_addr,
            ProbePath::Relay { relay_id, .. } => *self
                .relay_addrs
                .get(relay_id)
                .ok_or(ProbeError::Transport("Missing probe target for relay."))?,
        };
        let packet_len = (payload_bytes as usize).clamp(16, MAX_PAYLOAD_BYTES as usize);
        let socket = UdpSocket::bind("0.0.0.0:0")
            .map_err(|_| ProbeError::Transport("Unable to open local UDP probe socket."))?;
        socket
            .connect(target_addr)
            .map_err(|_| ProbeError::Transport("Unable to connect UDP probe socket."))?;
        let _ = socket.set_read_timeout(Some(Duration::from_millis(25)));

        let mut nonce = [0u8; 8];
        if os_random_bytes(&mut nonce).is_err() {
            return Err(ProbeError::Transport("Random nonce generation failed."));
        }
        let mut outbound = vec![0u8; packet_len];
        outbound[0..4].copy_from_slice(&PROBE_MAGIC);
        outbound[4..8].copy_from_slice(&(seq as u32).to_be_bytes());
        outbound[8..16].copy_from_slice(&nonce);

        let started = Instant::now();
        if socket.send(&outbound).is_err() {
            return Ok(None);
        }

        let mut inbound = vec![0u8; packet_len + 1];
        loop {
            if cancel.load(Ordering::Acquire) {
                return Err(ProbeError::Cancelled);
            }
            if started.elapsed() >= deadline {
                return Ok(None);
            }
            match socket.recv(&mut inbound) {
                Ok(n)
                    if n == packet_len
                        && inbound[0..4] == PROBE_MAGIC
                        && inbound[4..8] == outbound[4..8]
                        && inbound[8..16] == nonce =>
                {
                    let elapsed_ms = started.elapsed().as_millis();
                    if elapsed_ms > deadline.as_millis() {
                        return Ok(None);
                    }
                    return Ok(Some((elapsed_ms as u16).max(1)));
                }
                Ok(_) => continue,
                Err(err)
                    if matches!(
                        err.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    continue;
                }
                Err(_) => return Ok(None),
            }
        }
    }
}

/// Runs a paired target measurement across `Direct` and `relay_ids` over at least `config.window_ms`.
///
/// Aborts immediately without emitting partial evidence if `cancel` is toggled (e.g. `attempt_id` changed).
#[cfg(test)]
pub fn run_paired_probe_measurement(
    attempt_id: u64,
    cancel: &AtomicBool,
    config: &PairedProbeConfig,
    relay_ids: &[String],
    transport: &mut impl ProbeTransport,
    clock: &mut impl ProbeClock,
    mut on_progress: impl FnMut(ProbeProgress),
) -> Result<PairedMeasurement, ProbeError> {
    config.validate().map_err(ProbeError::InvalidConfig)?;
    if relay_ids.len() > MAX_MEASURED_RELAYS {
        return Err(ProbeError::InvalidConfig("Too many candidate relays."));
    }
    let mut unique_relays = Vec::with_capacity(relay_ids.len());
    for relay_id in relay_ids {
        if checked_segment(relay_id).is_err() {
            return Err(ProbeError::InvalidConfig("Invalid relay identifier."));
        }
        if !unique_relays.contains(relay_id) {
            unique_relays.push(relay_id.clone());
        }
    }
    if cancel.load(Ordering::Acquire) {
        return Err(ProbeError::Cancelled);
    }

    let deadline = Duration::from_millis(u64::from(config.deadline_ms));
    let total_window = Duration::from_millis(u64::from(config.window_ms));
    let mut direct_rtts = Vec::with_capacity(config.probe_count);
    let mut relay_rtts: BTreeMap<String, Vec<u16>> = unique_relays
        .iter()
        .map(|id| (id.clone(), Vec::with_capacity(config.probe_count)))
        .collect();

    for seq in 0..config.probe_count {
        if cancel.load(Ordering::Acquire) {
            return Err(ProbeError::Cancelled);
        }
        let target_offset = Duration::from_millis(
            (u64::from(config.window_ms) * (seq as u64)) / (config.probe_count as u64),
        );
        let elapsed = clock.elapsed();
        if target_offset > elapsed && !clock.sleep_or_cancel(target_offset - elapsed, cancel) {
            return Err(ProbeError::Cancelled);
        }

        let direct_sample = normalize_probe_sample(
            transport.probe_once(
                ProbePath::Direct {
                    target: &config.comparable_target,
                },
                seq,
                config.payload_bytes,
                deadline,
                cancel,
            )?,
            config.deadline_ms,
        );
        direct_rtts.push(direct_sample);

        for relay_id in &unique_relays {
            if cancel.load(Ordering::Acquire) {
                return Err(ProbeError::Cancelled);
            }
            let relay_sample = normalize_probe_sample(
                transport.probe_once(
                    ProbePath::Relay {
                        relay_id,
                        target: &config.comparable_target,
                    },
                    seq,
                    config.payload_bytes,
                    deadline,
                    cancel,
                )?,
                config.deadline_ms,
            );
            if let Some(samples) = relay_rtts.get_mut(relay_id) {
                samples.push(relay_sample);
            }
        }

        on_progress(ProbeProgress {
            attempt_id,
            completed_rounds: seq + 1,
            total_rounds: config.probe_count,
        });
    }

    let elapsed = clock.elapsed();
    if elapsed < total_window && !clock.sleep_or_cancel(total_window - elapsed, cancel) {
        return Err(ProbeError::Cancelled);
    }
    let final_window_ms = (clock.elapsed().as_millis().min(u32::MAX as u128) as u32)
        .clamp(config.window_ms, MAX_WINDOW_MS);

    Ok(PairedMeasurement {
        comparable_target: config.comparable_target.clone(),
        measured_at: format_rfc3339_utc(clock.system_now()),
        window_ms: final_window_ms,
        deadline_ms: config.deadline_ms,
        payload_bytes: config.payload_bytes,
        direct: PathSamples {
            rtt_ms: direct_rtts,
        },
        relays: relay_rtts
            .into_iter()
            .map(|(id, rtt_ms)| (id, PathSamples { rtt_ms }))
            .collect(),
    })
}

#[cfg(test)]
fn normalize_probe_sample(sample: Option<u16>, deadline_ms: u16) -> u16 {
    match sample {
        Some(rtt) if rtt <= deadline_ms => rtt.max(1),
        _ => 0,
    }
}

/// RFC 7636 S256 PKCE parameters and request-bound OAuth state.
#[derive(Clone, PartialEq, Eq)]
pub struct PkceChallenge {
    pub code_verifier: String,
    pub code_challenge: String,
    pub code_challenge_method: &'static str,
    pub state: String,
}

impl PkceChallenge {
    /// Generates cryptographic random `code_verifier`, `S256` `code_challenge`, and `state`.
    pub fn generate() -> Result<Self, &'static str> {
        let mut verifier_bytes = [0u8; 32];
        let mut state_bytes = [0u8; 32];
        os_random_bytes(&mut verifier_bytes)?;
        os_random_bytes(&mut state_bytes)?;
        let code_verifier = base64url_encode(&verifier_bytes);
        let state = base64url_encode(&state_bytes);
        Self::from_verifier(code_verifier, state)
    }

    /// Computes an `S256` challenge from an existing verifier (43–128 RFC 7636 characters) and state.
    pub fn from_verifier(
        code_verifier: impl Into<String>,
        state: impl Into<String>,
    ) -> Result<Self, &'static str> {
        let code_verifier = code_verifier.into();
        let state = state.into();
        if !(43..=128).contains(&code_verifier.len())
            || !code_verifier.bytes().all(is_pkce_unreserved)
        {
            return Err("Invalid PKCE code verifier.");
        }
        if state.len() < 16 || state.len() > 256 || !state.bytes().all(is_pkce_unreserved) {
            return Err("Invalid OAuth state parameter.");
        }
        let digest = sha256(code_verifier.as_bytes());
        Ok(Self {
            code_verifier,
            code_challenge: base64url_encode(&digest),
            code_challenge_method: "S256",
            state,
        })
    }
}

impl fmt::Debug for PkceChallenge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PkceChallenge")
            .field("code_verifier", &"[REDACTED]")
            .field("code_challenge", &self.code_challenge)
            .field("code_challenge_method", &self.code_challenge_method)
            .field("state", &"[REDACTED]")
            .finish()
    }
}

/// Callback output returned by `LoopbackOAuthListener::wait_for_callback`.
#[derive(Clone, PartialEq, Eq)]
pub struct OAuthCallbackResult {
    pub code: String,
    pub code_verifier: String,
    pub redirect_uri: String,
    pub state: String,
}

impl fmt::Debug for OAuthCallbackResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OAuthCallbackResult")
            .field("code", &"[REDACTED]")
            .field("code_verifier", &"[REDACTED]")
            .field("redirect_uri", &self.redirect_uri)
            .field("state", &"[REDACTED]")
            .finish()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OAuthError {
    StateMismatch,
    InvalidCallbackPath,
    AccessDenied,
    MissingCode,
    MalformedRequest,
    Cancelled,
    TimedOut,
    ListenerFailed,
}

impl OAuthError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::StateMismatch => "Sign-in could not be verified. Start sign-in again.",
            Self::InvalidCallbackPath => "Sign-in callback reached an unexpected address.",
            Self::AccessDenied => "Sign-in was canceled before completion.",
            Self::MissingCode | Self::MalformedRequest => {
                "Sign-in did not return a valid authorization code."
            }
            Self::Cancelled => "Sign-in was canceled.",
            Self::TimedOut => "Sign-in timed out while waiting for the browser.",
            Self::ListenerFailed => "Could not listen on the local sign-in callback port.",
        }
    }
}

impl fmt::Display for OAuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.user_message())
    }
}

impl std::error::Error for OAuthError {}

/// Single-use RFC 8252 loopback OAuth callback listener bound to `127.0.0.1:0`.
pub struct LoopbackOAuthListener {
    listener: TcpListener,
    port: u16,
    callback_path: String,
    challenge: PkceChallenge,
}

impl LoopbackOAuthListener {
    /// Binds an ephemeral loopback listener (`127.0.0.1:0`) and generates PKCE + state.
    pub fn bind(callback_path: &str) -> Result<Self, &'static str> {
        if !callback_path.starts_with('/')
            || callback_path.len() > 128
            || callback_path.contains('?')
            || callback_path.contains('#')
            || callback_path
                .bytes()
                .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
        {
            return Err("OAuth callback path must be a clean absolute path.");
        }
        let challenge = PkceChallenge::generate()?;
        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|_| "Could not bind loopback OAuth callback listener.")?;
        let port = listener
            .local_addr()
            .map_err(|_| "Could not inspect loopback callback port.")?
            .port();
        Ok(Self {
            listener,
            port,
            callback_path: callback_path.to_owned(),
            challenge,
        })
    }

    #[allow(dead_code)]
    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn redirect_uri(&self) -> String {
        format!("http://127.0.0.1:{}{}", self.port, self.callback_path)
    }

    #[allow(dead_code)]
    pub fn challenge(&self) -> &PkceChallenge {
        &self.challenge
    }

    /// Builds the system-browser authorization URL with PKCE S256 challenge and state.
    pub fn authorization_url(
        &self,
        backend_origin: &str,
        authorize_path: &str,
        extra_params: &[(&str, &str)],
    ) -> Result<String, &'static str> {
        let origin = validate_origin(backend_origin, cfg!(debug_assertions))?;
        if !authorize_path.starts_with('/')
            || authorize_path.contains('?')
            || authorize_path.contains('#')
            || authorize_path
                .bytes()
                .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
        {
            return Err("Invalid OAuth authorization path.");
        }
        let redirect_uri = self.redirect_uri();
        let mut query = vec![
            "response_type=code".to_owned(),
            "platform=windows".to_owned(),
            format!("redirect_uri={}", percent_encode_component(&redirect_uri)),
            format!(
                "code_challenge={}",
                percent_encode_component(&self.challenge.code_challenge)
            ),
            format!(
                "code_challenge_method={}",
                self.challenge.code_challenge_method
            ),
            format!("state={}", percent_encode_component(&self.challenge.state)),
        ];
        for (key, value) in extra_params {
            if key.is_empty()
                || key
                    .bytes()
                    .any(|b| !(b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
            {
                return Err("Invalid OAuth query parameter key.");
            }
            query.push(format!("{key}={}", percent_encode_component(value)));
        }
        Ok(format!("{origin}{authorize_path}?{}", query.join("&")))
    }

    /// Waits for one valid loopback callback or aborts on cancellation, timeout, path mismatch, or state mismatch.
    ///
    /// Consumes `self` so the loopback `TcpListener` is always closed immediately on exit.
    pub fn wait_for_callback(
        self,
        timeout: Duration,
        cancel: &AtomicBool,
    ) -> Result<OAuthCallbackResult, OAuthError> {
        self.listener
            .set_nonblocking(true)
            .map_err(|_| OAuthError::ListenerFailed)?;
        let deadline = Instant::now() + timeout;

        loop {
            if cancel.load(Ordering::Acquire) {
                return Err(OAuthError::Cancelled);
            }
            if Instant::now() >= deadline {
                return Err(OAuthError::TimedOut);
            }
            match self.listener.accept() {
                Ok((mut stream, _addr)) => {
                    match handle_oauth_connection(
                        &mut stream,
                        &self.callback_path,
                        &self.challenge.state,
                    ) {
                        LoopbackStep::IgnoreConnection => continue,
                        LoopbackStep::Success(code) => {
                            return Ok(OAuthCallbackResult {
                                code,
                                code_verifier: self.challenge.code_verifier.clone(),
                                redirect_uri: self.redirect_uri(),
                                state: self.challenge.state.clone(),
                            });
                        }
                        LoopbackStep::Failed(err) => return Err(err),
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(25));
                }
                Err(_) => return Err(OAuthError::ListenerFailed),
            }
        }
    }
}

enum LoopbackStep {
    IgnoreConnection,
    Success(String),
    Failed(OAuthError),
}

fn handle_oauth_connection(
    stream: &mut TcpStream,
    expected_path: &str,
    expected_state: &str,
) -> LoopbackStep {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

    let mut request_line = String::new();
    {
        let mut reader = BufReader::new(&*stream);
        let mut total = 0usize;
        // Browsers may open and discard a speculative socket before the redirect.
        let first_line = reader.read_line(&mut request_line);
        if request_line.is_empty()
            && (matches!(first_line, Ok(0))
                || first_line.as_ref().is_err_and(|err| {
                    matches!(
                        err.kind(),
                        std::io::ErrorKind::TimedOut
                            | std::io::ErrorKind::WouldBlock
                            | std::io::ErrorKind::ConnectionReset
                    )
                }))
        {
            return LoopbackStep::IgnoreConnection;
        }
        if first_line.is_err() {
            write_oauth_html(stream, "400 Bad Request", "Sign-in request was incomplete.");
            return LoopbackStep::Failed(OAuthError::MalformedRequest);
        }
        total += request_line.len();
        if total > MAX_OAUTH_CALLBACK_BYTES {
            write_oauth_html(stream, "400 Bad Request", "Sign-in request was too large.");
            return LoopbackStep::Failed(OAuthError::MalformedRequest);
        }
        let mut header = String::new();
        loop {
            header.clear();
            match reader.read_line(&mut header) {
                Ok(0) => break,
                Ok(n) => {
                    total += n;
                    if total > MAX_OAUTH_CALLBACK_BYTES {
                        write_oauth_html(
                            stream,
                            "400 Bad Request",
                            "Sign-in request headers were too large.",
                        );
                        return LoopbackStep::Failed(OAuthError::MalformedRequest);
                    }
                    if header == "\r\n" || header == "\n" {
                        break;
                    }
                }
                Err(_) => {
                    write_oauth_html(stream, "400 Bad Request", "Sign-in request timed out.");
                    return LoopbackStep::Failed(OAuthError::MalformedRequest);
                }
            }
        }
    }

    let mut parts = request_line.split_whitespace();
    let (Some(method), Some(target), Some(version)) = (parts.next(), parts.next(), parts.next())
    else {
        write_oauth_html(stream, "400 Bad Request", "Invalid HTTP request.");
        return LoopbackStep::Failed(OAuthError::MalformedRequest);
    };
    if parts.next().is_some() || !version.starts_with("HTTP/1.") || method != "GET" {
        write_oauth_html(stream, "405 Method Not Allowed", "Method not allowed.");
        return LoopbackStep::Failed(OAuthError::MalformedRequest);
    }

    let (path, raw_query) = match target.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (target, None),
    };
    if path == "/favicon.ico" {
        let _ = write!(
            stream,
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let _ = stream.flush();
        return LoopbackStep::IgnoreConnection;
    }
    if path != expected_path {
        write_oauth_html(stream, "404 Not Found", "Unexpected callback path.");
        return LoopbackStep::Failed(OAuthError::InvalidCallbackPath);
    }

    let Some(raw_query) = raw_query else {
        write_oauth_html(stream, "400 Bad Request", "Missing sign-in parameters.");
        return LoopbackStep::Failed(OAuthError::StateMismatch);
    };
    let Ok(params) = parse_query_params(raw_query) else {
        write_oauth_html(stream, "400 Bad Request", "Malformed sign-in parameters.");
        return LoopbackStep::Failed(OAuthError::MalformedRequest);
    };

    let Some(state) = params.get("state") else {
        write_oauth_html(stream, "400 Bad Request", "Missing sign-in state.");
        return LoopbackStep::Failed(OAuthError::StateMismatch);
    };
    if !constant_time_eq(state.as_bytes(), expected_state.as_bytes()) {
        write_oauth_html(
            stream,
            "400 Bad Request",
            "Sign-in state mismatch. Return to Flagg and try again.",
        );
        return LoopbackStep::Failed(OAuthError::StateMismatch);
    }

    if let Some(err_param) = params.get("error") {
        let step_err = if err_param == "access_denied" {
            OAuthError::AccessDenied
        } else {
            OAuthError::MalformedRequest
        };
        write_oauth_html(
            stream,
            "200 OK",
            "Sign-in was canceled. You can return to the Flagg app and close this tab.",
        );
        return LoopbackStep::Failed(step_err);
    }

    let Some(code) = params.get("code") else {
        write_oauth_html(stream, "400 Bad Request", "Missing authorization code.");
        return LoopbackStep::Failed(OAuthError::MissingCode);
    };
    if code.is_empty()
        || code.len() > 512
        || code
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    {
        write_oauth_html(stream, "400 Bad Request", "Invalid authorization code.");
        return LoopbackStep::Failed(OAuthError::MissingCode);
    }

    write_oauth_html(
        stream,
        "200 OK",
        "Sign-in received. You can return to the Flagg app and close this tab.",
    );
    LoopbackStep::Success(code.clone())
}

fn write_oauth_html(stream: &mut TcpStream, status: &str, message: &str) {
    let body = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><link rel=\"icon\" href=\"data:,\"><title>Flagg Sign-in</title></head><body style=\"font-family:sans-serif;background:#101216;color:#f3f5f7;padding:32px\"><h2>Flagg</h2><p>{message}</p></body></html>"
    );
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.flush();
}

fn parse_query_params(raw: &str) -> Result<HashMap<String, String>, &'static str> {
    let mut map = HashMap::new();
    for pair in raw.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k_raw, v_raw) = pair.split_once('=').unwrap_or((pair, ""));
        let key = percent_decode_component(k_raw)?;
        let val = percent_decode_component(v_raw)?;
        if map.insert(key, val).is_some() {
            return Err("Duplicate query parameter.");
        }
    }
    Ok(map)
}

/// Authentication material for Django `/platform/api/v1/*` endpoints.
#[cfg(test)]
#[derive(Clone, Debug)]
pub enum AccountAuth {
    Bearer(SecretToken),
    #[allow(dead_code)]
    SessionCookie {
        cookie: SecretToken,
        csrf_token: Option<String>,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OAuthCodeExchangeRequest {
    pub code: String,
    pub code_verifier: String,
    pub redirect_uri: String,
    pub state: String,
    pub platform: String,
    pub peer_key: String,
    pub installation_id: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub replace_peer_key: bool,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthCodeExchangeResponse {
    pub account_id: String,
    #[serde(default)]
    pub email: String,
    pub device_id: String,
    pub credential: String,
    pub peer_key: String,
}

impl fmt::Debug for OAuthCodeExchangeResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OAuthCodeExchangeResponse")
            .field("account_id", &self.account_id)
            .field("email", &"[REDACTED]")
            .field("device_id", &self.device_id)
            .field("credential", &"[REDACTED]")
            .finish()
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopAccessSnapshot {
    pub account_id: String,
    pub email: String,
    pub device_id: String,
    pub paid_until: Option<String>,
    pub free_remaining_seconds: Option<u32>,
    pub max_devices: u8,
    pub checked_at: String,
    pub devices: Vec<DesktopDevice>,
}

#[derive(Deserialize)]
pub struct DesktopDevice {
    pub id: String,
    pub platform: String,
}

#[cfg(test)]
#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AccountAccess {
    pub id: AccountIdValue,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub access_until: Option<String>,
    #[serde(default)]
    pub free_remaining: Option<i64>,
    #[serde(default)]
    pub max_devices: Option<u32>,
    #[serde(default)]
    pub access_reason: Option<String>,
}

#[cfg(test)]
impl fmt::Debug for AccountAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccountAccess")
            .field("id", &self.id)
            .field("email", &"[REDACTED]")
            .field("access_until", &self.access_until)
            .field("free_remaining", &self.free_remaining)
            .field("max_devices", &self.max_devices)
            .field("access_reason", &self.access_reason)
            .finish()
    }
}

/// Django `/platform/api/v1/account/` returns UUID string or integer primary key in tests.
#[cfg(test)]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum AccountIdValue {
    String(String),
    Integer(u64),
}

#[cfg(test)]
impl AccountIdValue {
    pub fn as_string(&self) -> String {
        match self {
            Self::String(s) => s.clone(),
            Self::Integer(n) => n.to_string(),
        }
    }
}

#[cfg(test)]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DeviceRecord {
    pub id: DeviceIdValue,
    pub platform: String,
    pub peer_key: String,
    #[serde(default)]
    pub revoked_at: Option<String>,
}

#[cfg(test)]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum DeviceIdValue {
    String(String),
    Integer(u64),
}

#[cfg(test)]
#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceDirectory {
    pub devices: Vec<DeviceRecord>,
    #[serde(default)]
    pub csrf_token: String,
}

#[cfg(test)]
impl fmt::Debug for DeviceDirectory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeviceDirectory")
            .field("devices", &self.devices)
            .field("csrf_token", &"[REDACTED]")
            .finish()
    }
}

#[cfg(test)]
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceEnrollRequest {
    pub platform: String,
    pub peer_key: String,
    #[serde(skip_serializing_if = "is_false")]
    pub rotate: bool,
}

#[cfg(test)]
fn is_false(value: &bool) -> bool {
    !*value
}

#[cfg(test)]
#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EnrolledDevice {
    pub device_id: String,
    pub credential: String,
}

#[cfg(test)]
impl EnrolledDevice {
    /// Validates and extracts the secret-redacted `DeviceCredential`.
    #[allow(dead_code)]
    pub fn into_credential(self) -> Result<(String, DeviceCredential), &'static str> {
        let credential = DeviceCredential::new(self.credential)?;
        Ok((self.device_id, credential))
    }
}

#[cfg(test)]
impl fmt::Debug for EnrolledDevice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EnrolledDevice")
            .field("device_id", &self.device_id)
            .field("credential", &"frt1_[REDACTED]")
            .finish()
    }
}

/// Combined read-only authenticated access + device status snapshot (`W07`, `B04`).
#[cfg(test)]
#[derive(Clone, PartialEq, Eq)]
pub struct AccessSnapshot {
    pub account_id: String,
    pub email: String,
    pub paid_until: Option<String>,
    pub free_remaining_seconds: Option<i64>,
    pub max_devices: u32,
    pub active_device_count: usize,
    pub devices: Vec<DeviceRecord>,
    pub access_reason: Option<String>,
    pub checked_at: String,
    pub active_device_revoked: Option<bool>,
}

#[cfg(test)]
impl fmt::Debug for AccessSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessSnapshot")
            .field("account_id", &self.account_id)
            .field("email", &"[REDACTED]")
            .field("paid_until", &self.paid_until)
            .field("free_remaining_seconds", &self.free_remaining_seconds)
            .field("max_devices", &self.max_devices)
            .field("active_device_count", &self.active_device_count)
            .field("devices", &self.devices.len())
            .field("access_reason", &self.access_reason)
            .field("checked_at", &self.checked_at)
            .field("active_device_revoked", &self.active_device_revoked)
            .finish()
    }
}

/// `POST /routing/v1/sessions/start` payload matching `routing_sessions.py`.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionStartRequest {
    pub request_id: String,
    pub game_id: String,
    pub game_region: String,
    pub relay_id: String,
}

/// `POST /routing/v1/sessions/renew` payload matching `routing_sessions.py`.
#[allow(dead_code)]
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionRenewRequest {
    pub request_id: String,
    pub game_id: String,
    pub game_region: String,
    pub relay_id: String,
    pub session_id: String,
}

/// `POST /routing/v1/sessions/stop` payload matching `routing_sessions.py`.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionStopRequest {
    pub request_id: String,
    pub session_id: String,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionResponse {
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub relay_id: Option<String>,
    #[serde(default)]
    pub valid_until: Option<String>,
    #[serde(default)]
    pub reserved_until: Option<String>,
    #[serde(default)]
    pub forwarding_until: Option<String>,
    #[serde(default)]
    pub free_remaining: Option<i64>,
    #[serde(default)]
    pub billing_basis: Option<String>,
    #[serde(default)]
    pub client_grant: Option<String>,
    #[serde(default)]
    pub profile_id: Option<String>,
}

impl fmt::Debug for SessionResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionResponse")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// Enforces `B04` / `W03` mutation idempotency: a `requestId` may only be retried with the exact same payload.
#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
pub struct IdempotentSessionTracker {
    fingerprints: HashMap<String, [u8; 32]>,
}

#[allow(dead_code)]
impl IdempotentSessionTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a mutation `requestId` + payload or verifies a retry has identical content.
    pub fn register_or_verify(
        &mut self,
        action: &str,
        request_id: &str,
        canonical_payload: &[u8],
    ) -> Result<(), ApiError> {
        let _ = checked_uuid(request_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let mut preimage = Vec::with_capacity(action.len() + 1 + canonical_payload.len());
        preimage.extend_from_slice(action.as_bytes());
        preimage.push(b':');
        preimage.extend_from_slice(canonical_payload);
        let digest = sha256(&preimage);
        if let Some(existing) = self.fingerprints.get(request_id) {
            if *existing != digest {
                return Err(ApiError::new(
                    ApiErrorCode::SessionConflict,
                    "Cannot reuse a request ID with a modified session payload.",
                ));
            }
            return Ok(());
        }
        self.fingerprints.insert(request_id.to_owned(), digest);
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsWindow {
    pub days: u8,
    pub zone: String,
    pub start_date: String,
    #[serde(default)]
    pub end_date_exclusive: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsDay {
    pub date: String,
    pub forwarding_seconds: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsGameSummary {
    pub id: String,
    pub name: String,
    pub sessions: u32,
    pub forwarding_seconds: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsSession {
    pub id: String,
    pub game_id: String,
    pub game_name: String,
    pub platform: String,
    pub game_region: String,
    pub relay_id: String,
    #[serde(default)]
    pub relay_label: String,
    pub first_confirmed_at: String,
    pub last_confirmed_at: String,
    pub forwarding_seconds: i64,
    #[serde(default)]
    pub intervals: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsCohort {
    pub game_id: String,
    pub game_region: String,
    #[serde(default)]
    pub relay_region: String,
    #[serde(default)]
    pub relay_id: String,
    #[serde(default)]
    pub device_label: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsTrendPoint {
    pub date: String,
    pub pairs: u32,
    #[serde(default)]
    pub direct_median_ms: Option<f64>,
    #[serde(default)]
    pub flagg_median_ms: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsTrend {
    pub source: String,
    pub cohort: AnalyticsCohort,
    pub points: Vec<AnalyticsTrendPoint>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsPathSummary {
    pub median_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub sent: u32,
    pub on_time_replies: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsLatestCheck {
    pub id: String,
    pub measured_at: String,
    #[serde(default)]
    pub direct: Option<AnalyticsPathSummary>,
    #[serde(default)]
    pub flagg: Option<AnalyticsPathSummary>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HomeAnalyticsReport {
    pub schema_version: u32,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub generated_at: String,
    pub window: AnalyticsWindow,
    #[serde(default)]
    pub forwarding_seconds: i64,
    #[serde(default)]
    pub sessions: u32,
    #[serde(default)]
    pub days: Vec<AnalyticsDay>,
    #[serde(default)]
    pub games: Vec<AnalyticsGameSummary>,
    #[serde(default)]
    pub recent_sessions: Vec<AnalyticsSession>,
    #[serde(default)]
    pub trend: Option<AnalyticsTrend>,
    #[serde(default)]
    pub latest_check: Option<AnalyticsLatestCheck>,
    #[serde(default)]
    pub coverage: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionAnalyticsReport {
    pub schema_version: u32,
    #[serde(default)]
    pub source: String,
    pub window: AnalyticsWindow,
    pub session: AnalyticsSession,
    #[serde(default)]
    pub route_check: Option<AnalyticsLatestCheck>,
}

/// Authenticated backend client targeting `FLAGG_BACKEND_ORIGIN`.
#[derive(Clone)]
pub struct BackendClient {
    origin: String,
    agent: ureq::Agent,
}

pub const COMPARISON_CAPABILITY: &str = "paired-udp-v2";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteComparison {
    pub mode: String,
    #[serde(default)]
    pub reason: String,
    pub attempt_id: Option<String>,
    pub policy_revision: Option<String>,
    pub round: Option<u8>,
    pub comparable_target: Option<String>,
    #[serde(default)]
    pub evidence_incomplete: bool,
    #[serde(default)]
    pub probes: Vec<RemoteProbe>,
    pub decision_token: Option<String>,
    pub selected_probe_id: Option<String>,
    pub relay_label: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteProbe {
    pub probe_id: String,
    pub authorization: String,
    pub direct: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonMeasurements {
    pub round: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub use_prior: bool,
    pub paths: Vec<ComparisonPath>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonPath {
    pub probe_id: String,
    pub samples: Vec<ComparisonSample>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonSample {
    pub rtt_ms: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<String>,
}

impl BackendClient {
    pub fn website() -> Result<Self, &'static str> {
        let debug = cfg!(debug_assertions);
        let origin = debug
            .then(|| std::env::var("FLAGG_WEBSITE_ORIGIN").ok())
            .flatten();
        Self::new(
            origin.as_deref().unwrap_or("https://flagg.dankey.tech"),
            debug,
        )
    }

    pub fn comparison_attempt(
        &self,
        token: &DeviceCredential,
        request_id: &str,
        game_id: &str,
        game_region: &str,
        location: &str,
    ) -> Result<RemoteComparison, ApiError> {
        self.post_v2_json(
            "/routing/v2/route-attempts",
            token,
            &serde_json::json!({
                "requestId": request_id, "gameId": game_id, "gameRegion": game_region,
                "relayLocationId": location, "capability": COMPARISON_CAPABILITY,
            }),
        )
    }

    pub fn comparison_measurements(
        &self,
        token: &DeviceCredential,
        attempt: &str,
        measurements: &ComparisonMeasurements,
    ) -> Result<RemoteComparison, ApiError> {
        let attempt = checked_uuid(attempt)
            .map_err(|message| ApiError::new(ApiErrorCode::InvalidRequest, message))?;
        self.post_v2_json(
            &format!("/routing/v2/route-attempts/{attempt}/measurements"),
            token,
            measurements,
        )
    }

    pub fn start_comparison_session(
        &self,
        credential: &DeviceCredential,
        request_id: &str,
        decision: &str,
    ) -> Result<SessionResponse, ApiError> {
        self.post_v2_json(
            "/routing/v2/sessions/start",
            credential,
            &serde_json::json!({
                "requestId": request_id, "decisionToken": decision,
            }),
        )
    }

    pub fn comparison_session_action(
        &self,
        credential: &DeviceCredential,
        action: &str,
        request_id: &str,
        session_id: &str,
    ) -> Result<SessionResponse, ApiError> {
        if !matches!(action, "renew" | "stop") {
            return Err(ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Invalid session action.",
            ));
        }
        self.post_v2_json(
            &format!("/routing/v2/sessions/{action}"),
            credential,
            &serde_json::json!({
                "requestId": request_id, "sessionId": session_id,
            }),
        )
    }

    fn post_v2_json<T: DeserializeOwned>(
        &self,
        path: &str,
        credential: &DeviceCredential,
        body: &impl Serialize,
    ) -> Result<T, ApiError> {
        let encoded = serde_json::to_vec(body).map_err(|_| {
            ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Could not encode routing request.",
            )
        })?;
        self.post_device_json(path, credential, &encoded)
    }

    pub fn relay_locations(
        &self,
        token: &DeviceCredential,
        game_id: &str,
        game_region: &str,
    ) -> Result<Vec<crate::state::RelayLocation>, ApiError> {
        let game_id = checked_segment(game_id)
            .map_err(|message| ApiError::new(ApiErrorCode::InvalidRequest, message))?;
        let game_region = checked_segment(game_region)
            .map_err(|message| ApiError::new(ApiErrorCode::InvalidRequest, message))?;
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Options {
            game_id: String,
            game_region: String,
            relay_locations: Vec<crate::state::RelayLocation>,
        }
        let url = format!(
            "{}/routing/v2/games/{game_id}/routing-options?gameRegion={game_region}",
            self.origin
        );
        let authorization = format!("Bearer {}", token.as_str());
        let options: Options = call_json_url(
            &self.agent,
            "GET",
            &url,
            None,
            &[("Authorization", &authorization)],
            MAX_SMALL_JSON_BYTES,
        )?;
        if options.game_id != game_id
            || options.game_region != game_region
            || options.relay_locations.iter().any(|location| {
                checked_segment(&location.id).is_err()
                    || location.label.trim().is_empty()
                    || location.label.len() > 96
                    || location.label.chars().any(char::is_control)
            })
        {
            return Err(ApiError::new(
                ApiErrorCode::UnexpectedResponse,
                "Flagg returned invalid relay location options.",
            ));
        }
        Ok(options.relay_locations)
    }

    #[cfg(test)]
    pub(super) fn test_loopback(addr: std::net::SocketAddr) -> Self {
        assert!(addr.ip().is_loopback());
        Self::new(&format!("http://{addr}"), true).unwrap()
    }

    pub fn desktop_sign_in_url(
        &self,
        listener: &LoopbackOAuthListener,
    ) -> Result<String, &'static str> {
        listener.authorization_url(&self.origin, "/platform/desktop/connect/", &[])
    }

    /// Builds a client from `FLAGG_BACKEND_ORIGIN`, enforcing HTTPS in release.
    pub fn configured() -> Result<Self, &'static str> {
        let origin = std::env::var("FLAGG_BACKEND_ORIGIN").ok();
        let fallback = if cfg!(debug_assertions) {
            LOCAL_BACKEND_ORIGIN
        } else {
            PRODUCTION_BACKEND_ORIGIN
        };
        Self::new(
            origin
                .as_deref()
                .filter(|value| !value.is_empty())
                .unwrap_or(fallback),
            cfg!(debug_assertions),
        )
    }

    /// Builds a client for an explicit backend origin, enforcing HTTPS in release.
    #[allow(dead_code)]
    pub fn with_origin(origin: &str) -> Result<Self, &'static str> {
        Self::new(origin, cfg!(debug_assertions))
    }

    fn new(origin: &str, debug: bool) -> Result<Self, &'static str> {
        let normalized =
            validate_origin(origin, debug).map_err(|_| "Set a valid HTTPS backend service URL.")?;
        Ok(Self {
            origin: normalized,
            agent: build_http_agent(),
        })
    }

    /// Exchanges a one-time authorization code and PKCE verifier with the backend native auth broker.
    pub fn exchange_oauth_code(
        &self,
        callback: &OAuthCallbackResult,
        peer_key: &str,
        installation_id: &str,
        replace_peer_key: bool,
    ) -> Result<OAuthCodeExchangeResponse, ApiError> {
        if !is_valid_peer_key(peer_key) {
            return Err(ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Invalid WireGuard public key.",
            ));
        }
        let payload = OAuthCodeExchangeRequest {
            code: callback.code.clone(),
            code_verifier: callback.code_verifier.clone(),
            redirect_uri: callback.redirect_uri.clone(),
            state: callback.state.clone(),
            platform: "windows".into(),
            peer_key: peer_key.to_owned(),
            installation_id: installation_id.to_owned(),
            replace_peer_key,
        };
        let body = serde_json::to_vec(&payload).map_err(|_| {
            ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Failed to serialize OAuth exchange payload.",
            )
        })?;
        let url = format!("{}/platform/api/v1/auth/desktop/exchange/", self.origin);
        call_json_url(
            &self.agent,
            "POST",
            &url,
            Some(&body),
            &[],
            MAX_SMALL_JSON_BYTES,
        )
    }

    pub fn read_desktop_access(
        &self,
        token: &DeviceCredential,
        account_id: &str,
        device_id: &str,
    ) -> Result<DesktopAccessSnapshot, ApiError> {
        let url = format!("{}/platform/api/v1/auth/desktop/access/", self.origin);
        let authorization = format!("Bearer {}", token.as_str());
        let snapshot: DesktopAccessSnapshot = call_json_url(
            &self.agent,
            "GET",
            &url,
            None,
            &[("Authorization", &authorization)],
            MAX_SMALL_JSON_BYTES,
        )?;
        if snapshot.account_id != account_id || snapshot.device_id != device_id {
            return Err(ApiError::new(
                ApiErrorCode::UnexpectedResponse,
                "Flagg returned access for a different account or device.",
            ));
        }
        Ok(snapshot)
    }

    /// Reads the authenticated account snapshot (`GET /platform/api/v1/account/`).
    #[cfg(test)]
    pub fn account_access(&self, auth: &AccountAuth) -> Result<AccountAccess, ApiError> {
        let headers = build_account_headers(auth, None);
        let url = format!("{}/platform/api/v1/account/", self.origin);
        call_json_url_owned(
            &self.agent,
            "GET",
            &url,
            None,
            &headers,
            MAX_SMALL_JSON_BYTES,
        )
    }

    /// Lists enrolled devices (`GET /platform/api/v1/routing/devices/`).
    #[cfg(test)]
    pub fn devices(&self, auth: &AccountAuth) -> Result<DeviceDirectory, ApiError> {
        let headers = build_account_headers(auth, None);
        let url = format!("{}/platform/api/v1/routing/devices/", self.origin);
        call_json_url_owned(
            &self.agent,
            "GET",
            &url,
            None,
            &headers,
            MAX_SMALL_JSON_BYTES,
        )
    }

    /// Enrolls or rotates a Windows device key (`POST /platform/api/v1/routing/devices/`).
    #[cfg(test)]
    pub fn enroll_device(
        &self,
        auth: &AccountAuth,
        request: &DeviceEnrollRequest,
    ) -> Result<EnrolledDevice, ApiError> {
        if request.platform != "windows" {
            return Err(ApiError::new(
                ApiErrorCode::ProfileUnsupported,
                "Only Windows device enrollment is supported.",
            ));
        }
        if !is_valid_peer_key(&request.peer_key) {
            return Err(ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Invalid WireGuard public key.",
            ));
        }

        let csrf_from_get = match auth {
            AccountAuth::SessionCookie {
                csrf_token: None, ..
            } => {
                let dir = self.devices(auth)?;
                if dir.csrf_token.is_empty() {
                    None
                } else {
                    Some(dir.csrf_token)
                }
            }
            _ => None,
        };

        let body = serde_json::to_vec(request).map_err(|_| {
            ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Failed to serialize device enrollment request.",
            )
        })?;
        let headers = build_account_headers(auth, csrf_from_get.as_deref());
        let url = format!("{}/platform/api/v1/routing/devices/", self.origin);
        let enrolled: EnrolledDevice = call_json_url_owned(
            &self.agent,
            "POST",
            &url,
            Some(&body),
            &headers,
            MAX_SMALL_JSON_BYTES,
        )?;
        if !is_valid_device_token(&enrolled.credential) {
            return Err(ApiError::new(
                ApiErrorCode::UnexpectedResponse,
                "The backend returned an invalid device credential format.",
            ));
        }
        Ok(enrolled)
    }

    /// Performs a read-only authenticated access + device status snapshot (`W07`, `B04`).
    #[cfg(test)]
    pub fn read_access_snapshot(
        &self,
        auth: &AccountAuth,
        active_peer_key: Option<&str>,
    ) -> Result<AccessSnapshot, ApiError> {
        let account = self.account_access(auth)?;
        let directory = self.devices(auth)?;
        let active_device_count = directory
            .devices
            .iter()
            .filter(|d| d.revoked_at.is_none())
            .count();
        let active_device_revoked = active_peer_key.map(|peer_key| {
            directory
                .devices
                .iter()
                .find(|d| d.peer_key == peer_key)
                .is_none_or(|d| d.revoked_at.is_some())
        });
        Ok(AccessSnapshot {
            account_id: account.id.as_string(),
            email: account.email,
            paid_until: account.access_until,
            free_remaining_seconds: account.free_remaining,
            max_devices: account.max_devices.unwrap_or(3),
            active_device_count,
            devices: directory.devices,
            access_reason: account.access_reason,
            checked_at: format_rfc3339_utc(SystemTime::now()),
            active_device_revoked,
        })
    }

    /// Admits a routing session (`POST /routing/v1/sessions/start`).
    pub fn start_session(
        &self,
        credential: &DeviceCredential,
        request: &SessionStartRequest,
    ) -> Result<SessionResponse, ApiError> {
        let _ = checked_uuid(&request.request_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let _ = checked_segment(&request.game_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let _ = checked_segment(&request.game_region)
            .map_err(|msg| ApiError::new(ApiErrorCode::RegionUnavailable, msg))?;
        let _ = checked_segment(&request.relay_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::RegionUnavailable, msg))?;

        let body = serde_json::to_vec(request).map_err(|_| {
            ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Failed to serialize session start payload.",
            )
        })?;
        self.post_device_json("/routing/v1/sessions/start", credential, &body)
    }

    /// Renews an active routing session (`POST /routing/v1/sessions/renew`).
    #[allow(dead_code)]
    pub fn renew_session(
        &self,
        credential: &DeviceCredential,
        request: &SessionRenewRequest,
    ) -> Result<SessionResponse, ApiError> {
        let _ = checked_uuid(&request.request_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let _ = checked_uuid(&request.session_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let _ = checked_segment(&request.game_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let _ = checked_segment(&request.game_region)
            .map_err(|msg| ApiError::new(ApiErrorCode::RegionUnavailable, msg))?;
        let _ = checked_segment(&request.relay_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::RegionUnavailable, msg))?;

        let body = serde_json::to_vec(request).map_err(|_| {
            ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Failed to serialize session renewal payload.",
            )
        })?;
        self.post_device_json("/routing/v1/sessions/renew", credential, &body)
    }

    /// Stops an active routing session (`POST /routing/v1/sessions/stop`).
    pub fn stop_session(
        &self,
        credential: &DeviceCredential,
        request: &SessionStopRequest,
    ) -> Result<SessionResponse, ApiError> {
        let _ = checked_uuid(&request.request_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let _ = checked_uuid(&request.session_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;

        let body = serde_json::to_vec(request).map_err(|_| {
            ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Failed to serialize session stop payload.",
            )
        })?;
        self.post_device_json("/routing/v1/sessions/stop", credential, &body)
    }

    /// Queries the current status of a known session (`GET /routing/v1/sessions/<uuid>`).
    #[allow(dead_code)]
    pub fn session_status(
        &self,
        credential: &DeviceCredential,
        session_id: &str,
    ) -> Result<SessionResponse, ApiError> {
        self.session_status_version(credential, session_id, false)
    }

    pub fn session_status_version(
        &self,
        credential: &DeviceCredential,
        session_id: &str,
        comparison: bool,
    ) -> Result<SessionResponse, ApiError> {
        let session_id = checked_uuid(session_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let version = if comparison { "v2" } else { "v1" };
        let auth_header = format!("Bearer {}", credential.as_str());
        let url = format!("{}/routing/{version}/sessions/{session_id}", self.origin);
        call_json_url(
            &self.agent,
            "GET",
            &url,
            None,
            &[("Authorization", auth_header.as_str())],
            MAX_SMALL_JSON_BYTES,
        )
    }

    /// Reads Home Player Analytics (`GET /routing/v1/analytics/home?days=7|30&zone=...`).
    pub fn analytics_home(
        &self,
        credential: &DeviceCredential,
        days: u8,
        zone: &str,
    ) -> Result<HomeAnalyticsReport, ApiError> {
        if days != 7 && days != 30 {
            return Err(ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Analytics window days must be 7 or 30.",
            ));
        }
        let zone = checked_iana_zone(zone)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let encoded_zone = percent_encode_component(zone);
        let auth_header = format!("Bearer {}", credential.as_str());
        let url = format!(
            "{}/routing/v1/analytics/home?days={days}&zone={encoded_zone}",
            self.origin
        );
        let report: HomeAnalyticsReport = call_json_url(
            &self.agent,
            "GET",
            &url,
            None,
            &[("Authorization", auth_header.as_str())],
            MAX_ANALYTICS_BYTES,
        )?;
        if report.schema_version != 1 {
            return Err(ApiError::new(
                ApiErrorCode::UnexpectedResponse,
                "Unsupported analytics schema version.",
            ));
        }
        Ok(report)
    }

    /// Reads a session report (`GET /routing/v1/analytics/sessions/<uuid>?days=...&zone=...`).
    #[allow(dead_code)]
    pub fn analytics_session(
        &self,
        credential: &DeviceCredential,
        session_id: &str,
        days: u8,
        zone: &str,
    ) -> Result<SessionAnalyticsReport, ApiError> {
        let session_id = checked_uuid(session_id)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        if days != 7 && days != 30 {
            return Err(ApiError::new(
                ApiErrorCode::InvalidRequest,
                "Analytics window days must be 7 or 30.",
            ));
        }
        let zone = checked_iana_zone(zone)
            .map_err(|msg| ApiError::new(ApiErrorCode::InvalidRequest, msg))?;
        let encoded_zone = percent_encode_component(zone);
        let auth_header = format!("Bearer {}", credential.as_str());
        let url = format!(
            "{}/routing/v1/analytics/sessions/{session_id}?days={days}&zone={encoded_zone}",
            self.origin
        );
        let report: SessionAnalyticsReport = call_json_url(
            &self.agent,
            "GET",
            &url,
            None,
            &[("Authorization", auth_header.as_str())],
            MAX_ANALYTICS_BYTES,
        )?;
        if report.schema_version != 1 || report.session.id != session_id {
            return Err(ApiError::new(
                ApiErrorCode::UnexpectedResponse,
                "The analytics service returned an unexpected session report.",
            ));
        }
        Ok(report)
    }

    pub fn post_telemetry(
        &self,
        credential: &DeviceCredential,
        events: &[serde_json::Value],
    ) -> Result<(), ApiError> {
        let body = serde_json::to_vec(events)
            .map_err(|_| ApiError::new(ApiErrorCode::InvalidRequest, "Invalid telemetry batch."))?;
        let _: serde_json::Value =
            self.post_device_json("/routing/v1/analytics/telemetry", credential, &body)?;
        Ok(())
    }

    fn post_device_json<T: DeserializeOwned>(
        &self,
        path: &str,
        credential: &DeviceCredential,
        body: &[u8],
    ) -> Result<T, ApiError> {
        let auth_header = format!("Bearer {}", credential.as_str());
        let url = format!("{}{path}", self.origin);
        call_json_url(
            &self.agent,
            "POST",
            &url,
            Some(body),
            &[("Authorization", auth_header.as_str())],
            MAX_SMALL_JSON_BYTES,
        )
    }
}

#[cfg(test)]
fn build_account_headers(auth: &AccountAuth, fetched_csrf: Option<&str>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    match auth {
        AccountAuth::Bearer(token) => {
            out.push(("Authorization".into(), format!("Bearer {}", token.as_str())));
        }
        AccountAuth::SessionCookie { cookie, csrf_token } => {
            out.push(("Cookie".into(), cookie.as_str().to_owned()));
            if let Some(csrf) = csrf_token.as_deref().or(fetched_csrf)
                && !csrf.is_empty()
            {
                out.push(("X-CSRFToken".into(), csrf.to_owned()));
            }
        }
    }
    out
}

fn build_http_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(REQUEST_TIMEOUT))
        .max_redirects(0)
        .http_status_as_error(false)
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
}

#[derive(Deserialize)]
struct ServerErrorEnvelope {
    #[serde(default)]
    error: String,
    #[serde(default)]
    revision: Option<String>,
}

#[cfg(test)]
fn call_json_url_owned<T: DeserializeOwned>(
    agent: &ureq::Agent,
    method: &str,
    url: &str,
    body: Option<&[u8]>,
    headers: &[(String, String)],
    limit: u64,
) -> Result<T, ApiError> {
    let borrowed: Vec<(&str, &str)> = headers
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    call_json_url_inner(agent, method, url, body, &borrowed, limit)
}

fn call_json_url<T: DeserializeOwned>(
    agent: &ureq::Agent,
    method: &str,
    url: &str,
    body: Option<&[u8]>,
    headers: &[(&str, &str)],
    limit: u64,
) -> Result<T, ApiError> {
    call_json_url_inner(agent, method, url, body, headers, limit)
}

fn call_json_url_inner<T: DeserializeOwned>(
    agent: &ureq::Agent,
    method: &str,
    url: &str,
    body: Option<&[u8]>,
    headers: &[(&str, &str)],
    limit: u64,
) -> Result<T, ApiError> {
    // Retry gateway errors only for reads and request-ID protected lease operations.
    // Reuse the identical body. A desktop authorization code is single-use.
    let replayable = method == "GET"
        || (method == "POST"
            && ["start", "renew", "stop"]
                .iter()
                .any(|op| url.ends_with(&format!("/routing/v1/sessions/{op}")))
            && body
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(bytes).ok())
                .is_some_and(|json| json["requestId"].as_str().is_some_and(|id| !id.is_empty())));
    let started = Instant::now();
    let mut retries = 0;
    let response = loop {
        let response = match method {
            "GET" => {
                let mut req = agent.get(url).header("Accept", "application/json");
                for &(name, value) in headers {
                    req = req.header(name, value);
                }
                req.call()
            }
            "POST" => {
                let mut req = agent
                    .post(url)
                    .header("Accept", "application/json")
                    .header("Content-Type", "application/json");
                for &(name, value) in headers {
                    req = req.header(name, value);
                }
                req.send(body.unwrap_or(&[]))
            }
            _ => {
                return Err(ApiError::new(
                    ApiErrorCode::InvalidRequest,
                    "Unsupported HTTP method.",
                ));
            }
        };

        let transient = match &response {
            Ok(res) => {
                matches!(res.status().as_u16(), 502..=504)
                    && !res.headers().contains_key("retry-after")
            }
            Err(ureq::Error::Io(err)) => matches!(
                err.kind(),
                std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::BrokenPipe
                    | std::io::ErrorKind::ConnectionRefused
            ),
            _ => false,
        };
        if !replayable || !transient || retries >= 2 || started.elapsed() > Duration::from_secs(2) {
            break response;
        }
        drop(response);
        retries += 1;
        thread::sleep(Duration::from_millis(200 * retries));
    };
    let mut response = match response {
        Ok(res) => res,
        Err(ureq::Error::Timeout(_)) => {
            return Err(ApiError::new(
                ApiErrorCode::TimedOut,
                "The service request timed out. Try again.",
            ));
        }
        Err(_) => {
            return Err(ApiError::new(
                ApiErrorCode::ServiceUnavailable,
                "The service could not be reached. Try again.",
            ));
        }
    };

    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        let envelope = response
            .body_mut()
            .with_config()
            .limit(MAX_ERROR_BODY_BYTES)
            .read_json::<ServerErrorEnvelope>()
            .ok();
        return Err(map_http_error(status, envelope));
    }

    response
        .body_mut()
        .with_config()
        .limit(limit)
        .read_json()
        .map_err(|_| {
            ApiError::new(
                ApiErrorCode::UnexpectedResponse,
                "The service returned an unexpected response.",
            )
        })
}

fn map_http_error(status: u16, envelope: Option<ServerErrorEnvelope>) -> ApiError {
    let server_code = envelope
        .as_ref()
        .map(|e| e.error.clone())
        .filter(|c| !c.is_empty());
    let revision = envelope.and_then(|e| e.revision).filter(|r| !r.is_empty());

    let (code, message) = match server_code.as_deref() {
        Some(
            "ACCOUNT_AUTH_REQUIRED"
            | "DEVICE_AUTH_REQUIRED"
            | "BROKER_AUTH_REQUIRED"
            | "sign_in_required",
        ) => (ApiErrorCode::AuthRequired, "Sign in again to continue."),
        Some("ACCESS_EXHAUSTED") => (
            ApiErrorCode::AccessExhausted,
            "Your routing access has been used.",
        ),
        Some("DEVICE_LIMIT") => (
            ApiErrorCode::DeviceLimit,
            "Your account already has 3 registered devices.",
        ),
        Some("DEVICE_ALREADY_REGISTERED") => (
            ApiErrorCode::DeviceAlreadyRegistered,
            "This device is already registered on your account.",
        ),
        Some("REPLAN_REQUIRED") => (
            ApiErrorCode::RegionUnavailable,
            "The relay changed after the route check.",
        ),
        Some("SESSION_CONFLICT" | "SESSION_EXPIRED" | "RENEWAL_NOT_DUE") => (
            ApiErrorCode::SessionConflict,
            "Another routing session is active or needs reconciliation.",
        ),
        Some("CATALOG_REVISION_CHANGED") => (
            ApiErrorCode::CatalogRevisionChanged,
            "The game catalog changed. Refresh and recheck the route.",
        ),
        Some("SESSION_NOT_FOUND") => (
            ApiErrorCode::SessionNotFound,
            "That routing session report was not found.",
        ),
        Some(
            "PLATFORM_UNSUPPORTED"
            | "PROFILE_UNAVAILABLE"
            | "UNKNOWN_GAME"
            | "PEER_OR_POLICY_UNAVAILABLE",
        ) => (
            ApiErrorCode::ProfileUnsupported,
            "No supported Windows routing profile is available for this title.",
        ),
        Some("INVALID_REGION") => (
            ApiErrorCode::RegionUnavailable,
            "The selected game server or relay region is unavailable.",
        ),
        Some(
            "INVALID_ROUTE_PLAN"
            | "INVALID_ROUTE_MEASUREMENT"
            | "INVALID_LEASE_REQUEST"
            | "INVALID_ENROLLMENT"
            | "INVALID_PEER_KEY"
            | "INVALID_PLATFORM"
            | "INVALID_ANALYTICS_WINDOW"
            | "INVALID_ANALYTICS_ZONE"
            | "INVALID_SESSION_IDENTITY"
            | "INVALID_ANALYTICS_IDENTITY",
        ) => (
            ApiErrorCode::InvalidRequest,
            "The service rejected the request parameters.",
        ),
        Some(
            "ROUTING_UNAVAILABLE"
            | "REGISTRY_UNAVAILABLE"
            | "ANALYTICS_UNAVAILABLE"
            | "ANALYTICS_BUSY"
            | "ENTITLEMENTS_UNAVAILABLE"
            | "SIGNING_UNAVAILABLE"
            | "DESTINATION_FEED_UNAVAILABLE"
            | "RELAY_UNAVAILABLE"
            | "RELAY_FULL",
        ) => (
            ApiErrorCode::ServiceUnavailable,
            "The routing service is temporarily unavailable.",
        ),
        _ => match status {
            401 | 302 => (ApiErrorCode::AuthRequired, "Sign in again to continue."),
            403 => (
                ApiErrorCode::AccessExhausted,
                "Your account does not have active routing access.",
            ),
            404 => (
                ApiErrorCode::SessionNotFound,
                "The requested resource was not found.",
            ),
            409 => (
                ApiErrorCode::SessionConflict,
                "The request conflicted with current account or session state.",
            ),
            422 => (
                ApiErrorCode::ProfileUnsupported,
                "This selection is not supported on Windows.",
            ),
            400 => (
                ApiErrorCode::InvalidRequest,
                "The request was rejected by the service.",
            ),
            502..=504 => (
                ApiErrorCode::ServiceUnavailable,
                "The service is temporarily unavailable. Try again.",
            ),
            _ => (
                ApiErrorCode::UnexpectedResponse,
                "The service returned an unexpected response.",
            ),
        },
    };

    ApiError {
        code,
        message,
        status: Some(status),
        server_code,
        revision,
    }
}

/// Validates an origin URL: HTTPS required in release, HTTP permitted in debug,
/// and no userinfo, query, fragment, whitespace, or control characters.
pub fn validate_origin(origin: &str, allow_http_in_debug: bool) -> Result<String, &'static str> {
    if origin.is_empty()
        || origin
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte.is_ascii_whitespace())
    {
        return Err("Set a valid HTTPS service URL.");
    }
    let uri: Uri = origin.parse().map_err(|_| "The service URL is invalid.")?;
    let valid_scheme = matches!(
        (uri.scheme_str(), allow_http_in_debug),
        (Some("https"), _) | (Some("http"), true)
    );
    let has_host = uri.host().is_some_and(|host| !host.is_empty());
    let has_userinfo = uri
        .authority()
        .is_some_and(|authority| authority.as_str().contains('@'));
    if !valid_scheme || !has_host || has_userinfo || uri.query().is_some() || origin.contains('#') {
        return Err("Set a valid HTTPS service URL.");
    }
    Ok(origin.trim_end_matches('/').to_owned())
}

/// Validates `FLAGG_ROUTING_ORIGIN` using current build mode (`debug_assertions`).
#[allow(dead_code)]
pub fn validate_routing_origin(origin: &str) -> Result<String, &'static str> {
    validate_origin(origin, cfg!(debug_assertions))
}

/// Validates `FLAGG_BACKEND_ORIGIN` using current build mode (`debug_assertions`).
#[allow(dead_code)]
pub fn validate_backend_origin(origin: &str) -> Result<String, &'static str> {
    validate_origin(origin, cfg!(debug_assertions))
}

/// Validates a path or query slug segment (`[a-z0-9-]`, 1..=64 bytes) against path injection.
pub fn checked_segment(value: &str) -> Result<&str, &'static str> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    {
        return Err("The routing service returned an invalid game or region.");
    }
    Ok(value)
}

/// Validates a canonical lowercase hyphenated UUID (`8-4-4-4-12`).
pub fn checked_uuid(value: &str) -> Result<&str, &'static str> {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return Err("Invalid UUID identifier.");
    }
    for (idx, &byte) in bytes.iter().enumerate() {
        let expects_hyphen = matches!(idx, 8 | 13 | 18 | 23);
        if expects_hyphen {
            if byte != b'-' {
                return Err("Invalid UUID identifier.");
            }
        } else if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
            return Err("Invalid UUID identifier.");
        }
    }
    Ok(value)
}

/// Validates an IANA time zone name matching `backend/platform_api/analytics.py`.
pub fn checked_iana_zone(zone: &str) -> Result<&str, &'static str> {
    if zone.is_empty() || zone.len() > 64 || zone == "Local" {
        return Err("Invalid analytics time zone.");
    }
    let parts: Vec<&str> = zone.split('/').collect();
    if parts.is_empty() || parts.len() > 4 {
        return Err("Invalid analytics time zone.");
    }
    for part in parts {
        if part.is_empty()
            || part == "."
            || part == ".."
            || !part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'-'))
        {
            return Err("Invalid analytics time zone.");
        }
    }
    Ok(zone)
}

/// Validates a 64-character lowercase SHA-256 hex digest.
#[allow(dead_code)]
pub fn checked_policy_sha256(digest: &str) -> Result<&str, &'static str> {
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("Invalid policy SHA-256 digest.");
    }
    Ok(digest)
}

/// Validates `frt1_[A-Za-z0-9_-]{43}`.
pub fn is_valid_device_token(token: &str) -> bool {
    let Some(suffix) = token.strip_prefix("frt1_") else {
        return false;
    };
    suffix.len() == 43
        && suffix
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Validates a canonical base64-encoded 32-byte non-zero WireGuard public key.
pub fn is_valid_peer_key(key: &str) -> bool {
    base64_decode_32(key)
        .map(|decoded| decoded.iter().any(|&b| b != 0))
        .unwrap_or(false)
}

/// Returns a display label for known region IDs.
pub fn region_label(region: &str) -> &str {
    match region {
        "in" => "India",
        "sg" => "Singapore",
        other => other,
    }
}

/// Redacts bearer tokens, `frt1_` credentials, URLs, and OAuth secret query values from text.
pub fn redact_secrets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for (idx, token) in text.split_inclusive(char::is_whitespace).enumerate() {
        let _ = idx;
        let trimmed = token.trim_end_matches(char::is_whitespace);
        let ws = &token[trimmed.len()..];
        let lower = trimmed.to_ascii_lowercase();
        if trimmed.starts_with("frt1_") {
            out.push_str("frt1_[REDACTED]");
        } else if lower.starts_with("http://") || lower.starts_with("https://") {
            let base = trimmed.split(['?', '#']).next().unwrap_or(trimmed);
            if let Some((scheme, rest)) = base.split_once("://") {
                if let Some((_, host_and_path)) = rest.split_once('@') {
                    out.push_str(scheme);
                    out.push_str("://[REDACTED]@");
                    out.push_str(host_and_path);
                } else {
                    out.push_str(base);
                }
            } else {
                out.push_str("[REDACTED_URL]");
            }
            if trimmed.len() > base.len() {
                out.push_str("?[REDACTED]");
            }
        } else if lower.starts_with("code=")
            || lower.starts_with("state=")
            || lower.starts_with("code_verifier=")
            || lower.starts_with("authorization:")
        {
            if let Some((k, _)) = trimmed.split_once('=') {
                out.push_str(k);
                out.push_str("=[REDACTED]");
            } else {
                out.push_str("[REDACTED]");
            }
        } else {
            out.push_str(trimmed);
        }
        out.push_str(ws);
    }

    // Also scrub "Bearer <token>" pairs across adjacent whitespace.
    let mut final_out = String::with_capacity(out.len());
    let mut redact_next = false;
    for chunk in out.split_inclusive(char::is_whitespace) {
        let trimmed = chunk.trim_end_matches(char::is_whitespace);
        let ws = &chunk[trimmed.len()..];
        if redact_next && !trimmed.is_empty() {
            final_out.push_str("[REDACTED]");
            redact_next = false;
        } else {
            final_out.push_str(trimmed);
            redact_next = trimmed.eq_ignore_ascii_case("bearer");
        }
        final_out.push_str(ws);
    }
    final_out
}

/// Generates a lowercase RFC 4122 UUID v4 using OS cryptographic randomness.
#[allow(dead_code)]
pub fn generate_request_id() -> Result<String, &'static str> {
    let mut bytes = [0u8; 16];
    os_random_bytes(&mut bytes)?;
    Ok(format_uuid_v4_bytes(bytes))
}

/// Derives a deterministic lowercase UUID from an attempt/request key for idempotent retries.
pub fn deterministic_request_uuid(key: &str) -> String {
    let mut preimage = Vec::with_capacity(17 + key.len());
    preimage.extend_from_slice(b"flagg-request-id:");
    preimage.extend_from_slice(key.as_bytes());
    let digest = sha256(&preimage);
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    format_uuid_v4_bytes(bytes)
}

fn format_uuid_v4_bytes(mut bytes: [u8; 16]) -> String {
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15]
    )
}

/// Computes SHA-256 per RFC 6234 in pure safe Rust.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let rem = data.len() % 64;
    let pad_zeros = if rem < 56 { 55 - rem } else { 119 - rem };
    let mut padded = Vec::with_capacity(data.len() + 1 + pad_zeros + 8);
    padded.extend_from_slice(data);
    padded.push(0x80);
    padded.resize(padded.len() + pad_zeros, 0);
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    let mut out = [0u8; 32];
    for (chunk, word) in out.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        chunk.copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Encodes bytes using unpadded URL-safe Base64 (RFC 4648 Section 5).
pub fn base64url_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    encode_base64_with_alphabet(data, TABLE, false)
}

/// Encodes bytes using standard padded Base64 (RFC 4648 Section 4).
#[allow(dead_code)]
pub fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    encode_base64_with_alphabet(data, TABLE, true)
}

fn encode_base64_with_alphabet(data: &[u8], alphabet: &[u8; 64], pad: bool) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(alphabet[(triple >> 18) & 0x3f] as char);
        out.push(alphabet[(triple >> 12) & 0x3f] as char);
        if chunk.len() > 1 {
            out.push(alphabet[(triple >> 6) & 0x3f] as char);
        } else if pad {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(alphabet[triple & 0x3f] as char);
        } else if pad {
            out.push('=');
        }
    }
    out
}

/// Strictly decodes a 44-character canonical standard base64 string into 32 bytes.
pub fn base64_decode_32(encoded: &str) -> Result<[u8; 32], &'static str> {
    let bytes = encoded.as_bytes();
    if bytes.len() != 44 || bytes[43] != b'=' {
        return Err("Invalid 32-byte base64 value.");
    }
    let decode_char = |c: u8| -> Result<u32, &'static str> {
        match c {
            b'A'..=b'Z' => Ok((c - b'A') as u32),
            b'a'..=b'z' => Ok((c - b'a' + 26) as u32),
            b'0'..=b'9' => Ok((c - b'0' + 52) as u32),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err("Invalid base64 character."),
        }
    };

    let mut out = [0u8; 32];
    let mut idx = 0usize;
    for chunk in bytes[..40].as_chunks::<4>().0 {
        let v = (decode_char(chunk[0])? << 18)
            | (decode_char(chunk[1])? << 12)
            | (decode_char(chunk[2])? << 6)
            | decode_char(chunk[3])?;
        out[idx] = ((v >> 16) & 0xff) as u8;
        out[idx + 1] = ((v >> 8) & 0xff) as u8;
        out[idx + 2] = (v & 0xff) as u8;
        idx += 3;
    }
    let last = &bytes[40..44];
    let v = (decode_char(last[0])? << 18)
        | (decode_char(last[1])? << 12)
        | (decode_char(last[2])? << 6);
    if v & 0x0f != 0 {
        return Err("Non-canonical base64 padding bits.");
    }
    out[30] = ((v >> 16) & 0xff) as u8;
    out[31] = ((v >> 8) & 0xff) as u8;
    Ok(out)
}

fn is_pkce_unreserved(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&a, &b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}

fn percent_encode_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(hex_digit(byte >> 4));
            out.push(hex_digit(byte & 0x0f));
        }
    }
    out
}

fn hex_digit(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'A' + (nibble - 10)) as char,
        _ => '0',
    }
}

fn percent_decode_component(input: &str) -> Result<String, &'static str> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' => {
                if i + 2 >= bytes.len() {
                    return Err("Incomplete percent escape.");
                }
                let hi = from_hex(bytes[i + 1])?;
                let lo = from_hex(bytes[i + 2])?;
                out.push((hi << 4) | lo);
                i += 3;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| "Invalid UTF-8 in query component.")
}

fn from_hex(byte: u8) -> Result<u8, &'static str> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err("Invalid hex digit."),
    }
}

/// Formats `SystemTime` as UTC RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`).
pub fn format_rfc3339_utc(time: SystemTime) -> String {
    let total_secs = time
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let days = total_secs.div_euclid(86_400);
    let secs_of_day = total_secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Parses an RFC 3339 timestamp string into `SystemTime`.
pub fn parse_rfc3339_utc(ts: &str) -> Option<SystemTime> {
    let (date_part, rest) = ts.split_once(['T', 't'])?;
    let mut date_iter = date_part.split('-');
    let year: i64 = date_iter.next()?.parse().ok()?;
    let month: u32 = date_iter.next()?.parse().ok()?;
    let day: u32 = date_iter.next()?.parse().ok()?;
    if date_iter.next().is_some() || !(1..=12).contains(&month) {
        return None;
    }
    let max_day = days_in_month(year, month);
    if !(1..=max_day).contains(&day) {
        return None;
    }

    let (time_body, offset_secs) = if let Some(stripped) = rest.strip_suffix(['Z', 'z']) {
        (stripped, 0i64)
    } else {
        let pos = rest.rfind(['+', '-'])?;
        let (time_body, offset_str) = rest.split_at(pos);
        let sign = if offset_str.starts_with('-') {
            -1i64
        } else {
            1i64
        };
        let (oh, om) = offset_str[1..].split_once(':')?;
        let oh: i64 = oh.parse().ok()?;
        let om: i64 = om.parse().ok()?;
        if !(0..=23).contains(&oh) || !(0..=59).contains(&om) {
            return None;
        }
        (time_body, sign * (oh * 3600 + om * 60))
    };

    let (hms, _frac) = time_body.split_once('.').unwrap_or((time_body, ""));
    let mut time_iter = hms.split(':');
    let hour: i64 = time_iter.next()?.parse().ok()?;
    let minute: i64 = time_iter.next()?.parse().ok()?;
    let second: i64 = time_iter.next()?.parse().ok()?;
    if time_iter.next().is_some()
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=59).contains(&second)
    {
        return None;
    }

    let days = days_from_civil(year, month, day);
    let unix_secs = days * 86_400 + hour * 3600 + minute * 60 + second - offset_secs;
    if unix_secs >= 0 {
        UNIX_EPOCH.checked_add(Duration::from_secs(unix_secs as u64))
    } else {
        UNIX_EPOCH.checked_sub(Duration::from_secs((-unix_secs) as u64))
    }
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m as u32, d as u32)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

fn days_in_month(year: i64, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
            if leap { 29 } else { 28 }
        }
        _ => 0,
    }
}

#[cfg(unix)]
fn os_random_bytes(buf: &mut [u8]) -> Result<(), &'static str> {
    let mut file = std::fs::File::open("/dev/urandom")
        .map_err(|_| "Could not open system cryptographic randomness source.")?;
    file.read_exact(buf)
        .map_err(|_| "Could not read system cryptographic randomness.")
}

#[cfg(windows)]
fn os_random_bytes(buf: &mut [u8]) -> Result<(), &'static str> {
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;
    #[link(name = "bcrypt")]
    unsafe extern "system" {
        fn BCryptGenRandom(
            algorithm: *mut core::ffi::c_void,
            buffer: *mut u8,
            buffer_len: u32,
            flags: u32,
        ) -> i32;
    }
    let len = u32::try_from(buf.len()).map_err(|_| "Requested random buffer is too large.")?;
    // SAFETY: `buf` is a valid mutable slice of `len` bytes and `algorithm` is null as required by BCRYPT_USE_SYSTEM_PREFERRED_RNG.
    let status = unsafe {
        BCryptGenRandom(
            core::ptr::null_mut(),
            buf.as_mut_ptr(),
            len,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status >= 0 {
        Ok(())
    } else {
        Err("Windows cryptographic random generation failed.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    struct VirtualProbeClock {
        elapsed: Duration,
        now: SystemTime,
        cancel_after_sleeps: Option<usize>,
        sleeps: usize,
    }

    impl VirtualProbeClock {
        fn new(cancel_after_sleeps: Option<usize>) -> Self {
            Self {
                elapsed: Duration::ZERO,
                now: UNIX_EPOCH + Duration::from_secs(1_763_649_000),
                cancel_after_sleeps,
                sleeps: 0,
            }
        }
    }

    impl ProbeClock for VirtualProbeClock {
        fn elapsed(&self) -> Duration {
            self.elapsed
        }

        fn system_now(&self) -> SystemTime {
            self.now + self.elapsed
        }

        fn sleep_or_cancel(&mut self, duration: Duration, cancel: &AtomicBool) -> bool {
            self.sleeps += 1;
            if let Some(limit) = self.cancel_after_sleeps
                && self.sleeps >= limit
            {
                cancel.store(true, Ordering::Release);
            }
            if cancel.load(Ordering::Acquire) {
                return false;
            }
            self.elapsed += duration;
            true
        }
    }

    struct StubTransport {
        direct: Vec<Option<u16>>,
        relays: HashMap<String, Vec<Option<u16>>>,
    }

    impl ProbeTransport for StubTransport {
        fn probe_once(
            &mut self,
            path: ProbePath<'_>,
            seq: usize,
            _payload_bytes: u16,
            _deadline: Duration,
            cancel: &AtomicBool,
        ) -> Result<Option<u16>, ProbeError> {
            if cancel.load(Ordering::Acquire) {
                return Err(ProbeError::Cancelled);
            }
            match path {
                ProbePath::Direct { .. } => Ok(self.direct[seq]),
                ProbePath::Relay { relay_id, .. } => Ok(self.relays[relay_id][seq]),
            }
        }
    }

    fn mock(expected: &'static str, body: &'static str) -> RoutingClient {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}/routing", socket.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = socket.accept().unwrap();
            let mut reader = BufReader::new(&mut stream);
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            assert_eq!(line.trim_end(), format!("GET {expected} HTTP/1.1"));
            while line != "\r\n" {
                line.clear();
                if reader.read_line(&mut line).unwrap() == 0 {
                    return;
                }
            }
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        RoutingClient::new(&origin, true).unwrap()
    }

    #[test]
    fn gateway_errors_retry_reads_and_idempotent_leases_only() {
        for (method, path, payload, expected) in [
            ("GET", "/v1/regions", "", 3),
            (
                "POST",
                "/routing/v1/sessions/start",
                r#"{"requestId":"8bb8f51c-d550-4c46-b309-0c9504af68b2"}"#,
                3,
            ),
            ("POST", "/routing/v1/sessions/start", "{}", 1),
            ("POST", "/platform/api/v1/auth/desktop/exchange/", "{}", 1),
        ] {
            let socket = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}{path}", socket.local_addr().unwrap());
            let server = thread::spawn(move || {
                for index in 0..expected {
                    let (mut stream, _) = socket.accept().unwrap();
                    let mut reader = BufReader::new(&mut stream);
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    assert_eq!(line.trim_end(), format!("{method} {path} HTTP/1.1"));
                    while line != "\r\n" {
                        line.clear();
                        assert!(reader.read_line(&mut line).unwrap() > 0);
                    }
                    let mut bytes = vec![0; payload.len()];
                    std::io::Read::read_exact(&mut reader, &mut bytes).unwrap();
                    assert_eq!(bytes, payload.as_bytes());
                    let status = ["502 Bad Gateway", "503 Unavailable", "200 OK"][index];
                    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}").unwrap();
                }
            });
            let result = call_json_url::<serde_json::Value>(
                &build_http_agent(),
                method,
                &url,
                (method == "POST").then_some(payload.as_bytes()),
                &[],
                MAX_SMALL_JSON_BYTES,
            );
            if expected == 1 {
                assert_eq!(result.unwrap_err().status, Some(502));
            } else {
                assert!(result.is_ok());
            }
            server.join().unwrap();
        }
    }

    #[test]
    #[ignore = "read-only production smoke test"]
    fn live_windows_routes() {
        let client = RoutingClient::with_origin(PRODUCTION_ORIGIN).unwrap();
        client.control_response_ms().unwrap();
        client.catalog_detailed().unwrap();
        let directory = client.relays_detailed().unwrap();
        for id in ["counter-strike-2", "dota-2", "apex-legends", "destiny-2"] {
            let game = client.game_detailed(id).unwrap();
            assert!(!game.approved_game_regions.is_empty(), "{id}");
            for region in game.approved_game_regions {
                let routes = client
                    .routes_detailed(id, &region.game_region, "auto")
                    .unwrap();
                assert!(
                    routes
                        .candidates
                        .iter()
                        .any(|c| c.traffic_scope == "steam-sdr"
                            && directory.nodes.iter().any(|n| n.id == c.relay_id
                                && n.agent_reporting
                                && n.forwarding_ready)),
                    "{id} / {}",
                    region.game_region
                );
            }
        }
    }

    #[test]
    fn control_response_uses_only_a_successful_health_reply() {
        let healthy = mock("/routing/healthz", r#"{"status":"ok"}"#);
        assert!(healthy.control_response_ms().unwrap() > 0);
        let unhealthy = mock("/routing/healthz", r#"{"status":"unavailable"}"#);
        assert!(unhealthy.control_response_ms().is_err());
    }

    #[test]
    fn origins_require_https_in_release_and_reject_credentials_and_queries() {
        assert!(RoutingClient::new(PRODUCTION_ORIGIN, false).is_ok());
        assert!(RoutingClient::new(LOCAL_ORIGIN, true).is_ok());
        assert!(BackendClient::new(PRODUCTION_BACKEND_ORIGIN, false).is_ok());
        assert!(BackendClient::new(LOCAL_BACKEND_ORIGIN, true).is_ok());
        for value in [
            LOCAL_ORIGIN,
            LOCAL_BACKEND_ORIGIN,
            "https://a:b@example.com",
            "https://example.com/?x",
            "https://example.com/#x",
            "https://example.com/ trailing",
            "/routing",
            "",
        ] {
            assert!(RoutingClient::new(value, false).is_err(), "{value}");
            assert!(BackendClient::new(value, false).is_err(), "{value}");
        }
    }

    #[test]
    fn route_query_keeps_game_server_and_relay_distinct() {
        let client = mock(
            "/routing/v1/games/counter-strike-2/routes?platform=windows&gameRegion=sg&relayPreference=in",
            r#"{"revision":"2026-11-20.2","gameId":"counter-strike-2","platform":"windows","gameRegion":"sg","routingScope":"process-scoped","candidates":[{"relayId":"in-blr-01","relayRegion":"in","profileId":"cs2-sg","policySha256":"1111111111111111111111111111111111111111111111111111111111111111","comparableTarget":"cs2-sg-sdr","trafficScope":"steam-sdr"}],"directAvailable":true,"reason":"READY_FOR_MEASUREMENT"}"#,
        );
        let routes = client.routes("counter-strike-2", "sg", "in").unwrap();
        assert_eq!(routes.revision, "2026-11-20.2");
        assert_eq!(routes.game_region, "sg");
        assert_eq!(routes.candidates[0].relay_region, "in");
        assert_eq!(routes.candidates[0].profile_id, "cs2-sg");
        assert_eq!(routes.candidates[0].comparable_target, "cs2-sg-sdr");
        assert_eq!(routes.candidates[0].traffic_scope, "steam-sdr");
        assert!(routes.direct_available);
    }

    #[test]
    fn rejects_crossed_route_responses_and_path_injection() {
        let client = mock(
            "/routing/v1/games/dota-2/routes?platform=windows&gameRegion=in&relayPreference=auto",
            r#"{"gameId":"counter-strike-2","platform":"windows","gameRegion":"in","candidates":[],"reason":"PROFILE_UNAVAILABLE"}"#,
        );
        assert!(client.routes("dota-2", "in", "auto").is_err());
        assert!(client.routes("a/b", "in", "auto").is_err());
        assert!(
            client
                .routes("dota-2", "sg&relayPreference=in", "auto")
                .is_err()
        );
        assert!(checked_uuid("not-a-uuid").is_err());
        assert!(checked_uuid("EFA9DF6B-03D1-4B08-A74D-BC988D37D21D").is_err());
        assert!(checked_uuid("efa9df6b-03d1-4b08-a74d-bc988d37d21d").is_ok());
        assert!(checked_iana_zone("Asia/Kathmandu").is_ok());
        assert!(checked_iana_zone("Local").is_err());
        assert!(checked_iana_zone("../etc/passwd").is_err());
    }

    #[test]
    fn details_only_return_valid_windows_regions_and_relays_include_probe_url() {
        let client = mock(
            "/routing/v1/games/dota-2",
            r#"{"revision":"2026-11-20.2","routingScopes":{"windows":"process-scoped"},"approvedGameRegions":[{"platform":"windows","gameRegion":"sg"},{"platform":"android","gameRegion":"jp"},{"platform":"windows","gameRegion":"in"},{"platform":"windows","gameRegion":"in"},{"platform":"windows","gameRegion":"../../"}]}"#,
        );
        let details = client.game("dota-2").unwrap();
        assert_eq!(details.revision, "2026-11-20.2");
        assert_eq!(
            details.routing_scopes.get("windows").map(String::as_str),
            Some("process-scoped")
        );
        assert_eq!(
            details
                .approved_game_regions
                .iter()
                .map(|r| r.game_region.as_str())
                .collect::<Vec<_>>(),
            ["in", "sg"]
        );

        let probe_url = "https://relay.example.test/v1/probe";
        let relay_socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let relay_origin = format!("http://{}/routing", relay_socket.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = relay_socket.accept().unwrap();
            let mut reader = BufReader::new(&mut stream);
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            assert_eq!(line.trim_end(), "GET /routing/v1/regions HTTP/1.1");
            while line != "\r\n" {
                line.clear();
                if reader.read_line(&mut line).unwrap() == 0 {
                    return;
                }
            }
            let body = format!(
                r#"{{"nodes":[{{"id":"in-blr-01","region":"in","label":"India · Bengaluru","probeUrl":"{probe_url}","agentReporting":true,"forwardingReady":true}}]}}"#
            );
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        let relay_client = RoutingClient::new(&relay_origin, true).unwrap();
        let dir = relay_client.relays_detailed().unwrap();
        assert_eq!(dir.nodes[0].probe_url.as_deref(), Some(probe_url));
    }

    #[test]
    fn route_plan_posts_measurement_and_handles_revision_conflict() {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}/routing", socket.local_addr().unwrap());
        thread::spawn(move || {
            for attempt in 0..2 {
                let (mut stream, _) = socket.accept().unwrap();
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                assert_eq!(
                    line.trim_end(),
                    "POST /routing/v1/games/valorant/route-plan HTTP/1.1"
                );
                let mut len = 0usize;
                loop {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    if let Some(rest) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        len = rest.trim().parse().unwrap();
                    }
                }
                let mut body = vec![0u8; len];
                reader.read_exact(&mut body).unwrap();
                if attempt == 0 {
                    let resp = r#"{"mode":"relay","reason":"MEASURED_IMPROVEMENT","candidate":{"relayId":"in-blr-01","relayRegion":"in","profileId":"valorant-sg","policySha256":"1111111111111111111111111111111111111111111111111111111111111111","comparableTarget":"valorant-sg-test"}}"#;
                    write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp}",
                        resp.len()
                    )
                    .unwrap();
                } else {
                    let resp = r#"{"error":"CATALOG_REVISION_CHANGED","revision":"2026-11-21.1"}"#;
                    write!(
                        stream,
                        "HTTP/1.1 409 Conflict\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp}",
                        resp.len()
                    )
                    .unwrap();
                }
            }
        });

        let client = RoutingClient::new(&origin, true).unwrap();
        let req = RoutePlanRequest {
            platform: "windows".into(),
            game_region: "sg".into(),
            relay_preference: "auto".into(),
            revision: "2026-11-20.2".into(),
            measurement: PairedMeasurement {
                comparable_target: "valorant-sg-test".into(),
                measured_at: format_rfc3339_utc(SystemTime::now()),
                window_ms: 5300,
                deadline_ms: 225,
                payload_bytes: 48,
                direct: PathSamples {
                    rtt_ms: vec![76; 24],
                },
                relays: BTreeMap::from([(
                    "in-blr-01".into(),
                    PathSamples {
                        rtt_ms: vec![45; 24],
                    },
                )]),
            },
        };
        let decision = client.route_plan("valorant", &req).unwrap();
        assert_eq!(decision.mode, "relay");
        assert_eq!(decision.reason, "MEASURED_IMPROVEMENT");
        let err = client.route_plan("valorant", &req).unwrap_err();
        assert_eq!(err.code, ApiErrorCode::CatalogRevisionChanged);
        assert_eq!(err.revision.as_deref(), Some("2026-11-21.1"));
    }

    #[test]
    fn sha256_and_rfc7636_pkce_s256_match_standard_vectors() {
        assert_eq!(
            sha256(b"")
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256(b"abc")
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // RFC 7636 Appendix B test vector.
        let pkce = PkceChallenge::from_verifier(
            "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk",
            "xyz-state-token-123456",
        )
        .unwrap();
        assert_eq!(pkce.code_challenge_method, "S256");
        assert_eq!(
            pkce.code_challenge,
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn loopback_oauth_validates_state_path_cancellation_and_closes_after_one_exchange() {
        // An empty browser preconnect must not consume the real callback.
        let listener = LoopbackOAuthListener::bind("/oauth/callback").unwrap();
        let port = listener.port();
        let state = listener.challenge().state.clone();
        let verifier = listener.challenge().code_verifier.clone();
        drop(TcpStream::connect(("127.0.0.1", port)).unwrap());
        // The backend must use HTTPS in a release build. Only the local
        // browser callback uses loopback HTTP; no backend request is made here.
        let auth_url = listener
            .authorization_url(
                "https://auth.example.test",
                "/platform/oauth/google/login/",
                &[],
            )
            .unwrap();
        assert!(auth_url.starts_with("https://auth.example.test/platform/oauth/google/login/?"));
        assert!(auth_url.contains(&format!(
            "redirect_uri=http%3A%2F%2F127.0.0.1%3A{port}%2Foauth%2Fcallback"
        )));
        assert!(auth_url.contains("code_challenge_method=S256"));
        let cancel = AtomicBool::new(false);
        let handle = thread::spawn(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(
                stream,
                "GET /oauth/callback?code=auth-code-123&state={state} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
            )
            .unwrap();
            let mut reply = String::new();
            stream.read_to_string(&mut reply).unwrap();
            assert!(reply.starts_with("HTTP/1.1 200 OK"));
            assert!(!reply.contains("auth-code-123"));
            assert!(!reply.contains(&state));
        });
        let result = listener
            .wait_for_callback(Duration::from_secs(2), &cancel)
            .unwrap();
        handle.join().unwrap();
        assert_eq!(result.code, "auth-code-123");
        assert_eq!(result.code_verifier, verifier);
        assert!(TcpStream::connect(("127.0.0.1", port)).is_err());

        // 2. State mismatch is rejected immediately.
        let listener = LoopbackOAuthListener::bind("/oauth/callback").unwrap();
        let port = listener.port();
        thread::spawn(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(
                stream,
                "GET /oauth/callback?code=bad&state=wrong-state-value-1234 HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
            )
            .unwrap();
        });
        let err = listener
            .wait_for_callback(Duration::from_secs(2), &cancel)
            .unwrap_err();
        assert_eq!(err, OAuthError::StateMismatch);

        // 3. Invalid path is rejected immediately.
        let listener = LoopbackOAuthListener::bind("/oauth/callback").unwrap();
        let port = listener.port();
        let state = listener.challenge().state.clone();
        thread::spawn(move || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(
                stream,
                "GET /wrong/path?code=bad&state={state} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
            )
            .unwrap();
        });
        let err = listener
            .wait_for_callback(Duration::from_secs(2), &cancel)
            .unwrap_err();
        assert_eq!(err, OAuthError::InvalidCallbackPath);

        // 4. Cancellation aborts waiting listener cleanly.
        let listener = LoopbackOAuthListener::bind("/oauth/callback").unwrap();
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let trigger = Arc::clone(&cancel_flag);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            trigger.store(true, Ordering::Release);
        });
        let err = listener
            .wait_for_callback(Duration::from_secs(5), &cancel_flag)
            .unwrap_err();
        assert_eq!(err, OAuthError::Cancelled);
    }

    #[test]
    fn path_metrics_cover_p50_p95_jitter_gaps_zero_loss_and_empty_samples() {
        // Gaps reset adjacency: [40, 44, 0, 50, 56, 52] -> diffs: |44-40|=4, |56-50|=6, |52-56|=4 -> sorted [4,4,6] -> median 4.0
        let stats = compute_path_metrics(&[40, 44, 0, 50, 56, 52], 225).unwrap();
        assert_eq!(stats.sent, 6);
        assert_eq!(stats.on_time_replies, 5);
        assert_eq!(stats.lost, 1);
        assert!((stats.loss_percent.unwrap() - (100.0 / 6.0)).abs() < 1e-9);
        assert_eq!(stats.median_ms, Some(50.0));
        assert_eq!(stats.p95_ms, Some(56));
        assert_eq!(stats.jitter_ms, Some(4.0));

        // Alternating gaps have no adjacent valid pair -> jitter unavailable (None).
        let gapped = compute_path_metrics(&[40, 0, 42, 0, 44, 0], 225).unwrap();
        assert_eq!(gapped.jitter_ms, None);
        assert_eq!(gapped.median_ms, Some(42.0));

        // 0% loss with 20 replies, even median, and nearest-rank p95 at ceil(0.95 * 20) = 19 (0-based 18).
        let mut twenty: Vec<u16> = (1..=20).map(|i| i * 10).collect();
        twenty.reverse();
        let full = compute_path_metrics(&twenty, 225).unwrap();
        assert_eq!(full.loss_percent, Some(0.0));
        assert_eq!(full.median_ms, Some(105.0));
        assert_eq!(full.p95_ms, Some(190));
        assert_eq!(full.jitter_ms, Some(10.0));

        // 0 sent probes -> loss unavailable.
        let empty = compute_path_metrics(&[], 225).unwrap();
        assert_eq!(empty.loss_percent, None);
        assert_eq!(empty.median_ms, None);
        assert_eq!(empty.p95_ms, None);
        assert_eq!(empty.jitter_ms, None);
    }

    #[test]
    fn advisory_evaluator_matches_choice_go_thresholds_and_insufficient_evidence() {
        let now = UNIX_EPOCH + Duration::from_secs(1_763_649_000);
        let candidates = vec![
            Candidate {
                relay_id: "in-01".into(),
                relay_region: "in".into(),
                relay_label: String::new(),
                profile_id: "p1".into(),
                policy_sha256: "a".repeat(64),
                comparable_target: "test-match".into(),
                traffic_scope: String::new(),
            },
            Candidate {
                relay_id: "sg-01".into(),
                relay_region: "sg".into(),
                relay_label: String::new(),
                profile_id: "p2".into(),
                policy_sha256: "b".repeat(64),
                comparable_target: "test-match".into(),
                traffic_scope: String::new(),
            },
        ];

        // < 15 direct replies -> INSUFFICIENT_EVIDENCE
        let mut low_direct = vec![74; 14];
        low_direct.extend(vec![0; 6]);
        let measure = PairedMeasurement {
            comparable_target: "test-match".into(),
            measured_at: format_rfc3339_utc(now),
            window_ms: 5000,
            deadline_ms: 225,
            payload_bytes: 48,
            direct: PathSamples { rtt_ms: low_direct },
            relays: BTreeMap::from([(
                "in-01".into(),
                PathSamples {
                    rtt_ms: vec![30; 20],
                },
            )]),
        };
        let eval = evaluate_advisory_route_at(now, &candidates, &measure).unwrap();
        assert_eq!(eval.verdict, AdvisoryVerdict::InsufficientEvidence);
        assert_eq!(eval.reason, "INSUFFICIENT_EVIDENCE");
        assert_eq!(eval.go_compatible_reason, "INSUFFICIENT_DIRECT_EVIDENCE");

        // Direct wins when improvement < max(8, 10%) or p95/loss regresses, preserving negative diff.
        let direct_wins = PairedMeasurement {
            comparable_target: "test-match".into(),
            measured_at: format_rfc3339_utc(now),
            window_ms: 5000,
            deadline_ms: 225,
            payload_bytes: 48,
            direct: PathSamples {
                rtt_ms: vec![50; 20],
            },
            relays: BTreeMap::from([
                (
                    "in-01".into(),
                    PathSamples {
                        rtt_ms: vec![65; 20],
                    },
                ),
                (
                    "sg-01".into(),
                    PathSamples {
                        rtt_ms: vec![43; 20],
                    },
                ), // only 7ms gain (< 8ms floor)
            ]),
        };
        let eval = evaluate_advisory_route_at(now, &candidates, &direct_wins).unwrap();
        assert_eq!(eval.verdict, AdvisoryVerdict::DirectBest);
        assert_eq!(eval.reason, "NO_MEASURED_IMPROVEMENT");
        assert_eq!(eval.paired_median_diff_ms, Some(7.0));
        assert_eq!(eval.comparisons["in-01"].paired_median_diff_ms, Some(-15.0));

        // Exact 10% threshold (100 -> 90 wins, 100 -> 91 loses, 20 -> 13 loses)
        let boundary = PairedMeasurement {
            comparable_target: "test-match".into(),
            measured_at: format_rfc3339_utc(now),
            window_ms: 5000,
            deadline_ms: 225,
            payload_bytes: 48,
            direct: PathSamples {
                rtt_ms: vec![100; 20],
            },
            relays: BTreeMap::from([
                (
                    "in-01".into(),
                    PathSamples {
                        rtt_ms: vec![91; 20],
                    },
                ),
                (
                    "sg-01".into(),
                    PathSamples {
                        rtt_ms: vec![90; 20],
                    },
                ),
            ]),
        };
        let eval = evaluate_advisory_route_at(now, &candidates, &boundary).unwrap();
        assert_eq!(eval.verdict, AdvisoryVerdict::RelayRecommended);
        assert_eq!(
            eval.selected_candidate
                .as_ref()
                .map(|c| c.relay_id.as_str()),
            Some("sg-01")
        );
        assert_eq!(eval.paired_median_diff_ms, Some(10.0));
    }

    #[test]
    fn paired_probe_runner_respects_5s_window_and_attempt_cancellation() {
        let config = PairedProbeConfig::default_for_target("valorant-sg-test");
        let relays = vec!["in-blr-01".to_owned()];
        let cancel = AtomicBool::new(false);
        let mut transport = StubTransport {
            direct: vec![Some(72); 20],
            relays: HashMap::from([("in-blr-01".into(), vec![Some(45); 20])]),
        };
        let mut clock = VirtualProbeClock::new(None);
        let progress_count = AtomicUsize::new(0);
        let measured = run_paired_probe_measurement(
            1,
            &cancel,
            &config,
            &relays,
            &mut transport,
            &mut clock,
            |_| {
                progress_count.fetch_add(1, Ordering::Relaxed);
            },
        )
        .unwrap();
        assert!(measured.window_ms >= 5000);
        assert_eq!(measured.direct.rtt_ms.len(), 20);
        assert_eq!(progress_count.load(Ordering::Relaxed), 20);

        // Cancellation mid-attempt aborts immediately with Cancelled.
        let mut clock_cancel = VirtualProbeClock::new(Some(5));
        let err = run_paired_probe_measurement(
            2,
            &cancel,
            &config,
            &relays,
            &mut transport,
            &mut clock_cancel,
            |_| {},
        )
        .unwrap_err();
        assert_eq!(err, ProbeError::Cancelled);
    }

    #[test]
    fn backend_enrollment_access_sessions_idempotency_and_analytics() {
        let token_str = format!("frt1_{}", "a".repeat(43));
        let credential = DeviceCredential::new(token_str.clone()).unwrap();
        assert_eq!(
            format!("{credential:?}"),
            "DeviceCredential(frt1_[REDACTED])"
        );
        assert!(!format!("{credential}").contains(&"a".repeat(10)));

        // IdempotentSessionTracker allows exact retry and rejects mutated body under same requestId.
        let mut tracker = IdempotentSessionTracker::new();
        let req_id = generate_request_id().unwrap();
        let start = SessionStartRequest {
            request_id: req_id.clone(),
            game_id: "valorant".into(),
            game_region: "in".into(),
            relay_id: "in-blr-01".into(),
        };
        let body = serde_json::to_vec(&start).unwrap();
        assert!(tracker.register_or_verify("start", &req_id, &body).is_ok());
        assert!(tracker.register_or_verify("start", &req_id, &body).is_ok());
        let mutated = SessionStartRequest {
            relay_id: "sg-01".into(),
            ..start.clone()
        };
        let mutated_body = serde_json::to_vec(&mutated).unwrap();
        assert_eq!(
            tracker
                .register_or_verify("start", &req_id, &mutated_body)
                .unwrap_err()
                .code,
            ApiErrorCode::SessionConflict
        );

        // Mock backend server handling enrollment, account access, session start/renew/stop/status, analytics.
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", socket.local_addr().unwrap());
        let session_uuid = "dc8f97c6-e890-4af1-9e7e-9f37d03d2c0b";
        let peer_key = base64_encode(&[7u8; 32]);
        let peer_key_srv = peer_key.clone();
        let token_copy = token_str.clone();
        thread::spawn(move || {
            for _ in 0..9 {
                let (mut stream, _) = socket.accept().unwrap();
                let mut reader = BufReader::new(&mut stream);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let req_line = line.trim_end().to_owned();
                let mut content_len = 0usize;
                loop {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    if let Some(rest) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        content_len = rest.trim().parse().unwrap();
                    }
                }
                let mut raw_body = vec![0u8; content_len];
                if content_len > 0 {
                    reader.read_exact(&mut raw_body).unwrap();
                }

                let (status, resp_body) = match req_line.as_str() {
                    "GET /platform/api/v1/account/ HTTP/1.1" => (
                        "200 OK",
                        r#"{"id":"efa9df6b-03d1-4b08-a74d-bc988d37d21d","email":"player@example.com","accessUntil":"2026-12-20T12:00:00Z"}"#.to_owned(),
                    ),
                    "GET /platform/api/v1/routing/devices/ HTTP/1.1" => (
                        "200 OK",
                        format!(r#"{{"devices":[{{"id":"1","platform":"windows","peer_key":"{peer_key_srv}","revoked_at":null}}],"csrfToken":"csrf-123"}}"#),
                    ),
                    "POST /platform/api/v1/routing/devices/ HTTP/1.1" => (
                        "201 Created",
                        format!(r#"{{"deviceId":"2","credential":"{token_copy}"}}"#),
                    ),
                    "POST /routing/v1/sessions/start HTTP/1.1" => (
                        "200 OK",
                        format!(r#"{{"state":"prepared","sessionId":"{session_uuid}","relayId":"in-blr-01","freeRemaining":3585,"billingBasis":"free"}}"#),
                    ),
                    "POST /routing/v1/sessions/renew HTTP/1.1" => (
                        "200 OK",
                        format!(r#"{{"state":"renewal_prepared","sessionId":"{session_uuid}","relayId":"in-blr-01","freeRemaining":3570,"billingBasis":"free"}}"#),
                    ),
                    "POST /routing/v1/sessions/stop HTTP/1.1" => (
                        "200 OK",
                        format!(r#"{{"state":"stop_prepared","sessionId":"{session_uuid}"}}"#),
                    ),
                    _ if req_line == format!("GET /routing/v1/sessions/{session_uuid} HTTP/1.1") => (
                        "200 OK",
                        format!(r#"{{"sessionId":"{session_uuid}","state":"active","reservedUntil":"2026-12-20T12:00:15Z","forwardingUntil":"2026-12-20T12:00:15Z"}}"#),
                    ),
                    "GET /routing/v1/analytics/home?days=30&zone=Asia%2FKathmandu HTTP/1.1" => (
                        "200 OK",
                        r#"{"schemaVersion":1,"generatedAt":"2026-11-20T14:30:00Z","window":{"days":30,"zone":"Asia/Kathmandu","startDate":"2026-10-22","endDateExclusive":"2026-11-21"},"trend":{"source":"paired_target_probe","cohort":{"gameId":"valorant","gameRegion":"mumbai","relayRegion":"bengaluru","deviceLabel":"My PC"},"points":[{"date":"2026-11-19","pairs":0,"directMedianMs":null,"flaggMedianMs":null},{"date":"2026-11-20","pairs":2,"directMedianMs":76,"flaggMedianMs":54}]},"latestCheck":{"id":"chk-1","measuredAt":"2026-11-20T13:55:00Z","direct":{"medianMs":76,"p95Ms":92,"jitterMs":6,"sent":100,"onTimeReplies":98},"flagg":{"medianMs":54,"p95Ms":66,"jitterMs":3,"sent":100,"onTimeReplies":99}},"recentSessions":[],"coverage":"partial"}"#.to_owned(),
                    ),
                    _ if req_line == format!("GET /routing/v1/analytics/sessions/{session_uuid}?days=7&zone=UTC HTTP/1.1") => (
                        "200 OK",
                        format!(r#"{{"schemaVersion":1,"source":"relay_acknowledged_permit","window":{{"days":7,"zone":"UTC","startDate":"2026-11-14","endDateExclusive":"2026-11-21"}},"session":{{"id":"{session_uuid}","gameId":"valorant","gameName":"VALORANT","platform":"windows","gameRegion":"in","relayId":"in-blr-01","relayLabel":"Bengaluru relay","firstConfirmedAt":"2026-11-20T12:00:00Z","lastConfirmedAt":"2026-11-20T12:01:30Z","forwardingSeconds":90,"intervals":1}}}}"#),
                    ),
                    _ => panic!("unexpected request line: {req_line}"),
                };

                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp_body}",
                    resp_body.len()
                )
                .unwrap();
            }
        });

        let client = BackendClient::new(&origin, true).unwrap();
        let auth = AccountAuth::SessionCookie {
            cookie: SecretToken::new("flagg_session=abc").unwrap(),
            csrf_token: Some("csrf-123".into()),
        };
        let snapshot = client.read_access_snapshot(&auth, Some(&peer_key)).unwrap();
        assert_eq!(snapshot.active_device_count, 1);
        assert_eq!(snapshot.active_device_revoked, Some(false));

        let enrolled = client
            .enroll_device(
                &auth,
                &DeviceEnrollRequest {
                    platform: "windows".into(),
                    peer_key: peer_key.clone(),
                    rotate: false,
                },
            )
            .unwrap();
        let (_dev_id, dev_cred) = enrolled.into_credential().unwrap();

        let started = client.start_session(&dev_cred, &start).unwrap();
        assert_eq!(started.state, "prepared");
        let renewed = client
            .renew_session(
                &dev_cred,
                &SessionRenewRequest {
                    request_id: generate_request_id().unwrap(),
                    game_id: "valorant".into(),
                    game_region: "in".into(),
                    relay_id: "in-blr-01".into(),
                    session_id: session_uuid.into(),
                },
            )
            .unwrap();
        assert_eq!(renewed.state, "renewal_prepared");
        let status = client.session_status(&dev_cred, session_uuid).unwrap();
        assert_eq!(status.state, "active");
        let stopped = client
            .stop_session(
                &dev_cred,
                &SessionStopRequest {
                    request_id: generate_request_id().unwrap(),
                    session_id: session_uuid.into(),
                },
            )
            .unwrap();
        assert_eq!(stopped.state, "stop_prepared");

        let home = client
            .analytics_home(&dev_cred, 30, "Asia/Kathmandu")
            .unwrap();
        let points = &home.trend.as_ref().unwrap().points;
        assert_eq!(points[0].pairs, 0);
        assert_eq!(points[0].flagg_median_ms, None);
        assert_eq!(points[1].flagg_median_ms, Some(54.0));

        let detail = client
            .analytics_session(&dev_cred, session_uuid, 7, "UTC")
            .unwrap();
        assert_eq!(detail.session.forwarding_seconds, 90);
        assert!(client.analytics_home(&dev_cred, 14, "UTC").is_err());
    }

    #[test]
    fn redacts_secrets_and_urls() {
        let raw = "failed https://user:pass@backend.flagg.dankey.tech/cb?code=secret&state=123 with Bearer frt1_abcdefghijklmnopqrstuvwxyz0123456789ABCDEFG";
        let scrubbed = redact_secrets(raw);
        assert!(!scrubbed.contains("pass"));
        assert!(!scrubbed.contains("secret"));
        assert!(!scrubbed.contains("abcdefghijklmnopqrstuvwxyz"));
        assert!(scrubbed.contains("frt1_[REDACTED]") || scrubbed.contains("[REDACTED]"));
    }

    #[test]
    fn evaluator_enforces_p95_loss_regression_tie_breaking_and_staleness() {
        let now = UNIX_EPOCH + Duration::from_secs(1_763_649_000);
        let candidates = vec![
            Candidate {
                relay_id: "in-01".into(),
                relay_region: "in".into(),
                relay_label: String::new(),
                profile_id: "p1".into(),
                policy_sha256: "a".repeat(64),
                comparable_target: "test-match".into(),
                traffic_scope: String::new(),
            },
            Candidate {
                relay_id: "sg-01".into(),
                relay_region: "sg".into(),
                relay_label: String::new(),
                profile_id: "p2".into(),
                policy_sha256: "b".repeat(64),
                comparable_target: "test-match".into(),
                traffic_scope: String::new(),
            },
        ];

        // 20 -> 13 fails 8ms absolute floor; loss/p95 regression blocks fast median; tie favors lower loss -> p95 -> median -> relay_id.
        let mut fast_with_p95_spike = vec![31u16; 20];
        fast_with_p95_spike[0] = 160;
        fast_with_p95_spike[1] = 160;
        let mut regressed_loss = vec![31u16; 20];
        regressed_loss[0] = 0;

        let measure = PairedMeasurement {
            comparable_target: "test-match".into(),
            measured_at: format_rfc3339_utc(now),
            window_ms: 5000,
            deadline_ms: 225,
            payload_bytes: 48,
            direct: PathSamples {
                rtt_ms: vec![74; 20],
            },
            relays: BTreeMap::from([
                (
                    "in-01".into(),
                    PathSamples {
                        rtt_ms: fast_with_p95_spike,
                    },
                ),
                (
                    "sg-01".into(),
                    PathSamples {
                        rtt_ms: regressed_loss,
                    },
                ),
            ]),
        };
        let eval = evaluate_advisory_route_at(now, &candidates, &measure).unwrap();
        assert_eq!(eval.verdict, AdvisoryVerdict::DirectBest);
        assert!(eval.comparisons["in-01"].p95_regressed);
        assert!(eval.comparisons["sg-01"].loss_regressed);

        // Relay < 15 replies gives InsufficientEvidence locally.
        let mut partial_relay = vec![40u16; 14];
        partial_relay.extend(vec![0; 6]);
        let measure_partial = PairedMeasurement {
            relays: BTreeMap::from([(
                "in-01".into(),
                PathSamples {
                    rtt_ms: partial_relay,
                },
            )]),
            ..measure.clone()
        };
        let eval = evaluate_advisory_route_at(now, &candidates, &measure_partial).unwrap();
        assert_eq!(eval.verdict, AdvisoryVerdict::InsufficientEvidence);

        // Stale timestamp (> 60s) and > deadline sample are rejected.
        let mut stale = measure.clone();
        stale.measured_at = format_rfc3339_utc(now - Duration::from_secs(65));
        assert!(evaluate_advisory_route_at(now, &candidates, &stale).is_err());

        let mut over_deadline = measure;
        over_deadline.direct.rtt_ms[0] = 226;
        assert!(evaluate_advisory_route_at(now, &candidates, &over_deadline).is_err());
    }

    #[test]
    fn udp_non_icmp_probe_transport_handles_replies_timeouts_and_cancellation() {
        let echo_sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        let echo_addr = echo_sock.local_addr().unwrap();
        let silent_sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        let silent_addr = silent_sock.local_addr().unwrap();

        let stop = Arc::new(AtomicBool::new(false));
        let stop_srv = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            let _ = echo_sock.set_read_timeout(Some(Duration::from_millis(50)));
            let mut buf = [0u8; 256];
            while !stop_srv.load(Ordering::Acquire) {
                if let Ok((n, peer)) = echo_sock.recv_from(&mut buf) {
                    let _ = echo_sock.send_to(&buf[..n], peer);
                }
            }
        });

        let mut transport = UdpProbeTransport::new(
            echo_addr,
            HashMap::from([("silent-01".into(), silent_addr)]),
        );
        let cancel = AtomicBool::new(false);
        let rtt = transport
            .probe_once(
                ProbePath::Direct { target: "cs2-sg" },
                0,
                48,
                Duration::from_millis(200),
                &cancel,
            )
            .unwrap();
        assert!(rtt.is_some_and(|ms| ms >= 1));

        let timeout = transport
            .probe_once(
                ProbePath::Relay {
                    relay_id: "silent-01",
                    target: "cs2-sg",
                },
                1,
                48,
                Duration::from_millis(40),
                &cancel,
            )
            .unwrap();
        assert_eq!(timeout, None);

        cancel.store(true, Ordering::Release);
        let cancelled = transport
            .probe_once(
                ProbePath::Direct { target: "cs2-sg" },
                2,
                48,
                Duration::from_millis(200),
                &cancel,
            )
            .unwrap_err();
        assert_eq!(cancelled, ProbeError::Cancelled);

        stop.store(true, Ordering::Release);
        handle.join().unwrap();
    }

    #[test]
    fn oauth_ignores_favicon_and_handles_access_denied_and_timeout() {
        // Ignore /favicon.ico then accept real callback.
        let listener = LoopbackOAuthListener::bind("/oauth/callback").unwrap();
        let port = listener.port();
        let state = listener.challenge().state.clone();
        let cancel = AtomicBool::new(false);
        thread::spawn(move || {
            let mut fav = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(
                fav,
                "GET /favicon.ico HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
            )
            .unwrap();
            let mut fav_resp = String::new();
            fav.read_to_string(&mut fav_resp).unwrap();
            assert!(fav_resp.starts_with("HTTP/1.1 404"));

            let mut cb = TcpStream::connect(("127.0.0.1", port)).unwrap();
            write!(
                cb,
                "GET /oauth/callback?error=access_denied&state={state} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n"
            )
            .unwrap();
        });
        let err = listener
            .wait_for_callback(Duration::from_secs(2), &cancel)
            .unwrap_err();
        assert_eq!(err, OAuthError::AccessDenied);

        // Timeout closes listener cleanly.
        let listener = LoopbackOAuthListener::bind("/oauth/callback").unwrap();
        let port = listener.port();
        let err = listener
            .wait_for_callback(Duration::from_millis(40), &cancel)
            .unwrap_err();
        assert_eq!(err, OAuthError::TimedOut);
        assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
    }

    #[test]
    fn desktop_access_requires_the_exchanged_account_and_device() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let token = format!("frt1_{}", "a".repeat(43));
        let authorization = format!("Authorization: Bearer {token}");
        let server = thread::spawn(move || {
            for (status, body) in [
                (
                    "200 OK",
                    r#"{"accountId":"account","email":"","deviceId":"desktop","maxDevices":3,"checkedAt":"2026-12-06T00:00:00Z","devices":[]}"#,
                ),
                (
                    "200 OK",
                    r#"{"accountId":"account","email":"","deviceId":"other","maxDevices":3,"checkedAt":"2026-12-06T00:00:00Z","devices":[]}"#,
                ),
                ("401 Unauthorized", r#"{"error":"DEVICE_AUTH_REQUIRED"}"#),
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut lines = BufReader::new(&mut stream).lines().map(Result::unwrap);
                assert_eq!(
                    lines.next().as_deref(),
                    Some("GET /platform/api/v1/auth/desktop/access/ HTTP/1.1"),
                );
                assert!(
                    lines
                        .take_while(|line| !line.is_empty())
                        .any(|line| line.eq_ignore_ascii_case(&authorization))
                );
                write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        let client = BackendClient::new(&origin, true).unwrap();
        let token = DeviceCredential::new(token).unwrap();
        let verified = client
            .read_desktop_access(&token, "account", "desktop")
            .unwrap();
        assert_eq!(verified.device_id, "desktop");
        for expected in [ApiErrorCode::UnexpectedResponse, ApiErrorCode::AuthRequired] {
            let result = client.read_desktop_access(&token, "account", "desktop");
            assert!(matches!(result, Err(error) if error.code == expected));
        }
        server.join().unwrap();
    }

    #[test]
    fn backend_bearer_auth_and_error_mappings() {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", socket.local_addr().unwrap());
        let session_uuid = "dc8f97c6-e890-4af1-9e7e-9f37d03d2c0b";
        thread::spawn(move || {
            for idx in 0..4 {
                let (mut stream, _) = socket.accept().unwrap();
                let mut reader = BufReader::new(&mut stream);
                let mut headers = Vec::new();
                let mut content_len = 0usize;
                let mut line = String::new();
                while reader.read_line(&mut line).unwrap() > 0 {
                    if line == "\r\n" {
                        break;
                    }
                    if let Some(rest) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        content_len = rest.trim().parse().unwrap_or(0);
                    }
                    headers.push(line.trim_end().to_owned());
                    line.clear();
                }
                if content_len > 0 {
                    let mut raw_body = vec![0u8; content_len];
                    reader.read_exact(&mut raw_body).unwrap();
                }
                match idx {
                    0 => {
                        assert!(headers.iter().any(|h| {
                            h.eq_ignore_ascii_case("authorization: Bearer bearer-abc-123")
                        }));
                        let body = r#"{"id":42,"email":"p@example.com","accessUntil":null}"#;
                        write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                    }
                    1 => {
                        let body = r#"{"error":"DEVICE_LIMIT"}"#;
                        write!(stream, "HTTP/1.1 409 Conflict\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                    }
                    2 => {
                        let body = r#"{"error":"SESSION_NOT_FOUND"}"#;
                        write!(stream, "HTTP/1.1 404 Not Found\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                    }
                    _ => {
                        let body = r#"{"error":"ACCESS_EXHAUSTED"}"#;
                        write!(stream, "HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                    }
                }
            }
        });

        let client = BackendClient::new(&origin, true).unwrap();
        let bearer = AccountAuth::Bearer(SecretToken::new("bearer-abc-123").unwrap());
        let acc = client.account_access(&bearer).unwrap();
        assert_eq!(acc.id.as_string(), "42");

        let peer_key = base64_encode(&[9u8; 32]);
        let dev_err = client
            .enroll_device(
                &bearer,
                &DeviceEnrollRequest {
                    platform: "windows".into(),
                    peer_key,
                    rotate: false,
                },
            )
            .unwrap_err();
        assert_eq!(dev_err.code, ApiErrorCode::DeviceLimit);
        assert_eq!(dev_err.code.as_w08_code(), "DEVICE_LIMIT");

        let cred = DeviceCredential::new(format!("frt1_{}", "b".repeat(43))).unwrap();
        let not_found = client
            .analytics_session(&cred, session_uuid, 7, "UTC")
            .unwrap_err();
        assert_eq!(not_found.code, ApiErrorCode::SessionNotFound);

        let exhausted = client
            .start_session(
                &cred,
                &SessionStartRequest {
                    request_id: generate_request_id().unwrap(),
                    game_id: "valorant".into(),
                    game_region: "in".into(),
                    relay_id: "in-blr-01".into(),
                },
            )
            .unwrap_err();
        assert_eq!(exhausted.code, ApiErrorCode::AccessExhausted);
        assert_eq!(exhausted.code.as_w08_code(), "ACCESS_EXHAUSTED");
    }
}
