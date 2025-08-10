//! Types for manipulating systemd userdb JSON records.
//! See <https://systemd.io/USER_RECORD/> for documentation.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum UserDisposition {
    Intrinsic,
    System,
    Dynamic,
    #[default]
    Regular,
    Container,
    Reserved,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum UserStorage {
    #[default]
    Classic,
    Luks,
    Directory,
    Subvolume,
    Fscrypt,
    Cifs,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum AutoResizeMode {
    #[default]
    Off,
    Grow,
    ShrinkAndGrow,
}

/// NOTE: all fields other than user_name are optional
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RegularProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blob_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blob_manifest: Option<HashMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub real_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposition: Option<UserDisposition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_change_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_password_change_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shell: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub umask: Option<u16>, // between 0 and 511
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_languages: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nice_level: Option<i8>, // between -20 and 19
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_before_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_after_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub storage: Option<UserStorage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_size_relative: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skeleton_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_mode: Option<u16>, // between 0 and 511
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasks_max: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_high: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_max: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_weight: Option<u64>, // between 0 and 10000, default 100
    #[serde(skip_serializing_if = "Option::is_none")]
    pub io_weight: Option<u64>, // between 0 and 10000, default 100
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mount_no_devices: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mount_no_suid: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mount_no_execute: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cifs_domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cifs_user_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cifs_service: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cifs_extra_mount_options: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gid: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_of: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_system_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub partition_uuid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_uuid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_system_uuid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_discard: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_offline_discard: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_extra_mount_options: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_cipher: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_cipher_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_volume_key_size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_pkbdf_hash_algorithm: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_pkbdf_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_pkbdf_force_iterations: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_pkbdf_time_cost_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_pkbdf_memory_cost: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_pkbdf_parallel_threads: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub luks_sector_size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_resize_mode: Option<AutoResizeMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rebalance_weight: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_interval_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_burst: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enforce_password_policy: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_login: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_session_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_session_launcher: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_delay_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kill_processes: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_change_min_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_change_max_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_change_warn_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_change_inactive_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_change_now: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pkcs_11_token_uri: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fido_2_hmac_credential: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_key_type: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_modifiable_fields: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_modifiable_blobs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_modifiable_privileged: Option<Vec<String>>,

    /// Extra unknown fields.
    #[serde(flatten)]
    pub unknown: HashMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Pkcs11Object {
    pub uri: String,
    pub data: String,
    pub hashed_password: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Fido2Object {
    pub credential: String,
    pub salt: String,
    pub hashed_password: String,
    pub up: bool,
    pub uv: bool,
    pub client_pin: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryKeyObject {
    #[serde(rename = "type")]
    pub key_type: String,
    pub hashed_password: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrivilegedProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hashed_password: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssh_authorized_keys: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pkcs_11_encrypted_key: Option<Vec<Pkcs11Object>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fido_2_hmac_salt: Option<Vec<Fido2Object>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_key: Option<Vec<RecoveryKeyObject>>,

    /// Extra unknown fields.
    #[serde(flatten)]
    pub unknown: HashMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(untagged)]
pub enum MaybeMultiple {
    Single(String),
    Multiple(Vec<String>),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PerMachineProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_machine_id: Option<MaybeMultiple>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_hostname: Option<MaybeMultiple>,

    #[serde(flatten)]
    pub properties: RegularProperties,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StatusProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_usage: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_free: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_ceiling: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_floor: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed_locally: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub good_authentication_counter: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bad_authentication_counter: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_good_authentication_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_bad_authentication_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_begin_u_sec: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_mode: Option<u16>, // between 0 and 511
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_system_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_shell: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_home_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_fallback: Option<bool>,

    /// Extra unknown fields.
    #[serde(flatten)]
    pub unknown: HashMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SignatureObject {
    pub data: String,
    pub key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SecretProperties {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_pin: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pkcs_11_protected_authentication_path_permitted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fido_2_user_presence_permitted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fido_2_user_verification_permitted: Option<bool>,

    /// Extra unknown fields.
    #[serde(flatten)]
    pub unknown: HashMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UserRecord {
    /// Non-standard extension attribute. Not to be used by anything else. If
    /// true, the user is considered "managed" by homed-reconciler, and is
    /// eligible for modification, including deletion. If false,
    /// homed-reconciler will refuse to manage the user.
    #[serde(rename = "__z_managed_by_nixos", default)]
    pub managed: bool,

    #[serde(flatten)]
    pub regular: RegularProperties,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub privileged: Option<PrivilegedProperties>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_machine: Option<Vec<PerMachineProperties>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<HashMap<String, RegularProperties>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<HashMap<String, StatusProperties>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<Vec<SignatureObject>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<SecretProperties>,
}
