use std::time::SystemTime;

use serde::Serialize;
use serde_json::{Value, json};

use crate::{
    platform::{default_credential_store, load_telemetry_queue, save_telemetry_queue},
    routing::{BackendClient, DeviceCredential, format_rfc3339_utc, generate_request_id},
    state::{Action, AppState, ConnectionSample, PathMetrics, RoutingPhase},
};

const BATCH_SIZE: usize = 32;
const QUEUE_SIZE: usize = 512;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub event_id: String,
    attempt_id: String,
    observed_at: String,
    game_id: String,
    game_region: String,
    kind: &'static str,
    data: Value,
}

impl Event {
    fn new(
        attempt: &str,
        game_id: &str,
        region: &str,
        kind: &'static str,
        data: Value,
    ) -> Option<Self> {
        Some(Self {
            event_id: generate_request_id().ok()?,
            attempt_id: attempt.to_owned(),
            observed_at: format_rfc3339_utc(SystemTime::now()),
            game_id: game_id.to_owned(),
            game_region: region.to_owned(),
            kind,
            data,
        })
    }
}

fn metrics(path: &PathMetrics) -> Value {
    json!({
        "medianMs": path.median_ms,
        "p95Ms": path.p95_ms,
        "jitterMs": path.jitter_ms,
        "sent": path.sent,
        "replies": path.on_time_replies,
    })
}

pub fn check_result(attempt: &str, state: &AppState, action: &Action) -> Option<Event> {
    let Action::MeasurementFinished {
        attempt_id,
        comparison,
        phase,
    } = action
    else {
        return None;
    };
    if *attempt_id != state.routing.attempt_id || comparison.is_sample_data {
        return None;
    }
    let outcome = match phase {
        RoutingPhase::Ready => "relay_selected",
        RoutingPhase::DirectBest => "direct_selected",
        RoutingPhase::NoEvidence => "insufficient",
        RoutingPhase::Unsupported => "unavailable",
        _ => return None,
    };
    Event::new(
        attempt,
        &comparison.game_id,
        &comparison.game_region,
        "route_check",
        json!({
            "target": comparison.comparable_target, "revision": comparison.policy_revision,
            "relayId": comparison.relay_id, "outcome": outcome,
            "direct": metrics(&comparison.direct), "relay": comparison.flagg.as_ref().map(metrics),
        }),
    )
}

pub fn observation(attempt: &str, state: &AppState, transition: Option<&str>) -> Option<Event> {
    let (game, region, relay, seconds) = if let Some(session) = &state.routing.direct_session {
        (
            session.game_id.as_str(),
            session.game_region.as_str(),
            None,
            session.started_at.elapsed().as_secs(),
        )
    } else if let Some(session) = &state.routing.active_session {
        (
            session.game_id.as_str(),
            session.game_region.as_str(),
            Some(session.relay_id.as_str()),
            u64::from(session.elapsed_seconds),
        )
    } else {
        (
            state.selection.game_id.as_deref()?,
            state.selection.game_region.as_str(),
            None,
            0,
        )
    };
    let seconds = seconds.min(604800);
    if let Some(status) = transition {
        return Event::new(
            attempt,
            game,
            region,
            "transition",
            json!({
                "status": status, "relayId": relay, "seconds": seconds,
            }),
        );
    }
    let (status, rtt) = match state.routing.connection_sample? {
        ConnectionSample::ServiceResponse { ms } => ("service_response", Some(ms)),
        ConnectionSample::ServiceUnreachable => ("service_unreachable", None),
        ConnectionSample::ForwardingConfirmed | ConnectionSample::RelayPackets { .. } => {
            ("forwarding_confirmed", None)
        }
        ConnectionSample::ForwardingUnconfirmed => ("forwarding_unconfirmed", None),
    };
    Event::new(
        attempt,
        game,
        region,
        "sample",
        json!({
            "status": status, "serviceRttMs": rtt, "path": if relay.is_some() { "relay" } else { "direct" },
            "relayId": relay, "seconds": seconds,
        }),
    )
}

/// Single worker owns disk and uploads so retries cannot reorder or overwrite the outbox.
pub enum Job {
    Upload {
        account_id: String,
        event: Option<Event>,
    },
    Clear {
        account_id: String,
    },
}

pub fn run_job(job: Job) {
    let account_id = match &job {
        Job::Upload { account_id, .. } | Job::Clear { account_id } => account_id,
    };
    let Ok(Some(stored)) = default_credential_store().load() else {
        return;
    };
    if &stored.account_id != account_id {
        return;
    }
    let Job::Upload { event, .. } = job else {
        let _ = save_telemetry_queue(&stored.device_id, &[]);
        return;
    };
    let mut queue: Vec<Value> = load_telemetry_queue(&stored.device_id)
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let now = SystemTime::now();
    queue.retain(|value| {
        value
            .get("observedAt")
            .and_then(Value::as_str)
            .and_then(crate::routing::parse_rfc3339_utc)
            .is_some_and(|at| now.duration_since(at).unwrap_or_default().as_secs() < 29 * 86400)
    });
    if let Some(event) = event.and_then(|event| serde_json::to_value(event).ok()) {
        if queue.len() >= QUEUE_SIZE {
            queue.remove(0);
        }
        queue.push(event);
    }
    if queue.is_empty() {
        let _ = save_telemetry_queue(&stored.device_id, &[]);
        return;
    }
    if let Ok(bytes) = serde_json::to_vec(&queue) {
        let _ = save_telemetry_queue(&stored.device_id, &bytes);
    }
    let (Ok(client), Ok(credential)) = (
        BackendClient::configured(),
        DeviceCredential::new(stored.device_token.clone()),
    ) else {
        return;
    };
    let size = queue.len().min(BATCH_SIZE);
    match client.post_telemetry(&credential, &queue[..size]) {
        Ok(()) => {}
        // Send individual rows after a bad batch so one incompatible row cannot
        // prevent subsequent observations from reaching the server.
        Err(error) if error.status == Some(400) => {
            let mut remove = 0;
            for row in &queue[..size] {
                match client.post_telemetry(&credential, std::slice::from_ref(row)) {
                    Ok(()) => remove += 1,
                    Err(error) if error.status == Some(400) => remove += 1,
                    Err(_) => break,
                }
            }
            queue.drain(..remove);
            if let Ok(bytes) = serde_json::to_vec(&queue) {
                let _ = save_telemetry_queue(&stored.device_id, &bytes);
            }
            return;
        }
        Err(_) => return,
    }
    queue.drain(..size);
    if let Ok(bytes) = serde_json::to_vec(&queue) {
        let _ = save_telemetry_queue(&stored.device_id, &bytes);
    }
}
