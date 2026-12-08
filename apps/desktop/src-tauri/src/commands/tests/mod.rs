//! Desktop command regression tests, grouped by domain. Shared imports live here and
//! reach each domain module through `use super::*`; shared helpers live in `fixtures`.

use super::staged_bundles::import_staged_bundle_at;
use super::*;
use nekodrop_core::Device;
use nekolink_protocol::SignedSessionIdentityBinding;
use std::net::IpAddr;

use crate::commands::transfer_dtos::RECEIVE_FILE_PREVIEW_LIMIT;
use nekolink_protocol::{
    BundleChecksums, BundleCompatibility, BundleFile, BundleManifest, BundlePermissionScope,
    BundlePermissions, BundleSecretsPolicy, BundleSender, BundleSummary, BundleType,
    BundleWriteMode, BundleWritePermission, Capability, BUNDLE_CHECKSUM_SHA256, BUNDLE_SCHEMA_V1,
    PROTOCOL_VERSION,
};
use std::collections::BTreeMap;

mod fixtures;

mod bridge_action_results;
mod bridge_action_status;
mod bridge_authorization;
mod bridge_authorization_store;
mod bridge_bundle_detail;
mod bridge_event_cursor;
mod bridge_event_delivery;
mod bridge_event_scope;
mod bridge_idempotency;
mod bridge_import_execution;
mod bridge_pending_actions;
mod bridge_queue;
mod bridge_read_scope;
mod bridge_send_execution;
mod bundle;
mod device_trust;
mod receive_policy;
mod transfer;
