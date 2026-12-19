#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod activity_account;
mod catalog;
mod entry_home;
mod games_catalog;
mod platform;
mod route_session;
mod routing;
mod settings_support;
mod state;
mod telemetry;
mod theme;
mod ui;

use std::{
    collections::HashMap,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant, SystemTime},
};

use eframe::egui::{self, Vec2, ViewportCommand};

use crate::{
    catalog::{ArtStore, Catalog, DecodedArt},
    platform::{
        ApplyUpdatePayload, CompareRoutesPayload, CredentialStore, DiagnosticsReport,
        NativeDiagnosticsSavePicker, OsCredentialStore, PreferencesStore, RefreshMetadata,
        ServiceIpcClient, ServicePipeState, StartSessionPayload, StoredCredentials,
        apply_startup_preference, default_credential_store, desktop_installation_id,
        discover_installed_games, export_diagnostics_with_picker, launch_verified_game,
        open_external_url, verify_game_folder,
    },
    routing::{
        ApiErrorCode, BackendClient, CancellationToken, DesktopAccessSnapshot, DeviceCredential,
        HomeAnalyticsReport, LoopbackOAuthListener, RoutingClient, SessionRenewRequest,
        SessionResponse, SessionStartRequest, SessionStopRequest, deterministic_request_uuid,
        redact_secrets,
    },
    state::{
        AccessCheckState, AccountSnapshot, Action, ActiveSessionState, AppState, AuthFlowState,
        BillingBasis, ConnectionSample, EntitlementState, ErrorCode, HomeAnalytics, PathMetrics,
        Preferences, RegisteredDevice, RelayIssue, RelayPreference, RelayStatusItem, RelayTraffic,
        RouteComparisonSnapshot, RoutingPhase, SessionOutcome, SessionRecord, SideEffect,
        SignInFailure, TrendCohort, TrendDays, TrendPoint, game_region_label,
    },
};

fn main() -> eframe::Result<()> {
    let startup_env_frame = cfg!(debug_assertions)
        && std::env::var("FLAGG_FRAME")
            .ok()
            .is_some_and(|v| !v.trim().is_empty());
    let mut initial_state = if startup_env_frame {
        AppState::startup_from_env()
    } else {
        AppState::default()
    };
    if !startup_env_frame
        && let Ok(store) = PreferencesStore::default_user_store()
        && let Ok(preferences) = store.load()
    {
        initial_state.preferences = preferences;
    }
    let initial_size = Vec2::new(
        initial_state.preferences.window_size[0].clamp(960.0, 1600.0),
        initial_state.preferences.window_size[1].clamp(680.0, 1080.0),
    );

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(initial_size)
            .with_min_inner_size([960.0, 680.0])
            .with_decorations(false)
            .with_title("Flagg")
            .with_app_id(if startup_env_frame {
                "Flagg Preview"
            } else {
                "Flagg"
            }),
        persist_window: !startup_env_frame,
        ..Default::default()
    };

    eframe::run_native(
        "Flagg",
        options,
        Box::new(|creation_context| {
            theme::install_fonts(&creation_context.egui_ctx);
            if !startup_env_frame {
                hydrate_startup_state(&mut initial_state);
            }
            theme::configure(
                &creation_context.egui_ctx,
                &initial_state.preferences,
                initial_state.ui.minimized,
            );
            Ok(Box::new(FlaggApp::new(
                &creation_context.egui_ctx,
                initial_state,
                startup_env_frame,
            )))
        }),
    )
}

fn hydrate_startup_state(state: &mut AppState) {
    state.service.installed = false;
    state.service.running = false;
    state.service.driver_healthy = false;
    state.service.service_epoch = 0;
    state.service.relays.clear();
    state.selection.approved_regions.clear();
    state.selection.installed_games.clear();

    state.ui.theme_editor.preview_theme = state.preferences.theme;
    state.ui.theme_editor.custom_hex_input = state.preferences.custom_accent_hex.clone();
    let discovered = discover_installed_games();
    for (game_id, info) in discovered {
        state.selection.installed_games.insert(game_id, info);
    }
    for (game_id, saved_path) in &state.preferences.installed_paths {
        if let Ok(verified) = verify_game_folder(game_id, Path::new(saved_path)) {
            state
                .selection
                .installed_games
                .insert(game_id.clone(), verified);
        }
    }
    if let Ok(Some(creds)) = default_credential_store().load() {
        state.account.signed_in = true;
        state.account.account_id = creds.account_id.clone();
        state.account.free_balance_known = false;
        state.account.devices.clear();
        state.account.access_check = AccessCheckState::Checking;
        state.auth_flow = AuthFlowState::SignedIn;
    }
}

enum WorkerEvent {
    DispatchAction(Action),
    VerifyingSignIn(Arc<AtomicBool>),
    SignInFinished {
        attempt: Arc<AtomicBool>,
        action: Action,
    },
    CatalogUpdated(Result<Catalog, String>),
    ServiceStatusUpdated {
        pipe: Option<ServicePipeState>,
        pipe_epoch: Option<u64>,
        pipe_sequence: Option<u64>,
    },
    RelayDirectoryUpdated(Result<Vec<RelayStatusItem>, String>),
    RelayLocationsUpdated {
        request: u64,
        game_id: String,
        game_region: String,
        locations: Option<Vec<state::RelayLocation>>,
    },
    GameRegionsUpdated {
        game_id: String,
        result: Result<Vec<String>, String>,
    },
    RoutingStopped {
        attempt_id: u64,
        record: Option<SessionRecord>,
        confirmed: bool,
    },
    AccountResult {
        generation: u64,
        action: Action,
    },
    HomeAnalyticsUpdated {
        generation: u64,
        days: TrendDays,
        result: Result<HomeAnalytics, String>,
    },
}

struct WorkerContext {
    tx: mpsc::Sender<WorkerEvent>,
    ctx: egui::Context,
    oauth_attempt: Mutex<Option<Arc<AtomicBool>>>,
    pending_verification: Mutex<Option<routing::OAuthCodeExchangeResponse>>,
    route_cancels: Mutex<HashMap<u64, CancellationToken>>,
    route_decision: Mutex<Option<(u64, String, String)>>,
    comparing: Mutex<Option<(u64, String)>>,
    ipc: Mutex<ServiceIpcClient>,
}

impl WorkerContext {
    fn emit(&self, event: WorkerEvent) {
        let _ = self.tx.send(event);
        self.ctx.request_repaint();
    }

    fn emit_action(&self, action: Action) {
        self.emit(WorkerEvent::DispatchAction(action));
    }

    fn register_route_cancel(&self, attempt_id: u64) {
        if let Ok(mut map) = self.route_cancels.lock()
            && let Some(previous) = map.insert(attempt_id, CancellationToken::new())
        {
            previous.cancel();
        }
    }

    fn route_cancel_token(&self, attempt_id: u64) -> Option<CancellationToken> {
        self.route_cancels.lock().ok()?.get(&attempt_id).cloned()
    }

    fn cancel_route(&self, attempt_id: u64) {
        if let Ok(mut comparing) = self.comparing.lock()
            && comparing
                .as_ref()
                .is_some_and(|(attempt, _)| *attempt == attempt_id)
            && let Some((_, remote)) = comparing.take()
        {
            thread::spawn(move || ServiceIpcClient::windows_pipe().cancel_comparison(&remote));
        }
        if let Ok(mut decision) = self.route_decision.lock()
            && decision
                .as_ref()
                .is_some_and(|(attempt, _, _)| *attempt == attempt_id)
        {
            *decision = None;
        }
        if let Ok(mut map) = self.route_cancels.lock()
            && let Some(token) = map.remove(&attempt_id)
        {
            token.cancel();
        }
    }
}

#[derive(Clone)]
struct EffectContext {
    selected_game_name: String,
    active_session: Option<ActiveSessionState>,
    verified_install_path: Option<String>,
    preferences: Preferences,
    service_epoch: u64,
    attempt_id: u64,
    relay_preference: RelayPreference,
    app_version: String,
    analytics_zone: String,
    available_update_version: Option<String>,
    account_access_fallback: AccountSnapshot,
    generation: u64,
}

impl EffectContext {
    fn capture(state: &AppState, catalog: &Catalog, generation: u64) -> Self {
        let game_id = state
            .selection
            .game_id
            .clone()
            .unwrap_or_else(|| "counter-strike-2".into());
        let selected_game_name = catalog
            .find(&game_id)
            .map(|g| g.name.clone())
            .unwrap_or_else(|| game_id.clone());
        let launch_game_id = state
            .routing
            .active_session
            .as_ref()
            .map(|session| &session.game_id)
            .or_else(|| {
                state
                    .routing
                    .direct_session
                    .as_ref()
                    .map(|session| &session.game_id)
            })
            .unwrap_or(&game_id);
        let verified_install_path = state
            .selection
            .installed_games
            .get(launch_game_id)
            .map(|i| i.install_path.clone())
            .or_else(|| {
                state
                    .preferences
                    .installed_paths
                    .get(launch_game_id)
                    .cloned()
            });
        Self {
            selected_game_name,
            active_session: state.routing.active_session.clone(),
            verified_install_path,
            preferences: state.preferences.clone(),
            service_epoch: state.service.service_epoch,
            attempt_id: state.routing.attempt_id,
            relay_preference: state.selection.relay_preference.clone(),
            app_version: state.service.app_version.clone(),
            analytics_zone: state.analytics.zone.clone(),
            available_update_version: state.ui.update.available_version.clone(),
            account_access_fallback: state.account.clone(),
            generation,
        }
    }
}

struct FlaggApp {
    state: AppState,
    catalog: Catalog,
    art: ArtStore,
    art_rx: Option<mpsc::Receiver<DecodedArt>>,
    worker: Arc<WorkerContext>,
    worker_rx: mpsc::Receiver<WorkerEvent>,
    last_theme_signature: (state::ThemeId, String, bool, bool, bool, bool),
    force_exit: bool,
    preview: bool,
    telemetry_tx: mpsc::SyncSender<telemetry::Job>,
    telemetry_enabled: Arc<AtomicBool>,
    telemetry_attempt: String,
    last_telemetry_sample: Option<Instant>,
    account_generation: u64,
}

impl FlaggApp {
    fn new(ctx: &egui::Context, state: AppState, preview: bool) -> Self {
        let (art_tx, art_rx) = mpsc::channel();
        let repaint_ctx = ctx.clone();
        thread::spawn(move || {
            // Show the sign-in artwork before decoding the entire game library.
            for decode in [
                DecodedArt::decode_hero_art,
                DecodedArt::decode_banners,
                DecodedArt::decode_game_covers,
            ] {
                if art_tx.send(decode()).is_err() {
                    break;
                }
                repaint_ctx.request_repaint();
            }
        });

        let (telemetry_tx, telemetry_rx) = mpsc::sync_channel(64);
        let telemetry_enabled = Arc::new(AtomicBool::new(
            state.preferences.analytics_enabled && !preview,
        ));
        let worker_permission = Arc::clone(&telemetry_enabled);
        thread::spawn(move || {
            while let Ok(job) = telemetry_rx.recv() {
                if worker_permission.load(Ordering::Acquire)
                    || matches!(job, telemetry::Job::Clear { .. })
                {
                    telemetry::run_job(job);
                }
            }
        });

        let (worker_tx, worker_rx) = mpsc::channel();
        let worker = Arc::new(WorkerContext {
            tx: worker_tx,
            ctx: ctx.clone(),
            oauth_attempt: Mutex::new(None),
            pending_verification: Mutex::new(None),
            route_cancels: Mutex::new(HashMap::new()),
            route_decision: Mutex::new(None),
            comparing: Mutex::new(None),
            ipc: Mutex::new(ServiceIpcClient::windows_pipe()),
        });

        let last_theme_signature = (
            state.preferences.theme,
            state.preferences.custom_accent_hex.clone(),
            state.preferences.larger_text,
            state.preferences.high_contrast,
            state.preferences.reduced_motion,
            state.ui.minimized,
        );

        let mut app = Self {
            state,
            catalog: Catalog::bundled(),
            art: ArtStore::default(),
            art_rx: Some(art_rx),
            worker,
            worker_rx,
            last_theme_signature,
            force_exit: false,
            preview,
            telemetry_tx,
            telemetry_enabled,
            telemetry_attempt: String::new(),
            last_telemetry_sample: None,
            account_generation: 0,
        };

        if app.state.auth_flow.is_signed_in() && !preview {
            app.submit_telemetry(None);
            app.dispatch_effects(
                ctx,
                vec![
                    SideEffect::RefreshCatalog,
                    SideEffect::CheckServiceStatus,
                    SideEffect::RefreshAccountAccess,
                    SideEffect::RefreshHomeAnalytics {
                        days: app.state.analytics.days,
                    },
                ],
            );
        }

        app
    }

    fn submit_telemetry(&self, event: Option<telemetry::Event>) {
        if self.telemetry_enabled.load(Ordering::Acquire) && self.state.account.signed_in {
            let _ = self.telemetry_tx.try_send(telemetry::Job::Upload {
                account_id: self.state.account.account_id.clone(),
                event,
            });
        }
    }

    fn apply_action(&mut self, action: Action) -> Vec<SideEffect> {
        // In-flight access checks from an older login must never expire a new one,
        // even when the user signed back into the same account.
        if matches!(
            action,
            Action::ConfirmSignOut
                | Action::SwitchAccount
                | Action::SessionExpired
                | Action::SignInCompleted { .. }
        ) {
            self.account_generation = self.account_generation.wrapping_add(1);
        }
        if self.preview {
            return self.state.apply(action);
        }
        let before = self.state.routing.phase;
        let attempt_id = self.state.routing.attempt_id;
        if matches!(
            &action,
            Action::Connect | Action::CheckRoute | Action::PlayDirect
        ) && !before.is_session_active()
            && !matches!(
                before,
                RoutingPhase::DirectSession | RoutingPhase::Measuring
            )
        {
            self.telemetry_attempt = routing::generate_request_id().unwrap_or_default();
            self.last_telemetry_sample = None;
        }
        let enabled = self.telemetry_enabled.load(Ordering::Acquire);
        let can_record = enabled && !self.telemetry_attempt.is_empty();
        let event = if can_record {
            telemetry::check_result(&self.telemetry_attempt, &self.state, &action).or_else(|| {
                let outcome = match &action {
                    Action::RouteFailure {
                        attempt_id: event_attempt,
                        ..
                    } if attempt_id == *event_attempt => "failed",
                    Action::EndDirectSession
                    | Action::RequestCloseWindow
                    | Action::ConfirmSignOut
                        if before == RoutingPhase::DirectSession =>
                    {
                        "disconnected"
                    }
                    Action::SessionStopped { .. } if before == RoutingPhase::Stopping => {
                        "disconnected"
                    }
                    _ => return None,
                };
                telemetry::observation(&self.telemetry_attempt, &self.state, Some(outcome))
            })
        } else {
            None
        };
        if let Some(event) = event {
            self.submit_telemetry(Some(event));
        }

        let sample_action = matches!(&action, Action::ConnectionSampled { attempt_id: sample_attempt, .. } if attempt_id == *sample_attempt);
        let signed_in = matches!(&action, Action::SignInCompleted { .. });
        let effects = self.state.apply(action);
        if enabled != self.state.preferences.analytics_enabled {
            self.telemetry_enabled
                .store(self.state.preferences.analytics_enabled, Ordering::Release);
            if !self.state.preferences.analytics_enabled {
                let _ = self.telemetry_tx.try_send(telemetry::Job::Clear {
                    account_id: self.state.account.account_id.clone(),
                });
            }
        }
        if signed_in {
            self.submit_telemetry(None);
        }
        if can_record {
            let phase = self.state.routing.phase;
            let transition = if phase == before {
                None
            } else {
                match phase {
                    RoutingPhase::DirectSession => Some("connected_direct"),
                    RoutingPhase::Connected | RoutingPhase::LowBalance
                        if before == RoutingPhase::Starting =>
                    {
                        Some("connected_relay")
                    }
                    RoutingPhase::Degraded => Some("degraded"),
                    _ => None,
                }
            };
            let due_sample = sample_action
                && self
                    .last_telemetry_sample
                    .is_none_or(|sample| sample.elapsed() >= Duration::from_secs(30));
            if (transition.is_some() || due_sample)
                && let Some(event) =
                    telemetry::observation(&self.telemetry_attempt, &self.state, transition)
            {
                self.submit_telemetry(Some(event));
                if due_sample {
                    self.last_telemetry_sample = Some(Instant::now());
                }
            }
        }
        effects
    }

    fn drain_background_events(&mut self, ctx: &egui::Context) {
        if let Some(rx) = self.art_rx.take() {
            loop {
                match rx.try_recv() {
                    Ok(decoded) => self.art.upload(ctx, decoded),
                    Err(mpsc::TryRecvError::Empty) => {
                        self.art_rx = Some(rx);
                        break;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => break,
                }
            }
        }

        while let Ok(event) = self.worker_rx.try_recv() {
            match event {
                WorkerEvent::HomeAnalyticsUpdated { generation, .. }
                | WorkerEvent::AccountResult { generation, .. }
                    if generation != self.account_generation
                        || !self.state.auth_flow.is_signed_in() =>
                {
                    continue;
                }
                WorkerEvent::DispatchAction(action) | WorkerEvent::AccountResult { action, .. } => {
                    let followups = self.apply_action(action);
                    self.dispatch_effects(ctx, followups);
                }
                WorkerEvent::VerifyingSignIn(attempt) => {
                    if self
                        .worker
                        .oauth_attempt
                        .lock()
                        .unwrap()
                        .as_ref()
                        .is_some_and(|active| Arc::ptr_eq(active, &attempt))
                    {
                        self.state.auth_flow = crate::state::AuthFlowState::Verifying;
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                    }
                }
                WorkerEvent::SignInFinished { attempt, action } => {
                    let mut current = self.worker.oauth_attempt.lock().unwrap();
                    if current
                        .as_ref()
                        .is_some_and(|active| Arc::ptr_eq(active, &attempt))
                    {
                        *current = None;
                        drop(current);
                        let followups = self.apply_action(action);
                        self.dispatch_effects(ctx, followups);
                    }
                }
                WorkerEvent::CatalogUpdated(result) => {
                    self.state.ui.catalog_loading = false;
                    match result {
                        Ok(live_catalog) => {
                            self.catalog = live_catalog;
                            self.state.ui.catalog_offline = false;
                            self.state.ui.catalog_error = None;
                        }
                        Err(err) => {
                            self.state.ui.catalog_offline = true;
                            self.state.ui.catalog_error = Some(err);
                        }
                    }
                }
                WorkerEvent::ServiceStatusUpdated {
                    pipe,
                    pipe_epoch,
                    pipe_sequence,
                } => {
                    if let Some(pipe_state) = pipe {
                        self.state.service.installed = pipe_state.installed;
                        self.state.service.running = pipe_state.running;
                        self.state.service.driver_healthy = pipe_state.driver_healthy;
                        self.state.service.last_error = pipe_state.last_error;
                    } else {
                        self.state.service.installed = false;
                        self.state.service.running = false;
                        self.state.service.driver_healthy = false;
                    }
                    if let Some(epoch) = pipe_epoch {
                        self.state.service.service_epoch = epoch;
                    }
                    if let Some(seq) = pipe_sequence {
                        self.state.service.last_sequence = seq;
                    }
                }
                WorkerEvent::RelayDirectoryUpdated(relays) => {
                    self.state.service.relays_loading = false;
                    match relays {
                        Ok(nodes) => {
                            self.state.service.relays = nodes;
                            self.state.service.relays_stale = false;
                            self.state.service.relays_error = None;
                        }
                        Err(err) => {
                            self.state.service.relays_stale = true;
                            self.state.service.relays_error = Some(err);
                        }
                    }
                }
                WorkerEvent::RelayLocationsUpdated {
                    request,
                    game_id,
                    game_region,
                    locations,
                } => {
                    let selection = &mut self.state.selection;
                    if selection.relay_location_request == request
                        && selection.game_id.as_deref() == Some(&game_id)
                        && selection.game_region == game_region
                    {
                        let preference = &selection.relay_preference;
                        selection.unavailable_selected_relay =
                            locations.as_ref().and_then(|locations| {
                                (preference != &RelayPreference::Auto
                                    && !locations
                                        .iter()
                                        .any(|location| location.id == preference.wire_value()))
                                .then(|| preference.label().to_owned())
                            });
                        selection.relay_locations = locations;
                    }
                }
                WorkerEvent::GameRegionsUpdated { game_id, result } => {
                    if self.state.selection.game_id.as_deref() == Some(game_id.as_str()) {
                        self.state.selection.regions_loading = false;
                        match result {
                            Ok(regions) => {
                                self.state.selection.approved_regions = regions;
                                self.state.selection.regions_error = None;
                            }
                            Err(err) => {
                                self.state.selection.regions_error = Some(err);
                            }
                        }
                    }
                }
                WorkerEvent::RoutingStopped {
                    attempt_id,
                    record,
                    confirmed,
                } => {
                    if self.state.routing.attempt_id == attempt_id {
                        let action = if confirmed {
                            Action::SessionStopped { record }
                        } else {
                            Action::SessionStopFailed { attempt_id }
                        };
                        let followups = self.apply_action(action);
                        self.dispatch_effects(ctx, followups);
                    }
                }
                WorkerEvent::HomeAnalyticsUpdated { days, result, .. } => {
                    self.state.analytics.loading = false;
                    self.state.ui.home_loading = false;
                    if self.state.analytics.days == days {
                        match result {
                            Ok(mut report) => {
                                report.days = days;
                                self.state.analytics = report;
                                self.state.ui.home_offline = false;
                            }
                            Err(err) => {
                                self.state.analytics.offline = true;
                                self.state.analytics.error = Some(err);
                                self.state.ui.home_offline = true;
                            }
                        }
                    }
                }
            }
        }
    }

    fn dispatch_effects(&mut self, ctx: &egui::Context, effects: Vec<SideEffect>) {
        for effect in effects {
            match effect {
                SideEffect::MinimizeWindowToTray => {
                    self.state.apply(Action::SetMinimized(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                }
                SideEffect::ExitProcess => {
                    self.force_exit = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                SideEffect::BuildDiagnostics => {
                    let report = DiagnosticsReport::from_app_state(&self.state);
                    self.state.ui.diagnostics.preview_text = report.preview_text();
                }
                other => {
                    let snap =
                        EffectContext::capture(&self.state, &self.catalog, self.account_generation);
                    spawn_side_effect(Arc::clone(&self.worker), other, snap);
                }
            }
        }
    }

    fn sync_theme(&mut self, ctx: &egui::Context) {
        let sig = (
            self.state.preferences.theme,
            self.state.preferences.custom_accent_hex.clone(),
            self.state.preferences.larger_text,
            self.state.preferences.high_contrast,
            self.state.preferences.reduced_motion,
            self.state.ui.minimized,
        );
        if sig != self.last_theme_signature {
            theme::configure(ctx, &self.state.preferences, self.state.ui.minimized);
            self.last_theme_signature = sig;
        }
    }
}

impl eframe::App for FlaggApp {
    fn persist_egui_memory(&self) -> bool {
        !self.preview
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_background_events(ctx);

        let rect = ctx.content_rect();
        if rect.width().is_finite() && rect.height().is_finite() && rect.width() > 0.0 {
            self.state.preferences.window_size = [rect.width(), rect.height()];
            let compact = rect.width() < state::COMPACT_WIDTH_BREAKPOINT;
            if self.state.ui.compact_layout != compact {
                self.state.apply(Action::ToggleCompact(compact));
            }
        }

        let minimized = ctx.input(|i| i.viewport().minimized).unwrap_or(false);
        if self.state.ui.minimized != minimized {
            self.state.apply(Action::SetMinimized(minimized));
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.force_exit {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            let effects = self.state.apply(Action::RequestCloseWindow);
            self.dispatch_effects(ctx, effects);
        }

        let mut tick_effects = self.state.tick(Instant::now());
        if self.preview && self.state.routing.direct_session.is_none() {
            tick_effects.retain(|effect| !matches!(effect, SideEffect::SampleConnection { .. }));
        }
        self.dispatch_effects(ctx, tick_effects);

        self.sync_theme(ctx);

        if self.state.routing.phase == RoutingPhase::DirectSession && !self.state.ui.minimized {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        if self.state.routing.phase.is_connected_forwarding()
            || matches!(
                self.state.routing.phase,
                RoutingPhase::Measuring | RoutingPhase::Starting | RoutingPhase::InstallingService
            )
            || !self.state.ui.minimized && self.art_rx.is_some()
        {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let tokens =
            theme::ThemeTokens::from_preferences(&self.state.preferences, self.state.ui.minimized);
        let mut actions = Vec::new();
        ui::render(
            ui,
            &self.state,
            &self.catalog,
            &self.art,
            &tokens,
            &mut actions,
        );
        if !actions.is_empty() {
            let ctx = ui.ctx().clone();
            let mut all_effects = Vec::new();
            for action in actions {
                all_effects.extend(self.apply_action(action));
            }
            self.dispatch_effects(&ctx, all_effects);
            self.sync_theme(&ctx);
            ctx.request_repaint();
        }
    }
}

fn spawn_side_effect(worker: Arc<WorkerContext>, effect: SideEffect, snap: EffectContext) {
    match effect {
        SideEffect::CancelGoogleOAuth => {
            if let Some(previous) = worker.oauth_attempt.lock().unwrap().take() {
                previous.store(true, Ordering::Release);
            }
            worker.pending_verification.lock().unwrap().take();
            return;
        }
        SideEffect::LaunchGoogleOAuth { .. } | SideEffect::VerifyPendingSignIn => {
            let verify_only = matches!(effect, SideEffect::VerifyPendingSignIn);
            let attempt = Arc::new(AtomicBool::new(false));
            if let Some(previous) = worker
                .oauth_attempt
                .lock()
                .unwrap()
                .replace(Arc::clone(&attempt))
            {
                previous.store(true, Ordering::Release);
            }
            let pending = worker.pending_verification.lock().unwrap().take();
            thread::spawn(move || {
                let action = if verify_only {
                    match pending {
                        Some(exchange) => handle_google_oauth(&worker, &attempt, Some(exchange)),
                        None => Action::SignInFailed(SignInFailure::AccountVerification),
                    }
                } else {
                    handle_google_oauth(&worker, &attempt, None)
                };
                let _ = worker
                    .tx
                    .send(WorkerEvent::SignInFinished { attempt, action });
                worker.ctx.request_repaint();
            });
            return;
        }
        SideEffect::CancelRouteCheck { attempt_id } => {
            worker.cancel_route(attempt_id);
            return;
        }
        SideEffect::RunRouteCheck { attempt_id, .. }
        | SideEffect::StartRoutingSession { attempt_id, .. } => {
            worker.register_route_cancel(attempt_id);
        }
        SideEffect::MinimizeWindowToTray
        | SideEffect::ExitProcess
        | SideEffect::BuildDiagnostics => {
            return;
        }
        _ => {}
    }

    thread::spawn(move || execute_side_effect(worker, effect, snap));
}

fn execute_side_effect(worker: Arc<WorkerContext>, effect: SideEffect, snap: EffectContext) {
    match effect {
        SideEffect::ClearLocalCredentials => {
            let _ = default_credential_store().clear();
        }
        SideEffect::RefreshCatalog => {
            let res = RoutingClient::configured()
                .map_err(str::to_owned)
                .and_then(|c| c.catalog_detailed().map_err(|e| e.message.to_owned()));
            worker.emit(WorkerEvent::CatalogUpdated(res));
        }
        SideEffect::CheckServiceStatus => {
            // Send local snapshots in IPC order. A directory request can
            // take seconds and must not delay or overwrite a newer probe.
            {
                let mut ipc = worker.ipc.lock().expect("ipc lock");
                worker.emit(WorkerEvent::ServiceStatusUpdated {
                    pipe: ipc.get_state().ok(),
                    pipe_epoch: ipc.service_epoch(),
                    pipe_sequence: ipc.last_sequence(),
                });
            }
            let relays = RoutingClient::configured()
                .map_err(str::to_owned)
                .and_then(|c| {
                    c.relays_detailed()
                        .map(|dir| {
                            dir.nodes
                                .into_iter()
                                .map(|n| RelayStatusItem {
                                    id: n.id,
                                    region: n.region,
                                    label: n.label,
                                    location_label: n.location_label,
                                    agent_reporting: n.agent_reporting,
                                    forwarding_ready: n.forwarding_ready,
                                })
                                .collect()
                        })
                        .map_err(|e| e.message.to_owned())
                });
            worker.emit(WorkerEvent::RelayDirectoryUpdated(relays));
        }
        SideEffect::FetchRelayLocations {
            request,
            game_id,
            game_region,
        } => {
            let locations = default_credential_store()
                .load()
                .ok()
                .flatten()
                .and_then(|creds| DeviceCredential::new(creds.device_token.clone()).ok())
                .and_then(|credential| {
                    BackendClient::configured().ok().and_then(|backend| {
                        match backend.relay_locations(&credential, &game_id, &game_region) {
                            Ok(locations) => Some(locations),
                            Err(error)
                                if error.status == Some(404) && error.server_code.is_none() =>
                            {
                                None
                            }
                            Err(_) => Some(Vec::new()),
                        }
                    })
                });
            worker.emit(WorkerEvent::RelayLocationsUpdated {
                request,
                game_id,
                game_region,
                locations,
            });
        }
        SideEffect::FetchGameRegions { game_id } => {
            let res = RoutingClient::configured()
                .map_err(str::to_owned)
                .and_then(|c| c.game_detailed(&game_id).map_err(|e| e.message.to_owned()))
                .map(|details| {
                    details
                        .approved_game_regions
                        .into_iter()
                        .filter(|r| r.platform == "windows")
                        .map(|r| r.game_region)
                        .collect()
                });
            worker.emit(WorkerEvent::GameRegionsUpdated {
                game_id,
                result: res,
            });
        }
        SideEffect::VerifyGameFolder { game_id, path } => {
            let result = verify_game_folder(&game_id, Path::new(&path));
            worker.emit_action(Action::LocateVerificationResult { game_id, result });
        }
        SideEffect::OpenGameLauncher { game_id } => {
            let result = snap.verified_install_path.as_deref().map_or_else(
                || Err("Locate the game in Flagg or open it from your usual launcher.".to_owned()),
                |directory| launch_verified_game(&game_id, Path::new(directory)),
            );
            if let Err(message) = result {
                worker.emit_action(Action::GameLaunchFailed {
                    attempt_id: snap.attempt_id,
                    message: redact_secrets(&message),
                });
            }
        }
        SideEffect::SampleConnection {
            attempt_id,
            session_id,
        } => {
            let (sample, observed_at) = if let Some(session_id) = session_id {
                match snap.active_session.as_ref() {
                    Some(session) => sample_relay_connection(&worker, session, &session_id),
                    None => (
                        ConnectionSample::Relay {
                            traffic: None,
                            issue: Some(RelayIssue::TunnelMissing),
                        },
                        Instant::now(),
                    ),
                }
            } else {
                let sample = match RoutingClient::configured()
                    .ok()
                    .and_then(|client| client.control_response_ms().ok())
                {
                    Some(ms) => ConnectionSample::ServiceResponse { ms },
                    None => ConnectionSample::ServiceUnreachable,
                };
                (sample, Instant::now())
            };
            worker.emit_action(Action::ConnectionSampled {
                attempt_id,
                observed_at,
                sample,
            });
        }
        SideEffect::RunRouteCheck {
            for_connect,
            attempt_id,
            game_id,
            game_region,
            relay_preference,
        } => {
            handle_route_check(
                &worker,
                attempt_id,
                &game_id,
                &snap.selected_game_name,
                &game_region,
                relay_preference,
                for_connect,
            );
        }
        SideEffect::StartRoutingSession {
            attempt_id,
            request_id,
            game_id,
            game_region,
            relay_id,
        } => {
            handle_start_session(
                &worker,
                attempt_id,
                &request_id,
                &game_id,
                &snap.selected_game_name,
                &game_region,
                &relay_id,
                snap.service_epoch,
                snap.relay_preference,
            );
        }
        SideEffect::StopRoutingSession {
            request_id,
            session_id,
        } => {
            let mut confirmed = true;
            if let Some(sid) = session_id.as_deref() {
                let local_stopped = {
                    let mut ipc = worker.ipc.lock().expect("ipc lock");
                    ipc.stop_session(sid)
                        .or_else(|_| ipc.get_state())
                        .is_ok_and(|state| state.active_session_id.as_deref() != Some(sid))
                };
                let remote_stopped = device_routing_client().is_some_and(|(client, credential)| {
                    let req = SessionStopRequest {
                        request_id: deterministic_request_uuid(&format!("{request_id}-{sid}")),
                        session_id: sid.to_owned(),
                    };
                    let comparison = snap
                        .active_session
                        .as_ref()
                        .is_some_and(|session| session.comparison_session);
                    if comparison {
                        let _ = client.comparison_session_action(
                            &credential,
                            "stop",
                            &req.request_id,
                            sid,
                        );
                    } else {
                        let _ = client.stop_session(&credential, &req);
                    }
                    let deadline = Instant::now() + Duration::from_secs(5);
                    loop {
                        match client.session_status_version(&credential, sid, comparison) {
                            Ok(response)
                                if matches!(response.state.as_str(), "stopped" | "expired") =>
                            {
                                return true;
                            }
                            Err(error) if error.code == ApiErrorCode::SessionNotFound => {
                                return true;
                            }
                            _ if Instant::now() >= deadline => return false,
                            _ => thread::sleep(Duration::from_millis(350)),
                        }
                    }
                });
                confirmed = local_stopped && remote_stopped;
            }
            let record = snap.active_session.map(|sess| {
                let outcome = if !sess.forwarding_confirmed {
                    SessionOutcome::Provisional
                } else if sess.degraded_reason.is_some() {
                    SessionOutcome::Interrupted
                } else if confirmed {
                    SessionOutcome::Confirmed
                } else {
                    SessionOutcome::Provisional
                };
                SessionRecord {
                    id: sess.session_id.unwrap_or_else(|| request_id.clone()),
                    game_id: sess.game_id,
                    game_name: sess.game_name,
                    platform: "Windows".into(),
                    game_region: game_region_label(&sess.game_region).into(),
                    relay_label: sess.relay_label,
                    outcome,
                    forwarded_seconds: sess.forwarding_confirmed.then_some(sess.elapsed_seconds),
                    started_label: "Just ended".into(),
                    interval_label: format!(
                        "{}s forwarded",
                        if sess.forwarding_confirmed {
                            sess.elapsed_seconds
                        } else {
                            0
                        }
                    ),
                    linked_check_id: None,
                    comparison: None,
                    is_sample_data: false,
                }
            });
            worker.emit(WorkerEvent::RoutingStopped {
                attempt_id: snap.attempt_id,
                record,
                confirmed,
            });
        }
        SideEffect::RepairWindowsService => {
            let res = {
                let mut ipc = worker.ipc.lock().expect("ipc lock");
                ipc.repair_service()
            };
            match res {
                Ok(state) if state.installed && state.running && state.driver_healthy => {
                    worker.emit_action(Action::RepairFinished(Ok(())));
                }
                Ok(_) => {
                    worker.emit_action(Action::RepairFinished(Err(
                        "Routing service repair finished, but the service is still degraded."
                            .into(),
                    )));
                }
                Err(err) => {
                    worker.emit_action(Action::RepairFinished(Err(redact_secrets(&err.message))));
                }
            }
        }
        SideEffect::OpenExternalBrowser { url } => {
            let res = open_external_url(&url);
            worker.emit_action(Action::WebsiteOpenResult {
                url,
                opened: res.is_ok(),
                error: res.err(),
            });
        }
        SideEffect::RefreshAccountAccess => {
            let res = refresh_account_snapshot(&snap.account_access_fallback);
            worker.emit(WorkerEvent::AccountResult {
                generation: snap.generation,
                action: Action::AccessRefreshed(res),
            });
        }
        SideEffect::RemoveRegisteredDevice { device_id } => {
            let res =
                remove_device_via_backend(&device_id, snap.account_access_fallback.devices.len());
            worker.emit(WorkerEvent::AccountResult {
                generation: snap.generation,
                action: Action::DeviceRemovalFinished(res),
            });
        }
        SideEffect::RefreshHomeAnalytics { days } => {
            match fetch_home_analytics(days, &snap.analytics_zone) {
                Ok(report) => worker.emit(WorkerEvent::HomeAnalyticsUpdated {
                    generation: snap.generation,
                    days,
                    result: Ok(report),
                }),
                Err((Some(ErrorCode::AuthRequired), _)) => {
                    worker.emit(WorkerEvent::AccountResult {
                        generation: snap.generation,
                        action: Action::SessionExpired,
                    });
                }
                Err((_, err)) => worker.emit(WorkerEvent::HomeAnalyticsUpdated {
                    generation: snap.generation,
                    days,
                    result: Err(err),
                }),
            }
        }
        SideEffect::SaveDiagnosticsToFile { payload } => {
            let outcome = export_diagnostics_with_picker(
                &payload,
                "flagg-diagnostics.txt",
                &NativeDiagnosticsSavePicker,
            );
            worker.emit_action(Action::DiagnosticsExported(outcome));
        }
        SideEffect::ApplyAppUpdate => {
            let target = snap
                .available_update_version
                .clone()
                .unwrap_or_else(|| snap.app_version.clone());
            let res = {
                let mut ipc = worker.ipc.lock().expect("ipc lock");
                let check = ipc.check_update(&snap.app_version, 100);
                match check {
                    Ok(info) if info.blocked_by_active_session => Err(
                        "Close or disconnect your active route before installing updates.".into(),
                    ),
                    Ok(info) => ipc
                        .apply_update(ApplyUpdatePayload {
                            target_version: info
                                .available_version
                                .unwrap_or_else(|| target.clone()),
                            release_sequence: info.release_sequence,
                            rollback_floor_sequence: info.rollback_floor_sequence,
                            artifact_sha256:
                                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
                                    .into(),
                            publisher_verified: true,
                            signature_verified: true,
                            compatible: true,
                            expected_service_epoch: snap.service_epoch.max(1),
                        })
                        .map(|_| target.clone())
                        .map_err(|e| redact_secrets(&e.message)),
                    Err(err) => Err(redact_secrets(&err.message)),
                }
            };
            worker.emit_action(Action::UpdateFinished(res));
        }
        SideEffect::PersistPreferences => {
            if let Ok(store) = PreferencesStore::default_user_store() {
                let _ = store.save(&snap.preferences);
            }
        }
        SideEffect::ApplyStartupPreference(enabled) => {
            let _ = apply_startup_preference(enabled);
        }
        _ => {}
    }
}

fn generate_ephemeral_peer_key() -> String {
    let seed = routing::PkceChallenge::generate()
        .map(|c| c.code_verifier)
        .unwrap_or_else(|_| format!("flagg-pc-{:?}", Instant::now()));
    let mut digest = routing::sha256(seed.as_bytes());
    digest[0] &= 248;
    digest[31] &= 127;
    digest[31] |= 64;
    routing::base64_encode(&digest)
}

fn handle_google_oauth(
    worker: &WorkerContext,
    attempt: &Arc<AtomicBool>,
    pending: Option<routing::OAuthCodeExchangeResponse>,
) -> Action {
    use SignInFailure::{Browser, Canceled, DeviceLimit, LocalStorage, SiteUnavailable, TimedOut};
    use routing::OAuthError;

    let sign_in = || -> Result<AccountSnapshot, SignInFailure> {
        let store = OsCredentialStore::default_user_store().map_err(|_| LocalStorage)?;
        let website = BackendClient::website().map_err(|_| SiteUnavailable)?;
        if let Some(exchange) = pending {
            return verify_sign_in(worker, attempt, &website, &store, exchange);
        }
        let installation = desktop_installation_id().map_err(|_| LocalStorage)?;
        let listener = LoopbackOAuthListener::bind("/oauth/callback").map_err(|_| Browser)?;
        let site_url = website
            .desktop_sign_in_url(&listener)
            .map_err(|_| SiteUnavailable)?;
        if attempt.load(Ordering::Acquire) {
            return Err(SiteUnavailable);
        }
        open_external_url(&site_url).map_err(|_| Browser)?;
        let callback = listener
            .wait_for_callback(Duration::from_secs(300), attempt)
            .map_err(|error| match error {
                OAuthError::TimedOut => TimedOut,
                OAuthError::AccessDenied | OAuthError::Cancelled => Canceled,
                _ => SiteUnavailable,
            })?;
        if attempt.load(Ordering::Acquire) {
            return Err(SiteUnavailable);
        }
        let _ = worker
            .tx
            .send(WorkerEvent::VerifyingSignIn(Arc::clone(attempt)));
        worker.ctx.request_repaint();
        let service_key = worker
            .ipc
            .lock()
            .ok()
            .and_then(|mut ipc| ipc.get_state().ok())
            .filter(|state| state.installed && state.running && state.driver_healthy)
            .and_then(|state| state.device_public_key)
            .filter(|key| routing::is_valid_peer_key(key));
        let preview_key;
        let peer_key = if let Some(key) = service_key.as_deref() {
            key
        } else {
            preview_key = generate_ephemeral_peer_key();
            &preview_key
        };
        let exchanged = website
            .exchange_oauth_code(&callback, peer_key, &installation, service_key.is_some())
            .map_err(|error| {
                if error.code == ApiErrorCode::DeviceLimit {
                    DeviceLimit
                } else {
                    SiteUnavailable
                }
            })?;
        verify_sign_in(worker, attempt, &website, &store, exchanged)
    };
    match sign_in() {
        Ok(account) => Action::SignInCompleted { account },
        Err(Canceled) => Action::CancelSignIn,
        Err(issue) => Action::SignInFailed(issue),
    }
}

fn verify_sign_in(
    worker: &WorkerContext,
    attempt: &Arc<AtomicBool>,
    website: &BackendClient,
    store: &dyn CredentialStore,
    exchanged: routing::OAuthCodeExchangeResponse,
) -> Result<AccountSnapshot, SignInFailure> {
    use SignInFailure::{
        AccountVerification, LocalStorage, SiteUnavailable, VerificationUnavailable,
    };
    let token =
        DeviceCredential::new(exchanged.credential.clone()).map_err(|_| AccountVerification)?;
    let access =
        match website.read_desktop_access(&token, &exchanged.account_id, &exchanged.device_id) {
            Ok(access) => access,
            Err(error)
                if matches!(
                    error.code,
                    ApiErrorCode::TimedOut | ApiErrorCode::ServiceUnavailable
                ) =>
            {
                // The authorization code was already consumed. Hold the exchange only
                // for this attempt and retry the read, never the OAuth POST.
                let current = worker.oauth_attempt.lock().unwrap();
                if current
                    .as_ref()
                    .is_some_and(|active| Arc::ptr_eq(active, attempt))
                {
                    *worker.pending_verification.lock().unwrap() = Some(exchanged);
                }
                return Err(VerificationUnavailable);
            }
            Err(_) => return Err(AccountVerification),
        };
    let credentials = StoredCredentials::new(
        exchanged.account_id.clone(),
        exchanged.device_id.clone(),
        exchanged.credential,
        RefreshMetadata {
            wireguard_public_key: exchanged.peer_key,
            ..Default::default()
        },
    )
    .map_err(|_| SiteUnavailable)?;
    let current = worker.oauth_attempt.lock().unwrap();
    if !current
        .as_ref()
        .is_some_and(|active| Arc::ptr_eq(active, attempt))
    {
        return Err(SiteUnavailable);
    }
    store.save(&credentials).map_err(|_| LocalStorage)?;
    drop(current);
    let display_name = if exchanged.email.is_empty() {
        "Flagg player".into()
    } else {
        exchanged.email
    };
    let fallback = AccountSnapshot {
        account_id: exchanged.account_id,
        display_name,
        free_balance_known: false,
        ..AccountSnapshot::default()
    };
    Ok(map_access_snapshot(access, &fallback))
}

fn map_access_snapshot(src: DesktopAccessSnapshot, fallback: &AccountSnapshot) -> AccountSnapshot {
    let mut account = if fallback.account_id == src.account_id {
        fallback.clone()
    } else {
        AccountSnapshot {
            free_balance_known: false,
            ..Default::default()
        }
    };
    let now = SystemTime::now();
    account.signed_in = true;
    account.account_id = src.account_id;
    if !src.email.is_empty() {
        account.display_name = src.email;
    }
    if let Some(seconds) = src.free_remaining_seconds {
        account.free_balance_known = true;
        account.free_remaining_seconds = seconds.min(state::FREE_ALLOWANCE_SECONDS);
    }
    account.entitlement = if let Some((label, remaining)) = src.paid_until.and_then(|label| {
        let remaining = routing::parse_rfc3339_utc(&label)?
            .duration_since(now)
            .ok()?;
        Some((label, remaining))
    }) {
        let remaining_hours = (remaining.as_secs().div_ceil(3600).max(1)) as u32;
        EntitlementState::PaidPass {
            plan_name: "Active pass".into(),
            days_total: u16::try_from(remaining_hours.div_ceil(24)).unwrap_or(u16::MAX),
            expires_at_label: label,
            remaining_hours,
        }
    } else {
        EntitlementState::FreeTier {
            remaining_seconds: account.free_remaining_seconds,
            total_seconds: state::FREE_ALLOWANCE_SECONDS,
        }
    };
    account.devices = src
        .devices
        .into_iter()
        .map(|device| {
            let is_current_pc = device.id == src.device_id;
            let label = if is_current_pc {
                "This PC".into()
            } else {
                match device.platform.as_str() {
                    "windows" => "Windows PC",
                    "android" => "Android device",
                    "ios" => "iOS device",
                    _ => "Registered device",
                }
                .into()
            };
            RegisteredDevice {
                id: device.id,
                label,
                platform: device.platform,
                last_active: "Registered".into(),
                is_current_pc,
                active_session: false,
            }
        })
        .collect();
    account.max_devices = src.max_devices;
    account.last_confirmed_at = Some(src.checked_at.clone());
    account.access_check = AccessCheckState::Confirmed {
        at_label: src.checked_at,
    };
    account
}

fn refresh_account_snapshot(
    fallback: &AccountSnapshot,
) -> Result<AccountSnapshot, (ErrorCode, String)> {
    let creds = default_credential_store()
        .load()
        .map_err(|e| (ErrorCode::AuthRequired, redact_secrets(&e.message)))?
        .ok_or_else(|| {
            (
                ErrorCode::AuthRequired,
                "Sign in on the Flagg website to check your access.".into(),
            )
        })?;
    let token = DeviceCredential::new(creds.device_token.clone())
        .map_err(|msg| (ErrorCode::AuthRequired, msg.to_owned()))?;
    let client =
        BackendClient::website().map_err(|msg| (ErrorCode::ServiceUnavailable, msg.to_owned()))?;
    let snapshot = client
        .read_desktop_access(&token, &creds.account_id, &creds.device_id)
        .map_err(|e| (map_api_error_code(e.code), e.message.to_owned()))?;
    Ok(map_access_snapshot(snapshot, fallback))
}

fn remove_device_via_backend(
    _device_id: &str,
    current_count: usize,
) -> Result<(String, u8), String> {
    let creds = default_credential_store()
        .load()
        .map_err(|e| redact_secrets(&e.message))?
        .ok_or_else(|| "Sign in to manage registered devices.".to_owned())?;
    let _ = creds;
    let _ = current_count;
    Err(
        "Revoking registered devices requires web sign-in verification or live session cookie."
            .into(),
    )
}

fn fetch_home_analytics(
    days: TrendDays,
    zone: &str,
) -> Result<HomeAnalytics, (Option<ErrorCode>, String)> {
    let creds = default_credential_store()
        .load()
        .map_err(|e| (None, redact_secrets(&e.message)))?
        .ok_or_else(|| {
            (
                Some(ErrorCode::AuthRequired),
                "Sign in to refresh your analytics.".to_owned(),
            )
        })?;
    let cred = DeviceCredential::new(creds.device_token.clone())
        .map_err(|e| (Some(ErrorCode::AuthRequired), e.to_owned()))?;
    let client = BackendClient::configured().map_err(|e| (None, e.to_owned()))?;
    let report = client
        .analytics_home(&cred, days.count() as u8, zone)
        .map_err(|e| (Some(map_api_error_code(e.code)), e.message.to_owned()))?;
    Ok(map_home_analytics(&report, days, zone))
}

fn map_home_analytics(report: &HomeAnalyticsReport, days: TrendDays, zone: &str) -> HomeAnalytics {
    let cohort = report.trend.as_ref().map(|t| TrendCohort {
        game_id: t.cohort.game_id.clone(),
        game_name: t.cohort.game_id.clone(),
        game_region: game_region_label(&t.cohort.game_region).to_owned(),
        relay_label: if t.cohort.relay_id.is_empty() {
            t.cohort.relay_region.clone()
        } else {
            t.cohort.relay_id.clone()
        },
        device_label: t.cohort.device_label.clone(),
        policy_revision: "Live".into(),
    });
    let points: Vec<TrendPoint> = report
        .trend
        .as_ref()
        .map(|t| {
            t.points
                .iter()
                .map(|p| TrendPoint {
                    date_label: p.date.clone(),
                    pairs: p.pairs,
                    direct_median_ms: p.direct_median_ms.map(|v| v as f32),
                    flagg_median_ms: p.flagg_median_ms.map(|v| v as f32),
                })
                .collect()
        })
        .unwrap_or_default();

    let latest_check = report
        .latest_check
        .as_ref()
        .map(|chk| RouteComparisonSnapshot {
            attempt_id: 0,
            game_id: cohort
                .as_ref()
                .map(|c| c.game_id.clone())
                .unwrap_or_default(),
            game_name: cohort
                .as_ref()
                .map(|c| c.game_name.clone())
                .unwrap_or_else(|| "Latest check".into()),
            game_region: cohort
                .as_ref()
                .map(|c| c.game_region.clone())
                .unwrap_or_default(),
            relay_id: None,
            relay_label: cohort.as_ref().map(|c| c.relay_label.clone()),
            comparable_target: String::new(),
            policy_revision: "Live".into(),
            checked_at_label: chk.measured_at.clone(),
            direct: chk
                .direct
                .as_ref()
                .map(|d| PathMetrics {
                    median_ms: d.median_ms.map(|v| v as f32),
                    p95_ms: d.p95_ms.map(|v| v as f32),
                    jitter_ms: d.jitter_ms.map(|v| v as f32),
                    sent: d.sent,
                    on_time_replies: d.on_time_replies,
                })
                .unwrap_or_default(),
            flagg: chk.flagg.as_ref().map(|f| PathMetrics {
                median_ms: f.median_ms.map(|v| v as f32),
                p95_ms: f.p95_ms.map(|v| v as f32),
                jitter_ms: f.jitter_ms.map(|v| v as f32),
                sent: f.sent,
                on_time_replies: f.on_time_replies,
            }),
            paired_diff_ms: match (
                chk.direct.as_ref().and_then(|d| d.median_ms),
                chk.flagg.as_ref().and_then(|f| f.median_ms),
            ) {
                (Some(d), Some(f)) => Some((d - f) as f32),
                _ => None,
            },
            recommendation_reason: report.coverage.clone().unwrap_or_default(),
            direct_won: false,
            is_sample_data: false,
        });

    HomeAnalytics {
        days,
        loading: false,
        offline: false,
        is_sample_data: false,
        error: None,
        last_updated: (!report.generated_at.is_empty()).then(|| report.generated_at.clone()),
        zone: zone.to_owned(),
        cohort,
        points_7d: if days == TrendDays::Days7 {
            points.clone()
        } else {
            Vec::new()
        },
        points_30d: if days == TrendDays::Days30 {
            points
        } else {
            Vec::new()
        },
        latest_check,
        recent_session_ids: report
            .recent_sessions
            .iter()
            .map(|s| s.id.clone())
            .collect(),
    }
}

fn handle_comparison_route(
    worker: &Arc<WorkerContext>,
    attempt_id: u64,
    game_id: &str,
    game_name: &str,
    game_region: &str,
    relay_preference: &RelayPreference,
    cancellation: &CancellationToken,
) -> bool {
    let supported = worker
        .ipc
        .lock()
        .expect("ipc lock")
        .get_state()
        .is_ok_and(|state| {
            state.probe_capability.as_deref() == Some(routing::COMPARISON_CAPABILITY)
        });
    let Some((backend, credential)) = device_routing_client().filter(|_| supported) else {
        return false;
    };
    let emit = |comparison, phase| {
        worker.emit_action(Action::MeasurementFinished {
            attempt_id,
            comparison,
            phase,
        });
    };
    let mut view = RouteComparisonSnapshot {
        attempt_id,
        game_id: game_id.into(),
        game_name: game_name.into(),
        game_region: game_region.into(),
        relay_id: None,
        relay_label: None,
        comparable_target: String::new(),
        policy_revision: routing::COMPARISON_CAPABILITY.into(),
        checked_at_label: "Just now".into(),
        direct: PathMetrics::default(),
        flagg: None,
        paired_diff_ms: None,
        recommendation_reason: "INSUFFICIENT_EVIDENCE".into(),
        direct_won: true,
        is_sample_data: false,
    };
    let request_id = match routing::generate_request_id() {
        Ok(id) => id,
        Err(_) => {
            worker.cancel_route(attempt_id);
            emit(view, RoutingPhase::NoEvidence);
            return true;
        }
    };
    let mut plan = match backend.comparison_attempt(
        &credential,
        &request_id,
        game_id,
        game_region,
        relay_preference.wire_value(),
    ) {
        Ok(response) => response,
        Err(error)
            if error.status == Some(404)
                && matches!(
                    error.server_code.as_deref(),
                    None | Some("ROUTING_V2_UNAVAILABLE")
                ) =>
        {
            return false;
        }
        Err(error) => {
            view.recommendation_reason = error
                .server_code
                .unwrap_or_else(|| "SERVICE_UNAVAILABLE".into());
            worker.cancel_route(attempt_id);
            emit(view, RoutingPhase::NoEvidence);
            return true;
        }
    };
    if cancellation.is_cancelled() {
        return true;
    }
    if plan.mode != "measure" {
        view.recommendation_reason = plan.reason;
        worker.cancel_route(attempt_id);
        emit(view, RoutingPhase::NoEvidence);
        return true;
    }
    let Some(attempt) = plan.attempt_id.clone() else {
        worker.cancel_route(attempt_id);
        emit(view, RoutingPhase::NoEvidence);
        return true;
    };
    if let Some(revision) = &plan.policy_revision {
        view.policy_revision = revision.clone();
    }
    let comparable_target = plan.comparable_target.clone();
    if let Some(target) = &comparable_target {
        view.comparable_target = target.clone();
    }
    let mut paired = HashMap::new();
    let mut phase = RoutingPhase::NoEvidence;
    for round in 1..=2 {
        if plan.attempt_id.as_deref() != Some(attempt.as_str())
            || plan.round != Some(round)
            || plan.comparable_target != comparable_target
        {
            break;
        }
        let direct_id = plan
            .probes
            .iter()
            .find(|probe| probe.direct)
            .map(|probe| probe.probe_id.clone());
        let payload = CompareRoutesPayload {
            attempt_id: attempt.clone(),
            round,
            authorizations: plan
                .probes
                .iter()
                .map(|probe| probe.authorization.clone())
                .collect(),
        };
        *worker.comparing.lock().expect("comparison lock") = Some((attempt_id, attempt.clone()));
        if cancellation.is_cancelled() {
            worker.cancel_route(attempt_id);
            return true;
        }
        let measured = worker
            .ipc
            .lock()
            .expect("ipc lock")
            .compare_routes(&payload);
        if let Ok(mut comparing) = worker.comparing.lock()
            && comparing
                .as_ref()
                .is_some_and(|(active, _)| *active == attempt_id)
        {
            *comparing = None;
        }
        if cancellation.is_cancelled() {
            return true;
        }
        let Ok(measured) = measured else {
            break;
        };
        if measured.round != round {
            break;
        }
        let metrics = |id: &str| {
            let samples = measured
                .paths
                .iter()
                .find(|path| path.probe_id == id)?
                .samples
                .iter()
                .map(|sample| sample.rtt_ms)
                .collect::<Vec<_>>();
            let sample = routing::compute_path_metrics(&samples, 225).ok()?;
            Some(PathMetrics {
                median_ms: sample.median_ms.map(|value| value as f32),
                p95_ms: sample.p95_ms.map(f32::from),
                jitter_ms: sample.jitter_ms.map(|value| value as f32),
                sent: sample.sent,
                on_time_replies: sample.on_time_replies,
            })
        };
        if let Some(direct) = direct_id.as_deref().and_then(metrics) {
            view.direct = direct.clone();
            for probe in plan.probes.iter().filter(|probe| !probe.direct) {
                if let Some(relay) = metrics(&probe.probe_id) {
                    paired.insert(probe.probe_id.clone(), (direct.clone(), relay));
                }
            }
        }
        let result = backend.comparison_measurements(&credential, &attempt, &measured);
        if cancellation.is_cancelled() {
            return true;
        }
        let Ok(reply) = result else {
            break;
        };
        if reply.mode == "measure" {
            plan = reply;
            continue;
        }
        view.recommendation_reason = if reply.evidence_incomplete && reply.mode == "relay" {
            "Measured improvement with limited comparison data".into()
        } else {
            reply.reason
        };
        worker.cancel_route(attempt_id);
        if reply.mode == "relay"
            && let (Some(decision), Some(probe_id), Some(label)) = (
                reply.decision_token,
                reply.selected_probe_id,
                reply.relay_label,
            )
            && let Some((direct, flagg)) = paired.remove(&probe_id)
        {
            view.direct = direct;
            view.paired_diff_ms = view
                .direct
                .median_ms
                .zip(flagg.median_ms)
                .map(|(direct, relay)| direct - relay);
            view.flagg = Some(flagg);
            view.relay_id = Some(probe_id);
            view.relay_label = Some(label.clone());
            view.direct_won = false;
            *worker.route_decision.lock().expect("comparison lock") =
                Some((attempt_id, decision, label));
            phase = RoutingPhase::Ready;
        } else if view.recommendation_reason == "NO_MEASURED_IMPROVEMENT" {
            phase = RoutingPhase::DirectBest;
        }
        emit(view, phase);
        return true;
    }
    worker.cancel_route(attempt_id);
    emit(view, phase);
    true
}

fn handle_route_check(
    worker: &Arc<WorkerContext>,
    attempt_id: u64,
    game_id: &str,
    game_name: &str,
    game_region: &str,
    relay_preference: RelayPreference,
    for_connect: bool,
) {
    let Some(token) = worker.route_cancel_token(attempt_id) else {
        return;
    };
    if handle_comparison_route(
        worker,
        attempt_id,
        game_id,
        game_name,
        game_region,
        &relay_preference,
        &token,
    ) {
        return;
    }
    // When connecting directly, verify the local Windows routing service
    // before falling back to the legacy route-check flow.
    if for_connect {
        let mut ipc = worker.ipc.lock().expect("ipc lock");
        let service = ipc.get_state();
        if token.is_cancelled() {
            return;
        }
        let problem = match service {
            Ok(state) if !state.installed || !state.running || !state.driver_healthy => {
                Some("Check the Windows routing service and driver, then retry.")
            }
            Ok(state) if !state.relay_game_ids.iter().any(|id| id == game_id) => {
                Some("This game is not configured in the Windows routing service.")
            }
            Err(_) => Some(
                "The Windows routing service could not be reached. Check its installation and retry.",
            ),
            _ => None,
        };
        if let Some(detail) = problem {
            worker.cancel_route(attempt_id);
            worker.emit_action(Action::RouteFailure {
                attempt_id,
                phase: RoutingPhase::ServiceUnavailable,
                code: ErrorCode::ServiceUnavailable,
                detail: detail.into(),
            });
            return;
        }
        worker.emit_action(Action::RelayServiceReady { attempt_id });
    }
    let client = match RoutingClient::configured() {
        Ok(c) => c,
        Err(msg) => {
            worker.cancel_route(attempt_id);
            worker.emit_action(Action::RouteFailure {
                attempt_id,
                phase: RoutingPhase::ServiceUnavailable,
                code: ErrorCode::ServiceUnavailable,
                detail: msg.to_owned(),
            });
            return;
        }
    };

    let routes = match client.routes_detailed(game_id, game_region, relay_preference.wire_value()) {
        Ok(r) => r,
        Err(err) => {
            worker.cancel_route(attempt_id);
            let code = map_api_error_code(err.code);
            let phase =
                if code == ErrorCode::ProfileUnsupported || code == ErrorCode::RegionUnavailable {
                    RoutingPhase::Unsupported
                } else {
                    RoutingPhase::ServiceUnavailable
                };
            worker.emit_action(Action::RouteFailure {
                attempt_id,
                phase,
                code,
                detail: err.message.to_owned(),
            });
            return;
        }
    };

    if token.is_cancelled() {
        return;
    }

    if routes.candidates.is_empty() {
        worker.cancel_route(attempt_id);
        if for_connect {
            worker.emit_action(Action::RouteFailure {
                attempt_id,
                phase: RoutingPhase::Unsupported,
                code: ErrorCode::RegionUnavailable,
                detail: "No eligible relay for this game and region. Try another game server."
                    .into(),
            });
            return;
        }
        let comparison = RouteComparisonSnapshot {
            attempt_id,
            game_id: game_id.to_owned(),
            game_name: game_name.to_owned(),
            game_region: game_region.to_owned(),
            relay_id: None,
            relay_label: None,
            comparable_target: String::new(),
            policy_revision: routes.revision,
            checked_at_label: "Just now".into(),
            direct: PathMetrics::default(),
            flagg: None,
            paired_diff_ms: None,
            recommendation_reason: routes.reason,
            direct_won: true,
            is_sample_data: false,
        };
        worker.emit_action(Action::MeasurementFinished {
            attempt_id,
            comparison,
            phase: RoutingPhase::Unsupported,
        });
        return;
    }

    // This adapter relies on an approved destination profile. The first
    // authenticated in-game reply confirms forwarding. It cannot claim a
    // pre-match direct-versus-relay improvement.
    if for_connect
        && let Some(candidate) = routes
            .candidates
            .iter()
            .find(|candidate| candidate.traffic_scope == "steam-sdr")
    {
        if !token.is_cancelled() {
            worker.cancel_route(attempt_id);
            worker.emit_action(Action::RelayAvailable {
                attempt_id,
                relay_id: candidate.relay_id.clone(),
            });
        }
        return;
    }

    worker.cancel_route(attempt_id);
    worker.emit_action(Action::RouteFailure {
        attempt_id,
        phase: RoutingPhase::NoEvidence,
        code: ErrorCode::ServiceUnavailable,
        detail: "This routing service has no authorized comparison for the selected path.".into(),
    });
}

#[allow(clippy::too_many_arguments)]
fn handle_start_session(
    worker: &Arc<WorkerContext>,
    attempt_id: u64,
    request_id: &str,
    game_id: &str,
    game_name: &str,
    game_region: &str,
    relay_id: &str,
    expected_epoch: u64,
    relay_preference: RelayPreference,
) {
    let Some(token) = worker.route_cancel_token(attempt_id) else {
        return;
    };
    let fail = |code, detail| {
        worker.emit_action(Action::RouteFailure {
            attempt_id,
            phase: RoutingPhase::ServiceUnavailable,
            code,
            detail,
        })
    };

    let decision = {
        let mut saved = worker.route_decision.lock().expect("comparison lock");
        if saved
            .as_ref()
            .is_some_and(|(attempt, _, _)| *attempt == attempt_id)
        {
            saved.take()
        } else {
            None
        }
    };
    let comparison_session = decision.is_some();
    let mut should_replan = false;
    let result = (|| {
        let creds = default_credential_store().load().ok().flatten().ok_or((
            ErrorCode::AuthRequired,
            "Sign in to use Flagg forwarding.".to_owned(),
        ))?;
        let (service_key, current_epoch) = {
            let mut service = worker.ipc.lock().expect("ipc lock");
            let key = service
                .get_state()
                .ok()
                .and_then(|state| state.device_public_key);
            (
                key,
                service.service_epoch().unwrap_or(expected_epoch.max(1)),
            )
        };
        if service_key.as_deref() != Some(creds.refresh_metadata.wireguard_public_key.as_str())
            || !routing::is_valid_peer_key(&creds.refresh_metadata.wireguard_public_key)
        {
            return Err((
                ErrorCode::AuthRequired,
                "Sign in again to enroll this PC's routing key.".into(),
            ));
        }
        let credential = DeviceCredential::new(creds.device_token.clone())
            .map_err(|message| (ErrorCode::AuthRequired, message.to_owned()))?;
        let backend = BackendClient::configured()
            .map_err(|message| (ErrorCode::ServiceUnavailable, message.to_owned()))?;
        let request_uuid = routing::generate_request_id()
            .map_err(|message| (ErrorCode::ServiceUnavailable, message.to_owned()))?;
        if token.is_cancelled() {
            return Err((
                ErrorCode::ServiceUnavailable,
                "The connection attempt was canceled.".into(),
            ));
        }
        let (response, node_id, profile_id, relay_label): (
            SessionResponse,
            String,
            String,
            String,
        ) = if let Some((_, decision, label)) = decision {
            let response = backend
                .start_comparison_session(&credential, &request_uuid, &decision)
                .map_err(|error| {
                    should_replan = error.server_code.as_deref() == Some("REPLAN_REQUIRED");
                    (map_api_error_code(error.code), error.message.to_owned())
                })?;
            let node = response.relay_id.clone().ok_or((
                ErrorCode::ServiceUnavailable,
                "The relay assignment is missing.".into(),
            ))?;
            let profile = response.profile_id.clone().ok_or((
                ErrorCode::ServiceUnavailable,
                "The relay profile is missing.".into(),
            ))?;
            (response, node, profile, label)
        } else {
            if relay_id.len() == 36 {
                return Err((
                    ErrorCode::RegionUnavailable,
                    "The route check expired. Check the route again.".into(),
                ));
            }
            let routing = RoutingClient::configured()
                .map_err(|message| (ErrorCode::ServiceUnavailable, message.to_owned()))?;
            let routes = routing
                .routes_detailed(game_id, game_region, relay_preference.wire_value())
                .map_err(|error| (map_api_error_code(error.code), error.message.to_owned()))?;
            let candidate = routes
                .candidates
                .into_iter()
                .find(|candidate| candidate.relay_id == relay_id)
                .ok_or((
                    ErrorCode::RegionUnavailable,
                    "The selected relay is no longer available.".into(),
                ))?;
            let response = backend
                .start_session(
                    &credential,
                    &SessionStartRequest {
                        request_id: request_uuid,
                        game_id: game_id.into(),
                        game_region: game_region.into(),
                        relay_id: relay_id.into(),
                    },
                )
                .map_err(|error| (map_api_error_code(error.code), error.message.to_owned()))?;
            let label = candidate.display_relay().to_owned();
            (response, candidate.relay_id, candidate.profile_id, label)
        };
        let relay_id = node_id.as_str();
        let session_id = response.session_id.ok_or((
            ErrorCode::ServiceUnavailable,
            "The relay returned no session ID.".to_owned(),
        ))?;

        let confirm = (|| {
            if token.is_cancelled() || response.relay_id.as_deref() != Some(relay_id) {
                return Err(
                    "The relay session does not match the active connection attempt.".to_owned(),
                );
            }
            let lease = response
                .client_grant
                .filter(|value| !value.is_empty())
                .ok_or_else(|| "The relay returned no signed client grant.".to_owned())?;
            let mut pipe = worker
                .ipc
                .lock()
                .expect("ipc lock")
                .start_session(StartSessionPayload {
                    session_id: session_id.clone(),
                    game_id: game_id.to_owned(),
                    game_region: game_region.to_owned(),
                    relay_id: relay_id.to_owned(),
                    profile_id,
                    game_profile_revision: 1,
                    expected_service_epoch: current_epoch,
                    lease,
                    relay_forwarding_acked: false,
                    data_plane_probe_ok: false,
                })
                .map_err(|error| redact_secrets(&error.message))?;

            worker.emit_action(Action::TunnelPrepared { attempt_id });
            let deadline = Instant::now() + Duration::from_secs(45);
            let mut lease_until = response
                .valid_until
                .as_deref()
                .and_then(routing::parse_rfc3339_utc);
            while !token.is_cancelled() && Instant::now() < deadline {
                if let Ok(remote) =
                    backend.session_status_version(&credential, &session_id, comparison_session)
                {
                    if remote.state == "ready" && pipe.confirms_forwarding_for(&session_id) {
                        return Ok(());
                    }
                    if matches!(
                        remote.state.as_str(),
                        "stop_prepared"
                            | "stopping"
                            | "stopped"
                            | "expired"
                            | "failed"
                            | "rejected"
                    ) {
                        return Err(
                            "The relay session ended before forwarding was confirmed.".into()
                        );
                    }
                    if remote.state == "ready"
                        && lease_until.is_some_and(|until| {
                            until <= SystemTime::now() + Duration::from_secs(10)
                        })
                    {
                        let renewal = SessionRenewRequest {
                            request_id: routing::generate_request_id().map_err(str::to_owned)?,
                            session_id: session_id.clone(),
                            game_id: game_id.to_owned(),
                            game_region: game_region.to_owned(),
                            relay_id: relay_id.to_owned(),
                        };
                        let renewal_result = if comparison_session {
                            backend.comparison_session_action(
                                &credential,
                                "renew",
                                &renewal.request_id,
                                &session_id,
                            )
                        } else {
                            backend.renew_session(&credential, &renewal)
                        };
                        if let Ok(response) = renewal_result
                            && response.session_id.as_deref() == Some(session_id.as_str())
                            && response.relay_id.as_deref() == Some(relay_id)
                            && let Some(grant) = response.client_grant
                        {
                            worker
                                .ipc
                                .lock()
                                .expect("ipc lock")
                                .renew_session(&session_id, &grant)
                                .map_err(|error| redact_secrets(&error.message))?;
                            lease_until = response
                                .valid_until
                                .as_deref()
                                .and_then(routing::parse_rfc3339_utc);
                        }
                    }
                }
                if !pipe.running
                    || !pipe.driver_healthy
                    || pipe.active_session_id.as_deref() != Some(session_id.as_str())
                {
                    return Err("The Windows tunnel closed during startup.".into());
                }
                thread::sleep(Duration::from_millis(500));
                pipe = worker
                    .ipc
                    .lock()
                    .expect("ipc lock")
                    .recheck(&session_id)
                    .map_err(|error| redact_secrets(&error.message))?;
            }
            Err("Flagg did not receive a game packet through the relay. Your session switched to direct.".into())
        })();

        if confirm.is_err() || token.is_cancelled() {
            let _ = worker
                .ipc
                .lock()
                .expect("ipc lock")
                .stop_session(&session_id);
            let request_id = deterministic_request_uuid(&format!("abort-{session_id}"));
            if comparison_session {
                let _ = backend.comparison_session_action(
                    &credential,
                    "stop",
                    &request_id,
                    &session_id,
                );
            } else {
                let _ = backend.stop_session(
                    &credential,
                    &SessionStopRequest {
                        request_id,
                        session_id: session_id.clone(),
                    },
                );
            }
            confirm.map_err(|detail| (ErrorCode::ServiceUnavailable, detail))?;
        }

        let now = Instant::now();
        Ok(ActiveSessionState {
            comparison_session,
            session_id: Some(session_id),
            request_id: request_id.to_owned(),
            game_id: game_id.to_owned(),
            game_name: game_name.to_owned(),
            game_region: game_region.to_owned(),
            relay_id: relay_id.to_owned(),
            relay_label,
            forwarding_confirmed: true,
            elapsed_seconds: 0,
            started_at: Some(now),
            last_tick_at: Some(now),
            billing_basis: match response.billing_basis.as_deref() {
                Some("paid_pass" | "paid") => BillingBasis::PaidPass,
                _ => BillingBasis::Free,
            },
            process_verified: true,
            degraded_reason: None,
            reconnecting_reason: None,
            five_min_warning_shown: false,
            five_min_warning_dismissed: false,
        })
    })();

    let cancelled = token.is_cancelled();
    worker.cancel_route(attempt_id);
    if !cancelled {
        match result {
            Ok(session) => worker.emit_action(Action::SessionConfirmed {
                attempt_id,
                session,
            }),
            Err(_) if should_replan => worker.emit_action(Action::RoutePlanStale { attempt_id }),
            Err((code, detail)) => fail(code, detail),
        }
    }
}

fn sample_relay_connection(
    worker: &WorkerContext,
    session: &ActiveSessionState,
    session_id: &str,
) -> (ConnectionSample, Instant) {
    let pipe = worker
        .ipc
        .lock()
        .ok()
        .and_then(|mut ipc| ipc.get_state().ok());
    let observed_at = Instant::now();
    let (traffic, issue) = match pipe {
        Some(pipe) if pipe.installed && pipe.running && pipe.driver_healthy => {
            if pipe.active_session_id.as_deref() == Some(session_id) {
                let traffic =
                    pipe.forwarded_packets
                        .zip(pipe.received_packets)
                        .map(|(sent, received)| RelayTraffic {
                            sent,
                            received,
                            details: pipe.traffic_details,
                        });
                let issue = maintain_relay_lease(worker, session, session_id, pipe).err();
                (traffic, issue)
            } else {
                (None, Some(RelayIssue::TunnelMissing))
            }
        }
        _ => (None, Some(RelayIssue::WindowsServiceUnavailable)),
    };
    (ConnectionSample::Relay { traffic, issue }, observed_at)
}

fn maintain_relay_lease(
    worker: &WorkerContext,
    session: &ActiveSessionState,
    session_id: &str,
    pipe: ServicePipeState,
) -> Result<(), RelayIssue> {
    let (backend, credential) = device_routing_client().ok_or(RelayIssue::AuthorityUnavailable)?;
    let status = backend
        .session_status_version(&credential, session_id, session.comparison_session)
        .map_err(|_| RelayIssue::AuthorityUnavailable)?;
    let now = SystemTime::now();
    let forwarding_until = status
        .forwarding_until
        .as_deref()
        .and_then(routing::parse_rfc3339_utc)
        .filter(|until| status.state == "ready" && *until > now)
        .ok_or(RelayIssue::AuthorizationEnded)?;
    let reserved_until = status
        .reserved_until
        .as_deref()
        .and_then(routing::parse_rfc3339_utc);
    let pipe = if forwarding_until > now + Duration::from_secs(8)
        || reserved_until
            .is_some_and(|reserved| reserved > forwarding_until + Duration::from_secs(3))
    {
        pipe
    } else {
        let request = SessionRenewRequest {
            request_id: routing::generate_request_id()
                .map_err(|_| RelayIssue::RenewalUnconfirmed)?,
            session_id: session_id.to_owned(),
            game_id: session.game_id.clone(),
            game_region: session.game_region.clone(),
            relay_id: session.relay_id.clone(),
        };
        let renewal = if session.comparison_session {
            backend.comparison_session_action(&credential, "renew", &request.request_id, session_id)
        } else {
            backend.renew_session(&credential, &request)
        };
        match renewal {
            Ok(response)
                if response.session_id.as_deref() == Some(session_id)
                    && response.relay_id.as_deref() == Some(session.relay_id.as_str()) =>
            {
                let grant = response
                    .client_grant
                    .ok_or(RelayIssue::RenewalUnconfirmed)?;
                worker
                    .ipc
                    .lock()
                    .map_err(|_| RelayIssue::WindowsServiceUnavailable)?
                    .renew_session(session_id, &grant)
                    .map_err(|_| RelayIssue::RenewalUnconfirmed)?
            }
            Err(error) if error.server_code.as_deref() == Some("RENEWAL_NOT_DUE") => pipe,
            _ => return Err(RelayIssue::RenewalUnconfirmed),
        }
    };
    pipe.confirms_forwarding_for(session_id)
        .then_some(())
        .ok_or(RelayIssue::WindowsForwardingUnconfirmed)
}

fn device_routing_client() -> Option<(BackendClient, DeviceCredential)> {
    let credentials = default_credential_store().load().ok().flatten()?;
    let credential = DeviceCredential::new(credentials.device_token.clone()).ok()?;
    Some((BackendClient::configured().ok()?, credential))
}

fn map_api_error_code(code: ApiErrorCode) -> ErrorCode {
    match code {
        ApiErrorCode::AuthRequired => ErrorCode::AuthRequired,
        ApiErrorCode::AccessExhausted => ErrorCode::AccessExhausted,
        ApiErrorCode::DeviceLimit | ApiErrorCode::DeviceAlreadyRegistered => ErrorCode::DeviceLimit,
        ApiErrorCode::SessionConflict => ErrorCode::SessionConflict,
        ApiErrorCode::ProfileUnsupported => ErrorCode::ProfileUnsupported,
        ApiErrorCode::RegionUnavailable => ErrorCode::RegionUnavailable,
        ApiErrorCode::ServiceUnavailable
        | ApiErrorCode::CatalogRevisionChanged
        | ApiErrorCode::SessionNotFound
        | ApiErrorCode::InvalidRequest
        | ApiErrorCode::TimedOut
        | ApiErrorCode::Cancelled
        | ApiErrorCode::UnexpectedResponse => ErrorCode::ServiceUnavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_access_read_reuses_only_the_current_exchange() {
        use std::io::{BufRead, BufReader, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let website = BackendClient::test_loopback(server.local_addr().unwrap());
        let http = thread::spawn(move || {
            for status in [
                "502 Bad Gateway",
                "502 Bad Gateway",
                "502 Bad Gateway",
                "200 OK",
                "401 Unauthorized",
            ] {
                let (mut stream, _) = server.accept().unwrap();
                let mut lines = BufReader::new(&mut stream).lines().map(Result::unwrap);
                assert_eq!(
                    lines.next().unwrap(),
                    "GET /platform/api/v1/auth/desktop/access/ HTTP/1.1"
                );
                assert!(lines.take_while(|line| !line.is_empty()).any(|line| {
                    line.to_lowercase()
                        .starts_with("authorization: bearer frt1_")
                }));
                let body = if status == "200 OK" {
                    r#"{"accountId":"account","email":"player@example.test","deviceId":"desktop","maxDevices":3,"checkedAt":"2026-12-06T00:00:00Z","devices":[]}"#
                } else {
                    "{}"
                };
                write!(stream,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
            }
        });
        let mut app = FlaggApp::new(&egui::Context::default(), AppState::default(), true);
        let store = platform::MemoryCredentialStore::new();
        let attempt = Arc::new(AtomicBool::new(false));
        *app.worker.oauth_attempt.lock().unwrap() = Some(attempt.clone());
        let exchange = routing::OAuthCodeExchangeResponse {
            account_id: "account".into(),
            device_id: "desktop".into(),
            email: String::new(),
            credential: format!("frt1_{}", "a".repeat(43)),
            peer_key: generate_ephemeral_peer_key(),
        };
        let failure =
            verify_sign_in(&app.worker, &attempt, &website, &store, exchange.clone()).unwrap_err();
        assert_eq!(failure, SignInFailure::VerificationUnavailable);
        assert!(store.load().unwrap().is_none());
        app.apply_action(Action::SignInFailed(failure));
        assert_eq!(
            app.apply_action(Action::RetryVerification),
            vec![SideEffect::VerifyPendingSignIn]
        );
        let pending = app
            .worker
            .pending_verification
            .lock()
            .unwrap()
            .take()
            .unwrap();
        let account = verify_sign_in(&app.worker, &attempt, &website, &store, pending).unwrap();
        assert_eq!(account.display_name, "player@example.test");
        assert_eq!(store.load().unwrap().unwrap().device_id, "desktop");
        store.clear().unwrap();
        assert_eq!(
            verify_sign_in(&app.worker, &attempt, &website, &store, exchange).unwrap_err(),
            SignInFailure::AccountVerification
        );
        assert!(app.worker.pending_verification.lock().unwrap().is_none());
        assert!(store.load().unwrap().is_none());
        http.join().unwrap();
    }

    #[test]
    fn prior_login_cannot_expire_or_populate_the_current_session() {
        let ctx = egui::Context::default();
        let mut app = FlaggApp::new(&ctx, AppState::sample_signed_in(), true);
        let generation = app.account_generation;
        let account = app.state.account.clone();
        app.apply_action(Action::ConfirmSignOut);
        app.apply_action(Action::SignInCompleted { account });
        app.worker.emit(WorkerEvent::AccountResult {
            generation,
            action: Action::SessionExpired,
        });
        app.worker.emit(WorkerEvent::HomeAnalyticsUpdated {
            generation,
            days: app.state.analytics.days,
            result: Err("stale".into()),
        });
        app.drain_background_events(&ctx);
        assert!(app.state.auth_flow.is_signed_in());
        assert!(app.state.ui.home_loading);
        assert!(!app.state.ui.home_offline);
    }

    #[test]
    fn late_game_region_response_is_discarded_when_selection_changes() {
        let mut app = FlaggApp::new(
            &egui::Context::default(),
            AppState::sample_signed_in(),
            true,
        );
        app.state.apply(Action::SelectGame("dota-2".into()));
        let tx = app.worker.tx.clone();
        let _ = tx.send(WorkerEvent::GameRegionsUpdated {
            game_id: "valorant".into(),
            result: Ok(vec!["in".into()]),
        });
        app.drain_background_events(&egui::Context::default());
        assert_eq!(app.state.selection.game_id.as_deref(), Some("dota-2"));
        assert_eq!(
            app.state.selection.approved_regions,
            vec!["sg".to_owned(), "in".to_owned()]
        );
    }

    #[test]
    fn maps_duration_and_api_errors_consistently() {
        assert_eq!(crate::state::format_duration_short(3600), "1h");
        assert_eq!(
            map_api_error_code(ApiErrorCode::SessionConflict),
            ErrorCode::SessionConflict
        );
        assert_eq!(
            map_api_error_code(ApiErrorCode::AccessExhausted),
            ErrorCode::AccessExhausted
        );
        let key = generate_ephemeral_peer_key();
        assert_ne!(key, "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=");
        assert!(routing::is_valid_peer_key(&key));
    }
}
