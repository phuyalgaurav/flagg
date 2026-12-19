use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt, fs,
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    sync::{Arc, Mutex},
};

use serde::{Deserialize, Serialize};

use crate::{
    catalog::{GameInstallHint, LauncherKind, all_install_hints, install_hint},
    routing::{checked_segment, is_valid_device_token, redact_secrets},
    state::{
        AppState, DiagnosticsExportOutcome, ErrorCode, InstalledGameInfo, Preferences,
        RouteComparisonSnapshot, RoutingPhase,
    },
};

/// IPC protocol version supported by the Flagg desktop client and Windows routing service.
pub const IPC_PROTOCOL_VERSION: u32 = 1;

/// Strict 64 KiB cap on any single named-pipe IPC frame (`W04`).
pub const MAX_IPC_FRAME_BYTES: usize = 64 * 1024;

/// Maximum lease envelope payload size permitted inside `StartSession` IPC requests.
pub const MAX_LEASE_BYTES: usize = 17 * 1024;

/// Maximum size for launcher manifest files read during bounded discovery.
const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;

/// Windows privileged service named pipe endpoint (`W04`).
pub const WINDOWS_NAMED_PIPE_PATH: &str = r"\\.\pipe\FlaggRoutingService";

/// Maximum number of privileged request IDs retained for replay rejection.
#[allow(dead_code)]
const MAX_REPLAY_WINDOW: usize = 1024;

/// Error domain for Windows platform, IPC, credential, discovery, and diagnostics operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum PlatformErrorKind {
    ServiceUnavailable,
    PermissionRequired,
    SessionConflict,
    AuthRequired,
    InvalidFrame,
    UnknownCommand,
    RejectedArgument,
    ReplayedRequest,
    EpochMismatch,
    UpdateRejected,
    CredentialError,
    DiscoveryError,
    IoError,
}

/// Structured platform error with optional mapping to a `W08` actionable error code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlatformError {
    pub kind: PlatformErrorKind,
    pub message: String,
    pub actionable: Option<ErrorCode>,
}

impl PlatformError {
    pub fn new(
        kind: PlatformErrorKind,
        message: impl Into<String>,
        actionable: Option<ErrorCode>,
    ) -> Self {
        Self {
            kind,
            message: redact_diagnostics_text(&message.into()),
            actionable,
        }
    }

    pub fn service_unavailable(message: impl Into<String>) -> Self {
        Self::new(
            PlatformErrorKind::ServiceUnavailable,
            message,
            Some(ErrorCode::ServiceUnavailable),
        )
    }

    pub fn permission_required(message: impl Into<String>) -> Self {
        Self::new(
            PlatformErrorKind::PermissionRequired,
            message,
            Some(ErrorCode::ServiceUnavailable),
        )
    }

    pub fn session_conflict(message: impl Into<String>) -> Self {
        Self::new(
            PlatformErrorKind::SessionConflict,
            message,
            Some(ErrorCode::SessionConflict),
        )
    }

    #[allow(dead_code)]
    pub fn auth_required(message: impl Into<String>) -> Self {
        Self::new(
            PlatformErrorKind::AuthRequired,
            message,
            Some(ErrorCode::AuthRequired),
        )
    }
}

impl fmt::Display for PlatformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PlatformError {}

// ============================================================================
// Protected Credential Store (`W04`)
// ============================================================================

/// Non-secret refresh & enrollment metadata associated with a device bearer credential.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefreshMetadata {
    pub enrolled_at_unix: u64,
    pub last_refreshed_unix: u64,
    pub expires_at_unix: Option<u64>,
    pub wireguard_public_key: String,
    pub token_key_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_handle: Option<String>,
}

impl Default for RefreshMetadata {
    fn default() -> Self {
        Self {
            enrolled_at_unix: 0,
            last_refreshed_unix: 0,
            expires_at_unix: None,
            wireguard_public_key: String::new(),
            token_key_version: 1,
            refresh_handle: None,
        }
    }
}

impl fmt::Debug for RefreshMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RefreshMetadata")
            .field("enrolled_at_unix", &self.enrolled_at_unix)
            .field("last_refreshed_unix", &self.last_refreshed_unix)
            .field("expires_at_unix", &self.expires_at_unix)
            .field("wireguard_public_key", &self.wireguard_public_key)
            .field("token_key_version", &self.token_key_version)
            .field(
                "refresh_handle",
                &self.refresh_handle.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

/// Device bearer credential (`frt1_...`) & refresh metadata scoped to the signed-in OS user.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredCredentials {
    pub account_id: String,
    pub os_user_scope: String,
    pub device_id: String,
    pub device_token: String,
    pub refresh_metadata: RefreshMetadata,
}

impl StoredCredentials {
    /// Creates validated credentials scoped to the current OS user.
    pub fn new(
        account_id: impl Into<String>,
        device_id: impl Into<String>,
        device_token: impl Into<String>,
        refresh_metadata: RefreshMetadata,
    ) -> Result<Self, PlatformError> {
        let account_id = account_id.into();
        let device_id = device_id.into();
        let device_token = device_token.into();
        if account_id.trim().is_empty() || device_id.trim().is_empty() {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Account ID and device ID must not be empty.",
                Some(ErrorCode::AuthRequired),
            ));
        }
        if !is_valid_device_token(&device_token) {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Device credential must match frt1_<43-char-token>.",
                Some(ErrorCode::AuthRequired),
            ));
        }
        Ok(Self {
            account_id,
            os_user_scope: current_os_user_scope(),
            device_id,
            device_token,
            refresh_metadata,
        })
    }

    /// Wipes sensitive secret buffers in memory on sign-out or account switch.
    pub fn wipe(&mut self) {
        zeroize_string(&mut self.device_token);
        if let Some(handle) = self.refresh_metadata.refresh_handle.as_mut() {
            zeroize_string(handle);
        }
        self.refresh_metadata.refresh_handle = None;
        zeroize_string(&mut self.account_id);
        zeroize_string(&mut self.device_id);
        zeroize_string(&mut self.os_user_scope);
        zeroize_string(&mut self.refresh_metadata.wireguard_public_key);
    }
}

impl Drop for StoredCredentials {
    fn drop(&mut self) {
        self.wipe();
    }
}

impl fmt::Debug for StoredCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoredCredentials")
            .field("account_id", &self.account_id)
            .field("os_user_scope", &self.os_user_scope)
            .field("device_id", &self.device_id)
            .field("device_token", &"frt1_[REDACTED]")
            .field("refresh_metadata", &self.refresh_metadata)
            .finish()
    }
}

impl fmt::Display for StoredCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "StoredCredentials(account={}, device={}, token=frt1_[REDACTED])",
            self.account_id, self.device_id
        )
    }
}

fn zeroize_string(value: &mut String) {
    let mut bytes = std::mem::take(value).into_bytes();
    bytes.fill(0);
}

/// Protected local storage contract for device credentials (`W04`).
pub trait CredentialStore: Send + Sync {
    fn load(&self) -> Result<Option<StoredCredentials>, PlatformError>;
    fn save(&self, creds: &StoredCredentials) -> Result<(), PlatformError>;
    fn clear(&self) -> Result<(), PlatformError>;
}

/// Clears any prior account's credentials before storing credentials for a newly signed-in account.
#[allow(dead_code)]
pub fn switch_account_credentials(
    store: &dyn CredentialStore,
    new_creds: &StoredCredentials,
) -> Result<(), PlatformError> {
    store.clear()?;
    store.save(new_creds)
}

/// Thread-safe in-memory credential store for deterministic tests and ephemeral runs.
#[derive(Default)]
pub struct MemoryCredentialStore {
    inner: Mutex<Option<StoredCredentials>>,
}

impl MemoryCredentialStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl CredentialStore for MemoryCredentialStore {
    fn load(&self) -> Result<Option<StoredCredentials>, PlatformError> {
        let guard = self.inner.lock().map_err(|_| {
            PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Credential store lock poisoned.",
                None,
            )
        })?;
        Ok(guard.clone())
    }

    fn save(&self, creds: &StoredCredentials) -> Result<(), PlatformError> {
        if !is_valid_device_token(&creds.device_token) {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Refusing to persist malformed device token.",
                Some(ErrorCode::AuthRequired),
            ));
        }
        let mut guard = self.inner.lock().map_err(|_| {
            PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Credential store lock poisoned.",
                None,
            )
        })?;
        if let Some(existing) = guard.as_mut() {
            existing.wipe();
        }
        *guard = Some(creds.clone());
        Ok(())
    }

    fn clear(&self) -> Result<(), PlatformError> {
        let mut guard = self.inner.lock().map_err(|_| {
            PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Credential store lock poisoned.",
                None,
            )
        })?;
        if let Some(existing) = guard.as_mut() {
            existing.wipe();
        }
        *guard = None;
        Ok(())
    }
}

/// OS-backed protected credential store.
///
/// - On Windows: encrypts payload with user-scoped Windows DPAPI (`CryptProtectData` without
///   `CRYPTPROTECT_LOCAL_MACHINE`) under `%LOCALAPPDATA%\Flagg\credentials`.
/// - On Unix/macOS: stores under `$XDG_CONFIG_HOME/flagg/credentials` (or `$HOME/.config/...`)
///   with strict `0700` directory and `0600` file permissions, failing closed if permissions widen.
pub struct OsCredentialStore {
    dir: PathBuf,
    expected_os_user: String,
}

impl OsCredentialStore {
    /// Resolves the default user-scoped Flagg credential directory for the current OS user.
    pub fn default_user_store() -> Result<Self, PlatformError> {
        let base = flagg_user_data_dir()?;
        Ok(Self {
            dir: base.join("credentials"),
            expected_os_user: current_os_user_scope(),
        })
    }

    /// Creates an OS credential store rooted at a caller-specified directory (used by tests).
    #[allow(dead_code)]
    pub fn with_dir(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            expected_os_user: current_os_user_scope(),
        }
    }

    /// Returns the path of the protected credential file on disk.
    pub fn file_path(&self) -> PathBuf {
        #[cfg(target_os = "windows")]
        {
            self.dir.join("device-credential.dpapi")
        }
        #[cfg(not(target_os = "windows"))]
        {
            self.dir.join("device-credential.json")
        }
    }
}

impl CredentialStore for OsCredentialStore {
    fn load(&self) -> Result<Option<StoredCredentials>, PlatformError> {
        let path = self.file_path();
        if !path.exists() {
            return Ok(None);
        }

        #[cfg(unix)]
        verify_unix_user_only_permissions(&path)?;

        let raw = fs::read(&path).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::CredentialError,
                format!("Failed to read local credential store: {err}"),
                Some(ErrorCode::AuthRequired),
            )
        })?;

        #[cfg(target_os = "windows")]
        let mut plaintext = win_dpapi::unprotect(&raw)?;

        #[cfg(not(target_os = "windows"))]
        let mut plaintext = raw;

        let parsed: StoredCredentials = serde_json::from_slice(&plaintext).map_err(|_| {
            plaintext.fill(0);
            PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Stored credential envelope is invalid or corrupted.",
                Some(ErrorCode::AuthRequired),
            )
        })?;
        plaintext.fill(0);

        if parsed.os_user_scope != self.expected_os_user {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Stored credentials belong to a different OS user session.",
                Some(ErrorCode::AuthRequired),
            ));
        }
        if !is_valid_device_token(&parsed.device_token) {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Stored device token failed validation.",
                Some(ErrorCode::AuthRequired),
            ));
        }
        Ok(Some(parsed))
    }

    fn save(&self, creds: &StoredCredentials) -> Result<(), PlatformError> {
        if !is_valid_device_token(&creds.device_token) {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Cannot save invalid device token.",
                Some(ErrorCode::AuthRequired),
            ));
        }
        if creds.account_id.trim().is_empty() || creds.device_id.trim().is_empty() {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Account ID and device ID are required.",
                Some(ErrorCode::AuthRequired),
            ));
        }

        let mut scoped = creds.clone();
        scoped.os_user_scope = self.expected_os_user.clone();

        ensure_private_dir(&self.dir)?;
        let json_bytes = serde_json::to_vec(&scoped).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::CredentialError,
                format!("Failed to serialize credential state: {err}"),
                None,
            )
        })?;

        #[cfg(target_os = "windows")]
        let disk_bytes = {
            let mut plain = json_bytes;
            let encrypted = win_dpapi::protect(&plain);
            plain.fill(0);
            encrypted?
        };

        #[cfg(not(target_os = "windows"))]
        let mut disk_bytes = json_bytes;

        let target = self.file_path();
        let res = write_private_atomic(&target, &disk_bytes);

        #[cfg(not(target_os = "windows"))]
        disk_bytes.fill(0);

        res
    }

    fn clear(&self) -> Result<(), PlatformError> {
        let path = self.file_path();
        if path.exists() {
            if let Ok(meta) = fs::metadata(&path) {
                let len = usize::try_from(meta.len()).unwrap_or(4096).min(1024 * 1024);
                if let Ok(mut file) = fs::OpenOptions::new().write(true).open(&path) {
                    let zeros = vec![0u8; len.max(64)];
                    let _ = file.write_all(&zeros);
                    let _ = file.sync_all();
                }
            }
            fs::remove_file(&path).map_err(|err| {
                PlatformError::new(
                    PlatformErrorKind::CredentialError,
                    format!("Failed to wipe local credential file: {err}"),
                    None,
                )
            })?;
        }
        let tmp = temp_sibling_path(&path);
        if tmp.exists() {
            let _ = fs::remove_file(tmp);
        }
        Ok(())
    }
}

/// Returns the default OS credential store, falling back to an in-memory store if OS config paths are unavailable.
pub fn default_credential_store() -> Box<dyn CredentialStore> {
    match OsCredentialStore::default_user_store() {
        Ok(store) => Box::new(store),
        Err(_) => Box::new(MemoryCredentialStore::new()),
    }
}

fn current_os_user_scope() -> String {
    #[cfg(target_os = "windows")]
    {
        let domain = std::env::var("USERDOMAIN").unwrap_or_default();
        let user = std::env::var("USERNAME").unwrap_or_else(|_| "windows-user".into());
        if domain.is_empty() {
            user
        } else {
            format!("{domain}\\{user}")
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("USER")
            .or_else(|_| std::env::var("LOGNAME"))
            .unwrap_or_else(|_| "local-user".into())
    }
}

fn telemetry_path(device_id: &str) -> Result<PathBuf, PlatformError> {
    if device_id.len() != 36
        || !device_id
            .bytes()
            .all(|character| character == b'-' || character.is_ascii_hexdigit())
    {
        return Err(PlatformError::service_unavailable(
            "Invalid telemetry device identity.",
        ));
    }
    let directory = flagg_user_data_dir()?;
    ensure_private_dir(&directory)?;
    Ok(directory.join(format!("telemetry-{device_id}.json")))
}

pub fn load_telemetry_queue(device_id: &str) -> Option<Vec<u8>> {
    let path = telemetry_path(device_id).ok()?;
    read_bounded_utf8(&path, 1024 * 1024)
        .ok()
        .map(String::into_bytes)
}

pub fn save_telemetry_queue(device_id: &str, bytes: &[u8]) -> Result<(), PlatformError> {
    let path = telemetry_path(device_id)?;
    if bytes.is_empty() {
        if path.exists() {
            fs::remove_file(path).map_err(|_| {
                PlatformError::service_unavailable("Could not clear local telemetry.")
            })?;
        }
        return Ok(());
    }
    write_private_atomic(&path, bytes)
}

fn flagg_user_data_dir() -> Result<PathBuf, PlatformError> {
    #[cfg(target_os = "windows")]
    {
        let local_app_data = std::env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("USERPROFILE")
                    .filter(|v| !v.is_empty())
                    .map(|p| PathBuf::from(p).join("AppData").join("Local"))
            })
            .ok_or_else(|| {
                PlatformError::new(
                    PlatformErrorKind::CredentialError,
                    "Windows LOCALAPPDATA path is unavailable.",
                    None,
                )
            })?;
        if !local_app_data.is_absolute() {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Windows LOCALAPPDATA must be an absolute path.",
                None,
            ));
        }
        Ok(local_app_data.join("Flagg"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .filter(|v| !v.is_empty())
                    .map(|h| PathBuf::from(h).join(".config"))
            })
            .ok_or_else(|| {
                PlatformError::new(
                    PlatformErrorKind::CredentialError,
                    "User config directory is unavailable.",
                    None,
                )
            })?;
        if !base.is_absolute() {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "User config directory must be an absolute path.",
                None,
            ));
        }
        Ok(base.join("flagg"))
    }
}

fn ensure_private_dir(dir: &Path) -> Result<(), PlatformError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        if !dir.exists() {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)
                .map_err(|err| {
                    PlatformError::new(
                        PlatformErrorKind::IoError,
                        format!("Could not create private directory: {err}"),
                        None,
                    )
                })?;
        }
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Could not set private directory permissions: {err}"),
                None,
            )
        })?;
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(dir).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Could not create Flagg data directory: {err}"),
                None,
            )
        })?;
    }
    Ok(())
}

#[cfg(unix)]
fn verify_unix_user_only_permissions(path: &Path) -> Result<(), PlatformError> {
    use std::os::unix::fs::PermissionsExt;
    let meta = fs::metadata(path).map_err(|err| {
        PlatformError::new(
            PlatformErrorKind::CredentialError,
            format!("Unable to inspect credential permissions: {err}"),
            Some(ErrorCode::AuthRequired),
        )
    })?;
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(PlatformError::new(
            PlatformErrorKind::CredentialError,
            "Refusing to load credential file with group/world permissions.",
            Some(ErrorCode::AuthRequired),
        ));
    }
    Ok(())
}

fn temp_sibling_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_else(|| "flagg-temp".into());
    name.push(".tmp");
    path.with_file_name(name)
}

fn write_private_atomic(target: &Path, data: &[u8]) -> Result<(), PlatformError> {
    let tmp = temp_sibling_path(target);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut file = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)
            .map_err(|err| {
                PlatformError::new(
                    PlatformErrorKind::IoError,
                    format!("Could not open private file for write: {err}"),
                    None,
                )
            })?;
        file.write_all(data).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Could not write private file: {err}"),
                None,
            )
        })?;
        file.sync_all().map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Could not flush private file: {err}"),
                None,
            )
        })?;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600)).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Could not restrict private file permissions: {err}"),
                None,
            )
        })?;
    }
    #[cfg(not(unix))]
    {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&tmp)
            .map_err(|err| {
                PlatformError::new(
                    PlatformErrorKind::IoError,
                    format!("Could not open protected file for write: {err}"),
                    None,
                )
            })?;
        file.write_all(data).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Could not write protected file: {err}"),
                None,
            )
        })?;
        file.sync_all().map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Could not flush protected file: {err}"),
                None,
            )
        })?;
    }

    fs::rename(&tmp, target).map_err(|err| {
        let _ = fs::remove_file(&tmp);
        PlatformError::new(
            PlatformErrorKind::IoError,
            format!("Could not commit protected file write: {err}"),
            None,
        )
    })
}

#[cfg(target_os = "windows")]
mod win_dpapi {
    use core::ffi::c_void;
    use std::ptr;

    use super::{PlatformError, PlatformErrorKind};
    use crate::state::ErrorCode;

    #[repr(C)]
    struct CryptIntegerBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;
    const ENTROPY: &[u8] = b"flagg-desktop-credentials-v1";

    #[link(name = "crypt32")]
    unsafe extern "system" {
        fn CryptProtectData(
            p_data_in: *const CryptIntegerBlob,
            sz_data_descr: *const u16,
            p_optional_entropy: *const CryptIntegerBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut CryptIntegerBlob,
        ) -> i32;

        fn CryptUnprotectData(
            p_data_in: *const CryptIntegerBlob,
            ppsz_data_descr: *mut *mut u16,
            p_optional_entropy: *const CryptIntegerBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut CryptIntegerBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    }

    pub(super) fn protect(plaintext: &[u8]) -> Result<Vec<u8>, PlatformError> {
        let mut input = plaintext.to_vec();
        let data_in = CryptIntegerBlob {
            cb_data: u32::try_from(input.len()).map_err(|_| {
                PlatformError::new(
                    PlatformErrorKind::CredentialError,
                    "Credential payload exceeds DPAPI bounds.",
                    None,
                )
            })?,
            pb_data: input.as_mut_ptr(),
        };
        let mut entropy = ENTROPY.to_vec();
        let entropy_blob = CryptIntegerBlob {
            cb_data: entropy.len() as u32,
            pb_data: entropy.as_mut_ptr(),
        };
        let mut data_out = CryptIntegerBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };

        // SAFETY: All pointers reference valid buffers for the duration of CryptProtectData,
        // and CRYPTPROTECT_LOCAL_MACHINE is omitted so encryption stays scoped to the current user.
        let ok = unsafe {
            CryptProtectData(
                &data_in,
                ptr::null(),
                &entropy_blob,
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut data_out,
            )
        };
        input.fill(0);

        if ok == 0 || data_out.pb_data.is_null() {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Windows protected credential encryption failed.",
                Some(ErrorCode::AuthRequired),
            ));
        }

        // SAFETY: CryptProtectData succeeded and populated data_out.pb_data for data_out.cb_data bytes.
        let out = unsafe {
            let slice = std::slice::from_raw_parts(data_out.pb_data, data_out.cb_data as usize);
            let copy = slice.to_vec();
            LocalFree(data_out.pb_data.cast::<c_void>());
            copy
        };
        Ok(out)
    }

    pub(super) fn unprotect(ciphertext: &[u8]) -> Result<Vec<u8>, PlatformError> {
        let mut input = ciphertext.to_vec();
        let data_in = CryptIntegerBlob {
            cb_data: u32::try_from(input.len()).map_err(|_| {
                PlatformError::new(
                    PlatformErrorKind::CredentialError,
                    "Stored DPAPI credential payload is too large.",
                    Some(ErrorCode::AuthRequired),
                )
            })?,
            pb_data: input.as_mut_ptr(),
        };
        let mut entropy = ENTROPY.to_vec();
        let entropy_blob = CryptIntegerBlob {
            cb_data: entropy.len() as u32,
            pb_data: entropy.as_mut_ptr(),
        };
        let mut data_out = CryptIntegerBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };

        // SAFETY: All pointers reference valid buffers for the duration of CryptUnprotectData.
        let ok = unsafe {
            CryptUnprotectData(
                &data_in,
                ptr::null_mut(),
                &entropy_blob,
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut data_out,
            )
        };
        if ok == 0 || data_out.pb_data.is_null() {
            return Err(PlatformError::new(
                PlatformErrorKind::CredentialError,
                "Windows protected credential decryption failed for the active user.",
                Some(ErrorCode::AuthRequired),
            ));
        }

        // SAFETY: CryptUnprotectData succeeded; copy plaintext out, zeroize OS buffer, and free via LocalFree.
        let out = unsafe {
            let slice = std::slice::from_raw_parts_mut(data_out.pb_data, data_out.cb_data as usize);
            let copy = slice.to_vec();
            slice.fill(0);
            LocalFree(data_out.pb_data.cast::<c_void>());
            copy
        };
        Ok(out)
    }
}

// ============================================================================
// Privileged Windows Service Named Pipe IPC Client & Local Broker (`W04`/`W09`)
// ============================================================================

/// Strictly allowlisted service IPC commands (`W04` — no shell or arbitrary execution command).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IpcCommand {
    GetState,
    InstallSetup,
    CompareRoutes,
    CancelComparison,
    StartSession,
    RenewSession,
    Recheck,
    StopSession,
    RepairService,
    CheckUpdate,
    ApplyUpdate,
}

impl IpcCommand {
    #[allow(dead_code)]
    pub fn is_privileged_mutation(self) -> bool {
        matches!(
            self,
            Self::InstallSetup
                | Self::StartSession
                | Self::RenewSession
                | Self::StopSession
                | Self::RepairService
                | Self::ApplyUpdate
        )
    }
}

/// Protocol v1 JSON request envelope (`{"protocol":1,"request_id":"...","command":"...","payload":{...}}`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IpcRequestEnvelope {
    pub protocol: u32,
    pub request_id: String,
    pub command: IpcCommand,
    pub payload: serde_json::Value,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GetStatePayload {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstallSetupPayload {
    #[serde(default)]
    pub expected_service_epoch: Option<u64>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompareRoutesPayload {
    pub attempt_id: String,
    pub round: u8,
    pub authorizations: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartSessionPayload {
    pub session_id: String,
    pub game_id: String,
    pub game_region: String,
    pub relay_id: String,
    pub profile_id: String,
    pub game_profile_revision: u64,
    pub expected_service_epoch: u64,
    pub lease: String,
    pub relay_forwarding_acked: bool,
    pub data_plane_probe_ok: bool,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenewSessionPayload {
    pub session_id: String,
    pub expected_service_epoch: u64,
    pub client_grant: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecheckPayload {
    pub session_id: String,
    pub expected_service_epoch: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StopSessionPayload {
    pub session_id: String,
    pub expected_service_epoch: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepairServicePayload {
    #[serde(default)]
    pub expected_service_epoch: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckUpdatePayload {
    pub current_version: String,
    pub current_release_sequence: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyUpdatePayload {
    pub target_version: String,
    pub release_sequence: u64,
    pub rollback_floor_sequence: u64,
    pub artifact_sha256: String,
    pub publisher_verified: bool,
    pub signature_verified: bool,
    pub compatible: bool,
    pub expected_service_epoch: u64,
}

/// Authoritative service state returned by `GetState` and IPC mutations/events.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServicePipeState {
    pub installed: bool,
    pub running: bool,
    pub driver_healthy: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_public_key: Option<String>,
    #[serde(default)]
    pub probe_capability: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relay_game_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forwarded_packets: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received_packets: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traffic_details: Option<crate::state::RelayTrafficDetails>,
    pub phase: RoutingPhase,
    pub active_session_id: Option<String>,
    pub active_game_id: Option<String>,
    pub active_relay_id: Option<String>,
    pub relay_forwarding_acked: bool,
    pub data_plane_probe_ok: bool,
    pub service_version: String,
    pub release_sequence: u64,
    pub rollback_floor_sequence: u64,
    pub last_error: Option<ErrorCode>,
}

impl Default for ServicePipeState {
    fn default() -> Self {
        Self {
            installed: true,
            running: true,
            driver_healthy: true,
            device_public_key: None,
            probe_capability: None,
            relay_game_ids: Vec::new(),
            forwarded_packets: None,
            received_packets: None,
            traffic_details: None,
            phase: RoutingPhase::Idle,
            active_session_id: None,
            active_game_id: None,
            active_relay_id: None,
            relay_forwarding_acked: false,
            data_plane_probe_ok: false,
            service_version: env!("CARGO_PKG_VERSION").into(),
            release_sequence: 100,
            rollback_floor_sequence: 100,
            last_error: None,
        }
    }
}

impl ServicePipeState {
    pub fn confirms_forwarding_for(&self, session_id: &str) -> bool {
        self.installed
            && self.running
            && self.driver_healthy
            && self.active_session_id.as_deref() == Some(session_id)
            && self.relay_forwarding_acked
            && self.data_plane_probe_ok
    }
}

/// Result returned by `CheckUpdate`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub update_available: bool,
    pub available_version: Option<String>,
    pub release_sequence: u64,
    pub rollback_floor_sequence: u64,
    pub blocked_by_active_session: bool,
    pub release_notes: String,
}

/// Protocol v1 IPC response envelope carrying `service_epoch` and monotonic `sequence`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IpcResponseEnvelope {
    pub protocol: u32,
    pub request_id: String,
    pub ok: bool,
    pub service_epoch: u64,
    pub sequence: u64,
    pub error_code: Option<String>,
    pub message: Option<String>,
    pub state: Option<ServicePipeState>,
    pub update_info: Option<UpdateCheckResult>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comparison_measurement: Option<crate::routing::ComparisonMeasurements>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum ServiceEventKind {
    StateChanged,
    ForwardingConfirmed,
    DataPlaneProbeValidated,
    ConnectionDegraded,
    Reconnecting,
    SessionStopped,
    ServiceRestarted,
}

/// Asynchronous service event carrying `service_epoch` and monotonic `sequence`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct ServiceEvent {
    pub protocol: u32,
    pub service_epoch: u64,
    pub sequence: u64,
    pub kind: ServiceEventKind,
    pub state: ServicePipeState,
}

impl IpcRequestEnvelope {
    pub fn new(
        request_id: impl Into<String>,
        command: IpcCommand,
        payload: serde_json::Value,
    ) -> Self {
        Self {
            protocol: IPC_PROTOCOL_VERSION,
            request_id: request_id.into(),
            command,
            payload,
        }
    }

    /// Validates protocol version, request_id, payload safety, command schema, and 64 KiB cap.
    pub fn validate(&self) -> Result<(), PlatformError> {
        if self.protocol != IPC_PROTOCOL_VERSION {
            return Err(PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                format!("Unsupported IPC protocol version: {}", self.protocol),
                None,
            ));
        }
        validate_safe_identifier(&self.request_id, 128, "request_id")?;
        if !self.payload.is_object() {
            return Err(PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                "IPC payload must be a JSON object.",
                None,
            ));
        }
        scan_json_for_forbidden_content(&self.payload, 0)?;

        match self.command {
            IpcCommand::GetState => {
                let _: GetStatePayload = deserialize_typed_payload(&self.payload)?;
            }
            IpcCommand::InstallSetup => {
                let _: InstallSetupPayload = deserialize_typed_payload(&self.payload)?;
            }
            IpcCommand::CompareRoutes => {
                let p: CompareRoutesPayload = deserialize_typed_payload(&self.payload)?;
                validate_safe_identifier(&p.attempt_id, 36, "comparison attempt")?;
                if !(1..=2).contains(&p.round)
                    || !(2..=4).contains(&p.authorizations.len())
                    || p.authorizations.iter().any(|authorization| {
                        authorization.is_empty()
                            || authorization.len() > 6000
                            || !authorization.bytes().all(|b| {
                                b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_')
                            })
                    })
                {
                    return Err(PlatformError::service_unavailable(
                        "Invalid comparison authorization.",
                    ));
                }
            }
            IpcCommand::CancelComparison => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Cancel {
                    attempt_id: String,
                }
                let payload: Cancel = deserialize_typed_payload(&self.payload)?;
                validate_safe_identifier(&payload.attempt_id, 36, "comparison attempt")?;
            }
            IpcCommand::StartSession => {
                let p: StartSessionPayload = deserialize_typed_payload(&self.payload)?;
                validate_safe_identifier(&p.session_id, 128, "session_id")?;
                checked_segment(&p.game_id).map_err(|_| {
                    PlatformError::new(
                        PlatformErrorKind::RejectedArgument,
                        "Invalid game_id in StartSession payload.",
                        None,
                    )
                })?;
                checked_segment(&p.game_region).map_err(|_| {
                    PlatformError::new(
                        PlatformErrorKind::RejectedArgument,
                        "Invalid game_region in StartSession payload.",
                        None,
                    )
                })?;
                checked_segment(&p.relay_id).map_err(|_| {
                    PlatformError::new(
                        PlatformErrorKind::RejectedArgument,
                        "Invalid relay_id in StartSession payload.",
                        None,
                    )
                })?;
                validate_safe_identifier(&p.profile_id, 64, "profile_id")?;
                if p.lease.trim().is_empty() || p.lease.len() > MAX_LEASE_BYTES {
                    return Err(PlatformError::new(
                        PlatformErrorKind::InvalidFrame,
                        "Signed client grant is missing or exceeds its size limit.",
                        None,
                    ));
                }
            }
            IpcCommand::RenewSession => {
                let p: RenewSessionPayload = deserialize_typed_payload(&self.payload)?;
                validate_safe_identifier(&p.session_id, 128, "session_id")?;
                if p.client_grant.is_empty() || p.client_grant.len() > MAX_LEASE_BYTES {
                    return Err(PlatformError::service_unavailable(
                        "Invalid client renewal grant.",
                    ));
                }
            }
            IpcCommand::Recheck => {
                let p: RecheckPayload = deserialize_typed_payload(&self.payload)?;
                validate_safe_identifier(&p.session_id, 128, "session_id")?;
            }
            IpcCommand::StopSession => {
                let p: StopSessionPayload = deserialize_typed_payload(&self.payload)?;
                validate_safe_identifier(&p.session_id, 128, "session_id")?;
            }
            IpcCommand::RepairService => {
                let _: RepairServicePayload = deserialize_typed_payload(&self.payload)?;
            }
            IpcCommand::CheckUpdate => {
                let p: CheckUpdatePayload = deserialize_typed_payload(&self.payload)?;
                validate_safe_version_string(&p.current_version)?;
            }
            IpcCommand::ApplyUpdate => {
                let p: ApplyUpdatePayload = deserialize_typed_payload(&self.payload)?;
                validate_safe_version_string(&p.target_version)?;
                if !is_valid_sha256_hex(&p.artifact_sha256) {
                    return Err(PlatformError::new(
                        PlatformErrorKind::UpdateRejected,
                        "Update artifact SHA-256 must be 64 lowercase hex characters.",
                        None,
                    ));
                }
            }
        }
        Ok(())
    }

    /// Serializes and validates the frame, enforcing the strict 64 KiB cap.
    pub fn to_frame_bytes(&self) -> Result<Vec<u8>, PlatformError> {
        self.validate()?;
        let bytes = serde_json::to_vec(self).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                format!("Failed to serialize IPC frame: {err}"),
                None,
            )
        })?;
        if bytes.len() > MAX_IPC_FRAME_BYTES {
            return Err(PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                format!(
                    "IPC frame size {} exceeds strict 64 KiB limit.",
                    bytes.len()
                ),
                None,
            ));
        }
        Ok(bytes)
    }
}

/// Decodes and strictly validates an incoming Protocol v1 IPC request frame capped at 64 KiB.
#[allow(dead_code)]
pub fn decode_ipc_request_frame(bytes: &[u8]) -> Result<IpcRequestEnvelope, PlatformError> {
    if bytes.is_empty() || bytes.len() > MAX_IPC_FRAME_BYTES {
        return Err(PlatformError::new(
            PlatformErrorKind::InvalidFrame,
            format!(
                "IPC frame size {} is outside 1..={} byte bounds.",
                bytes.len(),
                MAX_IPC_FRAME_BYTES
            ),
            None,
        ));
    }
    let envelope: IpcRequestEnvelope = serde_json::from_slice(bytes).map_err(|err| {
        let msg = err.to_string();
        if msg.contains("unknown variant") {
            PlatformError::new(
                PlatformErrorKind::UnknownCommand,
                "Rejected unknown or unpermitted IPC command.",
                None,
            )
        } else {
            PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                "Malformed IPC request frame.",
                None,
            )
        }
    })?;
    envelope.validate()?;
    Ok(envelope)
}

/// Decodes an incoming IPC response frame capped at 64 KiB.
pub fn decode_ipc_response_frame(bytes: &[u8]) -> Result<IpcResponseEnvelope, PlatformError> {
    if bytes.is_empty() || bytes.len() > MAX_IPC_FRAME_BYTES {
        return Err(PlatformError::new(
            PlatformErrorKind::InvalidFrame,
            format!(
                "IPC response frame size {} exceeds 64 KiB limit.",
                bytes.len()
            ),
            None,
        ));
    }
    let resp: IpcResponseEnvelope = serde_json::from_slice(bytes).map_err(|_| {
        PlatformError::new(
            PlatformErrorKind::InvalidFrame,
            "Malformed IPC response frame.",
            None,
        )
    })?;
    if resp.protocol != IPC_PROTOCOL_VERSION {
        return Err(PlatformError::new(
            PlatformErrorKind::InvalidFrame,
            "IPC response protocol version mismatch.",
            None,
        ));
    }
    Ok(resp)
}

/// Writes a 4-byte little-endian length-prefixed frame capped at 64 KiB.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn write_length_prefixed_frame<W: Write>(
    writer: &mut W,
    frame_bytes: &[u8],
) -> Result<(), PlatformError> {
    if frame_bytes.is_empty() || frame_bytes.len() > MAX_IPC_FRAME_BYTES {
        return Err(PlatformError::new(
            PlatformErrorKind::InvalidFrame,
            "Refusing to write empty or oversized (>64 KiB) IPC frame.",
            None,
        ));
    }
    let len = u32::try_from(frame_bytes.len()).map_err(|_| {
        PlatformError::new(
            PlatformErrorKind::InvalidFrame,
            "IPC frame length overflow.",
            None,
        )
    })?;
    writer
        .write_all(&len.to_le_bytes())
        .and_then(|()| writer.write_all(frame_bytes))
        .and_then(|()| writer.flush())
        .map_err(|err| map_io_ipc_error(&err))
}

/// Reads a 4-byte little-endian length-prefixed frame, rejecting lengths > 64 KiB before allocation.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn read_length_prefixed_frame<R: Read>(reader: &mut R) -> Result<Vec<u8>, PlatformError> {
    let mut len_buf = [0u8; 4];
    reader
        .read_exact(&mut len_buf)
        .map_err(|err| map_io_ipc_error(&err))?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len == 0 || len > MAX_IPC_FRAME_BYTES {
        return Err(PlatformError::new(
            PlatformErrorKind::InvalidFrame,
            format!("Incoming IPC frame length {len} exceeds 64 KiB cap."),
            None,
        ));
    }
    let mut buf = vec![0u8; len];
    reader
        .read_exact(&mut buf)
        .map_err(|err| map_io_ipc_error(&err))?;
    Ok(buf)
}

fn deserialize_typed_payload<T: for<'de> Deserialize<'de>>(
    value: &serde_json::Value,
) -> Result<T, PlatformError> {
    serde_json::from_value(value.clone()).map_err(|_| {
        PlatformError::new(
            PlatformErrorKind::InvalidFrame,
            "IPC payload fields did not match the expected command schema.",
            None,
        )
    })
}

fn validate_safe_identifier(value: &str, max_len: usize, field: &str) -> Result<(), PlatformError> {
    if value.is_empty()
        || value.len() > max_len
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(PlatformError::new(
            PlatformErrorKind::RejectedArgument,
            format!("Invalid {field} identifier in IPC frame."),
            None,
        ));
    }
    Ok(())
}

fn validate_safe_version_string(value: &str) -> Result<(), PlatformError> {
    if value.is_empty()
        || value.len() > 32
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-' || b == b'+')
    {
        return Err(PlatformError::new(
            PlatformErrorKind::RejectedArgument,
            "Invalid version identifier in update payload.",
            None,
        ));
    }
    Ok(())
}

fn is_valid_sha256_hex(hex: &str) -> bool {
    hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn scan_json_for_forbidden_content(
    value: &serde_json::Value,
    depth: usize,
) -> Result<(), PlatformError> {
    if depth > 8 {
        return Err(PlatformError::new(
            PlatformErrorKind::InvalidFrame,
            "IPC payload nesting depth exceeded.",
            None,
        ));
    }
    const FORBIDDEN_KEYS: &[&str] = &[
        "args",
        "argv",
        "command_line",
        "cmdline",
        "shell",
        "script",
        "executable",
        "exe_path",
        "binary_path",
        "install_path",
        "sid",
        "user_sid",
        "caller_sid",
        "impersonate",
        "deep_link",
        "url",
        "command",
    ];
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                let lower = k.to_ascii_lowercase();
                if FORBIDDEN_KEYS.contains(&lower.as_str()) {
                    return Err(PlatformError::new(
                        PlatformErrorKind::RejectedArgument,
                        format!("Forbidden IPC field rejected: {k}"),
                        None,
                    ));
                }
                scan_json_for_forbidden_content(v, depth + 1)?;
            }
        }
        serde_json::Value::Array(items) => {
            if items.len() > 64 {
                return Err(PlatformError::new(
                    PlatformErrorKind::InvalidFrame,
                    "IPC array exceeds maximum permitted elements.",
                    None,
                ));
            }
            for item in items {
                scan_json_for_forbidden_content(item, depth + 1)?;
            }
        }
        serde_json::Value::String(s) if contains_injection_markers(s) => {
            return Err(PlatformError::new(
                PlatformErrorKind::RejectedArgument,
                "Rejected potentially unsafe command/path characters in IPC string.",
                None,
            ));
        }
        _ => {}
    }
    Ok(())
}

fn contains_injection_markers(s: &str) -> bool {
    s.bytes().any(|b| b == 0 || b == b'\r' || b == b'\n')
        || s.contains("../")
        || s.contains("..\\")
        || s.contains("$(")
        || s.contains('`')
        || s.contains("&&")
        || s.contains("||")
        || s.contains(';')
        || s.contains('|')
        || s.contains("cmd.exe")
        || s.contains("powershell")
}

/// Abstract IPC byte-frame transport between the unprivileged client and the service.
pub trait IpcTransport: Send + Sync {
    fn exchange(&self, request_frame: &[u8]) -> Result<Vec<u8>, PlatformError>;
}

/// Windows named-pipe transport targeting `\\.\pipe\FlaggRoutingService` (`W04`).
///
/// Maps absent service (`ERROR_FILE_NOT_FOUND` / `ERROR_PIPE_BUSY`) cleanly to
/// `SERVICE_UNAVAILABLE` and access errors (`ERROR_ACCESS_DENIED`) to `PERMISSION_REQUIRED`.
#[derive(Clone, Debug)]
pub struct WindowsNamedPipeTransport {
    pipe_path: String,
}

impl Default for WindowsNamedPipeTransport {
    fn default() -> Self {
        Self {
            pipe_path: WINDOWS_NAMED_PIPE_PATH.into(),
        }
    }
}

impl WindowsNamedPipeTransport {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(dead_code)]
    pub fn pipe_path(&self) -> &str {
        &self.pipe_path
    }
}

impl IpcTransport for WindowsNamedPipeTransport {
    fn exchange(&self, request_frame: &[u8]) -> Result<Vec<u8>, PlatformError> {
        if request_frame.is_empty() || request_frame.len() > MAX_IPC_FRAME_BYTES {
            return Err(PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                "IPC request exceeds strict 64 KiB cap.",
                None,
            ));
        }

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::fs::OpenOptionsExt;
            const SECURITY_SQOS_PRESENT: u32 = 0x0010_0000;
            const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;

            let mut pipe = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .security_qos_flags(SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION)
                .open(&self.pipe_path)
                .map_err(|err| map_io_ipc_error(&err))?;

            write_length_prefixed_frame(&mut pipe, request_frame)?;
            read_length_prefixed_frame(&mut pipe)
        }

        #[cfg(not(target_os = "windows"))]
        {
            Err(PlatformError::service_unavailable(format!(
                "Windows routing service named pipe ({}) is not available on this host OS.",
                self.pipe_path
            )))
        }
    }
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn map_io_ipc_error(err: &io::Error) -> PlatformError {
    #[cfg(target_os = "windows")]
    if let Some(code) = err.raw_os_error() {
        match code {
            5 | 1314 => {
                return PlatformError::permission_required(
                    "Administrator setup or permission is required for the Windows routing service.",
                );
            }
            2 | 109 | 231 | 232 | 233 => {
                return PlatformError::service_unavailable(
                    "Flagg couldn't reach the Windows routing service.",
                );
            }
            _ => {}
        }
    }

    match err.kind() {
        io::ErrorKind::PermissionDenied => PlatformError::permission_required(
            "Permission denied when contacting the Flagg routing service.",
        ),
        io::ErrorKind::NotFound
        | io::ErrorKind::ConnectionRefused
        | io::ErrorKind::BrokenPipe
        | io::ErrorKind::UnexpectedEof => PlatformError::service_unavailable(
            "The Windows routing service is currently unavailable.",
        ),
        _ => PlatformError::service_unavailable(format!("Service IPC communication failed: {err}")),
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
struct BrokerInner {
    service_epoch: u64,
    sequence: u64,
    state: ServicePipeState,
    permission_denied: bool,
    available_update: Option<(String, u64, String)>,
    seen_request_ids: VecDeque<String>,
    seen_lookup: HashSet<String>,
}

impl Default for BrokerInner {
    fn default() -> Self {
        Self {
            service_epoch: 1,
            sequence: 1,
            state: ServicePipeState::default(),
            permission_denied: false,
            available_update: Some((
                "1.1.0".into(),
                101,
                "Includes fixes for reconnect recovery and route reporting.".into(),
            )),
            seen_request_ids: VecDeque::new(),
            seen_lookup: HashSet::new(),
        }
    }
}

/// Deterministic local service broker/simulator for unprivileged runs and tests (`W04`/`W09`).
#[derive(Clone, Default)]
#[allow(dead_code)]
pub struct LocalServiceBroker {
    inner: Arc<Mutex<BrokerInner>>,
}

#[allow(dead_code)]
impl LocalServiceBroker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Configures whether the simulated service is installed and running.
    pub fn set_service_health(&self, installed: bool, running: bool, driver_healthy: bool) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.state.installed = installed;
            guard.state.running = running;
            guard.state.driver_healthy = driver_healthy;
            guard.sequence += 1;
        }
    }

    /// Simulates a service restart that advances `service_epoch` and resets/advances `sequence`.
    pub fn simulate_service_restart(&self) -> (u64, u64) {
        let mut guard = self.inner.lock().expect("broker mutex");
        guard.service_epoch += 1;
        guard.sequence = 1;
        guard.state.phase = RoutingPhase::Idle;
        guard.state.active_session_id = None;
        guard.state.active_game_id = None;
        guard.state.active_relay_id = None;
        guard.state.relay_forwarding_acked = false;
        guard.state.data_plane_probe_ok = false;
        (guard.service_epoch, guard.sequence)
    }

    /// Simulates an out-of-band event that creates a `sequence` gap on the client.
    pub fn emit_sequence_gap_event(&self, skip_steps: u64) -> ServiceEvent {
        let mut guard = self.inner.lock().expect("broker mutex");
        guard.sequence += skip_steps.max(2);
        ServiceEvent {
            protocol: IPC_PROTOCOL_VERSION,
            service_epoch: guard.service_epoch,
            sequence: guard.sequence,
            kind: ServiceEventKind::StateChanged,
            state: guard.state.clone(),
        }
    }

    /// Updates relay forwarding acknowledgment and data-plane probe validation for an active/starting session.
    pub fn confirm_session_forwarding(
        &self,
        relay_forwarding_acked: bool,
        data_plane_probe_ok: bool,
    ) -> ServiceEvent {
        let mut guard = self.inner.lock().expect("broker mutex");
        guard.state.relay_forwarding_acked = relay_forwarding_acked;
        guard.state.data_plane_probe_ok = data_plane_probe_ok;
        if guard.state.active_session_id.is_some() {
            guard.state.phase = if relay_forwarding_acked && data_plane_probe_ok {
                RoutingPhase::Connected
            } else {
                RoutingPhase::Starting
            };
        }
        guard.sequence += 1;
        let kind = if guard.state.phase == RoutingPhase::Connected {
            ServiceEventKind::DataPlaneProbeValidated
        } else {
            ServiceEventKind::StateChanged
        };
        ServiceEvent {
            protocol: IPC_PROTOCOL_VERSION,
            service_epoch: guard.service_epoch,
            sequence: guard.sequence,
            kind,
            state: guard.state.clone(),
        }
    }

    /// Snapshot of current `(service_epoch, sequence)` on the broker.
    pub fn epoch_and_sequence(&self) -> (u64, u64) {
        let guard = self.inner.lock().expect("broker mutex");
        (guard.service_epoch, guard.sequence)
    }

    fn record_request_id(guard: &mut BrokerInner, request_id: &str) -> Result<(), PlatformError> {
        if guard.seen_lookup.contains(request_id) {
            return Err(PlatformError::new(
                PlatformErrorKind::ReplayedRequest,
                format!("Rejected replayed privileged request_id '{request_id}'."),
                None,
            ));
        }
        if guard.seen_request_ids.len() >= MAX_REPLAY_WINDOW
            && let Some(oldest) = guard.seen_request_ids.pop_front()
        {
            guard.seen_lookup.remove(&oldest);
        }
        guard.seen_request_ids.push_back(request_id.to_owned());
        guard.seen_lookup.insert(request_id.to_owned());
        Ok(())
    }

    fn handle_request(&self, req: IpcRequestEnvelope) -> IpcResponseEnvelope {
        let mut guard = self.inner.lock().expect("broker mutex");
        if guard.permission_denied && !matches!(req.command, IpcCommand::GetState) {
            return error_resp(
                &req.request_id,
                guard.service_epoch,
                guard.sequence,
                "PERMISSION_REQUIRED",
                "Administrator permission is required.",
                Some(guard.state.clone()),
            );
        }

        if req.command.is_privileged_mutation()
            && let Err(err) = Self::record_request_id(&mut guard, &req.request_id)
        {
            return error_resp(
                &req.request_id,
                guard.service_epoch,
                guard.sequence,
                "REPLAYED_REQUEST",
                &err.message,
                Some(guard.state.clone()),
            );
        }

        match req.command {
            IpcCommand::GetState => ok_resp(
                &req.request_id,
                guard.service_epoch,
                guard.sequence,
                Some(guard.state.clone()),
                None,
            ),
            IpcCommand::CompareRoutes | IpcCommand::CancelComparison => error_resp(
                &req.request_id,
                guard.service_epoch,
                guard.sequence,
                "SERVICE_UNAVAILABLE",
                "The local simulator does not measure game routes.",
                None,
            ),
            IpcCommand::InstallSetup => {
                guard.state.installed = true;
                guard.state.running = true;
                guard.state.driver_healthy = true;
                guard.state.last_error = None;
                if !guard.state.phase.is_session_active() {
                    guard.state.phase = RoutingPhase::Idle;
                }
                guard.sequence += 1;
                ok_resp(
                    &req.request_id,
                    guard.service_epoch,
                    guard.sequence,
                    Some(guard.state.clone()),
                    None,
                )
            }
            IpcCommand::StartSession => {
                let p: StartSessionPayload =
                    serde_json::from_value(req.payload).expect("validated start payload");
                if !guard.state.installed {
                    guard.state.last_error = Some(ErrorCode::ServiceUnavailable);
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "PERMISSION_REQUIRED",
                        "Install the Windows routing service before starting a session.",
                        Some(guard.state.clone()),
                    );
                }
                if !guard.state.running || !guard.state.driver_healthy {
                    guard.state.last_error = Some(ErrorCode::ServiceUnavailable);
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "SERVICE_UNAVAILABLE",
                        "Windows routing service or driver is unavailable.",
                        Some(guard.state.clone()),
                    );
                }
                if p.expected_service_epoch != guard.service_epoch {
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "EPOCH_MISMATCH",
                        "Service restarted; reconcile state with GetState.",
                        Some(guard.state.clone()),
                    );
                }
                if guard.state.active_session_id.is_some() {
                    guard.state.last_error = Some(ErrorCode::SessionConflict);
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "SESSION_CONFLICT",
                        "Another routing session is already active on this PC.",
                        Some(guard.state.clone()),
                    );
                }

                guard.state.active_session_id = Some(p.session_id);
                guard.state.active_game_id = Some(p.game_id);
                guard.state.active_relay_id = Some(p.relay_id);
                guard.state.relay_forwarding_acked = p.relay_forwarding_acked;
                guard.state.data_plane_probe_ok = p.data_plane_probe_ok;
                guard.state.last_error = None;
                // W03/W06: Only report Connected after relay forwarding ack AND validated data-plane probe.
                guard.state.phase = if p.relay_forwarding_acked && p.data_plane_probe_ok {
                    RoutingPhase::Connected
                } else {
                    RoutingPhase::Starting
                };
                guard.sequence += 1;
                ok_resp(
                    &req.request_id,
                    guard.service_epoch,
                    guard.sequence,
                    Some(guard.state.clone()),
                    None,
                )
            }
            IpcCommand::RenewSession => error_resp(
                &req.request_id,
                guard.service_epoch,
                guard.sequence,
                "SERVICE_UNAVAILABLE",
                "The local simulator does not renew forwarding grants.",
                None,
            ),
            IpcCommand::Recheck => {
                let p: RecheckPayload =
                    serde_json::from_value(req.payload).expect("validated recheck payload");
                if p.expected_service_epoch != guard.service_epoch {
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "EPOCH_MISMATCH",
                        "Service restarted; reconcile state.",
                        Some(guard.state.clone()),
                    );
                }
                if guard.state.active_session_id.as_deref() != Some(p.session_id.as_str()) {
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "SESSION_CONFLICT",
                        "Active session ID does not match recheck request.",
                        Some(guard.state.clone()),
                    );
                }
                guard.state.phase =
                    if guard.state.relay_forwarding_acked && guard.state.data_plane_probe_ok {
                        RoutingPhase::Connected
                    } else {
                        RoutingPhase::Degraded
                    };
                guard.sequence += 1;
                ok_resp(
                    &req.request_id,
                    guard.service_epoch,
                    guard.sequence,
                    Some(guard.state.clone()),
                    None,
                )
            }
            IpcCommand::StopSession => {
                let p: StopSessionPayload =
                    serde_json::from_value(req.payload).expect("validated stop payload");
                if p.expected_service_epoch != guard.service_epoch {
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "EPOCH_MISMATCH",
                        "Service restarted; reconcile state.",
                        Some(guard.state.clone()),
                    );
                }
                if let Some(active) = guard.state.active_session_id.as_deref()
                    && active != p.session_id
                {
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "SESSION_CONFLICT",
                        "Cannot stop a different active session.",
                        Some(guard.state.clone()),
                    );
                }
                guard.state.active_session_id = None;
                guard.state.active_game_id = None;
                guard.state.active_relay_id = None;
                guard.state.relay_forwarding_acked = false;
                guard.state.data_plane_probe_ok = false;
                guard.state.phase = RoutingPhase::Idle;
                guard.sequence += 1;
                ok_resp(
                    &req.request_id,
                    guard.service_epoch,
                    guard.sequence,
                    Some(guard.state.clone()),
                    None,
                )
            }
            IpcCommand::RepairService => {
                guard.service_epoch += 1;
                guard.sequence = 1;
                guard.state.installed = true;
                guard.state.running = true;
                guard.state.driver_healthy = true;
                guard.state.active_session_id = None;
                guard.state.active_game_id = None;
                guard.state.active_relay_id = None;
                guard.state.relay_forwarding_acked = false;
                guard.state.data_plane_probe_ok = false;
                guard.state.phase = RoutingPhase::Idle;
                guard.state.last_error = None;
                ok_resp(
                    &req.request_id,
                    guard.service_epoch,
                    guard.sequence,
                    Some(guard.state.clone()),
                    None,
                )
            }
            IpcCommand::CheckUpdate => {
                let p: CheckUpdatePayload =
                    serde_json::from_value(req.payload).expect("validated check_update payload");
                let blocked = guard.state.phase.is_session_active();
                let update_info = match &guard.available_update {
                    Some((ver, seq, notes)) if *seq > p.current_release_sequence => {
                        UpdateCheckResult {
                            update_available: true,
                            available_version: Some(ver.clone()),
                            release_sequence: *seq,
                            rollback_floor_sequence: guard.state.rollback_floor_sequence,
                            blocked_by_active_session: blocked,
                            release_notes: notes.clone(),
                        }
                    }
                    _ => UpdateCheckResult {
                        update_available: false,
                        available_version: None,
                        release_sequence: guard.state.release_sequence,
                        rollback_floor_sequence: guard.state.rollback_floor_sequence,
                        blocked_by_active_session: blocked,
                        release_notes: "Flagg is up to date.".into(),
                    },
                };
                guard.sequence += 1;
                ok_resp(
                    &req.request_id,
                    guard.service_epoch,
                    guard.sequence,
                    Some(guard.state.clone()),
                    Some(update_info),
                )
            }
            IpcCommand::ApplyUpdate => {
                let p: ApplyUpdatePayload =
                    serde_json::from_value(req.payload).expect("validated apply_update payload");
                if guard.state.phase.is_session_active() || guard.state.active_session_id.is_some()
                {
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "UPDATE_BLOCKED_MID_SESSION",
                        "Close active sessions before updating the Windows service or driver.",
                        Some(guard.state.clone()),
                    );
                }
                if p.expected_service_epoch != guard.service_epoch {
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "EPOCH_MISMATCH",
                        "Service restarted; reconcile state before applying update.",
                        Some(guard.state.clone()),
                    );
                }
                if !p.publisher_verified || !p.signature_verified || !p.compatible {
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "UPDATE_VERIFICATION_FAILED",
                        "Update installer signature, publisher, or compatibility verification failed.",
                        Some(guard.state.clone()),
                    );
                }
                if p.release_sequence <= guard.state.release_sequence
                    || p.release_sequence < guard.state.rollback_floor_sequence
                    || p.release_sequence < p.rollback_floor_sequence
                {
                    return error_resp(
                        &req.request_id,
                        guard.service_epoch,
                        guard.sequence,
                        "UPDATE_ROLLBACK_REJECTED",
                        "Update violates monotonic release sequence or security rollback floor.",
                        Some(guard.state.clone()),
                    );
                }
                guard.state.service_version = p.target_version;
                guard.state.release_sequence = p.release_sequence;
                guard.state.rollback_floor_sequence = guard
                    .state
                    .rollback_floor_sequence
                    .max(p.rollback_floor_sequence);
                guard.available_update = None;
                guard.service_epoch += 1;
                guard.sequence = 1;
                ok_resp(
                    &req.request_id,
                    guard.service_epoch,
                    guard.sequence,
                    Some(guard.state.clone()),
                    None,
                )
            }
        }
    }
}

impl IpcTransport for LocalServiceBroker {
    fn exchange(&self, request_frame: &[u8]) -> Result<Vec<u8>, PlatformError> {
        let req = decode_ipc_request_frame(request_frame)?;
        let resp = self.handle_request(req);
        let out = serde_json::to_vec(&resp).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                format!("Failed to serialize broker response: {err}"),
                None,
            )
        })?;
        if out.len() > MAX_IPC_FRAME_BYTES {
            return Err(PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                "IPC response exceeds 64 KiB cap.",
                None,
            ));
        }
        Ok(out)
    }
}

#[allow(dead_code)]
fn ok_resp(
    request_id: &str,
    service_epoch: u64,
    sequence: u64,
    state: Option<ServicePipeState>,
    update_info: Option<UpdateCheckResult>,
) -> IpcResponseEnvelope {
    IpcResponseEnvelope {
        protocol: IPC_PROTOCOL_VERSION,
        request_id: request_id.to_owned(),
        ok: true,
        service_epoch,
        sequence,
        error_code: None,
        message: None,
        state,
        update_info,
        comparison_measurement: None,
    }
}

#[allow(dead_code)]
fn error_resp(
    request_id: &str,
    service_epoch: u64,
    sequence: u64,
    code: &str,
    message: &str,
    state: Option<ServicePipeState>,
) -> IpcResponseEnvelope {
    IpcResponseEnvelope {
        protocol: IPC_PROTOCOL_VERSION,
        request_id: request_id.to_owned(),
        ok: false,
        service_epoch,
        sequence,
        error_code: Some(code.to_owned()),
        message: Some(message.to_owned()),
        state,
        update_info: None,
        comparison_measurement: None,
    }
}

/// Stateful client tracking `service_epoch` and monotonic `sequence`, reconciling gaps via `GetState`.
pub struct ServiceIpcClient {
    transport: Box<dyn IpcTransport>,
    last_service_epoch: Option<u64>,
    last_sequence: Option<u64>,
    reconciliation_count: u64,
    request_counter: u64,
    cached_state: Option<ServicePipeState>,
}

impl ServiceIpcClient {
    pub fn new(transport: Box<dyn IpcTransport>) -> Self {
        Self {
            transport,
            last_service_epoch: None,
            last_sequence: None,
            reconciliation_count: 0,
            request_counter: 0,
            cached_state: None,
        }
    }

    /// Creates a client backed by the real Windows named pipe (`\\.\pipe\FlaggRoutingService`).
    pub fn windows_pipe() -> Self {
        Self::new(Box::new(WindowsNamedPipeTransport::new()))
    }

    /// Creates a client backed by an in-process deterministic local broker/simulator.
    #[allow(dead_code)]
    pub fn with_local_broker(broker: LocalServiceBroker) -> Self {
        Self::new(Box::new(broker))
    }

    pub fn service_epoch(&self) -> Option<u64> {
        self.last_service_epoch
    }

    pub fn last_sequence(&self) -> Option<u64> {
        self.last_sequence
    }

    #[allow(dead_code)]
    pub fn reconciliation_count(&self) -> u64 {
        self.reconciliation_count
    }

    #[allow(dead_code)]
    pub fn cached_state(&self) -> Option<&ServicePipeState> {
        self.cached_state.as_ref()
    }

    fn next_request_id(&mut self, prefix: &str) -> String {
        self.request_counter = self.request_counter.wrapping_add(1);
        format!("{prefix}-{}", self.request_counter)
    }

    /// Ingests an asynchronous service event, triggering `GetState` reconciliation on any
    /// `service_epoch` change or monotonic `sequence` gap (`W04`).
    #[allow(dead_code)]
    pub fn ingest_event(
        &mut self,
        event: &ServiceEvent,
    ) -> Result<ServicePipeState, PlatformError> {
        if event.protocol != IPC_PROTOCOL_VERSION {
            return Err(PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                "Service event protocol mismatch.",
                None,
            ));
        }
        let needs_reconcile = match (self.last_service_epoch, self.last_sequence) {
            (Some(prev_epoch), _) if prev_epoch != event.service_epoch => true,
            (Some(_), Some(prev_seq)) if event.sequence > prev_seq + 1 => true,
            (Some(_), Some(prev_seq)) if event.sequence <= prev_seq => {
                // Ignore stale/duplicate event inside the same epoch.
                return Ok(self
                    .cached_state
                    .clone()
                    .unwrap_or_else(|| event.state.clone()));
            }
            _ => false,
        };

        if needs_reconcile {
            return self.reconcile_get_state();
        }

        self.last_service_epoch = Some(event.service_epoch);
        self.last_sequence = Some(event.sequence);
        self.cached_state = Some(event.state.clone());
        Ok(event.state.clone())
    }

    /// Executes an explicit `GetState` command to synchronize authoritative state, epoch, and sequence.
    pub fn get_state(&mut self) -> Result<ServicePipeState, PlatformError> {
        let req_id = self.next_request_id("get-state");
        let env = IpcRequestEnvelope::new(req_id, IpcCommand::GetState, serde_json::json!({}));
        let resp = self.send_raw(&env, false)?;
        resp.state.ok_or_else(|| {
            PlatformError::service_unavailable("GetState response omitted service state.")
        })
    }

    fn reconcile_get_state(&mut self) -> Result<ServicePipeState, PlatformError> {
        self.reconciliation_count = self.reconciliation_count.wrapping_add(1);
        self.get_state()
    }

    pub fn start_session(
        &mut self,
        payload: StartSessionPayload,
    ) -> Result<ServicePipeState, PlatformError> {
        let req_id = self.next_request_id("start-session");
        let value = serde_json::to_value(payload).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                format!("Invalid StartSession payload: {err}"),
                None,
            )
        })?;
        let env = IpcRequestEnvelope::new(req_id, IpcCommand::StartSession, value);
        let resp = self.send_raw(&env, true)?;
        resp.state
            .ok_or_else(|| PlatformError::service_unavailable("StartSession returned empty state."))
    }

    pub fn compare_routes(
        &mut self,
        payload: &CompareRoutesPayload,
    ) -> Result<crate::routing::ComparisonMeasurements, PlatformError> {
        let request = IpcRequestEnvelope::new(
            self.next_request_id("compare-routes"),
            IpcCommand::CompareRoutes,
            serde_json::to_value(payload).expect("serializable payload"),
        );
        self.send_raw(&request, true)?
            .comparison_measurement
            .ok_or_else(|| {
                PlatformError::service_unavailable(
                    "The Windows service returned no comparison samples.",
                )
            })
    }

    pub fn cancel_comparison(&mut self, attempt_id: &str) {
        let request = IpcRequestEnvelope::new(
            self.next_request_id("cancel-comparison"),
            IpcCommand::CancelComparison,
            serde_json::json!({ "attempt_id": attempt_id }),
        );
        let _ = self.send_raw(&request, false);
    }

    pub fn renew_session(
        &mut self,
        session_id: &str,
        client_grant: &str,
    ) -> Result<ServicePipeState, PlatformError> {
        let payload = RenewSessionPayload {
            session_id: session_id.to_owned(),
            expected_service_epoch: self.last_service_epoch.unwrap_or(1),
            client_grant: client_grant.to_owned(),
        };
        let env = IpcRequestEnvelope::new(
            self.next_request_id("renew-session"),
            IpcCommand::RenewSession,
            serde_json::to_value(payload).expect("serializable payload"),
        );
        self.send_raw(&env, true)?.state.ok_or_else(|| {
            PlatformError::service_unavailable("RenewSession response omitted service state.")
        })
    }

    pub fn recheck(&mut self, session_id: &str) -> Result<ServicePipeState, PlatformError> {
        let epoch = self.last_service_epoch.unwrap_or(1);
        let req_id = self.next_request_id("recheck");
        let payload = serde_json::to_value(RecheckPayload {
            session_id: session_id.to_owned(),
            expected_service_epoch: epoch,
        })
        .expect("serializable payload");
        let env = IpcRequestEnvelope::new(req_id, IpcCommand::Recheck, payload);
        let resp = self.send_raw(&env, true)?;
        resp.state
            .ok_or_else(|| PlatformError::service_unavailable("Recheck returned empty state."))
    }

    pub fn stop_session(&mut self, session_id: &str) -> Result<ServicePipeState, PlatformError> {
        let epoch = self.last_service_epoch.unwrap_or(1);
        let req_id = self.next_request_id("stop-session");
        let payload = serde_json::to_value(StopSessionPayload {
            session_id: session_id.to_owned(),
            expected_service_epoch: epoch,
        })
        .expect("serializable payload");
        let env = IpcRequestEnvelope::new(req_id, IpcCommand::StopSession, payload);
        let resp = self.send_raw(&env, true)?;
        resp.state
            .ok_or_else(|| PlatformError::service_unavailable("StopSession returned empty state."))
    }

    pub fn repair_service(&mut self) -> Result<ServicePipeState, PlatformError> {
        let req_id = self.next_request_id("repair-service");
        let payload = serde_json::to_value(RepairServicePayload {
            expected_service_epoch: self.last_service_epoch,
        })
        .expect("serializable payload");
        let env = IpcRequestEnvelope::new(req_id, IpcCommand::RepairService, payload);
        let resp = self.send_raw(&env, false)?;
        resp.state.ok_or_else(|| {
            PlatformError::service_unavailable("RepairService returned empty state.")
        })
    }

    pub fn check_update(
        &mut self,
        current_version: &str,
        current_release_sequence: u64,
    ) -> Result<UpdateCheckResult, PlatformError> {
        let req_id = self.next_request_id("check-update");
        let payload = serde_json::to_value(CheckUpdatePayload {
            current_version: current_version.to_owned(),
            current_release_sequence,
        })
        .expect("serializable payload");
        let env = IpcRequestEnvelope::new(req_id, IpcCommand::CheckUpdate, payload);
        let resp = self.send_raw(&env, true)?;
        resp.update_info.ok_or_else(|| {
            PlatformError::service_unavailable("CheckUpdate returned no update metadata.")
        })
    }

    pub fn apply_update(
        &mut self,
        payload: ApplyUpdatePayload,
    ) -> Result<ServicePipeState, PlatformError> {
        let req_id = self.next_request_id("apply-update");
        let value = serde_json::to_value(payload).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                format!("Invalid ApplyUpdate payload: {err}"),
                None,
            )
        })?;
        let env = IpcRequestEnvelope::new(req_id, IpcCommand::ApplyUpdate, value);
        let resp = self.send_raw(&env, false)?;
        resp.state
            .ok_or_else(|| PlatformError::service_unavailable("ApplyUpdate returned empty state."))
    }

    /// Sends an envelope directly (exposed so tests can verify raw request validation / replays).
    #[allow(dead_code)]
    pub fn send_envelope(
        &mut self,
        envelope: &IpcRequestEnvelope,
    ) -> Result<IpcResponseEnvelope, PlatformError> {
        self.send_raw(envelope, true)
    }

    fn send_raw(
        &mut self,
        envelope: &IpcRequestEnvelope,
        reconcile_on_gap: bool,
    ) -> Result<IpcResponseEnvelope, PlatformError> {
        let frame = envelope.to_frame_bytes()?;
        let resp_bytes = self.transport.exchange(&frame)?;
        let resp = decode_ipc_response_frame(&resp_bytes)?;

        if resp.request_id != envelope.request_id {
            return Err(PlatformError::new(
                PlatformErrorKind::InvalidFrame,
                "IPC response request_id did not match the outbound request.",
                None,
            ));
        }

        let gap_or_restart = match (self.last_service_epoch, self.last_sequence) {
            (Some(prev_epoch), _) if prev_epoch != resp.service_epoch => true,
            (Some(_), Some(prev_seq)) if resp.sequence > prev_seq + 1 => true,
            _ => false,
        };

        self.last_service_epoch = Some(resp.service_epoch);
        self.last_sequence = Some(resp.sequence);
        if let Some(state) = &resp.state {
            self.cached_state = Some(state.clone());
        }

        if reconcile_on_gap && gap_or_restart && envelope.command != IpcCommand::GetState {
            let _ = self.reconcile_get_state()?;
        }

        if !resp.ok {
            let code = resp.error_code.as_deref().unwrap_or("SERVICE_UNAVAILABLE");
            let msg = resp
                .message
                .clone()
                .unwrap_or_else(|| "Windows routing service command failed.".into());
            return Err(map_service_error_code(code, msg));
        }

        Ok(resp)
    }
}

fn map_service_error_code(code: &str, message: String) -> PlatformError {
    match code {
        "PERMISSION_REQUIRED" => PlatformError::permission_required(message),
        "SESSION_CONFLICT" | "UPDATE_BLOCKED_MID_SESSION" => {
            PlatformError::session_conflict(message)
        }
        "REPLAYED_REQUEST" => PlatformError::new(PlatformErrorKind::ReplayedRequest, message, None),
        "EPOCH_MISMATCH" => PlatformError::new(PlatformErrorKind::EpochMismatch, message, None),
        "UPDATE_VERIFICATION_FAILED" | "UPDATE_ROLLBACK_REJECTED" => {
            PlatformError::new(PlatformErrorKind::UpdateRejected, message, None)
        }
        _ => PlatformError::service_unavailable(message),
    }
}

// ============================================================================
// Safe Launcher Manifest Game Discovery & Folder Verification (`W05`)
// ============================================================================

/// Documented launcher manifest locations inspected without whole-disk scanning (`W05`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscoveryRoots {
    pub steam_vdf_paths: Vec<PathBuf>,
    pub epic_manifests_dirs: Vec<PathBuf>,
    pub riot_installs_paths: Vec<PathBuf>,
    pub local_appdata_dir: Option<PathBuf>,
}

impl DiscoveryRoots {
    /// Returns documented Windows launcher manifest paths (empty on non-Windows hosts).
    pub fn documented_windows_defaults() -> Self {
        #[cfg(target_os = "windows")]
        {
            let mut steam_vdf_paths = Vec::new();
            for var in ["PROGRAMFILES(X86)", "PROGRAMFILES"] {
                if let Some(base) = std::env::var_os(var).filter(|v| !v.is_empty()) {
                    steam_vdf_paths.push(
                        PathBuf::from(base)
                            .join("Steam")
                            .join("steamapps")
                            .join("libraryfolders.vdf"),
                    );
                }
            }
            let mut epic_manifests_dirs = Vec::new();
            let mut riot_installs_paths = Vec::new();
            if let Some(pd) = std::env::var_os("PROGRAMDATA").filter(|v| !v.is_empty()) {
                let pd = PathBuf::from(pd);
                epic_manifests_dirs.push(
                    pd.join("Epic")
                        .join("EpicGamesLauncher")
                        .join("Data")
                        .join("Manifests"),
                );
                riot_installs_paths.push(pd.join("Riot Games").join("RiotClientInstalls.json"));
            }
            let local_appdata_dir = std::env::var_os("LOCALAPPDATA")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from);
            Self {
                steam_vdf_paths,
                epic_manifests_dirs,
                riot_installs_paths,
                local_appdata_dir,
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            Self::default()
        }
    }
}

/// Parsed Steam `appmanifest_<appid>.acf` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SteamAppManifest {
    pub app_id: String,
    pub name: String,
    pub install_dir: String,
    pub state_flags: u32,
}

/// Parsed Epic Games Launcher `.item` manifest entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpicManifestItem {
    pub app_name: String,
    pub display_name: String,
    pub install_location: String,
    pub launch_executable: String,
    pub is_incomplete: bool,
}

/// Parsed Riot `RiotClientInstalls.json` entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RiotClientInstalls {
    pub associated_clients: HashMap<String, String>,
    pub rc_live: Option<String>,
    pub rc_default: Option<String>,
}

/// Discovers installed Windows catalog titles strictly from documented launcher manifests.
pub fn discover_installed_games() -> HashMap<String, InstalledGameInfo> {
    discover_installed_games_in(&DiscoveryRoots::documented_windows_defaults())
}

/// Discovers installed games from explicit manifest roots (bounded, never scanning whole disks).
pub fn discover_installed_games_in(roots: &DiscoveryRoots) -> HashMap<String, InstalledGameInfo> {
    let mut found = HashMap::new();
    let hints = all_install_hints();

    // 1. Steam: libraryfolders.vdf -> appmanifest_<appid>.acf
    let mut steam_libs = Vec::new();
    for vdf_path in &roots.steam_vdf_paths {
        if let Ok(content) = read_bounded_utf8(vdf_path, MAX_MANIFEST_BYTES)
            && let Ok(libs) = parse_steam_library_folders(&content)
        {
            for lib in libs {
                if !steam_libs.contains(&lib) {
                    steam_libs.push(lib);
                }
            }
        }
    }

    for lib in &steam_libs {
        let steamapps = lib.join("steamapps");
        for hint in hints {
            let Some(app_id) = hint.steam_app_id else {
                continue;
            };
            if found.contains_key(hint.game_id) {
                continue;
            }
            let manifest_path = steamapps.join(format!("appmanifest_{app_id}.acf"));
            let Ok(content) = read_bounded_utf8(&manifest_path, MAX_MANIFEST_BYTES) else {
                continue;
            };
            let Ok(manifest) = parse_steam_app_manifest(&content) else {
                continue;
            };
            if manifest.app_id != app_id {
                continue;
            }
            // Steam StateFlags bit 4 (StateFullyInstalled) or non-zero install dir on disk.
            let install_path = steamapps.join("common").join(&manifest.install_dir);
            if (manifest.state_flags & 4 != 0) || install_path.is_dir() {
                found.insert(
                    hint.game_id.to_owned(),
                    InstalledGameInfo {
                        game_id: hint.game_id.to_owned(),
                        install_path: install_path.to_string_lossy().into_owned(),
                        launcher: LauncherKind::Steam.label().to_owned(),
                        verified_by_user: false,
                    },
                );
            }
        }
    }

    // 2. Epic Games: *.item manifests directly inside the documented Manifests directory.
    for dir in &roots.epic_manifests_dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten().take(256) {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("item") {
                continue;
            }
            let Ok(content) = read_bounded_utf8(&path, MAX_MANIFEST_BYTES) else {
                continue;
            };
            let Ok(item) = parse_epic_manifest_item(&content) else {
                continue;
            };
            if item.is_incomplete {
                continue;
            }
            if let Some(hint) = hints.iter().find(|h| {
                h.epic_app_name
                    .is_some_and(|app| app.eq_ignore_ascii_case(&item.app_name))
            }) {
                found
                    .entry(hint.game_id.to_owned())
                    .or_insert_with(|| InstalledGameInfo {
                        game_id: hint.game_id.to_owned(),
                        install_path: item.install_location.clone(),
                        launcher: LauncherKind::Epic.label().to_owned(),
                        verified_by_user: false,
                    });
            }
        }
    }

    // 3. Riot Client: RiotClientInstalls.json
    for riot_path in &roots.riot_installs_paths {
        let Ok(content) = read_bounded_utf8(riot_path, MAX_MANIFEST_BYTES) else {
            continue;
        };
        let Ok(riot) = parse_riot_client_installs(&content) else {
            continue;
        };
        for (install_dir, client_exe) in &riot.associated_clients {
            for hint in hints {
                if hint.launcher != LauncherKind::Riot || found.contains_key(hint.game_id) {
                    continue;
                }
                let matched_product = hint.riot_product.is_some_and(|prod| {
                    let norm_dir = install_dir.to_ascii_lowercase();
                    let norm_exe = client_exe.to_ascii_lowercase();
                    let prod_space = prod.replace('_', " ");
                    norm_dir.contains(prod)
                        || norm_dir.contains(&prod_space)
                        || norm_exe.contains(prod)
                });
                if matched_product {
                    found.insert(
                        hint.game_id.to_owned(),
                        InstalledGameInfo {
                            game_id: hint.game_id.to_owned(),
                            install_path: install_dir.trim_end_matches(['/', '\\']).to_owned(),
                            launcher: LauncherKind::Riot.label().to_owned(),
                            verified_by_user: false,
                        },
                    );
                }
            }
        }
    }

    // 4. Standalone Roblox documented user directory (`%LOCALAPPDATA%\Roblox\Versions`).
    if let Some(local_appdata) = &roots.local_appdata_dir
        && !found.contains_key("roblox")
    {
        let versions_dir = local_appdata.join("Roblox").join("Versions");
        if let Ok(entries) = fs::read_dir(&versions_dir) {
            for entry in entries.flatten().take(32) {
                let candidate = entry.path();
                if candidate.is_dir() && candidate.join("RobloxPlayerBeta.exe").is_file() {
                    found.insert(
                        "roblox".into(),
                        InstalledGameInfo {
                            game_id: "roblox".into(),
                            install_path: candidate.to_string_lossy().into_owned(),
                            launcher: LauncherKind::Standalone.label().to_owned(),
                            verified_by_user: false,
                        },
                    );
                    break;
                }
            }
        }
    }

    found
}

/// Verifies a user-selected directory against documented game folder and executable hints (`W05`).
///
/// Inspects only bounded relative subpaths inside `path`; never scans whole disks or runs external commands.
pub fn verify_game_folder(game_id: &str, path: &Path) -> Result<InstalledGameInfo, String> {
    checked_segment(game_id).map_err(|_| "Invalid game identifier.".to_owned())?;
    let hint = install_hint(game_id);
    if hint.game_id == "unknown" || hint.executable_names.is_empty() {
        return Err("This title has no documented Windows installation hints.".into());
    }
    if path.as_os_str().is_empty() || !path.is_dir() {
        return Err("Choose an existing game installation folder.".into());
    }
    if is_filesystem_root(path) {
        return Err("Select the game's folder rather than a whole drive root.".into());
    }

    if find_matching_executable_in_folder(path, &hint).is_some() {
        return Ok(InstalledGameInfo {
            game_id: game_id.to_owned(),
            install_path: path.to_string_lossy().into_owned(),
            launcher: hint.launcher.label().to_owned(),
            verified_by_user: true,
        });
    }

    let expected_exes = hint.executable_names.join(" or ");
    Err(format!(
        "Could not find {expected_exes} inside the selected folder."
    ))
}

fn find_matching_executable_in_folder(root: &Path, hint: &GameInstallHint) -> Option<PathBuf> {
    const RELATIVE_BIN_DIRS: &[&str] = &[
        "",
        "game/bin/win64",
        "Binaries/Win64",
        "ShooterGame/Binaries/Win64",
        "live/ShooterGame/Binaries/Win64",
        "TslGame/Binaries/Win64",
        "Game",
        "Win64",
    ];

    for rel in RELATIVE_BIN_DIRS {
        let dir = if rel.is_empty() {
            root.to_path_buf()
        } else {
            let mut joined = root.to_path_buf();
            for part in rel.split('/') {
                joined.push(part);
            }
            joined
        };
        if !dir.is_dir() {
            continue;
        }
        // Fast exact check first.
        for exe in hint.executable_names {
            let candidate = dir.join(exe);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        // Single-level case-insensitive check within the bounded binary directory only.
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten().take(256) {
                let p = entry.path();
                if !p.is_file() {
                    continue;
                }
                if let Some(name) = p.file_name().and_then(|n| n.to_str())
                    && hint
                        .executable_names
                        .iter()
                        .any(|exe| exe.eq_ignore_ascii_case(name))
                {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn is_filesystem_root(path: &Path) -> bool {
    let mut non_root_parts = 0usize;
    for comp in path.components() {
        match comp {
            Component::Prefix(_) | Component::RootDir => {}
            Component::Normal(_) | Component::CurDir | Component::ParentDir => {
                non_root_parts += 1;
            }
        }
    }
    non_root_parts == 0
}

fn read_bounded_utf8(path: &Path, limit: u64) -> Result<String, PlatformError> {
    let file = fs::File::open(path).map_err(|err| {
        PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            format!("Unable to open manifest: {err}"),
            None,
        )
    })?;
    let mut buf = Vec::new();
    file.take(limit + 1).read_to_end(&mut buf).map_err(|err| {
        PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            format!("Unable to read manifest: {err}"),
            None,
        )
    })?;
    if buf.len() as u64 > limit {
        return Err(PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Launcher manifest exceeded bounded size limit.",
            None,
        ));
    }
    String::from_utf8(buf).map_err(|_| {
        PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Launcher manifest was not valid UTF-8.",
            None,
        )
    })
}

/// Parses Steam `libraryfolders.vdf` KeyValues safely without recursion or whole-disk IO.
pub fn parse_steam_library_folders(content: &str) -> Result<Vec<PathBuf>, PlatformError> {
    if content.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Steam libraryfolders.vdf exceeds size limit.",
            None,
        ));
    }
    let tokens = tokenize_vdf(content)?;
    let mut paths = Vec::new();
    let mut depth = 0usize;
    let mut expect_root_block = false;
    let mut i = 0usize;

    while i < tokens.len() {
        match &tokens[i] {
            VdfToken::BraceOpen => {
                depth += 1;
                if depth > 16 {
                    return Err(PlatformError::new(
                        PlatformErrorKind::DiscoveryError,
                        "Steam VDF nesting depth exceeded.",
                        None,
                    ));
                }
                i += 1;
            }
            VdfToken::BraceClose => {
                depth = depth.saturating_sub(1);
                i += 1;
            }
            VdfToken::Text(key) => {
                if !expect_root_block && depth == 0 && key.eq_ignore_ascii_case("libraryfolders") {
                    expect_root_block = true;
                    i += 1;
                    continue;
                }
                if i + 1 < tokens.len()
                    && let VdfToken::Text(val) = &tokens[i + 1]
                {
                    let is_path_key = key.eq_ignore_ascii_case("path");
                    let is_legacy_numeric_entry =
                        depth == 1 && !key.is_empty() && key.bytes().all(|b| b.is_ascii_digit());
                    if (is_path_key || is_legacy_numeric_entry) && !val.trim().is_empty() {
                        let pb = PathBuf::from(val);
                        if !paths.contains(&pb) {
                            paths.push(pb);
                        }
                    }
                    i += 2;
                    continue;
                }
                i += 1;
            }
        }
    }
    Ok(paths)
}

/// Parses Steam `appmanifest_<appid>.acf` safely and validates single-component `installdir`.
pub fn parse_steam_app_manifest(content: &str) -> Result<SteamAppManifest, PlatformError> {
    if content.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Steam appmanifest exceeds size limit.",
            None,
        ));
    }
    let tokens = tokenize_vdf(content)?;
    let mut app_id = None;
    let mut name = None;
    let mut install_dir = None;
    let mut state_flags = 0u32;
    let mut depth = 0usize;
    let mut i = 0usize;

    while i < tokens.len() {
        match &tokens[i] {
            VdfToken::BraceOpen => {
                depth += 1;
                if depth > 16 {
                    return Err(PlatformError::new(
                        PlatformErrorKind::DiscoveryError,
                        "Steam ACF nesting depth exceeded.",
                        None,
                    ));
                }
                i += 1;
            }
            VdfToken::BraceClose => {
                depth = depth.saturating_sub(1);
                i += 1;
            }
            VdfToken::Text(key) => {
                if depth == 1
                    && i + 1 < tokens.len()
                    && let VdfToken::Text(val) = &tokens[i + 1]
                {
                    if key.eq_ignore_ascii_case("appid") {
                        app_id = Some(val.clone());
                    } else if key.eq_ignore_ascii_case("name") {
                        name = Some(val.clone());
                    } else if key.eq_ignore_ascii_case("installdir") {
                        install_dir = Some(val.clone());
                    } else if key.eq_ignore_ascii_case("StateFlags") {
                        state_flags = val.parse::<u32>().unwrap_or(0);
                    }
                    i += 2;
                    continue;
                }
                i += 1;
            }
        }
    }

    let app_id = app_id
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
        .ok_or_else(|| {
            PlatformError::new(
                PlatformErrorKind::DiscoveryError,
                "Steam appmanifest missing valid appid.",
                None,
            )
        })?;
    let install_dir = install_dir.ok_or_else(|| {
        PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Steam appmanifest missing installdir.",
            None,
        )
    })?;
    if !is_safe_single_folder_name(&install_dir) {
        return Err(PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Steam appmanifest installdir contains unsafe path characters.",
            None,
        ));
    }

    Ok(SteamAppManifest {
        app_id,
        name: name.unwrap_or_default(),
        install_dir,
        state_flags,
    })
}

fn is_safe_single_folder_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name != "."
        && name != ".."
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains(':')
        && !name.bytes().any(|b| b.is_ascii_control())
}

#[derive(Debug, PartialEq, Eq)]
enum VdfToken {
    Text(String),
    BraceOpen,
    BraceClose,
}

fn tokenize_vdf(input: &str) -> Result<Vec<VdfToken>, PlatformError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0usize;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '{' {
            tokens.push(VdfToken::BraceOpen);
            i += 1;
            continue;
        }
        if ch == '}' {
            tokens.push(VdfToken::BraceClose);
            i += 1;
            continue;
        }
        if ch == '"' {
            i += 1;
            let mut s = String::new();
            let mut closed = false;
            while i < chars.len() {
                let c = chars[i];
                if c == '"' {
                    closed = true;
                    i += 1;
                    break;
                }
                if c == '\\' && i + 1 < chars.len() {
                    let next = chars[i + 1];
                    match next {
                        '\\' => s.push('\\'),
                        '"' => s.push('"'),
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        other => {
                            s.push('\\');
                            s.push(other);
                        }
                    }
                    i += 2;
                    continue;
                }
                s.push(c);
                i += 1;
            }
            if !closed {
                return Err(PlatformError::new(
                    PlatformErrorKind::DiscoveryError,
                    "Unterminated string in Steam VDF manifest.",
                    None,
                ));
            }
            tokens.push(VdfToken::Text(s));
            continue;
        }

        let mut bare = String::new();
        while i < chars.len()
            && !chars[i].is_whitespace()
            && chars[i] != '{'
            && chars[i] != '}'
            && chars[i] != '"'
        {
            bare.push(chars[i]);
            i += 1;
        }
        if !bare.is_empty() {
            tokens.push(VdfToken::Text(bare));
        }
    }

    Ok(tokens)
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RawEpicItem {
    #[serde(default)]
    app_name: String,
    #[serde(default)]
    display_name: String,
    #[serde(default)]
    install_location: String,
    #[serde(default)]
    launch_executable: String,
    #[serde(rename = "bIsIncompleteInstall", default)]
    b_is_incomplete_install: bool,
}

/// Parses an Epic Games Launcher `.item` JSON manifest safely.
pub fn parse_epic_manifest_item(content: &str) -> Result<EpicManifestItem, PlatformError> {
    if content.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Epic manifest exceeds size limit.",
            None,
        ));
    }
    let raw: RawEpicItem = serde_json::from_str(content).map_err(|_| {
        PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Invalid Epic .item manifest JSON.",
            None,
        )
    })?;
    if raw.app_name.trim().is_empty() || raw.install_location.trim().is_empty() {
        return Err(PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Epic manifest missing AppName or InstallLocation.",
            None,
        ));
    }
    Ok(EpicManifestItem {
        app_name: raw.app_name,
        display_name: raw.display_name,
        install_location: raw.install_location,
        launch_executable: raw.launch_executable,
        is_incomplete: raw.b_is_incomplete_install,
    })
}

#[derive(Deserialize)]
struct RawRiotInstalls {
    #[serde(default)]
    associated_client: HashMap<String, String>,
    #[serde(default)]
    rc_live: Option<String>,
    #[serde(default)]
    rc_default: Option<String>,
}

/// Parses `RiotClientInstalls.json` safely.
pub fn parse_riot_client_installs(content: &str) -> Result<RiotClientInstalls, PlatformError> {
    if content.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "RiotClientInstalls.json exceeds size limit.",
            None,
        ));
    }
    let raw: RawRiotInstalls = serde_json::from_str(content).map_err(|_| {
        PlatformError::new(
            PlatformErrorKind::DiscoveryError,
            "Invalid RiotClientInstalls.json.",
            None,
        )
    })?;
    Ok(RiotClientInstalls {
        associated_clients: raw.associated_client,
        rc_live: raw.rc_live,
        rc_default: raw.rc_default,
    })
}

// ============================================================================
// Redacted Diagnostics & Save-As Export (`W08`)
// ============================================================================

/// Summarized probe metrics safe for diagnostics export (no raw IPs or packet payloads).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagnosticsProbeSummary {
    pub game_id: String,
    pub game_region: String,
    pub relay_region: Option<String>,
    pub policy_revision: String,
    pub checked_at_label: String,
    pub direct_median_ms: Option<f32>,
    pub direct_p95_ms: Option<f32>,
    pub direct_loss_pct: Option<f32>,
    pub flagg_median_ms: Option<f32>,
    pub flagg_p95_ms: Option<f32>,
    pub flagg_loss_pct: Option<f32>,
    pub sample_count: u32,
    pub direct_won: bool,
}

impl DiagnosticsProbeSummary {
    pub fn from_comparison(cmp: &RouteComparisonSnapshot) -> Self {
        Self {
            game_id: redact_diagnostics_text(&cmp.game_id),
            game_region: redact_diagnostics_text(&cmp.game_region),
            relay_region: cmp.relay_label.as_deref().map(redact_diagnostics_text),
            policy_revision: redact_diagnostics_text(&cmp.policy_revision),
            checked_at_label: redact_diagnostics_text(&cmp.checked_at_label),
            direct_median_ms: cmp.direct.median_ms,
            direct_p95_ms: cmp.direct.p95_ms,
            direct_loss_pct: cmp.direct.loss_percent(),
            flagg_median_ms: cmp.flagg.as_ref().and_then(|f| f.median_ms),
            flagg_p95_ms: cmp.flagg.as_ref().and_then(|f| f.p95_ms),
            flagg_loss_pct: cmp.flagg.as_ref().and_then(|f| f.loss_percent()),
            sample_count: cmp.direct.sent,
            direct_won: cmp.direct_won,
        }
    }
}

/// Input snapshot used to generate a redacted `DiagnosticsReport`.
#[derive(Clone, Debug)]
pub struct DiagnosticsInput {
    pub correlation_id: String,
    pub app_version: String,
    pub os_target: String,
    pub routing_phase: RoutingPhase,
    pub service_epoch: u64,
    pub service_sequence: u64,
    pub service_installed: bool,
    pub service_running: bool,
    pub driver_healthy: bool,
    pub last_error_code: Option<ErrorCode>,
    pub last_error_detail: Option<String>,
    pub recent_probe_summary: Option<DiagnosticsProbeSummary>,
    pub notes: Vec<String>,
}

/// Opt-in previewable diagnostics report excluding tokens, emails, raw IPs, and full user paths (`W08`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiagnosticsReport {
    pub correlation_id: String,
    pub app_version: String,
    pub os_target: String,
    pub routing_phase: String,
    pub service_epoch: u64,
    pub service_sequence: u64,
    pub service_status: String,
    pub last_error_code: Option<String>,
    pub last_error_detail: Option<String>,
    pub recent_probe_summary: Option<DiagnosticsProbeSummary>,
    pub notes: Vec<String>,
    pub identifiers_excluded: bool,
}

impl DiagnosticsReport {
    /// Builds a strictly redacted diagnostics report from the unified application state.
    pub fn from_app_state(state: &AppState) -> Self {
        let comparison = state
            .routing
            .comparison
            .as_ref()
            .or(state.analytics.latest_check.as_ref());
        let last_error_code = state.routing.error_code.or(state.service.last_error);
        let last_error_detail = state
            .routing
            .error_detail
            .clone()
            .or_else(|| state.service.last_error_detail.clone());
        let mut notes = Vec::new();
        if let Some(banner) = &state.ui.notice_banner {
            notes.push(banner.clone());
        }
        if let Some(err) = &state.analytics.error {
            notes.push(err.clone());
        }
        Self::build(DiagnosticsInput {
            correlation_id: state.ui.diagnostics.correlation_id.clone(),
            app_version: state.service.app_version.clone(),
            os_target: format!(
                "{} ({}-{})",
                state.service.os_label,
                std::env::consts::OS,
                std::env::consts::ARCH
            ),
            routing_phase: state.routing.phase,
            service_epoch: state.service.service_epoch,
            service_sequence: state.service.last_sequence,
            service_installed: state.service.installed,
            service_running: state.service.running,
            driver_healthy: state.service.driver_healthy,
            last_error_code,
            last_error_detail,
            recent_probe_summary: comparison.map(DiagnosticsProbeSummary::from_comparison),
            notes,
        })
    }

    /// Builds a strictly redacted diagnostics report from explicit inputs.
    pub fn build(input: DiagnosticsInput) -> Self {
        let service_status = if !input.service_installed {
            "Setup required"
        } else if !input.service_running {
            "Service unavailable"
        } else if !input.driver_healthy {
            "Driver degraded"
        } else {
            "Available"
        };

        let correlation_id = sanitize_correlation_id(&input.correlation_id);
        let last_error_detail = input
            .last_error_detail
            .as_deref()
            .map(redact_diagnostics_text)
            .filter(|s| !s.trim().is_empty());
        let notes = input
            .notes
            .into_iter()
            .map(|n| redact_diagnostics_text(&n))
            .filter(|s| !s.trim().is_empty())
            .take(32)
            .collect();

        let recent_probe_summary = input.recent_probe_summary.map(|p| DiagnosticsProbeSummary {
            game_id: redact_diagnostics_text(&p.game_id),
            game_region: redact_diagnostics_text(&p.game_region),
            relay_region: p.relay_region.as_deref().map(redact_diagnostics_text),
            policy_revision: redact_diagnostics_text(&p.policy_revision),
            checked_at_label: redact_diagnostics_text(&p.checked_at_label),
            ..p
        });

        Self {
            correlation_id,
            app_version: redact_diagnostics_text(&input.app_version),
            os_target: redact_diagnostics_text(&input.os_target),
            routing_phase: input.routing_phase.label().to_owned(),
            service_epoch: input.service_epoch,
            service_sequence: input.service_sequence,
            service_status: service_status.to_owned(),
            last_error_code: input.last_error_code.map(|c| c.as_str().to_owned()),
            last_error_detail,
            recent_probe_summary,
            notes,
            identifiers_excluded: true,
        }
    }

    /// Renders a human-readable opt-in preview string suitable for the diagnostics UI and plain export.
    pub fn preview_text(&self) -> String {
        let mut lines = vec![
            format!("Support reference: {}", self.correlation_id),
            format!("App version: {}", self.app_version),
            format!("OS/target: {}", self.os_target),
            format!("Routing phase: {}", self.routing_phase),
            format!(
                "Service: {} (epoch {}, seq {})",
                self.service_status, self.service_epoch, self.service_sequence
            ),
            format!(
                "Last error: {}",
                self.last_error_code.as_deref().unwrap_or("NONE")
            ),
        ];
        if let Some(detail) = &self.last_error_detail {
            lines.push(format!("Detail: {detail}"));
        }
        if let Some(probe) = &self.recent_probe_summary {
            let direct_med = probe
                .direct_median_ms
                .map(|v| format!("{v:.0} ms"))
                .unwrap_or_else(|| "n/a".into());
            let flagg_med = probe
                .flagg_median_ms
                .map(|v| format!("{v:.0} ms"))
                .unwrap_or_else(|| "n/a".into());
            lines.push(format!(
                "Recent probe: {} ({}) via {} · Direct {} vs Flagg {} ({} samples · {})",
                probe.game_id,
                probe.game_region,
                probe.relay_region.as_deref().unwrap_or("Direct"),
                direct_med,
                flagg_med,
                probe.sample_count,
                probe.checked_at_label
            ));
        }
        for note in &self.notes {
            lines.push(format!("Note: {note}"));
        }
        lines.push(
            "Personal identifiers excluded: tokens, email, raw destination IPs, and full executable paths are stripped."
                .into(),
        );
        redact_diagnostics_text(&lines.join("\n"))
    }

    /// Renders a redacted pretty-printed JSON diagnostics report.
    #[allow(dead_code)]
    pub fn to_redacted_json(&self) -> Result<String, PlatformError> {
        let raw = serde_json::to_string_pretty(self).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Failed to encode diagnostics JSON: {err}"),
                None,
            )
        })?;
        Ok(redact_diagnostics_text(&raw))
    }
}

fn sanitize_correlation_id(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(48)
        .collect();
    if cleaned.is_empty() {
        "FLG-WIN-0000".into()
    } else {
        cleaned
    }
}

/// Strictly redacts bearer tokens, `frt1_` credentials, JWTs, email addresses,
/// raw destination IPv4/IPv6 addresses, and full Windows/Unix executable paths (`W08`).
pub fn redact_diagnostics_text(input: &str) -> String {
    // Pass 1: scrub URLs, query parameters, and whitespace-separated `Bearer <tok>` / `frt1_...`.
    let stage1 = redact_secrets(input);
    // Pass 2: scrub patterns embedded inside JSON strings, paths, emails, and raw IPv4/IPv6 tokens.
    let stage2 = scrub_paths_and_tokens(&stage1);
    scrub_emails_and_ips(&stage2)
}

fn scrub_paths_and_tokens(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        // 1. Embedded `frt1_...` anywhere (even inside quotes).
        if bytes[i..].starts_with(b"frt1_") {
            out.push_str("[REDACTED_TOKEN]");
            i += 5;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-')
            {
                i += 1;
            }
            continue;
        }

        // 2. Embedded `Bearer <token>` (case-insensitive) even inside JSON quotes.
        if bytes.len() - i >= 7 && bytes[i..i + 7].eq_ignore_ascii_case(b"bearer ") {
            out.push_str("Bearer [REDACTED_TOKEN]");
            i += 7;
            while i < bytes.len()
                && !bytes[i].is_ascii_whitespace()
                && !matches!(bytes[i], b'"' | b'\'' | b',' | b'}' | b']')
            {
                i += 1;
            }
            continue;
        }

        // 3. Embedded JWT `eyJ... . ... . ...`
        if bytes[i..].starts_with(b"eyJ") {
            let start = i;
            let mut dots = 0u8;
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric()
                    || bytes[j] == b'_'
                    || bytes[j] == b'-'
                    || bytes[j] == b'.')
            {
                if bytes[j] == b'.' {
                    dots += 1;
                }
                j += 1;
            }
            if dots >= 2 && j - start >= 24 {
                out.push_str("[REDACTED_TOKEN]");
                i = j;
                continue;
            }
        }

        // 4. Windows drive path `C:\...` or `C:/...` or UNC `\\server\...`
        let is_drive_path = i + 2 < bytes.len()
            && bytes[i].is_ascii_alphabetic()
            && bytes[i + 1] == b':'
            && (bytes[i + 2] == b'\\' || bytes[i + 2] == b'/')
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric());
        let is_unc_path = i + 2 < bytes.len()
            && bytes[i] == b'\\'
            && bytes[i + 1] == b'\\'
            && bytes[i + 2] != b'\\';

        if is_drive_path || is_unc_path {
            out.push_str("[REDACTED_PATH]");
            i = advance_over_path(bytes, i);
            continue;
        }

        // 5. Full Unix filesystem paths (`/Users/...`, `/home/...`, `/var/...`, `/tmp/...`, `/opt/...`, `/Applications/...`, `/Library/...`, `/usr/...`, `/etc/...`)
        if bytes[i] == b'/'
            && (i == 0
                || matches!(
                    bytes[i - 1],
                    b' ' | b'\t' | b'\n' | b'"' | b'\'' | b'(' | b'=' | b':'
                ))
        {
            const UNIX_PREFIXES: &[&[u8]] = &[
                b"/Users/",
                b"/home/",
                b"/var/",
                b"/tmp/",
                b"/opt/",
                b"/Applications/",
                b"/Library/",
                b"/usr/",
                b"/etc/",
            ];
            if UNIX_PREFIXES
                .iter()
                .any(|prefix| bytes[i..].starts_with(prefix))
            {
                out.push_str("[REDACTED_PATH]");
                i = advance_over_path(bytes, i);
                continue;
            }
        }

        // 6. Embedded IPv4 dotted quad anywhere (including inside URLs like `https://203.0.113.45:8443/path`).
        if bytes[i].is_ascii_digit()
            && (i == 0 || (!bytes[i - 1].is_ascii_digit() && bytes[i - 1] != b'.'))
            && let Some(end) = match_ipv4_span(&bytes[i..])
        {
            out.push_str("[REDACTED_IP]");
            i += end;
            // Also consume optional `:port` immediately attached to the IPv4 literal.
            if i < bytes.len() && bytes[i] == b':' {
                let mut p = i + 1;
                while p < bytes.len() && bytes[p].is_ascii_digit() {
                    p += 1;
                }
                if p > i + 1 {
                    i = p;
                }
            }
            continue;
        }

        let ch = input[i..].chars().next().expect("valid utf8 boundary");
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn match_ipv4_span(bytes: &[u8]) -> Option<usize> {
    let mut idx = 0usize;
    for oct in 0..4 {
        let start = idx;
        while idx < bytes.len() && bytes[idx].is_ascii_digit() && idx - start < 3 {
            idx += 1;
        }
        if idx == start {
            return None;
        }
        let octet_str = std::str::from_utf8(&bytes[start..idx]).ok()?;
        if octet_str.parse::<u8>().is_err() {
            return None;
        }
        if oct < 3 {
            if idx >= bytes.len() || bytes[idx] != b'.' {
                return None;
            }
            idx += 1;
        }
    }
    if idx < bytes.len() && (bytes[idx].is_ascii_digit() || bytes[idx] == b'.') {
        return None;
    }
    Some(idx)
}

fn advance_over_path(bytes: &[u8], start: usize) -> usize {
    let quote_delim = if start > 0 && matches!(bytes[start - 1], b'"' | b'\'') {
        Some(bytes[start - 1])
    } else {
        None
    };
    let mut i = start;
    let mut last_sep = start;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote_delim {
            if b == q || matches!(b, b'\r' | b'\n') {
                break;
            }
        } else if b == b' ' {
            let current_leaf = &bytes[last_sep..i];
            if has_file_extension(current_leaf) || !ahead_continues_path(&bytes[i + 1..]) {
                break;
            }
        } else if b.is_ascii_whitespace()
            || matches!(b, b'"' | b'\'' | b',' | b';' | b')' | b'>' | b'}' | b']')
        {
            // Keep `(x86)` inside Windows paths like `C:\Program Files (x86)\...`.
            if b == b')' && bytes[last_sep..i].contains(&b'(') {
                i += 1;
                continue;
            }
            break;
        }
        if b == b'\\' || b == b'/' {
            last_sep = i + 1;
        }
        i += 1;
    }
    i
}

fn has_file_extension(leaf: &[u8]) -> bool {
    const EXTS: &[&[u8]] = &[
        b".exe", b".dll", b".sys", b".sh", b".bat", b".cmd", b".ps1", b".log", b".txt", b".json",
        b".acf", b".vdf",
    ];
    EXTS.iter().any(|ext| {
        leaf.len() > ext.len() && leaf[leaf.len() - ext.len()..].eq_ignore_ascii_case(ext)
    })
}

fn ahead_continues_path(rest: &[u8]) -> bool {
    let stop = rest
        .iter()
        .position(|&c| matches!(c, b'\r' | b'\n' | b'"' | b'\'' | b',' | b';' | b'{' | b'}'))
        .unwrap_or(rest.len());
    let slice = &rest[..stop];
    let Some(sep_pos) = slice.iter().position(|&c| c == b'\\' || c == b'/') else {
        return false;
    };
    let prefix = &slice[..sep_pos];
    let mut words = prefix.split(|&c| c == b' ').filter(|w| !w.is_empty());
    let mut count = 0usize;
    for w in &mut words {
        count += 1;
        if count > 4
            || w.eq_ignore_ascii_case(b"and")
            || w.eq_ignore_ascii_case(b"or")
            || w.eq_ignore_ascii_case(b"from")
            || w.eq_ignore_ascii_case(b"to")
            || w.eq_ignore_ascii_case(b"with")
            || w.eq_ignore_ascii_case(b"at")
            || w.eq_ignore_ascii_case(b"in")
            || w.eq_ignore_ascii_case(b"http:")
            || w.eq_ignore_ascii_case(b"https:")
        {
            return false;
        }
    }
    true
}

fn scrub_emails_and_ips(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut start = 0usize;
    for (idx, ch) in input.char_indices() {
        if is_token_separator(ch) {
            if start < idx {
                out.push_str(&redact_atom(&input[start..idx]));
            }
            out.push(ch);
            start = idx + ch.len_utf8();
        }
    }
    if start < input.len() {
        out.push_str(&redact_atom(&input[start..]));
    }
    out
}

fn is_token_separator(ch: char) -> bool {
    ch.is_whitespace()
        || matches!(
            ch,
            '"' | '\'' | ',' | ';' | '(' | ')' | '{' | '}' | '<' | '>'
        )
}

fn redact_atom(atom: &str) -> String {
    if atom.is_empty() {
        return String::new();
    }
    if looks_like_email(atom) {
        return "[REDACTED_EMAIL]".into();
    }
    if looks_like_ipv4_or_socket(atom) || looks_like_ipv6(atom) {
        return "[REDACTED_IP]".into();
    }
    atom.to_owned()
}

fn looks_like_email(atom: &str) -> bool {
    let Some((local, domain)) = atom.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+'))
        && domain
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
}

fn looks_like_ipv4_or_socket(atom: &str) -> bool {
    let host = if let Some((h, port)) = atom.rsplit_once(':') {
        if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) {
            h
        } else {
            atom
        }
    } else {
        atom
    };
    let host = host.split('/').next().unwrap_or(host);
    let mut parts = host.split('.');
    let mut count = 0u8;
    for part in &mut parts {
        count += 1;
        if count > 4
            || part.is_empty()
            || part.len() > 3
            || !part.bytes().all(|b| b.is_ascii_digit())
        {
            return false;
        }
        if part.parse::<u8>().is_err() {
            return false;
        }
    }
    count == 4
}

fn looks_like_ipv6(atom: &str) -> bool {
    let trimmed = atom.trim_start_matches('[');
    let trimmed = if let Some((inside, _port)) = trimmed.split_once("]:") {
        inside
    } else {
        trimmed.trim_end_matches(']')
    };
    let trimmed = trimmed.split('%').next().unwrap_or(trimmed);
    let colons = trimmed.bytes().filter(|&b| b == b':').count();
    if colons < 2 {
        return false;
    }
    // Avoid catching timestamps like `14:30:00Z` or `12:34:56` (no `::`, exactly 2 colons, <= 2 digits/group).
    if !trimmed.contains("::") && colons == 2 {
        return false;
    }
    trimmed
        .bytes()
        .all(|b| b.is_ascii_hexdigit() || b == b':' || b == b'.')
}

/// Destination picker abstraction for Windows Save As (`W08`).
pub trait DiagnosticsSavePicker {
    fn pick_save_path(&self, default_filename: &str) -> Result<Option<PathBuf>, String>;
}

/// Native Windows Save As dialog (`GetSaveFileNameW`) or safe fallback picker on non-Windows hosts.
#[derive(Default)]
pub struct NativeDiagnosticsSavePicker;

impl DiagnosticsSavePicker for NativeDiagnosticsSavePicker {
    fn pick_save_path(&self, default_filename: &str) -> Result<Option<PathBuf>, String> {
        #[cfg(target_os = "windows")]
        {
            win_dialog::save_file_dialog(default_filename)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let dir = flagg_user_data_dir()
                .map(|d| d.join("diagnostics"))
                .unwrap_or_else(|_| std::env::temp_dir());
            Ok(Some(dir.join(default_filename)))
        }
    }
}

/// Exports diagnostics via an interactive Save As picker, returning `Saved`, `Canceled`, or `WriteFailed`.
pub fn export_diagnostics_with_picker(
    payload: &str,
    default_filename: &str,
    picker: &dyn DiagnosticsSavePicker,
) -> DiagnosticsExportOutcome {
    match picker.pick_save_path(default_filename) {
        Ok(Some(path)) => export_diagnostics_to_path(payload, Some(&path)),
        Ok(None) => DiagnosticsExportOutcome::Canceled,
        Err(reason) => DiagnosticsExportOutcome::WriteFailed {
            reason: redact_diagnostics_text(&reason),
        },
    }
}

/// Writes redacted diagnostics payload to an explicit destination path (or returns `Canceled` when `None`).
pub fn export_diagnostics_to_path(payload: &str, path: Option<&Path>) -> DiagnosticsExportOutcome {
    let Some(path) = path else {
        return DiagnosticsExportOutcome::Canceled;
    };
    if path.as_os_str().is_empty() {
        return DiagnosticsExportOutcome::WriteFailed {
            reason: "Export destination path cannot be empty.".into(),
        };
    }
    let redacted = redact_diagnostics_text(payload);
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && !parent.exists()
        && let Err(err) = fs::create_dir_all(parent)
    {
        return DiagnosticsExportOutcome::WriteFailed {
            reason: redact_diagnostics_text(&format!("Could not prepare export folder: {err}")),
        };
    }
    match fs::write(path, redacted.as_bytes()) {
        Ok(()) => {
            let display = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| "flagg-diagnostics.txt".into());
            DiagnosticsExportOutcome::Saved {
                path_display: display,
            }
        }
        Err(err) => DiagnosticsExportOutcome::WriteFailed {
            reason: redact_diagnostics_text(&format!("Could not save diagnostics report: {err}")),
        },
    }
}

#[cfg(target_os = "windows")]
mod win_dialog {
    use core::ffi::c_void;
    use std::{
        ffi::OsString,
        os::windows::ffi::{OsStrExt, OsStringExt},
        path::PathBuf,
        ptr,
    };

    #[repr(C)]
    struct OpenFileNameW {
        l_struct_size: u32,
        hwnd_owner: *mut c_void,
        h_instance: *mut c_void,
        lpstr_filter: *const u16,
        lpstr_custom_filter: *mut u16,
        n_max_cust_filter: u32,
        n_filter_index: u32,
        lpstr_file: *mut u16,
        n_max_file: u32,
        lpstr_file_title: *mut u16,
        n_max_file_title: u32,
        lpstr_initial_dir: *const u16,
        lpstr_title: *const u16,
        flags: u32,
        n_file_offset: u16,
        n_file_extension: u16,
        lpstr_def_ext: *const u16,
        l_cust_data: isize,
        lpfn_hook: *mut c_void,
        lp_template_name: *const u16,
        pv_reserved: *mut c_void,
        dw_reserved: u32,
        flags_ex: u32,
    }

    const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_EXPLORER: u32 = 0x0008_0000;

    #[link(name = "comdlg32")]
    unsafe extern "system" {
        fn GetSaveFileNameW(lpofn: *mut OpenFileNameW) -> i32;
        fn CommDlgExtendedError() -> u32;
    }

    pub(super) fn save_file_dialog(default_filename: &str) -> Result<Option<PathBuf>, String> {
        let mut file_buf = vec![0u16; 4096];
        let initial: Vec<u16> = OsString::from(default_filename).encode_wide().collect();
        let copy_len = initial.len().min(file_buf.len() - 1);
        file_buf[..copy_len].copy_from_slice(&initial[..copy_len]);

        let filter: Vec<u16> = "Text / JSON (*.txt;*.json)\0*.txt;*.json\0All files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
        let title: Vec<u16> = "Save Flagg diagnostics\0".encode_utf16().collect();
        let def_ext: Vec<u16> = "txt\0".encode_utf16().collect();

        let mut ofn = OpenFileNameW {
            l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
            hwnd_owner: ptr::null_mut(),
            h_instance: ptr::null_mut(),
            lpstr_filter: filter.as_ptr(),
            lpstr_custom_filter: ptr::null_mut(),
            n_max_cust_filter: 0,
            n_filter_index: 1,
            lpstr_file: file_buf.as_mut_ptr(),
            n_max_file: file_buf.len() as u32,
            lpstr_file_title: ptr::null_mut(),
            n_max_file_title: 0,
            lpstr_initial_dir: ptr::null(),
            lpstr_title: title.as_ptr(),
            flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER,
            n_file_offset: 0,
            n_file_extension: 0,
            lpstr_def_ext: def_ext.as_ptr(),
            l_cust_data: 0,
            lpfn_hook: ptr::null_mut(),
            lp_template_name: ptr::null(),
            pv_reserved: ptr::null_mut(),
            dw_reserved: 0,
            flags_ex: 0,
        };

        // SAFETY: `ofn` and all referenced wide buffers remain alive for the GetSaveFileNameW call.
        let ok = unsafe { GetSaveFileNameW(&mut ofn) };
        if ok != 0 {
            let end = file_buf
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(file_buf.len());
            let selected = OsString::from_wide(&file_buf[..end]);
            return Ok(Some(PathBuf::from(selected)));
        }
        // SAFETY: CommDlgExtendedError reads thread-local common dialog status.
        let err = unsafe { CommDlgExtendedError() };
        if err == 0 {
            Ok(None)
        } else {
            Err(format!("Windows Save As dialog failed (code {err:#x})."))
        }
    }
}

// ============================================================================
// Startup & Tray Preference Persistence Helpers (`W03` / `W08`)
// ============================================================================

/// Local JSON persistence store for user display, accessibility, startup, and tray preferences.
#[derive(Clone, Debug)]
pub struct PreferencesStore {
    path: PathBuf,
}

impl PreferencesStore {
    pub fn default_user_store() -> Result<Self, PlatformError> {
        let dir = flagg_user_data_dir()?;
        Ok(Self {
            path: dir.join("preferences.json"),
        })
    }

    #[allow(dead_code)]
    pub fn with_path(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    #[allow(dead_code)]
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<Preferences, PlatformError> {
        if !self.path.exists() {
            return Ok(Preferences::default());
        }
        let data = read_bounded_utf8(&self.path, MAX_MANIFEST_BYTES)?;
        serde_json::from_str(&data).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Stored preferences could not be parsed: {err}"),
                None,
            )
        })
    }

    pub fn save(&self, prefs: &Preferences) -> Result<(), PlatformError> {
        if let Some(parent) = self.path.parent() {
            ensure_private_dir(parent)?;
        }
        let encoded = serde_json::to_vec_pretty(prefs).map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Failed to serialize preferences: {err}"),
                None,
            )
        })?;
        write_private_atomic(&self.path, &encoded)
    }
}

/// Startup and tray close-behavior policy helper (`W03`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum CloseWindowBehavior {
    MinimizePaidRouteToTray,
    PromptDisconnectBeforeExit,
    ExitImmediately,
}

/// Determines close-window behavior: only explicit tray consent + active paid pass preserves routing in tray.
#[allow(dead_code)]
pub fn close_window_behavior(
    prefs: &Preferences,
    session_active: bool,
    has_paid_pass: bool,
) -> CloseWindowBehavior {
    if !session_active {
        CloseWindowBehavior::ExitImmediately
    } else if has_paid_pass && prefs.keep_paid_route_in_tray {
        CloseWindowBehavior::MinimizePaidRouteToTray
    } else {
        CloseWindowBehavior::PromptDisconnectBeforeExit
    }
}

/// Applies the "Launch when I sign in" preference safely on Windows (`HKCU\...\Run`).
pub fn apply_startup_preference(enabled: bool) -> Result<(), PlatformError> {
    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe().map_err(|err| {
            PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Could not resolve Flagg executable path: {err}"),
                None,
            )
        })?;
        win_startup::set_run_at_signin(enabled, &exe)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Ok(())
    }
}

/// Validates an external website URL before passing it to the OS browser (`W07`).
pub fn validate_external_website_url(url: &str) -> Result<&str, &'static str> {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || trimmed.len() > 2048
        || trimmed
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
        || trimmed.contains('"')
        || trimmed.contains('\'')
    {
        return Err("External URL contains invalid characters.");
    }
    let allowed = trimmed.starts_with("https://")
        || (cfg!(debug_assertions) && trimmed.starts_with("http://127.0.0.1:"));
    if !allowed {
        return Err("External URL must use HTTPS.");
    }
    Ok(trimmed)
}

/// Opens a validated external URL in the user's system browser without shell interpolation.
pub fn open_external_url(url: &str) -> Result<(), String> {
    let valid = validate_external_website_url(url).map_err(|e| e.to_owned())?;
    #[cfg(target_os = "windows")]
    {
        #[link(name = "shell32")]
        unsafe extern "system" {
            fn ShellExecuteW(
                hwnd: *mut std::ffi::c_void,
                operation: *const u16,
                file: *const u16,
                parameters: *const u16,
                directory: *const u16,
                show: i32,
            ) -> isize;
        }
        let url: Vec<u16> = valid.encode_utf16().chain([0]).collect();
        // ShellExecuteW copies these null-terminated strings during the call.
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                std::ptr::null(),
                url.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            )
        };
        if result > 32 {
            Ok(())
        } else {
            Err("Windows could not open the default browser.".to_owned())
        }
    }
    #[cfg(target_os = "macos")]
    {
        let status = std::process::Command::new("/usr/bin/open")
            .arg(valid)
            .status()
            .map_err(|err| format!("Could not open browser: {err}"))?;
        status
            .success()
            .then_some(())
            .ok_or_else(|| "macOS could not open the default browser.".into())
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(valid)
            .spawn()
            .map(|_| ())
            .map_err(|err| format!("Could not open browser: {err}"))
    }
}

/// Stable per-user installation identifier, independent of sign-in credentials.
pub fn desktop_installation_id() -> Result<String, PlatformError> {
    let directory = flagg_user_data_dir()?;
    ensure_private_dir(&directory)?;
    let path = directory.join("desktop-installation-id");
    if path.exists() {
        return read_bounded_utf8(&path, 36);
    }
    let id = crate::routing::generate_request_id()
        .map_err(|message| PlatformError::new(PlatformErrorKind::CredentialError, message, None))?;
    write_private_atomic(&path, id.as_bytes())?;
    Ok(id)
}

/// Launches a verified game executable directly without invoking a shell (`W05`).
pub fn launch_verified_game(game_id: &str, install_dir: &Path) -> Result<(), String> {
    let verified = verify_game_folder(game_id, install_dir)?;
    let hint = install_hint(&verified.game_id);
    let exe = find_matching_executable_in_folder(Path::new(&verified.install_path), &hint)
        .ok_or_else(|| "Verified game executable is no longer present.".to_owned())?;
    std::process::Command::new(&exe)
        .current_dir(&verified.install_path)
        .spawn()
        .map(|_| ())
        .map_err(|err| format!("Could not launch game executable: {err}"))
}

#[cfg(target_os = "windows")]
mod win_startup {
    use core::ffi::c_void;
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt, path::Path, ptr};

    use super::{PlatformError, PlatformErrorKind};

    type Hkey = *mut c_void;
    const HKEY_CURRENT_USER: Hkey = (-2147483647_i32 as isize) as Hkey;
    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_SZ: u32 = 1;
    const ERROR_FILE_NOT_FOUND: i32 = 2;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegCreateKeyExW(
            h_key: Hkey,
            lp_sub_key: *const u16,
            reserved: u32,
            lp_class: *const u16,
            dw_options: u32,
            sam_desired: u32,
            lp_security_attributes: *const c_void,
            phk_result: *mut Hkey,
            lpdw_disposition: *mut u32,
        ) -> i32;

        fn RegSetValueExW(
            h_key: Hkey,
            lp_value_name: *const u16,
            reserved: u32,
            dw_type: u32,
            lp_data: *const u8,
            cb_data: u32,
        ) -> i32;

        fn RegDeleteValueW(h_key: Hkey, lp_value_name: *const u16) -> i32;
        fn RegCloseKey(h_key: Hkey) -> i32;
    }

    pub(super) fn set_run_at_signin(enabled: bool, exe_path: &Path) -> Result<(), PlatformError> {
        let subkey: Vec<u16> = OsStr::new("Software\\Microsoft\\Windows\\CurrentVersion\\Run\0")
            .encode_wide()
            .collect();
        let value_name: Vec<u16> = OsStr::new("Flagg\0").encode_wide().collect();
        let mut hkey: Hkey = ptr::null_mut();

        // SAFETY: All wide strings are NUL-terminated and live across RegCreateKeyExW.
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                ptr::null(),
                0,
                KEY_SET_VALUE,
                ptr::null(),
                &mut hkey,
                ptr::null_mut(),
            )
        };
        if status != 0 {
            return Err(PlatformError::new(
                PlatformErrorKind::IoError,
                format!("Could not open Windows startup registry key (code {status})."),
                None,
            ));
        }

        let result = if enabled {
            let quoted = format!("\"{}\"", exe_path.display());
            let mut wide: Vec<u16> = OsStr::new(&quoted).encode_wide().collect();
            wide.push(0);
            let byte_len = u32::try_from(wide.len() * 2).unwrap_or(0);
            // SAFETY: hkey is an open HKEY from RegCreateKeyExW and wide is NUL-terminated UTF-16.
            let rc = unsafe {
                RegSetValueExW(
                    hkey,
                    value_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr().cast::<u8>(),
                    byte_len,
                )
            };
            if rc == 0 {
                Ok(())
            } else {
                Err(PlatformError::new(
                    PlatformErrorKind::IoError,
                    format!("Could not save Windows startup entry (code {rc})."),
                    None,
                ))
            }
        } else {
            // SAFETY: hkey is open and value_name is NUL-terminated.
            let rc = unsafe { RegDeleteValueW(hkey, value_name.as_ptr()) };
            if rc == 0 || rc == ERROR_FILE_NOT_FOUND {
                Ok(())
            } else {
                Err(PlatformError::new(
                    PlatformErrorKind::IoError,
                    format!("Could not remove Windows startup entry (code {rc})."),
                    None,
                ))
            }
        };

        // SAFETY: hkey was opened above and is closed once.
        unsafe {
            RegCloseKey(hkey);
        }
        result
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempTestDir {
        path: PathBuf,
    }

    impl TempTestDir {
        fn new(label: &str) -> Self {
            static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let seq = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "flagg_platform_test_{label}_{}_{}_{}",
                std::process::id(),
                nanos,
                seq
            ));
            fs::create_dir_all(&path).expect("create temp test dir");
            Self { path }
        }
    }

    impl Drop for TempTestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn valid_test_token() -> String {
        format!("frt1_{}", "a".repeat(43))
    }

    fn sample_start_payload(epoch: u64, acked: bool, probe_ok: bool) -> StartSessionPayload {
        StartSessionPayload {
            session_id: "sess-1234-abcd".into(),
            game_id: "counter-strike-2".into(),
            game_region: "sg".into(),
            relay_id: "in-blr-01".into(),
            profile_id: "cs2_sg_in".into(),
            game_profile_revision: 42,
            expected_service_epoch: epoch,
            lease: "signed-lease-envelope-v1".into(),
            relay_forwarding_acked: acked,
            data_plane_probe_ok: probe_ok,
        }
    }

    #[test]
    fn credential_store_redacts_debug_display_and_clears_on_sign_out_or_switch() {
        let token_a = valid_test_token();
        let token_b = format!("frt1_{}", "b".repeat(43));
        let creds_a = StoredCredentials::new(
            "acct-alice",
            "dev-win-1",
            token_a.clone(),
            RefreshMetadata {
                enrolled_at_unix: 1700000000,
                last_refreshed_unix: 1700000100,
                expires_at_unix: Some(1700086400),
                wireguard_public_key: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".into(),
                token_key_version: 1,
                refresh_handle: Some("super_secret_refresh_handle".into()),
            },
        )
        .expect("valid credentials");

        let dbg = format!("{creds_a:?}");
        let disp = format!("{creds_a}");
        assert!(!dbg.contains(&token_a));
        assert!(!disp.contains(&token_a));
        assert!(!dbg.contains("super_secret_refresh_handle"));
        assert!(dbg.contains("[REDACTED]"));

        let mem = MemoryCredentialStore::new();
        mem.save(&creds_a).unwrap();
        assert_eq!(mem.load().unwrap().unwrap().device_token, token_a);

        let creds_b = StoredCredentials::new(
            "acct-bob",
            "dev-win-2",
            token_b.clone(),
            RefreshMetadata::default(),
        )
        .unwrap();
        switch_account_credentials(&mem, &creds_b).unwrap();
        let loaded = mem.load().unwrap().unwrap();
        assert_eq!(loaded.account_id, "acct-bob");
        assert_eq!(loaded.device_token, token_b);

        mem.clear().unwrap();
        assert!(mem.load().unwrap().is_none());

        // OS store round-trip in isolated test dir.
        let tmp = TempTestDir::new("cred_os");
        let os_store = OsCredentialStore::with_dir(tmp.path.join("creds"));
        os_store.save(&creds_b).unwrap();
        let raw_on_disk = fs::read(os_store.file_path()).unwrap();
        #[cfg(target_os = "windows")]
        {
            let text = String::from_utf8_lossy(&raw_on_disk);
            assert!(
                !text.contains(&token_b),
                "DPAPI disk blob must not expose plaintext token"
            );
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(os_store.file_path())
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
            // Widening permissions must cause OsCredentialStore::load() to fail closed.
            fs::set_permissions(os_store.file_path(), fs::Permissions::from_mode(0o644)).unwrap();
            assert!(os_store.load().is_err());
            fs::set_permissions(os_store.file_path(), fs::Permissions::from_mode(0o600)).unwrap();
        }
        let reloaded = os_store.load().unwrap().unwrap();
        assert_eq!(reloaded.account_id, "acct-bob");
        assert_eq!(reloaded.device_token, token_b);
        os_store.clear().unwrap();
        assert!(os_store.load().unwrap().is_none());
        let _ = raw_on_disk;
    }

    #[test]
    #[cfg(target_os = "windows")]
    #[ignore = "requires the installed qualification service on a disposable Windows runner"]
    fn installed_windows_desktop_pipe() {
        let mut client = ServiceIpcClient::windows_pipe();
        let state = client
            .get_state()
            .expect("desktop must decode installed service state");
        assert!(state.installed && state.running && state.driver_healthy);
        assert!(
            state
                .device_public_key
                .as_deref()
                .is_some_and(crate::routing::is_valid_peer_key)
        );
        assert!(
            state
                .relay_game_ids
                .iter()
                .any(|game| game == "counter-strike-2")
        );
        assert_eq!(state.phase, RoutingPhase::Idle);
        let epoch = client.service_epoch().unwrap();
        let mut payload = sample_start_payload(epoch, false, false);
        payload.session_id = "cc0922f9-82f8-4cb5-8a44-80cb07dbc421".into();
        let error = client
            .start_session(payload)
            .expect_err("unsigned lease must be rejected");
        assert!(
            error.message.contains("signed grant"),
            "unexpected failure: {error}"
        );
        let state = client.get_state().unwrap();
        assert!(state.active_session_id.is_none());
        assert_eq!(client.service_epoch(), Some(epoch));
    }

    #[test]
    fn service_pipe_reads_new_traffic_and_older_service_replies() {
        let mut wire = serde_json::to_value(ServicePipeState::default()).unwrap();
        let fields = wire.as_object_mut().unwrap();
        fields.remove("forwarded_packets");
        fields.remove("received_packets");
        let older: ServicePipeState = serde_json::from_value(wire.clone()).unwrap();
        assert!(older.forwarded_packets.is_none());
        assert!(older.received_packets.is_none());
        assert!(older.traffic_details.is_none());

        wire["forwarded_packets"] = serde_json::json!(2);
        wire["received_packets"] = serde_json::json!(1);
        wire["traffic_details"] = serde_json::json!({
            "sent_bytes": 100,
            "received_bytes": 64,
            "last_reply_age_ms": 0,
        });
        let current: ServicePipeState = serde_json::from_value(wire).unwrap();
        assert_eq!(current.forwarded_packets, Some(2));
        assert_eq!(current.received_packets, Some(1));
        assert_eq!(current.traffic_details.unwrap().last_reply_age_ms, Some(0));
    }

    #[test]
    fn missing_windows_named_pipe_maps_gracefully_without_panicking() {
        let transport = WindowsNamedPipeTransport::new();
        assert_eq!(transport.pipe_path(), WINDOWS_NAMED_PIPE_PATH);

        let mut client = ServiceIpcClient::new(Box::new(transport));
        let err = client.get_state().unwrap_err();
        assert_eq!(err.kind, PlatformErrorKind::ServiceUnavailable);
        assert_eq!(err.actionable, Some(ErrorCode::ServiceUnavailable));

        let perm_err = map_io_ipc_error(&io::Error::from(io::ErrorKind::PermissionDenied));
        assert_eq!(perm_err.kind, PlatformErrorKind::PermissionRequired);
        let missing_err = map_io_ipc_error(&io::Error::from(io::ErrorKind::NotFound));
        assert_eq!(missing_err.kind, PlatformErrorKind::ServiceUnavailable);
        let auth_err = PlatformError::auth_required("Sign in required.");
        assert_eq!(auth_err.kind, PlatformErrorKind::AuthRequired);
        assert_eq!(auth_err.actionable, Some(ErrorCode::AuthRequired));
    }

    #[test]
    fn ipc_enforces_64kib_cap_and_rejects_unknown_shell_arg_sid_and_replay() {
        // 1. Strict 64 KiB cap on both encode and decode.
        let oversized_lease = "x".repeat(MAX_IPC_FRAME_BYTES);
        let oversized_env = IpcRequestEnvelope::new(
            "req-oversized",
            IpcCommand::GetState,
            serde_json::json!({ "extra": oversized_lease }),
        );
        assert!(oversized_env.to_frame_bytes().is_err());

        let raw_over = vec![b' '; MAX_IPC_FRAME_BYTES + 1];
        let err = decode_ipc_request_frame(&raw_over).unwrap_err();
        assert_eq!(err.kind, PlatformErrorKind::InvalidFrame);

        let mut cursor = Cursor::new(Vec::new());
        let valid_bytes =
            IpcRequestEnvelope::new("req-ok", IpcCommand::GetState, serde_json::json!({}))
                .to_frame_bytes()
                .unwrap();
        assert!(valid_bytes.len() <= MAX_IPC_FRAME_BYTES);
        write_length_prefixed_frame(&mut cursor, &valid_bytes).unwrap();
        cursor.set_position(0);
        let read_back = read_length_prefixed_frame(&mut cursor).unwrap();
        assert_eq!(read_back, valid_bytes);

        // Length prefix > 64 KiB rejected before allocation.
        let too_big_len = ((MAX_IPC_FRAME_BYTES as u32) + 1).to_le_bytes();
        let mut bad_cursor = Cursor::new(too_big_len.to_vec());
        assert_eq!(
            read_length_prefixed_frame(&mut bad_cursor)
                .unwrap_err()
                .kind,
            PlatformErrorKind::InvalidFrame
        );

        // 2. Unknown / shell execution commands rejected.
        for bad_cmd in ["shell", "exec", "cmd", "powershell", "launch_exe"] {
            let raw = format!(
                r#"{{"protocol":1,"request_id":"req-1","command":"{bad_cmd}","payload":{{}}}}"#
            );
            assert!(decode_ipc_request_frame(raw.as_bytes()).is_err());
        }

        // 3. Argument injection, paths, and spoofed SID rejected.
        for bad_payload in [
            r#"{"protocol":1,"request_id":"r1","command":"get_state","payload":{"args":["/c","whoami"]}}"#,
            r#"{"protocol":1,"request_id":"r2","command":"get_state","payload":{"sid":"S-1-5-18"}}"#,
            r#"{"protocol":1,"request_id":"r3","command":"start_session","payload":{"session_id":"s1;calc","game_id":"counter-strike-2","game_region":"sg","relay_id":"in-blr-01","profile_id":"p1","game_profile_revision":1,"expected_service_epoch":1,"lease":"ok","relay_forwarding_acked":true,"data_plane_probe_ok":true}}"#,
            r#"{"protocol":2,"request_id":"r4","command":"get_state","payload":{}}"#,
        ] {
            assert!(
                decode_ipc_request_frame(bad_payload.as_bytes()).is_err(),
                "{bad_payload}"
            );
        }

        // 4. Replay of privileged request_id rejected.
        let broker = LocalServiceBroker::new();
        let mut client = ServiceIpcClient::with_local_broker(broker);
        let env = IpcRequestEnvelope::new(
            "priv-unique-1",
            IpcCommand::InstallSetup,
            serde_json::json!({}),
        );
        assert!(client.send_envelope(&env).is_ok());
        let replay_err = client.send_envelope(&env).unwrap_err();
        assert_eq!(replay_err.kind, PlatformErrorKind::ReplayedRequest);
    }

    #[test]
    fn ipc_tracks_epoch_and_sequence_gaps_and_requires_forwarding_plus_probe_for_connected() {
        let broker = LocalServiceBroker::new();
        let mut client = ServiceIpcClient::with_local_broker(broker.clone());

        let initial = client.get_state().unwrap();
        assert_eq!(initial.phase, RoutingPhase::Idle);
        let epoch1 = client.service_epoch().unwrap();

        // StartSession without forwarding ack or data-plane probe must NOT report Connected.
        let starting = client
            .start_session(sample_start_payload(epoch1, false, false))
            .unwrap();
        assert_eq!(starting.phase, RoutingPhase::Starting);

        // Forwarding ack alone without data-plane probe still must NOT report Connected.
        let still_starting = broker.confirm_session_forwarding(true, false);
        let state_mid = client.ingest_event(&still_starting).unwrap();
        assert_eq!(state_mid.phase, RoutingPhase::Starting);

        // Once relay forwarding ack AND data-plane probe succeed, Connected is reported.
        let ready_event = broker.confirm_session_forwarding(true, true);
        let connected = client.ingest_event(&ready_event).unwrap();
        assert_eq!(connected.phase, RoutingPhase::Connected);
        assert_eq!(
            client.cached_state().map(|s| s.phase),
            Some(RoutingPhase::Connected)
        );

        // Sequence gap triggers automatic GetState reconciliation.
        let before_reconcile = client.reconciliation_count();
        let gapped = broker.emit_sequence_gap_event(5);
        let reconciled = client.ingest_event(&gapped).unwrap();
        assert_eq!(client.reconciliation_count(), before_reconcile + 1);
        assert_eq!(reconciled.phase, RoutingPhase::Connected);
        assert_eq!(client.last_sequence(), Some(broker.epoch_and_sequence().1));

        // Service restart advances service_epoch and triggers GetState reconciliation.
        let (new_epoch, _new_seq) = broker.simulate_service_restart();
        let restart_event = ServiceEvent {
            protocol: IPC_PROTOCOL_VERSION,
            service_epoch: new_epoch,
            sequence: 1,
            kind: ServiceEventKind::ServiceRestarted,
            state: ServicePipeState::default(),
        };
        let after_restart = client.ingest_event(&restart_event).unwrap();
        assert_eq!(client.service_epoch(), Some(new_epoch));
        assert_eq!(after_restart.phase, RoutingPhase::Idle);
        assert_eq!(client.reconciliation_count(), before_reconcile + 2);

        // Health flag toggling returns SERVICE_UNAVAILABLE cleanly.
        broker.set_service_health(true, false, false);
        let unhealthy_err = client
            .start_session(sample_start_payload(new_epoch, true, true))
            .unwrap_err();
        assert_eq!(unhealthy_err.kind, PlatformErrorKind::ServiceUnavailable);
        broker.set_service_health(true, true, true);
    }

    #[test]
    fn apply_update_refuses_mid_session_and_validates_signature_and_rollback_floor() {
        let broker = LocalServiceBroker::new();
        let mut client = ServiceIpcClient::with_local_broker(broker);
        client.get_state().unwrap();
        let epoch = client.service_epoch().unwrap();

        let update_check = client.check_update("0.1.0", 100).unwrap();
        assert!(update_check.update_available);
        assert!(!update_check.blocked_by_active_session);

        // Start active session -> ApplyUpdate MUST be refused mid-session!
        let active = client
            .start_session(sample_start_payload(epoch, true, true))
            .unwrap();
        assert_eq!(active.phase, RoutingPhase::Connected);

        let blocked_err = client
            .apply_update(ApplyUpdatePayload {
                target_version: "1.1.0".into(),
                release_sequence: 101,
                rollback_floor_sequence: 100,
                artifact_sha256: "a".repeat(64),
                publisher_verified: true,
                signature_verified: true,
                compatible: true,
                expected_service_epoch: epoch,
            })
            .unwrap_err();
        assert_eq!(blocked_err.kind, PlatformErrorKind::SessionConflict);
        assert_eq!(blocked_err.actionable, Some(ErrorCode::SessionConflict));

        // Stop session -> unsigned update still rejected.
        client.stop_session("sess-1234-abcd").unwrap();
        let unsigned_err = client
            .apply_update(ApplyUpdatePayload {
                target_version: "1.1.0".into(),
                release_sequence: 101,
                rollback_floor_sequence: 100,
                artifact_sha256: "a".repeat(64),
                publisher_verified: true,
                signature_verified: false,
                compatible: true,
                expected_service_epoch: epoch,
            })
            .unwrap_err();
        assert_eq!(unsigned_err.kind, PlatformErrorKind::UpdateRejected);

        // Valid signed monotonic update succeeds when Idle.
        let updated = client
            .apply_update(ApplyUpdatePayload {
                target_version: "1.1.0".into(),
                release_sequence: 101,
                rollback_floor_sequence: 101,
                artifact_sha256: "b".repeat(64),
                publisher_verified: true,
                signature_verified: true,
                compatible: true,
                expected_service_epoch: epoch,
            })
            .unwrap();
        assert_eq!(updated.service_version, "1.1.0");
        assert_eq!(updated.release_sequence, 101);

        // Downgrade below rollback floor rejected.
        let new_epoch = client.service_epoch().unwrap();
        let downgrade_err = client
            .apply_update(ApplyUpdatePayload {
                target_version: "1.0.0".into(),
                release_sequence: 100,
                rollback_floor_sequence: 100,
                artifact_sha256: "c".repeat(64),
                publisher_verified: true,
                signature_verified: true,
                compatible: true,
                expected_service_epoch: new_epoch,
            })
            .unwrap_err();
        assert_eq!(downgrade_err.kind, PlatformErrorKind::UpdateRejected);
    }

    #[test]
    fn diagnostics_strictly_redacts_tokens_emails_ips_and_paths_and_reports_save_outcomes() {
        let token = valid_test_token();
        let report = DiagnosticsReport::build(DiagnosticsInput {
            correlation_id: "FLG-WIN-0F42".into(),
            app_version: "Flagg 0.1.0".into(),
            os_target: "Windows 11 (x86_64)".into(),
            routing_phase: RoutingPhase::ServiceUnavailable,
            service_epoch: 4,
            service_sequence: 19,
            service_installed: true,
            service_running: false,
            driver_healthy: false,
            last_error_code: Some(ErrorCode::ServiceUnavailable),
            last_error_detail: Some(format!(
                "Failed for alice.player@example.com with Bearer secret_abc123 and {token} connecting to 203.0.113.45:27015 and [2001:db8::42]:443 from C:\\Users\\alice\\Games\\Counter-Strike\\cs2.exe and /Users/alice/Downloads/run.sh"
            )),
            recent_probe_summary: Some(DiagnosticsProbeSummary {
                game_id: "counter-strike-2".into(),
                game_region: "sg".into(),
                relay_region: Some("India · Bengaluru".into()),
                policy_revision: "rev-42".into(),
                checked_at_label: "2026-11-25T14:30:00Z".into(),
                direct_median_ms: Some(78.0),
                direct_p95_ms: Some(92.0),
                direct_loss_pct: Some(0.0),
                flagg_median_ms: Some(54.0),
                flagg_p95_ms: Some(65.0),
                flagg_loss_pct: Some(0.0),
                sample_count: 20,
                direct_won: false,
            }),
            notes: vec!["Authorization: Bearer another_secret".into()],
        });

        let preview = report.preview_text();
        let json = report.to_redacted_json().unwrap();
        for text in [&preview, &json] {
            assert!(text.contains("FLG-WIN-0F42"));
            assert!(text.contains("SERVICE_UNAVAILABLE"));
            assert!(text.contains("2026-11-25T14:30:00Z"));
            assert!(!text.contains(&token));
            assert!(!text.contains("secret_abc123"));
            assert!(!text.contains("another_secret"));
            assert!(!text.contains("alice.player@example.com"));
            assert!(!text.contains("203.0.113.45"));
            assert!(!text.contains("2001:db8::42"));
            assert!(!text.contains("C:\\Users\\alice"));
            assert!(!text.contains("cs2.exe"));
            assert!(!text.contains("/Users/alice"));
        }

        let url_and_spaced_path = redact_diagnostics_text(
            r#"India · Bengaluru 🇳🇵 {"url":"https://203.0.113.99:8443/probe","email":"bob@example.org","token":"frt1_abcdef"} at C:\Program Files (x86)\Steam\cs2.exe · Bearer tok_xyz"#,
        );
        assert!(url_and_spaced_path.contains("India · Bengaluru"));
        assert!(!url_and_spaced_path.contains("203.0.113.99"));
        assert!(!url_and_spaced_path.contains("bob@example.org"));
        assert!(!url_and_spaced_path.contains("frt1_abcdef"));
        assert!(!url_and_spaced_path.contains("tok_xyz"));
        assert!(!url_and_spaced_path.contains("Program Files"));
        assert!(!url_and_spaced_path.contains("cs2.exe"));

        // Save As outcomes: Canceled, Saved, WriteFailed.
        assert_eq!(
            export_diagnostics_to_path(&preview, None),
            DiagnosticsExportOutcome::Canceled
        );

        let tmp = TempTestDir::new("diag_export");
        let export_file = tmp.path.join("flagg-diag.txt");
        let saved = export_diagnostics_to_path(&preview, Some(&export_file));
        assert_eq!(
            saved,
            DiagnosticsExportOutcome::Saved {
                path_display: "flagg-diag.txt".into()
            }
        );
        assert!(
            fs::read_to_string(&export_file)
                .unwrap()
                .contains("FLG-WIN-0F42")
        );

        // Attempting to write into a path where parent is a regular file yields WriteFailed.
        let bad_target = export_file.join("nested.txt");
        let failed = export_diagnostics_to_path(&preview, Some(&bad_target));
        assert!(matches!(
            failed,
            DiagnosticsExportOutcome::WriteFailed { .. }
        ));
    }

    #[test]
    fn parses_steam_epic_riot_manifests_and_verifies_game_folders_without_disk_scan() {
        let tmp = TempTestDir::new("launcher_discovery");
        let steam_lib = tmp.path.join("SteamLibrary");
        let steamapps = steam_lib.join("steamapps");
        let cs2_dir = steamapps
            .join("common")
            .join("Counter-Strike Global Offensive");
        fs::create_dir_all(cs2_dir.join("game/bin/win64")).unwrap();
        fs::write(cs2_dir.join("game/bin/win64/cs2.exe"), b"MZ").unwrap();

        let vdf_path = steamapps.join("libraryfolders.vdf");
        let escaped_lib = steam_lib.to_string_lossy().replace('\\', "\\\\");
        fs::write(
            &vdf_path,
            format!(
                r#""libraryfolders"
{{
    "0"
    {{
        "path"		"{escaped_lib}"
        "apps"
        {{
            "730"		"35000000000"
        }}
    }}
}}"#
            ),
        )
        .unwrap();
        fs::write(
            steamapps.join("appmanifest_730.acf"),
            r#""AppState"
{
    "appid"		"730"
    "name"		"Counter-Strike 2"
    "StateFlags"		"4"
    "installdir"		"Counter-Strike Global Offensive"
}"#,
        )
        .unwrap();

        // Epic manifest
        let epic_dir = tmp.path.join("EpicManifests");
        fs::create_dir_all(&epic_dir).unwrap();
        let fn_dir = tmp.path.join("Fortnite");
        fs::create_dir_all(fn_dir.join("Binaries/Win64")).unwrap();
        fs::write(
            fn_dir.join("Binaries/Win64/FortniteClient-Win64-Shipping.exe"),
            b"MZ",
        )
        .unwrap();
        fs::write(
            epic_dir.join("fortnite.item"),
            serde_json::json!({
                "AppName": "Fortnite",
                "DisplayName": "Fortnite",
                "InstallLocation": fn_dir.to_string_lossy(),
                "LaunchExecutable": "FortniteClient-Win64-Shipping.exe",
                "bIsIncompleteInstall": false
            })
            .to_string(),
        )
        .unwrap();

        // Riot manifest
        let val_dir = tmp.path.join("Riot Games").join("VALORANT").join("live");
        fs::create_dir_all(val_dir.join("ShooterGame/Binaries/Win64")).unwrap();
        fs::write(
            val_dir.join("ShooterGame/Binaries/Win64/VALORANT-Win64-Shipping.exe"),
            b"MZ",
        )
        .unwrap();
        let riot_json = tmp.path.join("RiotClientInstalls.json");
        fs::write(
            &riot_json,
            serde_json::json!({
                "associated_client": {
                    val_dir.to_string_lossy(): "C:/Riot Games/Riot Client/RiotClientServices.exe"
                },
                "rc_live": "C:/Riot Games/Riot Client/RiotClientServices.exe"
            })
            .to_string(),
        )
        .unwrap();

        let roots = DiscoveryRoots {
            steam_vdf_paths: vec![vdf_path],
            epic_manifests_dirs: vec![epic_dir],
            riot_installs_paths: vec![riot_json],
            local_appdata_dir: None,
        };
        let discovered = discover_installed_games_in(&roots);
        assert_eq!(discovered["counter-strike-2"].launcher, "Steam");
        assert_eq!(discovered["fortnite"].launcher, "Epic Games");
        assert_eq!(discovered["valorant"].launcher, "Riot Client");

        // Folder verification succeeds on valid folder and rejects mismatched/root paths.
        let verified = verify_game_folder("counter-strike-2", &cs2_dir).unwrap();
        assert!(verified.verified_by_user);
        assert!(verify_game_folder("dota-2", &cs2_dir).is_err());
        assert!(verify_game_folder("counter-strike-2", Path::new("/")).is_err());
        assert!(
            parse_steam_app_manifest(r#""AppState" { "appid" "730" "installdir" "../escape" }"#)
                .is_err()
        );
    }

    #[test]
    fn persists_preferences_and_enforces_tray_consent_policy() {
        let tmp = TempTestDir::new("prefs");
        let prefs_path = tmp.path.join("preferences.json");
        let store = PreferencesStore::with_path(&prefs_path);
        assert_eq!(store.path(), prefs_path.as_path());
        let mut prefs = Preferences {
            launch_at_startup: true,
            keep_paid_route_in_tray: true,
            larger_text: true,
            ..Preferences::default()
        };
        prefs.favorites.insert("counter-strike-2".into());
        store.save(&prefs).unwrap();

        let loaded = store.load().unwrap();
        assert!(loaded.launch_at_startup);
        assert!(loaded.keep_paid_route_in_tray);
        assert!(loaded.larger_text);
        assert!(loaded.favorites.contains("counter-strike-2"));

        assert_eq!(
            close_window_behavior(&loaded, true, true),
            CloseWindowBehavior::MinimizePaidRouteToTray
        );
        assert_eq!(
            close_window_behavior(&loaded, true, false),
            CloseWindowBehavior::PromptDisconnectBeforeExit
        );
        assert_eq!(
            close_window_behavior(&loaded, false, true),
            CloseWindowBehavior::ExitImmediately
        );
    }
}
