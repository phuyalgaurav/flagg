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
mod theme;
mod ui;

use std::{
    collections::HashMap,
    net::{SocketAddr, ToSocketAddrs},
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
        ApplyUpdatePayload, DiagnosticsReport, NativeDiagnosticsSavePicker, PreferencesStore,
        RefreshMetadata, ServiceIpcClient, ServicePipeState, StartSessionPayload,
        StoredCredentials, apply_startup_preference, default_credential_store,
        discover_installed_games, export_diagnostics_with_picker, launch_verified_game,
        open_external_url, verify_game_folder,
    },
    routing::{
        AccessSnapshot, AccountAuth, AdvisoryVerdict, ApiErrorCode, BackendClient,
        CancellationToken, Candidate, DeviceCredential, DeviceEnrollRequest, HomeAnalyticsReport,
        LOCAL_BACKEND_ORIGIN, LoopbackOAuthListener, PRODUCTION_BACKEND_ORIGIN, PairedProbeConfig,
        RoutePlanRequest, RoutingClient, SecretToken, SessionResponse, SessionStartRequest,
        SessionStopRequest, SystemProbeClock, TcpProbeTransport, deterministic_request_uuid,
        evaluate_advisory_route, is_valid_device_token, redact_secrets,
        run_paired_probe_measurement,
    },
    state::{
        AccessCheckState, AccountSnapshot, Action, ActiveSessionState, AppState, AuthFlowState,
        BillingBasis, EntitlementState, ErrorCode, HomeAnalytics, PathMetrics, Preferences,
        RegisteredDevice, RelayPreference, RelayStatusItem, RouteComparisonSnapshot, RoutingPhase,
        SessionOutcome, SessionRecord, SideEffect, TrendCohort, TrendDays, TrendPoint,
        game_region_label,
    },
};

fn main() -> eframe::Result<()> {
    let startup_env_frame = std::env::var("FLAGG_FRAME")
        .ok()
        .is_some_and(|v| !v.trim().is_empty());
    let mut initial_state = AppState::startup_from_env();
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
    if let Ok(pref_store) = PreferencesStore::default_user_store()
        && let Ok(prefs) = pref_store.load()
    {
        state.preferences = prefs;
        state.ui.theme_editor.preview_theme = state.preferences.theme;
        state.ui.theme_editor.custom_hex_input = state.preferences.custom_accent_hex.clone();
    }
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
        state.auth_flow = AuthFlowState::SignedIn;
    }
}

enum WorkerEvent {
    DispatchAction(Action),
    CatalogUpdated(Result<Catalog, String>),
    ServiceStatusUpdated {
        pipe: Option<ServicePipeState>,
        pipe_epoch: Option<u64>,
        pipe_sequence: Option<u64>,
        relays: Result<Vec<RelayStatusItem>, String>,
    },
    GameRegionsUpdated {
        game_id: String,
        result: Result<Vec<String>, String>,
    },
    ProbeProgress {
        attempt_id: u64,
        completed: u32,
        total: u32,
    },
    HomeAnalyticsUpdated {
        days: TrendDays,
        result: Result<HomeAnalytics, String>,
    },
}

struct WorkerContext {
    tx: mpsc::Sender<WorkerEvent>,
    ctx: egui::Context,
    oauth_cancel: Arc<AtomicBool>,
    route_cancels: Mutex<HashMap<u64, CancellationToken>>,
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

    fn register_route_cancel(&self, attempt_id: u64) -> CancellationToken {
        let token = CancellationToken::new();
        if let Ok(mut map) = self.route_cancels.lock() {
            map.insert(attempt_id, token.clone());
        }
        token
    }

    fn cancel_route(&self, attempt_id: u64) {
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
    app_version: String,
    analytics_zone: String,
    available_update_version: Option<String>,
    account_access_fallback: AccountSnapshot,
}

impl EffectContext {
    fn capture(state: &AppState, catalog: &Catalog) -> Self {
        let game_id = state
            .selection
            .game_id
            .clone()
            .unwrap_or_else(|| "counter-strike-2".into());
        let selected_game_name = catalog
            .find(&game_id)
            .map(|g| g.name.clone())
            .unwrap_or_else(|| game_id.clone());
        let verified_install_path = state
            .selection
            .installed_games
            .get(&game_id)
            .map(|i| i.install_path.clone())
            .or_else(|| state.preferences.installed_paths.get(&game_id).cloned());
        Self {
            selected_game_name,
            active_session: state.routing.active_session.clone(),
            verified_install_path,
            preferences: state.preferences.clone(),
            service_epoch: state.service.service_epoch,
            app_version: state.service.app_version.clone(),
            analytics_zone: state.analytics.zone.clone(),
            available_update_version: state.ui.update.available_version.clone(),
            account_access_fallback: state.account.clone(),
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
}

impl FlaggApp {
    fn new(ctx: &egui::Context, state: AppState, preview: bool) -> Self {
        let (art_tx, art_rx) = mpsc::channel();
        let repaint_ctx = ctx.clone();
        thread::spawn(move || {
            let decoded = DecodedArt::decode_all();
            let _ = art_tx.send(decoded);
            repaint_ctx.request_repaint();
        });

        let (worker_tx, worker_rx) = mpsc::channel();
        let worker = Arc::new(WorkerContext {
            tx: worker_tx,
            ctx: ctx.clone(),
            oauth_cancel: Arc::new(AtomicBool::new(false)),
            route_cancels: Mutex::new(HashMap::new()),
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
        };

        if app.state.auth_flow.is_signed_in() && !preview {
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

    fn drain_background_events(&mut self, ctx: &egui::Context) {
        if let Some(rx) = self.art_rx.take() {
            match rx.try_recv() {
                Ok(decoded) => self.art.upload(ctx, decoded),
                Err(mpsc::TryRecvError::Empty) => self.art_rx = Some(rx),
                Err(mpsc::TryRecvError::Disconnected) => {}
            }
        }

        while let Ok(event) = self.worker_rx.try_recv() {
            match event {
                WorkerEvent::DispatchAction(action) => {
                    let followups = self.state.apply(action);
                    self.dispatch_effects(ctx, followups);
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
                    relays,
                } => {
                    self.state.service.relays_loading = false;
                    if let Some(pipe_state) = pipe {
                        self.state.service.installed = pipe_state.installed;
                        self.state.service.running = pipe_state.running;
                        self.state.service.driver_healthy = pipe_state.driver_healthy;
                        self.state.service.last_error = pipe_state.last_error;
                    }
                    if let Some(epoch) = pipe_epoch {
                        self.state.service.service_epoch = epoch;
                    }
                    if let Some(seq) = pipe_sequence {
                        self.state.service.last_sequence = seq;
                    }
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
                WorkerEvent::GameRegionsUpdated { game_id, result } => {
                    self.state.selection.regions_loading = false;
                    if self.state.selection.game_id.as_deref() == Some(game_id.as_str()) {
                        match result {
                            Ok(regions) => {
                                if !regions.is_empty() {
                                    self.state.selection.approved_regions = regions;
                                }
                                self.state.selection.regions_error = None;
                            }
                            Err(err) => {
                                self.state.selection.regions_error = Some(err);
                            }
                        }
                    }
                }
                WorkerEvent::ProbeProgress {
                    attempt_id,
                    completed,
                    total,
                } => {
                    if self.state.routing.attempt_id == attempt_id
                        && self.state.routing.phase == RoutingPhase::Measuring
                    {
                        self.state.routing.probes_completed = completed;
                        self.state.routing.probes_total = total.max(1);
                        self.state.routing.probe_progress = (completed as f32
                            / self.state.routing.probes_total as f32)
                            .clamp(0.0, 1.0);
                    }
                }
                WorkerEvent::HomeAnalyticsUpdated { days, result } => {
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
                    let snap = EffectContext::capture(&self.state, &self.catalog);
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

        let tick_effects = self.state.tick(Instant::now());
        if !tick_effects.is_empty() {
            self.dispatch_effects(ctx, tick_effects);
        }

        self.sync_theme(ctx);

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
                all_effects.extend(self.state.apply(action));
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
            worker.oauth_cancel.store(true, Ordering::Release);
            return;
        }
        SideEffect::CancelRouteCheck { attempt_id } => {
            worker.cancel_route(attempt_id);
            return;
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
        SideEffect::LaunchGoogleOAuth { returning: _ } => {
            handle_google_oauth(&worker, snap);
        }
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
            let (pipe, pipe_epoch, pipe_sequence) = {
                let mut ipc = worker.ipc.lock().expect("ipc lock");
                match ipc.get_state() {
                    Ok(state) => (Some(state), ipc.service_epoch(), ipc.last_sequence()),
                    Err(_) => (None, ipc.service_epoch(), ipc.last_sequence()),
                }
            };
            let relays = RoutingClient::configured()
                .map_err(str::to_owned)
                .and_then(|c| {
                    c.relays_detailed()
                        .map(|dir| {
                            dir.nodes
                                .into_iter()
                                .map(|n| RelayStatusItem {
                                    id: n.id,
                                    label: n.label,
                                    agent_reporting: n.agent_reporting,
                                    forwarding_ready: n.forwarding_ready,
                                })
                                .collect()
                        })
                        .map_err(|e| e.message.to_owned())
                });
            worker.emit(WorkerEvent::ServiceStatusUpdated {
                pipe,
                pipe_epoch,
                pipe_sequence,
                relays,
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
            if let Some(dir) = snap.verified_install_path.as_deref() {
                let _ = launch_verified_game(&game_id, Path::new(dir));
            }
        }
        SideEffect::RunRouteCheck {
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
            );
        }
        SideEffect::RecheckActiveSession { session_id } => {
            let ipc_res = {
                let mut ipc = worker.ipc.lock().expect("ipc lock");
                ipc.recheck(&session_id)
            };
            match ipc_res {
                Ok(state) if state.relay_forwarding_acked && state.data_plane_probe_ok => {
                    worker.emit_action(Action::KeepCurrentRoute);
                }
                Ok(_) => {
                    worker.emit_action(Action::RouteFailure {
                        attempt_id: 0,
                        phase: RoutingPhase::Degraded,
                        code: ErrorCode::ServiceUnavailable,
                        detail: "The active relay connection degraded during recheck.".into(),
                    });
                }
                Err(err) => {
                    worker.emit_action(Action::RouteFailure {
                        attempt_id: 0,
                        phase: RoutingPhase::Degraded,
                        code: err.actionable.unwrap_or(ErrorCode::ServiceUnavailable),
                        detail: redact_secrets(&err.message),
                    });
                }
            }
        }
        SideEffect::StopRoutingSession {
            request_id,
            session_id,
        } => {
            let mut ipc_stopped_ok = false;
            if let Some(sid) = session_id.as_deref() {
                ipc_stopped_ok = {
                    let mut ipc = worker.ipc.lock().expect("ipc lock");
                    ipc.stop_session(sid).is_ok()
                };
                if let Ok(Some(creds)) = default_credential_store().load()
                    && let Ok(cred) = DeviceCredential::new(creds.device_token.clone())
                    && let Ok(client) = BackendClient::configured()
                {
                    let req = SessionStopRequest {
                        request_id: deterministic_request_uuid(&request_id),
                        session_id: deterministic_request_uuid(sid),
                    };
                    let _ = client.stop_session(&cred, &req);
                }
            }
            let record = snap.active_session.map(|sess| {
                let outcome = if !sess.forwarding_confirmed {
                    SessionOutcome::Provisional
                } else if sess.degraded_reason.is_some() {
                    SessionOutcome::Interrupted
                } else if ipc_stopped_ok {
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
            worker.emit_action(Action::SessionStopped { record });
        }
        SideEffect::InstallWindowsService => {
            let res = {
                let mut ipc = worker.ipc.lock().expect("ipc lock");
                ipc.install_setup()
            };
            match res {
                Ok(state) if state.installed && state.running => {
                    worker.emit_action(Action::SetupCompleted {
                        success: true,
                        error: None,
                    });
                }
                Ok(_) => {
                    worker.emit_action(Action::SetupCompleted {
                        success: false,
                        error: Some(
                            "Windows routing setup completed without an active service state."
                                .into(),
                        ),
                    });
                }
                Err(err) => {
                    worker.emit_action(Action::SetupCompleted {
                        success: false,
                        error: Some(redact_secrets(&err.message)),
                    });
                }
            }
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
            worker.emit_action(Action::AccessRefreshed(res));
        }
        SideEffect::RemoveRegisteredDevice { device_id } => {
            let res =
                remove_device_via_backend(&device_id, snap.account_access_fallback.devices.len());
            worker.emit_action(Action::DeviceRemovalFinished(res));
        }
        SideEffect::RefreshHomeAnalytics { days } => {
            match fetch_home_analytics(days, &snap.analytics_zone) {
                Ok(report) => worker.emit(WorkerEvent::HomeAnalyticsUpdated {
                    days,
                    result: Ok(report),
                }),
                Err((Some(ErrorCode::AuthRequired), _)) => {
                    worker.emit_action(Action::SessionExpired);
                }
                Err((_, err)) => worker.emit(WorkerEvent::HomeAnalyticsUpdated {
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

fn backend_origin_str() -> String {
    std::env::var("FLAGG_BACKEND_ORIGIN")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| {
            if cfg!(debug_assertions) {
                LOCAL_BACKEND_ORIGIN.to_owned()
            } else {
                PRODUCTION_BACKEND_ORIGIN.to_owned()
            }
        })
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

fn handle_google_oauth(worker: &Arc<WorkerContext>, snap: EffectContext) {
    worker.oauth_cancel.store(false, Ordering::Release);
    let listener = match LoopbackOAuthListener::bind("/oauth/callback") {
        Ok(l) => l,
        Err(_) => {
            worker.emit_action(Action::SignInFailedOffline);
            return;
        }
    };
    let origin = backend_origin_str();
    let Ok(auth_url) = listener.authorization_url(&origin, "/platform/oauth/google/desktop/", &[])
    else {
        worker.emit_action(Action::SignInFailedOffline);
        return;
    };
    if open_external_url(&auth_url).is_err() {
        worker.emit_action(Action::SignInFailedOffline);
        return;
    }
    let callback = match listener.wait_for_callback(Duration::from_secs(120), &worker.oauth_cancel)
    {
        Ok(cb) => cb,
        Err(routing::OAuthError::Cancelled | routing::OAuthError::AccessDenied) => {
            worker.emit_action(Action::CancelSignIn);
            return;
        }
        Err(_) => {
            worker.emit_action(Action::SignInFailedOffline);
            return;
        }
    };
    let Ok(backend) = BackendClient::configured() else {
        worker.emit_action(Action::SignInFailedOffline);
        return;
    };
    let peer_key = generate_ephemeral_peer_key();
    let Ok(exchanged) = backend.exchange_oauth_code(
        "/platform/api/v1/auth/desktop/exchange/",
        &callback,
        Some(&peer_key),
    ) else {
        worker.emit_action(Action::SignInFailedOffline);
        return;
    };

    let Some(access_token) = exchanged.access_token.as_deref() else {
        worker.emit_action(Action::SignInFailedOffline);
        return;
    };
    let Ok(secret) = SecretToken::new(access_token) else {
        worker.emit_action(Action::SignInFailedOffline);
        return;
    };
    let auth = AccountAuth::Bearer(secret);

    let (device_id, device_token) =
        match (exchanged.device_id.clone(), exchanged.credential.clone()) {
            (Some(id), Some(token)) if is_valid_device_token(&token) => (id, token),
            _ => {
                let enroll = backend.enroll_device(
                    &auth,
                    &DeviceEnrollRequest {
                        platform: "windows".into(),
                        peer_key: peer_key.clone(),
                        rotate: false,
                    },
                );
                match enroll {
                    Ok(dev) => (dev.device_id, dev.credential),
                    Err(_) => {
                        worker.emit_action(Action::SignInFailedOffline);
                        return;
                    }
                }
            }
        };

    if let Ok(creds) = StoredCredentials::new(
        exchanged.account_id.clone(),
        device_id,
        device_token,
        RefreshMetadata {
            wireguard_public_key: peer_key.clone(),
            token_key_version: 1,
            refresh_handle: Some(access_token.to_owned()),
            ..Default::default()
        },
    ) {
        let _ = default_credential_store().save(&creds);
    }

    let account = match backend.read_access_snapshot(&auth, Some(&peer_key)) {
        Ok(snapshot) => map_access_snapshot(&snapshot, &snap.account_access_fallback),
        Err(_) => AccountSnapshot {
            signed_in: true,
            account_id: exchanged.account_id,
            display_name: "Flagg account".into(),
            ..snap.account_access_fallback
        },
    };
    worker.emit_action(Action::SignInCompleted { account });
}

fn map_access_snapshot(src: &AccessSnapshot, fallback: &AccountSnapshot) -> AccountSnapshot {
    let free_secs = src
        .free_remaining_seconds
        .and_then(|s| u32::try_from(s.max(0)).ok())
        .unwrap_or(fallback.free_remaining_seconds);

    let entitlement = if src.is_paid_active_at(SystemTime::now()) {
        EntitlementState::PaidPass {
            plan_name: "Active pass".into(),
            days_total: 30,
            expires_at_label: src.paid_until.clone().unwrap_or_default(),
            remaining_hours: 24 * 7,
        }
    } else {
        EntitlementState::FreeTier {
            remaining_seconds: free_secs,
            total_seconds: state::FREE_ALLOWANCE_SECONDS,
        }
    };

    let devices: Vec<RegisteredDevice> = src
        .devices
        .iter()
        .filter(|d| d.revoked_at.is_none())
        .map(|d| RegisteredDevice {
            id: d.id.as_string(),
            label: if d.platform == "windows" {
                "Windows PC".into()
            } else {
                d.platform.clone()
            },
            platform: d.platform.clone(),
            last_active: "Synced".into(),
            is_current_pc: d.platform == "windows",
            active_session: false,
        })
        .collect();

    AccountSnapshot {
        signed_in: true,
        account_id: src.account_id.clone(),
        display_name: if src.email.is_empty() {
            fallback.display_name.clone()
        } else {
            src.email.clone()
        },
        entitlement,
        free_remaining_seconds: free_secs,
        devices: if devices.is_empty() {
            fallback.devices.clone()
        } else {
            devices
        },
        max_devices: u8::try_from(src.max_devices).unwrap_or(state::MAX_DEVICES),
        active_sessions_count: fallback.active_sessions_count,
        max_sessions: state::MAX_OPTIMIZED_SESSIONS,
        active_session_device: fallback.active_session_device.clone(),
        access_check: AccessCheckState::Confirmed {
            at_label: src.checked_at.clone(),
        },
        last_confirmed_at: Some(src.checked_at.clone()),
    }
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
                "Sign in with Google to verify your routing access.".to_owned(),
            )
        })?;
    let refresh_token = creds
        .refresh_metadata
        .refresh_handle
        .as_deref()
        .ok_or_else(|| {
            (
                ErrorCode::AuthRequired,
                "Sign in again to confirm updated passes on this PC.".to_owned(),
            )
        })?;
    let secret = SecretToken::new(refresh_token).map_err(|_| {
        (
            ErrorCode::AuthRequired,
            "Stored session expired.".to_owned(),
        )
    })?;
    let client = BackendClient::configured()
        .map_err(|msg| (ErrorCode::ServiceUnavailable, msg.to_owned()))?;
    let snapshot = client
        .read_access_snapshot(
            &AccountAuth::Bearer(secret),
            Some(&creds.refresh_metadata.wireguard_public_key),
        )
        .map_err(|e| (map_api_error_code(e.code), e.message.to_owned()))?;
    Ok(map_access_snapshot(&snapshot, fallback))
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

fn handle_route_check(
    worker: &Arc<WorkerContext>,
    attempt_id: u64,
    game_id: &str,
    game_name: &str,
    game_region: &str,
    relay_preference: RelayPreference,
) {
    let token = worker.register_route_cancel(attempt_id);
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

    let target = routes
        .candidates
        .first()
        .map(|c| c.comparable_target.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{game_id}-{game_region}"));
    let relay_ids: Vec<String> = routes
        .candidates
        .iter()
        .map(|c| c.relay_id.clone())
        .collect();

    let (direct_addr, relay_addrs) = resolve_probe_socket_addrs(&client, &routes.candidates);
    let config = PairedProbeConfig::default_for_target(&target);
    let mut transport = TcpProbeTransport::new(direct_addr, relay_addrs);
    let mut clock = SystemProbeClock::new();

    let measurement = match run_paired_probe_measurement(
        attempt_id,
        token.as_atomic(),
        &config,
        &relay_ids,
        &mut transport,
        &mut clock,
        |progress| {
            worker.emit(WorkerEvent::ProbeProgress {
                attempt_id: progress.attempt_id,
                completed: progress.completed_rounds as u32,
                total: progress.total_rounds as u32,
            });
        },
    ) {
        Ok(m) => m,
        Err(routing::ProbeError::Cancelled) => {
            worker.cancel_route(attempt_id);
            return;
        }
        Err(err) => {
            worker.cancel_route(attempt_id);
            worker.emit_action(Action::RouteFailure {
                attempt_id,
                phase: RoutingPhase::NoEvidence,
                code: ErrorCode::ServiceUnavailable,
                detail: err.to_string(),
            });
            return;
        }
    };

    let advisory = match evaluate_advisory_route(&routes.candidates, &measurement) {
        Ok(eval) => eval,
        Err(msg) => {
            worker.cancel_route(attempt_id);
            worker.emit_action(Action::RouteFailure {
                attempt_id,
                phase: RoutingPhase::NoEvidence,
                code: ErrorCode::ServiceUnavailable,
                detail: msg.to_owned(),
            });
            return;
        }
    };

    let _ = client.route_plan(
        game_id,
        &RoutePlanRequest {
            platform: "windows".into(),
            game_region: game_region.to_owned(),
            relay_preference: relay_preference.wire_value().to_owned(),
            revision: if routes.revision.is_empty() {
                "v1".into()
            } else {
                routes.revision.clone()
            },
            measurement,
        },
    );

    let (phase, direct_won) = match advisory.verdict {
        AdvisoryVerdict::RelayRecommended => (RoutingPhase::Ready, false),
        AdvisoryVerdict::DirectBest => (RoutingPhase::DirectBest, true),
        AdvisoryVerdict::InsufficientEvidence => (RoutingPhase::NoEvidence, true),
        AdvisoryVerdict::NoComparableRelay => (RoutingPhase::Unsupported, true),
    };

    let selected_candidate = advisory.selected_candidate.as_ref();
    let best_relay = advisory.best_compared_relay.as_ref();
    let comparison = RouteComparisonSnapshot {
        attempt_id,
        game_id: game_id.to_owned(),
        game_name: game_name.to_owned(),
        game_region: game_region.to_owned(),
        relay_id: selected_candidate.map(|c| c.relay_id.clone()),
        relay_label: selected_candidate.map(|c| routing::region_label(&c.relay_region).to_owned()),
        comparable_target: target,
        policy_revision: routes.revision,
        checked_at_label: "Checked just now".into(),
        direct: PathMetrics {
            median_ms: advisory.direct.median_ms.map(|v| v as f32),
            p95_ms: advisory.direct.p95_ms.map(f32::from),
            jitter_ms: advisory.direct.jitter_ms.map(|v| v as f32),
            sent: advisory.direct.sent,
            on_time_replies: advisory.direct.on_time_replies,
        },
        flagg: best_relay.map(|r| PathMetrics {
            median_ms: r.metrics.median_ms.map(|v| v as f32),
            p95_ms: r.metrics.p95_ms.map(f32::from),
            jitter_ms: r.metrics.jitter_ms.map(|v| v as f32),
            sent: r.metrics.sent,
            on_time_replies: r.metrics.on_time_replies,
        }),
        paired_diff_ms: advisory.paired_median_diff_ms.map(|v| v as f32),
        recommendation_reason: advisory.reason,
        direct_won,
        is_sample_data: false,
    };

    worker.cancel_route(attempt_id);
    worker.emit_action(Action::MeasurementFinished {
        attempt_id,
        comparison,
        phase,
    });
}

fn resolve_probe_socket_addrs(
    client: &RoutingClient,
    candidates: &[Candidate],
) -> (SocketAddr, HashMap<String, SocketAddr>) {
    let fallback: SocketAddr = "127.0.0.1:9".parse().expect("valid loopback addr");
    let mut relay_addrs = HashMap::new();
    let relays = client.relays_detailed().ok();
    for candidate in candidates {
        let resolved = relays
            .as_ref()
            .and_then(|dir| dir.nodes.iter().find(|n| n.id == candidate.relay_id))
            .and_then(|n| n.probe_url.as_deref())
            .and_then(socket_addr_from_url)
            .unwrap_or(fallback);
        relay_addrs.insert(candidate.relay_id.clone(), resolved);
    }
    (fallback, relay_addrs)
}

fn socket_addr_from_url(url: &str) -> Option<SocketAddr> {
    let without_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let authority = without_scheme.split('/').next()?;
    let host_port = if authority.contains(':') {
        authority.to_owned()
    } else if url.starts_with("https://") {
        format!("{authority}:443")
    } else {
        format!("{authority}:80")
    };
    host_port.to_socket_addrs().ok()?.next()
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
) {
    let Ok(Some(creds)) = default_credential_store().load() else {
        worker.emit_action(Action::RouteFailure {
            attempt_id,
            phase: RoutingPhase::ServiceUnavailable,
            code: ErrorCode::AuthRequired,
            detail: "Sign in before enabling Flagg routing.".into(),
        });
        return;
    };
    let Ok(cred) = DeviceCredential::new(creds.device_token.clone()) else {
        worker.emit_action(Action::RouteFailure {
            attempt_id,
            phase: RoutingPhase::ServiceUnavailable,
            code: ErrorCode::AuthRequired,
            detail: "Stored device credential is invalid. Sign in again.".into(),
        });
        return;
    };
    let Ok(backend) = BackendClient::configured() else {
        worker.emit_action(Action::RouteFailure {
            attempt_id,
            phase: RoutingPhase::ServiceUnavailable,
            code: ErrorCode::ServiceUnavailable,
            detail: "Backend service origin is invalid.".into(),
        });
        return;
    };

    let req = SessionStartRequest {
        request_id: deterministic_request_uuid(request_id),
        game_id: game_id.to_owned(),
        game_region: game_region.to_owned(),
        relay_id: relay_id.to_owned(),
    };
    let session_resp: SessionResponse = match backend.start_session(&cred, &req) {
        Ok(resp) => resp,
        Err(err) => {
            worker.emit_action(Action::RouteFailure {
                attempt_id,
                phase: RoutingPhase::ServiceUnavailable,
                code: map_api_error_code(err.code),
                detail: err.message.to_owned(),
            });
            return;
        }
    };

    let session_id = session_resp
        .session_id
        .clone()
        .unwrap_or_else(|| deterministic_request_uuid(request_id));
    let mut lease = session_resp
        .tunnel
        .as_ref()
        .map(|t| {
            format!(
                "endpoint={};addr={};key={}",
                t.endpoint, t.address, t.relay_public_key
            )
        })
        .unwrap_or_else(|| {
            format!(
                "session={session_id};relay={relay_id};state={}",
                session_resp.state
            )
        });
    if lease.trim().is_empty() {
        lease = format!("session={session_id};relay={relay_id}");
    }
    lease.truncate(crate::platform::MAX_LEASE_BYTES);

    let initial_pipe = {
        let mut ipc = worker.ipc.lock().expect("ipc lock");
        ipc.start_session(StartSessionPayload {
            session_id: session_id.clone(),
            game_id: game_id.to_owned(),
            game_region: game_region.to_owned(),
            relay_id: relay_id.to_owned(),
            profile_id: format!("windows-{game_id}"),
            game_profile_revision: 1,
            expected_service_epoch: expected_epoch.max(1),
            lease,
            relay_forwarding_acked: false,
            data_plane_probe_ok: false,
        })
    };

    let confirmed_state = match initial_pipe {
        Ok(state) if state.relay_forwarding_acked && state.data_plane_probe_ok => Ok(state),
        Ok(_) => {
            // W03/W06: Session starts in Starting; wait for relay forwarding ack + data-plane validation.
            let mut latest = None;
            let mut last_err = None;
            for _ in 0..10 {
                thread::sleep(Duration::from_millis(300));
                if let Ok(remote) = backend.session_status(&cred, &session_id)
                    && matches!(remote.state.as_str(), "stopped" | "failed" | "rejected")
                {
                    last_err = Some(remote.error.unwrap_or_else(|| {
                        "Relay session ended before forwarding confirmed.".into()
                    }));
                    break;
                }
                let polled = {
                    let mut ipc = worker.ipc.lock().expect("ipc lock");
                    ipc.recheck(&session_id).or_else(|_| ipc.get_state())
                };
                match polled {
                    Ok(state) if state.relay_forwarding_acked && state.data_plane_probe_ok => {
                        latest = Some(state);
                        break;
                    }
                    Ok(state) if !state.running || !state.driver_healthy => {
                        last_err = Some("Windows routing service stopped during startup.".into());
                        break;
                    }
                    Ok(_) => {}
                    Err(err) => {
                        last_err = Some(redact_secrets(&err.message));
                        break;
                    }
                }
            }
            if let Some(state) = latest {
                Ok(state)
            } else {
                let _ = {
                    let mut ipc = worker.ipc.lock().expect("ipc lock");
                    ipc.stop_session(&session_id)
                };
                let stop_req = SessionStopRequest {
                    request_id: deterministic_request_uuid(&format!("abort-{request_id}")),
                    session_id: session_id.clone(),
                };
                let _ = backend.stop_session(&cred, &stop_req);
                Err(last_err.unwrap_or_else(|| {
                    "Relay forwarding and data-plane validation timed out before confirming.".into()
                }))
            }
        }
        Err(err) => Err(redact_secrets(&err.message)),
    };

    match confirmed_state {
        Ok(_state) => {
            let now = Instant::now();
            let billing_basis = match session_resp.billing_basis.as_deref() {
                Some("paid_pass" | "paid") => BillingBasis::PaidPass,
                _ => BillingBasis::Free,
            };
            let relay_label = if relay_id.starts_with("in") {
                "India · Bengaluru".to_owned()
            } else {
                "Singapore".to_owned()
            };
            worker.emit_action(Action::SessionConfirmed {
                attempt_id,
                session: ActiveSessionState {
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
                    billing_basis,
                    process_verified: true,
                    degraded_reason: None,
                    reconnecting_reason: None,
                    five_min_warning_shown: false,
                    five_min_warning_dismissed: false,
                },
            });
        }
        Err(detail) => {
            worker.emit_action(Action::RouteFailure {
                attempt_id,
                phase: RoutingPhase::ServiceUnavailable,
                code: ErrorCode::ServiceUnavailable,
                detail,
            });
        }
    }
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
