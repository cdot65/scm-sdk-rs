//! Canonical SCM Subscription services (`/subscription/v1/instances` and `/subscription/v1/licenses`).
//!
//! Backed by pinned `PaloAltoNetworks/pan.dev` (`fdd6556`) `Instance.yaml` and
//! `Licenses.yaml`, reconciled with live SCM responses.

use crate::data::{Extensions, JsonValue, Optional, Patch};
#[cfg(feature = "subscription")]
use crate::{Client, Error, ErrorKind, RawRequest, RequestOptions, Result};
#[cfg(feature = "subscription")]
use http::Method;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::DeserializeOwned,
    ser::{Error as _, SerializeMap},
};
use serde_json::{Map, Value};

/// Default Strata Cloud Manager Subscription endpoint (`https://api.sase.paloaltonetworks.com`).
pub const DEFAULT_SUBSCRIPTION_ENDPOINT: &str = "https://api.sase.paloaltonetworks.com";

/// Typed contracts for SCM Subscription. Enabled by `models-subscription`, `subscription`, or `models`.
pub mod models {
    pub use super::{
        AllocationType, ClaimedLicense, CreateFreeInstanceRequest, CreateInstanceResponse,
        InstanceAssociation, LicenseAllocationItem, LicenseEntitlement, OnboardInstanceItem,
        OnboardInstanceResponse, SubscriptionInstance,
    };
}

fn take_optional<T: DeserializeOwned>(raw: &mut Map<String, Value>, key: &str) -> Optional<T> {
    let Some(value) = raw.remove(key) else {
        return Optional::Unset;
    };
    match crate::json_decode::from_value::<Optional<T>>(value.clone()) {
        Ok(parsed) => parsed,
        Err(_) => {
            raw.insert(key.into(), value);
            Optional::Unset
        }
    }
}

fn take_patch<T: DeserializeOwned>(raw: &mut Map<String, Value>, key: &str) -> Patch<T> {
    let Some(value) = raw.remove(key) else {
        return Patch::Unset;
    };
    match crate::json_decode::from_value::<Patch<T>>(value.clone()) {
        Ok(parsed) => parsed,
        Err(_) => {
            raw.insert(key.into(), value);
            Patch::Unset
        }
    }
}

fn take_patch_i64_or_string(raw: &mut Map<String, Value>, key: &str) -> Patch<i64> {
    let Some(value) = raw.remove(key) else {
        return Patch::Unset;
    };
    match &value {
        Value::Null => Patch::Null,
        Value::Number(num) => {
            if let Some(v) = num.as_i64() {
                Patch::Value(v)
            } else if let Ok(v) = num.to_string().parse::<i64>() {
                Patch::Value(v)
            } else {
                raw.insert(key.into(), value);
                Patch::Unset
            }
        }
        Value::String(s) => match s.trim().parse::<i64>() {
            Ok(v) => Patch::Value(v),
            Err(_) => {
                raw.insert(key.into(), value);
                Patch::Unset
            }
        },
        _ => {
            raw.insert(key.into(), value);
            Patch::Unset
        }
    }
}

fn remaining_extensions(raw: Map<String, Value>) -> Extensions<JsonValue> {
    raw.into_iter()
        .map(|(k, v)| (k, JsonValue::new(v)))
        .collect()
}

fn check_collisions<S: Serializer>(
    present: &[(&str, bool)],
    extensions: &Extensions<JsonValue>,
) -> std::result::Result<(), S::Error> {
    if present
        .iter()
        .any(|(key, is_set)| *is_set && extensions.get(key).is_some())
    {
        return Err(S::Error::custom(
            "extension collides with a known model field",
        ));
    }
    Ok(())
}

#[cfg(feature = "subscription")]
fn validate_nonblank(value: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Instances (/subscription/v1/instances)
// ---------------------------------------------------------------------------

/// Related app instance association attached to a [`SubscriptionInstance`].
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct InstanceAssociation {
    pub app_id: Optional<String>,
    pub instance_id: Patch<String>,
    pub tenant_id: Patch<String>,
    pub csp_tenant_id: Patch<String>,
    pub tsg_id: Patch<String>,
    pub region: Patch<String>,
    pub serial_number: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(InstanceAssociation);

impl<'de> Deserialize<'de> for InstanceAssociation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let app_id = take_optional(&mut raw, "app_id");
        let instance_id = take_patch(&mut raw, "instance_id");
        let tenant_id = take_patch(&mut raw, "tenant_id");
        let csp_tenant_id = take_patch(&mut raw, "csp_tenant_id");
        let tsg_id = take_patch(&mut raw, "tsg_id");
        let region = take_patch(&mut raw, "region");
        let serial_number = take_patch(&mut raw, "serial_number");
        Ok(Self {
            app_id,
            instance_id,
            tenant_id,
            csp_tenant_id,
            tsg_id,
            region,
            serial_number,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for InstanceAssociation {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("app_id", !self.app_id.is_unset()),
                ("instance_id", !self.instance_id.is_unset()),
                ("tenant_id", !self.tenant_id.is_unset()),
                ("csp_tenant_id", !self.csp_tenant_id.is_unset()),
                ("tsg_id", !self.tsg_id.is_unset()),
                ("region", !self.region.is_unset()),
                ("serial_number", !self.serial_number.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.instance_id.is_unset() {
            map.serialize_entry("instance_id", &self.instance_id)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.csp_tenant_id.is_unset() {
            map.serialize_entry("csp_tenant_id", &self.csp_tenant_id)?;
        }
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        if !self.region.is_unset() {
            map.serialize_entry("region", &self.region)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Provisioned SCM application instance returned by `GET /subscription/v1/instances`.
///
/// Ordinary `Debug` formatting is fully redacted so sensitive metadata such as
/// `auth_code` or `extra.wildfire_api_key` is never printed implicitly.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionInstance {
    pub app_id: Optional<String>,
    pub instance_id: Patch<String>,
    pub tenant_id: Patch<String>,
    pub csp_tenant_id: Patch<String>,
    pub tsg_id: Patch<String>,
    pub tenant_instance_name: Patch<String>,
    pub license_name: Patch<String>,
    pub license_quota_id: Patch<String>,
    pub auth_code: Patch<String>,
    pub created_by: Patch<String>,
    pub description: Patch<String>,
    pub region: Patch<String>,
    pub platform_region: Patch<String>,
    pub serial_number: Patch<String>,
    pub sku: Patch<String>,
    pub status: Patch<String>,
    pub provisioning_status: Patch<String>,
    pub provisioning_message: Patch<String>,
    pub message: Patch<String>,
    pub support_account_id: Patch<String>,
    pub support_account_name: Patch<String>,
    pub source_version: Patch<String>,
    pub url: Patch<String>,
    pub iam_controlled: Patch<bool>,
    pub associations: Patch<Vec<InstanceAssociation>>,
    pub developer_defined_fields: Patch<JsonValue>,
    pub extra: Patch<JsonValue>,
    pub runtime_attributes: Patch<JsonValue>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(SubscriptionInstance);

impl<'de> Deserialize<'de> for SubscriptionInstance {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let app_id = take_optional(&mut raw, "app_id");
        let instance_id = take_patch(&mut raw, "instance_id");
        let tenant_id = take_patch(&mut raw, "tenant_id");
        let csp_tenant_id = take_patch(&mut raw, "csp_tenant_id");
        let tsg_id = take_patch(&mut raw, "tsg_id");
        let tenant_instance_name = take_patch(&mut raw, "tenant_instance_name");
        let license_name = take_patch(&mut raw, "license_name");
        let license_quota_id = take_patch(&mut raw, "license_quota_id");
        let auth_code = take_patch(&mut raw, "auth_code");
        let created_by = take_patch(&mut raw, "created_by");
        let description = take_patch(&mut raw, "description");
        let region = take_patch(&mut raw, "region");
        let platform_region = take_patch(&mut raw, "platform_region");
        let serial_number = take_patch(&mut raw, "serial_number");
        let sku = take_patch(&mut raw, "sku");
        let status = take_patch(&mut raw, "status");
        let provisioning_status = take_patch(&mut raw, "provisioning_status");
        let provisioning_message = take_patch(&mut raw, "provisioning_message");
        let message = take_patch(&mut raw, "message");
        let support_account_id = take_patch(&mut raw, "support_account_id");
        let support_account_name = take_patch(&mut raw, "support_account_name");
        let source_version = take_patch(&mut raw, "source_version");
        let url = take_patch(&mut raw, "url");
        let iam_controlled = take_patch(&mut raw, "iam_controlled");
        let associations = take_patch(&mut raw, "associations");
        let developer_defined_fields = take_patch(&mut raw, "developer_defined_fields");
        let extra = take_patch(&mut raw, "extra");
        let runtime_attributes = take_patch(&mut raw, "runtime_attributes");
        Ok(Self {
            app_id,
            instance_id,
            tenant_id,
            csp_tenant_id,
            tsg_id,
            tenant_instance_name,
            license_name,
            license_quota_id,
            auth_code,
            created_by,
            description,
            region,
            platform_region,
            serial_number,
            sku,
            status,
            provisioning_status,
            provisioning_message,
            message,
            support_account_id,
            support_account_name,
            source_version,
            url,
            iam_controlled,
            associations,
            developer_defined_fields,
            extra,
            runtime_attributes,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for SubscriptionInstance {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("app_id", !self.app_id.is_unset()),
                ("instance_id", !self.instance_id.is_unset()),
                ("tenant_id", !self.tenant_id.is_unset()),
                ("csp_tenant_id", !self.csp_tenant_id.is_unset()),
                ("tsg_id", !self.tsg_id.is_unset()),
                (
                    "tenant_instance_name",
                    !self.tenant_instance_name.is_unset(),
                ),
                ("license_name", !self.license_name.is_unset()),
                ("license_quota_id", !self.license_quota_id.is_unset()),
                ("auth_code", !self.auth_code.is_unset()),
                ("created_by", !self.created_by.is_unset()),
                ("description", !self.description.is_unset()),
                ("region", !self.region.is_unset()),
                ("platform_region", !self.platform_region.is_unset()),
                ("serial_number", !self.serial_number.is_unset()),
                ("sku", !self.sku.is_unset()),
                ("status", !self.status.is_unset()),
                ("provisioning_status", !self.provisioning_status.is_unset()),
                (
                    "provisioning_message",
                    !self.provisioning_message.is_unset(),
                ),
                ("message", !self.message.is_unset()),
                ("support_account_id", !self.support_account_id.is_unset()),
                (
                    "support_account_name",
                    !self.support_account_name.is_unset(),
                ),
                ("source_version", !self.source_version.is_unset()),
                ("url", !self.url.is_unset()),
                ("iam_controlled", !self.iam_controlled.is_unset()),
                ("associations", !self.associations.is_unset()),
                (
                    "developer_defined_fields",
                    !self.developer_defined_fields.is_unset(),
                ),
                ("extra", !self.extra.is_unset()),
                ("runtime_attributes", !self.runtime_attributes.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.instance_id.is_unset() {
            map.serialize_entry("instance_id", &self.instance_id)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.csp_tenant_id.is_unset() {
            map.serialize_entry("csp_tenant_id", &self.csp_tenant_id)?;
        }
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        if !self.tenant_instance_name.is_unset() {
            map.serialize_entry("tenant_instance_name", &self.tenant_instance_name)?;
        }
        if !self.license_name.is_unset() {
            map.serialize_entry("license_name", &self.license_name)?;
        }
        if !self.license_quota_id.is_unset() {
            map.serialize_entry("license_quota_id", &self.license_quota_id)?;
        }
        if !self.auth_code.is_unset() {
            map.serialize_entry("auth_code", &self.auth_code)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.region.is_unset() {
            map.serialize_entry("region", &self.region)?;
        }
        if !self.platform_region.is_unset() {
            map.serialize_entry("platform_region", &self.platform_region)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        if !self.sku.is_unset() {
            map.serialize_entry("sku", &self.sku)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.provisioning_status.is_unset() {
            map.serialize_entry("provisioning_status", &self.provisioning_status)?;
        }
        if !self.provisioning_message.is_unset() {
            map.serialize_entry("provisioning_message", &self.provisioning_message)?;
        }
        if !self.message.is_unset() {
            map.serialize_entry("message", &self.message)?;
        }
        if !self.support_account_id.is_unset() {
            map.serialize_entry("support_account_id", &self.support_account_id)?;
        }
        if !self.support_account_name.is_unset() {
            map.serialize_entry("support_account_name", &self.support_account_name)?;
        }
        if !self.source_version.is_unset() {
            map.serialize_entry("source_version", &self.source_version)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.iam_controlled.is_unset() {
            map.serialize_entry("iam_controlled", &self.iam_controlled)?;
        }
        if !self.associations.is_unset() {
            map.serialize_entry("associations", &self.associations)?;
        }
        if !self.developer_defined_fields.is_unset() {
            map.serialize_entry("developer_defined_fields", &self.developer_defined_fields)?;
        }
        if !self.extra.is_unset() {
            map.serialize_entry("extra", &self.extra)?;
        }
        if !self.runtime_attributes.is_unset() {
            map.serialize_entry("runtime_attributes", &self.runtime_attributes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

#[cfg(feature = "subscription")]
const CREATE_FREE_KNOWN: &[&str] = &[
    "app_id",
    "support_account_id",
    "support_account_name",
    "region",
    "is_eula_accepted",
];

/// Request body for provisioning a free app instance (`POST /subscription/v1/instances`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateFreeInstanceRequest {
    pub app_id: String,
    pub support_account_id: String,
    pub support_account_name: String,
    pub region: String,
    pub is_eula_accepted: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(CreateFreeInstanceRequest);

impl CreateFreeInstanceRequest {
    pub fn new(
        app_id: impl Into<String>,
        support_account_id: impl Into<String>,
        support_account_name: impl Into<String>,
        region: impl Into<String>,
        is_eula_accepted: bool,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            support_account_id: support_account_id.into(),
            support_account_name: support_account_name.into(),
            region: region.into(),
            is_eula_accepted,
            extensions: Extensions::new(),
        }
    }

    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    #[cfg(feature = "subscription")]
    fn validate(&self) -> Result<()> {
        validate_nonblank(&self.app_id)?;
        validate_nonblank(&self.support_account_id)?;
        validate_nonblank(&self.support_account_name)?;
        validate_nonblank(&self.region)?;
        if self
            .extensions
            .keys()
            .any(|k| CREATE_FREE_KNOWN.contains(&k.as_str()))
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
}

impl Serialize for CreateFreeInstanceRequest {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("app_id", true),
                ("support_account_id", true),
                ("support_account_name", true),
                ("region", true),
                ("is_eula_accepted", true),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("app_id", &self.app_id)?;
        map.serialize_entry("support_account_id", &self.support_account_id)?;
        map.serialize_entry("support_account_name", &self.support_account_name)?;
        map.serialize_entry("region", &self.region)?;
        map.serialize_entry("is_eula_accepted", &self.is_eula_accepted)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Response from `POST /subscription/v1/instances` (free app instance creation).
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct CreateInstanceResponse {
    pub app_id: Patch<String>,
    pub job_id: Optional<String>,
    pub status: Patch<String>,
    pub tenant_id: Patch<String>,
    pub tenant_instance_name: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(CreateInstanceResponse);

impl<'de> Deserialize<'de> for CreateInstanceResponse {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let app_id = take_patch(&mut raw, "app_id");
        let job_id = take_optional(&mut raw, "job_id");
        let status = take_patch(&mut raw, "status");
        let tenant_id = take_patch(&mut raw, "tenant_id");
        let tenant_instance_name = take_patch(&mut raw, "tenant_instance_name");
        Ok(Self {
            app_id,
            job_id,
            status,
            tenant_id,
            tenant_instance_name,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for CreateInstanceResponse {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("app_id", !self.app_id.is_unset()),
                ("job_id", !self.job_id.is_unset()),
                ("status", !self.status.is_unset()),
                ("tenant_id", !self.tenant_id.is_unset()),
                (
                    "tenant_instance_name",
                    !self.tenant_instance_name.is_unset(),
                ),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.job_id.is_unset() {
            map.serialize_entry("job_id", &self.job_id)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.tenant_instance_name.is_unset() {
            map.serialize_entry("tenant_instance_name", &self.tenant_instance_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// License allocation mode for onboarding a child tenant instance.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AllocationType {
    Full,
    Shared,
    Custom(String),
}
crate::redaction::redacted_debug!(AllocationType);

impl AllocationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Full => "FULL",
            Self::Shared => "SHARED",
            Self::Custom(v) => v.as_str(),
        }
    }
}

impl Serialize for AllocationType {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for AllocationType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "FULL" => Self::Full,
            "SHARED" => Self::Shared,
            _ => Self::Custom(s),
        })
    }
}

/// Single SKU allocation line inside [`OnboardInstanceItem`].
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LicenseAllocationItem {
    pub app_id: String,
    pub license_type: String,
    pub allocation_size: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(LicenseAllocationItem);

impl LicenseAllocationItem {
    pub fn new(
        app_id: impl Into<String>,
        license_type: impl Into<String>,
        allocation_size: impl Into<String>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            license_type: license_type.into(),
            allocation_size: allocation_size.into(),
            extensions: Extensions::new(),
        }
    }
}

impl Serialize for LicenseAllocationItem {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("app_id", true),
                ("license_type", true),
                ("allocation_size", true),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("app_id", &self.app_id)?;
        map.serialize_entry("license_type", &self.license_type)?;
        map.serialize_entry("allocation_size", &self.allocation_size)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Single entry in an `onboard_instances` batch array (`POST /subscription/v1/instances`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OnboardInstanceItem {
    pub app_id: String,
    #[serde(default)]
    pub allocation: Optional<Vec<LicenseAllocationItem>>,
    #[serde(default)]
    pub allocation_type: Optional<AllocationType>,
    #[serde(default)]
    pub is_eula_accepted: Optional<bool>,
    #[serde(default)]
    pub license_id: Optional<String>,
    #[serde(default)]
    pub platform_region: Optional<String>,
    #[serde(default)]
    pub tenant_id: Optional<String>,
    #[serde(default)]
    pub tsg_name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(OnboardInstanceItem);

impl OnboardInstanceItem {
    pub fn new(app_id: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            allocation: Optional::Unset,
            allocation_type: Optional::Unset,
            is_eula_accepted: Optional::Unset,
            license_id: Optional::Unset,
            platform_region: Optional::Unset,
            tenant_id: Optional::Unset,
            tsg_name: Optional::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_allocation(mut self, allocation: Vec<LicenseAllocationItem>) -> Self {
        self.allocation = Optional::Value(allocation);
        self
    }

    pub fn with_allocation_type(mut self, allocation_type: AllocationType) -> Self {
        self.allocation_type = Optional::Value(allocation_type);
        self
    }

    pub fn with_eula_accepted(mut self, accepted: bool) -> Self {
        self.is_eula_accepted = Optional::Value(accepted);
        self
    }

    pub fn with_license_id(mut self, license_id: impl Into<String>) -> Self {
        self.license_id = Optional::Value(license_id.into());
        self
    }

    pub fn with_platform_region(mut self, region: impl Into<String>) -> Self {
        self.platform_region = Optional::Value(region.into());
        self
    }

    pub fn with_tenant_id(mut self, tenant_id: impl Into<String>) -> Self {
        self.tenant_id = Optional::Value(tenant_id.into());
        self
    }

    pub fn with_tsg_name(mut self, tsg_name: impl Into<String>) -> Self {
        self.tsg_name = Optional::Value(tsg_name.into());
        self
    }

    pub fn with_extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    #[cfg(feature = "subscription")]
    fn validate(&self) -> Result<()> {
        validate_nonblank(&self.app_id)
    }
}

impl Serialize for OnboardInstanceItem {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("app_id", true),
                ("allocation", !self.allocation.is_unset()),
                ("allocation_type", !self.allocation_type.is_unset()),
                ("is_eula_accepted", !self.is_eula_accepted.is_unset()),
                ("license_id", !self.license_id.is_unset()),
                ("platform_region", !self.platform_region.is_unset()),
                ("tenant_id", !self.tenant_id.is_unset()),
                ("tsg_name", !self.tsg_name.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("app_id", &self.app_id)?;
        if !self.allocation.is_unset() {
            map.serialize_entry("allocation", &self.allocation)?;
        }
        if !self.allocation_type.is_unset() {
            map.serialize_entry("allocation_type", &self.allocation_type)?;
        }
        if !self.is_eula_accepted.is_unset() {
            map.serialize_entry("is_eula_accepted", &self.is_eula_accepted)?;
        }
        if !self.license_id.is_unset() {
            map.serialize_entry("license_id", &self.license_id)?;
        }
        if !self.platform_region.is_unset() {
            map.serialize_entry("platform_region", &self.platform_region)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.tsg_name.is_unset() {
            map.serialize_entry("tsg_name", &self.tsg_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Asynchronous job response from `POST /subscription/v1/instances` (onboard batch).
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct OnboardInstanceResponse {
    pub job_id: Optional<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(OnboardInstanceResponse);

impl<'de> Deserialize<'de> for OnboardInstanceResponse {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let job_id = take_optional(&mut raw, "job_id");
        Ok(Self {
            job_id,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for OnboardInstanceResponse {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(&[("job_id", !self.job_id.is_unset())], &self.extensions)?;
        let mut map = serializer.serialize_map(None)?;
        if !self.job_id.is_unset() {
            map.serialize_entry("job_id", &self.job_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

// ---------------------------------------------------------------------------
// Licenses (/subscription/v1/licenses)
// ---------------------------------------------------------------------------

/// Single SKU entitlement entry within a [`ClaimedLicense`].
///
/// Reconciles `Licenses.yaml` drifts: accepts both `"license_expiration"` and
/// `"license_expiry"`, and decodes both integer and numeric-string quantities.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct LicenseEntitlement {
    pub app_id: Optional<String>,
    pub license_type: Patch<String>,
    pub license_expiration: Patch<String>,
    pub purchased_size: Patch<i64>,
    pub remaining_size: Patch<i64>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(LicenseEntitlement);

impl<'de> Deserialize<'de> for LicenseEntitlement {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let app_id = take_optional(&mut raw, "app_id");
        let license_type = take_patch(&mut raw, "license_type");
        let mut license_expiration = take_patch(&mut raw, "license_expiration");
        if license_expiration.is_unset() {
            license_expiration = take_patch(&mut raw, "license_expiry");
        }
        let purchased_size = take_patch_i64_or_string(&mut raw, "purchased_size");
        let remaining_size = take_patch_i64_or_string(&mut raw, "remaining_size");
        Ok(Self {
            app_id,
            license_type,
            license_expiration,
            purchased_size,
            remaining_size,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for LicenseEntitlement {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("app_id", !self.app_id.is_unset()),
                ("license_type", !self.license_type.is_unset()),
                ("license_expiration", !self.license_expiration.is_unset()),
                ("purchased_size", !self.purchased_size.is_unset()),
                ("remaining_size", !self.remaining_size.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.license_type.is_unset() {
            map.serialize_entry("license_type", &self.license_type)?;
        }
        if !self.license_expiration.is_unset() {
            map.serialize_entry("license_expiration", &self.license_expiration)?;
        }
        if !self.purchased_size.is_unset() {
            map.serialize_entry("purchased_size", &self.purchased_size)?;
        }
        if !self.remaining_size.is_unset() {
            map.serialize_entry("remaining_size", &self.remaining_size)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

/// Claimed license record returned by `GET /subscription/v1/licenses`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ClaimedLicense {
    pub app_id: Optional<String>,
    pub claim_at: Patch<String>,
    pub claim_by: Patch<String>,
    pub license_id: Patch<String>,
    pub licenses: Patch<Vec<LicenseEntitlement>>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ClaimedLicense);

impl<'de> Deserialize<'de> for ClaimedLicense {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let app_id = take_optional(&mut raw, "app_id");
        let claim_at = take_patch(&mut raw, "claim_at");
        let claim_by = take_patch(&mut raw, "claim_by");
        let license_id = take_patch(&mut raw, "license_id");
        let licenses = take_patch(&mut raw, "licenses");
        Ok(Self {
            app_id,
            claim_at,
            claim_by,
            license_id,
            licenses,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for ClaimedLicense {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("app_id", !self.app_id.is_unset()),
                ("claim_at", !self.claim_at.is_unset()),
                ("claim_by", !self.claim_by.is_unset()),
                ("license_id", !self.license_id.is_unset()),
                ("licenses", !self.licenses.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.claim_at.is_unset() {
            map.serialize_entry("claim_at", &self.claim_at)?;
        }
        if !self.claim_by.is_unset() {
            map.serialize_entry("claim_by", &self.claim_by)?;
        }
        if !self.license_id.is_unset() {
            map.serialize_entry("license_id", &self.license_id)?;
        }
        if !self.licenses.is_unset() {
            map.serialize_entry("licenses", &self.licenses)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

// ---------------------------------------------------------------------------
// Clients
// ---------------------------------------------------------------------------

#[cfg(feature = "subscription")]
fn scope_subscription_client(client: Client) -> Result<Client> {
    client.require_auth(crate::engine::AuthKind::Strata)?;
    if client.oauth_context().is_some() {
        client.with_tsg_header(false)
    } else {
        Ok(client)
    }
}

/// Client for SCM Subscription application instances (`/subscription/v1/instances`).
#[cfg(feature = "subscription")]
#[derive(Clone, Debug)]
pub struct InstancesClient {
    client: Client,
}

#[cfg(feature = "subscription")]
impl InstancesClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: scope_subscription_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List provisioned application instances (`GET /subscription/v1/instances`).
    pub async fn list(
        &self,
        with_children: Option<bool>,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<SubscriptionInstance>> {
        let mut request = RawRequest::read("/subscription/v1/instances")
            .named("shared.subscription.instances.list");
        if let Some(with_children) = with_children {
            request = request.query(vec![("with_children".into(), with_children.to_string())]);
        }
        self.client.send_json(request, options).await
    }

    /// Provision a free application instance (`POST /subscription/v1/instances`).
    ///
    /// Non-replayable asynchronous mutation.
    pub async fn create_free_instance(
        &self,
        body: &CreateFreeInstanceRequest,
        options: Option<&RequestOptions>,
    ) -> Result<CreateInstanceResponse> {
        body.validate()?;
        let request = RawRequest::new(Method::POST, "/subscription/v1/instances")
            .named("shared.subscription.instances.create_free")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// Onboard licensed child tenant instances (`POST /subscription/v1/instances`).
    ///
    /// Non-replayable asynchronous mutation. Rejects an empty slice locally.
    pub async fn onboard_instances(
        &self,
        items: &[OnboardInstanceItem],
        options: Option<&RequestOptions>,
    ) -> Result<OnboardInstanceResponse> {
        if items.is_empty() {
            return Err(Error::new(ErrorKind::Validation));
        }
        for item in items {
            item.validate()?;
        }
        let request = RawRequest::new(Method::POST, "/subscription/v1/instances")
            .named("shared.subscription.instances.onboard")
            .json(items, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }
}

/// Client for SCM Subscription claimed licenses (`/subscription/v1/licenses`).
#[cfg(feature = "subscription")]
#[derive(Clone, Debug)]
pub struct LicensesClient {
    client: Client,
}

#[cfg(feature = "subscription")]
impl LicensesClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: scope_subscription_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List claimed licenses (`GET /subscription/v1/licenses`), optionally filtered by `license_id`.
    pub async fn list(
        &self,
        license_id: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<ClaimedLicense>> {
        let mut request = RawRequest::read("/subscription/v1/licenses")
            .named("shared.subscription.licenses.list");
        if let Some(license_id) = license_id {
            validate_nonblank(license_id)?;
            request = request.query(vec![("license_id".into(), license_id.to_owned())]);
        }
        self.client.send_json(request, options).await
    }
}
