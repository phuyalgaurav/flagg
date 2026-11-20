use std::time::Duration;

use serde::Deserialize;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

#[derive(Deserialize)]
pub struct RegionDirectory {
    pub nodes: Vec<Relay>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Relay {
    pub label: String,
    pub id: String,
    pub agent_reporting: bool,
}

pub fn fetch(origin: &str) -> Result<RegionDirectory, String> {
    if !cfg!(debug_assertions) && !origin.starts_with("https://") {
        return Err("A release build requires an HTTPS routing origin.".to_owned());
    }
    let endpoint = format!("{}/v1/regions", origin.trim_end_matches('/'));
    let client: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(4)))
        .max_redirects(0)
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into();
    let mut response = client
        .get(&endpoint)
        .call()
        .map_err(|_| "The relay directory could not be reached.".to_owned())?;
    response
        .body_mut()
        .with_config()
        .limit(32 * 1024)
        .read_json()
        .map_err(|_| "The relay directory returned an unexpected response.".to_owned())
}
