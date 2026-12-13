//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s009560`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentProtectionItem {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "action")]
    pub action: String,
    #[serde(rename = "severity", default)]
    pub severity: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentProtectionItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "action", "severity"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("action", &self.action)?;
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentProtectionItem {
    pub fn builder() -> AgentProtectionItemBuilder {
        AgentProtectionItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009560";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AgentProtectionItemBuilder {
    name: Option<String>,
    action: Option<String>,
    severity: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AgentProtectionItemBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn action(mut self, value: String) -> Self {
        self.action = Some(value);
        self
    }
    pub fn severity(mut self, value: Optional<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentProtectionItem> {
        Ok(AgentProtectionItem {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            severity: self.severity,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AgentProtectionItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AgentProtectionItem::parse(value, mode)
    }
}
impl fmt::Debug for AgentProtectionItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProtectionItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentProtectionItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProtectionItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009599`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct AiSecurityProfile {
    pub model_type: Optional<String>,
    pub content_type: Optional<String>,
    pub model_configuration: Optional<ModelConfiguration>,
    pub content_type_mode: Optional<String>,
    pub content_type_configurations: Optional<ContentTypeConfigurations>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for AiSecurityProfile {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut content_type_mode: Optional<String> = Default::default();
        if let Some(value) = raw.remove("content-type-mode") {
            match crate::json_decode::from_value::<Optional<String>>(value.clone()) {
                Ok(value) => content_type_mode = value,
                Err(_) => {
                    raw.insert("content-type-mode".into(), value);
                }
            }
        }
        let mut content_type_configurations: Optional<ContentTypeConfigurations> =
            Default::default();
        if let Some(value) = raw.remove("content-type-configurations") {
            match crate::json_decode::from_value::<Optional<ContentTypeConfigurations>>(
                value.clone(),
            ) {
                Ok(value) => content_type_configurations = value,
                Err(_) => {
                    raw.insert("content-type-configurations".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "model-type", default)]
            model_type: Optional<String>,
            #[serde(rename = "content-type", default)]
            content_type: Optional<String>,
            #[serde(rename = "model-configuration", default)]
            model_configuration: Optional<ModelConfiguration>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            model_type: baseline.model_type,
            content_type: baseline.content_type,
            model_configuration: baseline.model_configuration,
            content_type_mode,
            content_type_configurations,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for AiSecurityProfile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["model-type", "content-type", "model-configuration"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.model_type.is_unset() {
            map.serialize_entry("model-type", &self.model_type)?;
        }
        if !self.content_type.is_unset() {
            map.serialize_entry("content-type", &self.content_type)?;
        }
        if !self.model_configuration.is_unset() {
            map.serialize_entry("model-configuration", &self.model_configuration)?;
        }
        if !self.content_type_mode.is_unset() {
            map.serialize_entry("content-type-mode", &self.content_type_mode)?;
        }
        if !self.content_type_configurations.is_unset() {
            map.serialize_entry(
                "content-type-configurations",
                &self.content_type_configurations,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "content-type-mode" && !self.content_type_mode.is_unset() {
                continue;
            }
            if key == "content-type-configurations" && !self.content_type_configurations.is_unset()
            {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AiSecurityProfile {
    pub fn builder() -> AiSecurityProfileBuilder {
        AiSecurityProfileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009599";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AiSecurityProfileBuilder {
    model_type: Optional<String>,
    content_type: Optional<String>,
    model_configuration: Optional<ModelConfiguration>,
    content_type_mode: Optional<String>,
    content_type_configurations: Optional<ContentTypeConfigurations>,
    extensions: Extensions<JsonValue>,
}
impl AiSecurityProfileBuilder {
    pub fn model_type(mut self, value: Optional<String>) -> Self {
        self.model_type = value;
        self
    }
    pub fn content_type(mut self, value: Optional<String>) -> Self {
        self.content_type = value;
        self
    }
    pub fn model_configuration(mut self, value: Optional<ModelConfiguration>) -> Self {
        self.model_configuration = value;
        self
    }
    pub fn content_type_mode(mut self, value: Optional<String>) -> Self {
        self.content_type_mode = value;
        self
    }
    pub fn content_type_configurations(
        mut self,
        value: Optional<ContentTypeConfigurations>,
    ) -> Self {
        self.content_type_configurations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AiSecurityProfile> {
        Ok(AiSecurityProfile {
            model_type: self.model_type,
            content_type: self.content_type,
            model_configuration: self.model_configuration,
            content_type_mode: self.content_type_mode,
            content_type_configurations: self.content_type_configurations,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AiSecurityProfile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AiSecurityProfile::parse(value, mode)
    }
}
impl fmt::Debug for AiSecurityProfileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AiSecurityProfileBuilder([REDACTED])")
    }
}
impl fmt::Debug for AiSecurityProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AiSecurityProfile([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008781`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApiKey {
    #[serde(rename = "api_key_id")]
    pub api_key_id: String,
    #[serde(rename = "api_key_last8")]
    pub api_key_last8: String,
    #[serde(rename = "api_key_name", default)]
    pub api_key_name: Optional<String>,
    #[serde(rename = "auth_code")]
    pub auth_code: String,
    #[serde(rename = "csp_id", default)]
    pub csp_id: Optional<String>,
    #[serde(rename = "tsg_id", default)]
    pub tsg_id: Optional<String>,
    #[serde(rename = "expiration")]
    pub expiration: String,
    #[serde(rename = "revoked")]
    pub revoked: bool,
    #[serde(rename = "revoke_reason", default)]
    pub revoke_reason: Optional<String>,
    #[serde(rename = "cust_app", default)]
    pub cust_app: Optional<String>,
    #[serde(rename = "cust_env", default)]
    pub cust_env: Optional<String>,
    #[serde(rename = "cust_ai_agent_framework", default)]
    pub cust_ai_agent_framework: Optional<String>,
    #[serde(rename = "cust_cloud_provider", default)]
    pub cust_cloud_provider: Optional<String>,
    #[serde(rename = "created_by", default)]
    pub created_by: Optional<String>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Optional<String>,
    #[serde(rename = "last_modified_ts", default)]
    pub last_modified_ts: Optional<String>,
    #[serde(rename = "rotation_time_interval", default)]
    pub rotation_time_interval: Optional<FiniteNumber>,
    #[serde(rename = "rotation_time_unit", default)]
    pub rotation_time_unit: Optional<String>,
    #[serde(rename = "dp_name", default)]
    pub dp_name: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "api_key", default)]
    pub api_key: Optional<String>,
    #[serde(rename = "lic_expiration", default)]
    pub lic_expiration: Optional<String>,
    #[serde(rename = "avg_text_records", default)]
    pub avg_text_records: Optional<FiniteNumber>,
    #[serde(rename = "creation_ts", default)]
    pub creation_ts: Optional<String>,
    #[serde(rename = "customer_appId", default)]
    pub customer_app_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApiKey {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "api_key_id",
            "api_key_last8",
            "api_key_name",
            "auth_code",
            "csp_id",
            "tsg_id",
            "expiration",
            "revoked",
            "revoke_reason",
            "cust_app",
            "cust_env",
            "cust_ai_agent_framework",
            "cust_cloud_provider",
            "created_by",
            "updated_by",
            "last_modified_ts",
            "rotation_time_interval",
            "rotation_time_unit",
            "dp_name",
            "status",
            "api_key",
            "lic_expiration",
            "avg_text_records",
            "creation_ts",
            "customer_appId",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("api_key_id", &self.api_key_id)?;
        map.serialize_entry("api_key_last8", &self.api_key_last8)?;
        if !self.api_key_name.is_unset() {
            map.serialize_entry("api_key_name", &self.api_key_name)?;
        }
        map.serialize_entry("auth_code", &self.auth_code)?;
        if !self.csp_id.is_unset() {
            map.serialize_entry("csp_id", &self.csp_id)?;
        }
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        map.serialize_entry("expiration", &self.expiration)?;
        map.serialize_entry("revoked", &self.revoked)?;
        if !self.revoke_reason.is_unset() {
            map.serialize_entry("revoke_reason", &self.revoke_reason)?;
        }
        if !self.cust_app.is_unset() {
            map.serialize_entry("cust_app", &self.cust_app)?;
        }
        if !self.cust_env.is_unset() {
            map.serialize_entry("cust_env", &self.cust_env)?;
        }
        if !self.cust_ai_agent_framework.is_unset() {
            map.serialize_entry("cust_ai_agent_framework", &self.cust_ai_agent_framework)?;
        }
        if !self.cust_cloud_provider.is_unset() {
            map.serialize_entry("cust_cloud_provider", &self.cust_cloud_provider)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        if !self.last_modified_ts.is_unset() {
            map.serialize_entry("last_modified_ts", &self.last_modified_ts)?;
        }
        if !self.rotation_time_interval.is_unset() {
            map.serialize_entry("rotation_time_interval", &self.rotation_time_interval)?;
        }
        if !self.rotation_time_unit.is_unset() {
            map.serialize_entry("rotation_time_unit", &self.rotation_time_unit)?;
        }
        if !self.dp_name.is_unset() {
            map.serialize_entry("dp_name", &self.dp_name)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.api_key.is_unset() {
            map.serialize_entry("api_key", &self.api_key)?;
        }
        if !self.lic_expiration.is_unset() {
            map.serialize_entry("lic_expiration", &self.lic_expiration)?;
        }
        if !self.avg_text_records.is_unset() {
            map.serialize_entry("avg_text_records", &self.avg_text_records)?;
        }
        if !self.creation_ts.is_unset() {
            map.serialize_entry("creation_ts", &self.creation_ts)?;
        }
        if !self.customer_app_id.is_unset() {
            map.serialize_entry("customer_appId", &self.customer_app_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApiKey {
    pub fn builder() -> ApiKeyBuilder {
        ApiKeyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008781";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ApiKeyBuilder {
    api_key_id: Option<String>,
    api_key_last8: Option<String>,
    api_key_name: Optional<String>,
    auth_code: Option<String>,
    csp_id: Optional<String>,
    tsg_id: Optional<String>,
    expiration: Option<String>,
    revoked: Option<bool>,
    revoke_reason: Optional<String>,
    cust_app: Optional<String>,
    cust_env: Optional<String>,
    cust_ai_agent_framework: Optional<String>,
    cust_cloud_provider: Optional<String>,
    created_by: Optional<String>,
    updated_by: Optional<String>,
    last_modified_ts: Optional<String>,
    rotation_time_interval: Optional<FiniteNumber>,
    rotation_time_unit: Optional<String>,
    dp_name: Optional<String>,
    status: Optional<String>,
    api_key: Optional<String>,
    lic_expiration: Optional<String>,
    avg_text_records: Optional<FiniteNumber>,
    creation_ts: Optional<String>,
    customer_app_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ApiKeyBuilder {
    pub fn api_key_id(mut self, value: String) -> Self {
        self.api_key_id = Some(value);
        self
    }
    pub fn api_key_last8(mut self, value: String) -> Self {
        self.api_key_last8 = Some(value);
        self
    }
    pub fn api_key_name(mut self, value: Optional<String>) -> Self {
        self.api_key_name = value;
        self
    }
    pub fn auth_code(mut self, value: String) -> Self {
        self.auth_code = Some(value);
        self
    }
    pub fn csp_id(mut self, value: Optional<String>) -> Self {
        self.csp_id = value;
        self
    }
    pub fn tsg_id(mut self, value: Optional<String>) -> Self {
        self.tsg_id = value;
        self
    }
    pub fn expiration(mut self, value: String) -> Self {
        self.expiration = Some(value);
        self
    }
    pub fn revoked(mut self, value: bool) -> Self {
        self.revoked = Some(value);
        self
    }
    pub fn revoke_reason(mut self, value: Optional<String>) -> Self {
        self.revoke_reason = value;
        self
    }
    pub fn cust_app(mut self, value: Optional<String>) -> Self {
        self.cust_app = value;
        self
    }
    pub fn cust_env(mut self, value: Optional<String>) -> Self {
        self.cust_env = value;
        self
    }
    pub fn cust_ai_agent_framework(mut self, value: Optional<String>) -> Self {
        self.cust_ai_agent_framework = value;
        self
    }
    pub fn cust_cloud_provider(mut self, value: Optional<String>) -> Self {
        self.cust_cloud_provider = value;
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn updated_by(mut self, value: Optional<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn last_modified_ts(mut self, value: Optional<String>) -> Self {
        self.last_modified_ts = value;
        self
    }
    pub fn rotation_time_interval(mut self, value: Optional<FiniteNumber>) -> Self {
        self.rotation_time_interval = value;
        self
    }
    pub fn rotation_time_unit(mut self, value: Optional<String>) -> Self {
        self.rotation_time_unit = value;
        self
    }
    pub fn dp_name(mut self, value: Optional<String>) -> Self {
        self.dp_name = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn api_key(mut self, value: Optional<String>) -> Self {
        self.api_key = value;
        self
    }
    pub fn lic_expiration(mut self, value: Optional<String>) -> Self {
        self.lic_expiration = value;
        self
    }
    pub fn avg_text_records(mut self, value: Optional<FiniteNumber>) -> Self {
        self.avg_text_records = value;
        self
    }
    pub fn creation_ts(mut self, value: Optional<String>) -> Self {
        self.creation_ts = value;
        self
    }
    pub fn customer_app_id(mut self, value: Optional<String>) -> Self {
        self.customer_app_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApiKey> {
        Ok(ApiKey {
            api_key_id: self
                .api_key_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            api_key_last8: self
                .api_key_last8
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            api_key_name: self.api_key_name,
            auth_code: self
                .auth_code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            csp_id: self.csp_id,
            tsg_id: self.tsg_id,
            expiration: self
                .expiration
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            revoked: self
                .revoked
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            revoke_reason: self.revoke_reason,
            cust_app: self.cust_app,
            cust_env: self.cust_env,
            cust_ai_agent_framework: self.cust_ai_agent_framework,
            cust_cloud_provider: self.cust_cloud_provider,
            created_by: self.created_by,
            updated_by: self.updated_by,
            last_modified_ts: self.last_modified_ts,
            rotation_time_interval: self.rotation_time_interval,
            rotation_time_unit: self.rotation_time_unit,
            dp_name: self.dp_name,
            status: self.status,
            api_key: self.api_key,
            lic_expiration: self.lic_expiration,
            avg_text_records: self.avg_text_records,
            creation_ts: self.creation_ts,
            customer_app_id: self.customer_app_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ApiKey> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ApiKey::parse(value, mode)
    }
}
impl fmt::Debug for ApiKeyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKey([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008828`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApiKeyCreateRequest {
    #[serde(rename = "dp_name", default)]
    pub dp_name: Optional<String>,
    #[serde(rename = "auth_code")]
    pub auth_code: String,
    #[serde(rename = "cust_app")]
    pub cust_app: String,
    #[serde(rename = "cust_env", default)]
    pub cust_env: Optional<String>,
    #[serde(rename = "cust_cloud_provider", default)]
    pub cust_cloud_provider: Optional<String>,
    #[serde(rename = "cust_ai_agent_framework", default)]
    pub cust_ai_agent_framework: Optional<String>,
    #[serde(rename = "revoked")]
    pub revoked: bool,
    #[serde(rename = "created_by")]
    pub created_by: String,
    #[serde(rename = "api_key_name")]
    pub api_key_name: String,
    #[serde(rename = "rotation_time_interval")]
    pub rotation_time_interval: FiniteNumber,
    #[serde(rename = "rotation_time_unit")]
    pub rotation_time_unit: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApiKeyCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dp_name",
            "auth_code",
            "cust_app",
            "cust_env",
            "cust_cloud_provider",
            "cust_ai_agent_framework",
            "revoked",
            "created_by",
            "api_key_name",
            "rotation_time_interval",
            "rotation_time_unit",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.dp_name.is_unset() {
            map.serialize_entry("dp_name", &self.dp_name)?;
        }
        map.serialize_entry("auth_code", &self.auth_code)?;
        map.serialize_entry("cust_app", &self.cust_app)?;
        if !self.cust_env.is_unset() {
            map.serialize_entry("cust_env", &self.cust_env)?;
        }
        if !self.cust_cloud_provider.is_unset() {
            map.serialize_entry("cust_cloud_provider", &self.cust_cloud_provider)?;
        }
        if !self.cust_ai_agent_framework.is_unset() {
            map.serialize_entry("cust_ai_agent_framework", &self.cust_ai_agent_framework)?;
        }
        map.serialize_entry("revoked", &self.revoked)?;
        map.serialize_entry("created_by", &self.created_by)?;
        map.serialize_entry("api_key_name", &self.api_key_name)?;
        map.serialize_entry("rotation_time_interval", &self.rotation_time_interval)?;
        map.serialize_entry("rotation_time_unit", &self.rotation_time_unit)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApiKeyCreateRequest {
    pub fn builder() -> ApiKeyCreateRequestBuilder {
        ApiKeyCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008828";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ApiKeyCreateRequestBuilder {
    dp_name: Optional<String>,
    auth_code: Option<String>,
    cust_app: Option<String>,
    cust_env: Optional<String>,
    cust_cloud_provider: Optional<String>,
    cust_ai_agent_framework: Optional<String>,
    revoked: Option<bool>,
    created_by: Option<String>,
    api_key_name: Option<String>,
    rotation_time_interval: Option<FiniteNumber>,
    rotation_time_unit: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ApiKeyCreateRequestBuilder {
    pub fn dp_name(mut self, value: Optional<String>) -> Self {
        self.dp_name = value;
        self
    }
    pub fn auth_code(mut self, value: String) -> Self {
        self.auth_code = Some(value);
        self
    }
    pub fn cust_app(mut self, value: String) -> Self {
        self.cust_app = Some(value);
        self
    }
    pub fn cust_env(mut self, value: Optional<String>) -> Self {
        self.cust_env = value;
        self
    }
    pub fn cust_cloud_provider(mut self, value: Optional<String>) -> Self {
        self.cust_cloud_provider = value;
        self
    }
    pub fn cust_ai_agent_framework(mut self, value: Optional<String>) -> Self {
        self.cust_ai_agent_framework = value;
        self
    }
    pub fn revoked(mut self, value: bool) -> Self {
        self.revoked = Some(value);
        self
    }
    pub fn created_by(mut self, value: String) -> Self {
        self.created_by = Some(value);
        self
    }
    pub fn api_key_name(mut self, value: String) -> Self {
        self.api_key_name = Some(value);
        self
    }
    pub fn rotation_time_interval(mut self, value: FiniteNumber) -> Self {
        self.rotation_time_interval = Some(value);
        self
    }
    pub fn rotation_time_unit(mut self, value: String) -> Self {
        self.rotation_time_unit = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApiKeyCreateRequest> {
        Ok(ApiKeyCreateRequest {
            dp_name: self.dp_name,
            auth_code: self
                .auth_code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cust_app: self
                .cust_app
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cust_env: self.cust_env,
            cust_cloud_provider: self.cust_cloud_provider,
            cust_ai_agent_framework: self.cust_ai_agent_framework,
            revoked: self
                .revoked
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self
                .created_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            api_key_name: self
                .api_key_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rotation_time_interval: self
                .rotation_time_interval
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rotation_time_unit: self
                .rotation_time_unit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ApiKeyCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ApiKeyCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ApiKeyCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApiKeyCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008928`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApiKeyDPInfo {
    #[serde(rename = "api_key_name")]
    pub api_key_name: String,
    #[serde(rename = "dp_name")]
    pub dp_name: String,
    #[serde(rename = "auth_code")]
    pub auth_code: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApiKeyDPInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["api_key_name", "dp_name", "auth_code"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("api_key_name", &self.api_key_name)?;
        map.serialize_entry("dp_name", &self.dp_name)?;
        map.serialize_entry("auth_code", &self.auth_code)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApiKeyDPInfo {
    pub fn builder() -> ApiKeyDPInfoBuilder {
        ApiKeyDPInfoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008928";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ApiKeyDPInfoBuilder {
    api_key_name: Option<String>,
    dp_name: Option<String>,
    auth_code: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ApiKeyDPInfoBuilder {
    pub fn api_key_name(mut self, value: String) -> Self {
        self.api_key_name = Some(value);
        self
    }
    pub fn dp_name(mut self, value: String) -> Self {
        self.dp_name = Some(value);
        self
    }
    pub fn auth_code(mut self, value: String) -> Self {
        self.auth_code = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApiKeyDPInfo> {
        Ok(ApiKeyDPInfo {
            api_key_name: self
                .api_key_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            dp_name: self
                .dp_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            auth_code: self
                .auth_code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ApiKeyDPInfo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ApiKeyDPInfo::parse(value, mode)
    }
}
impl fmt::Debug for ApiKeyDPInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyDPInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApiKeyDPInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyDPInfo([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008857`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ApiKeyDeleteResponse {
    Variant1(ApiKeyDeleteResponseVariant1),
    Variant2(ApiKeyDeleteResponseVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for ApiKeyDeleteResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyDeleteResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008858`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApiKeyDeleteResponseVariant1 {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApiKeyDeleteResponseVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApiKeyDeleteResponseVariant1 {
    pub fn builder() -> ApiKeyDeleteResponseVariant1Builder {
        ApiKeyDeleteResponseVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s008858";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ApiKeyDeleteResponseVariant1Builder {
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ApiKeyDeleteResponseVariant1Builder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApiKeyDeleteResponseVariant1> {
        Ok(ApiKeyDeleteResponseVariant1 {
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ApiKeyDeleteResponseVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ApiKeyDeleteResponseVariant1::parse(value, mode)
    }
}
impl fmt::Debug for ApiKeyDeleteResponseVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyDeleteResponseVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for ApiKeyDeleteResponseVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyDeleteResponseVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008860`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApiKeyDeleteResponseVariant2 {
    #[serde(rename = "message", default)]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApiKeyDeleteResponseVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.message.is_unset() {
            map.serialize_entry("message", &self.message)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApiKeyDeleteResponseVariant2 {
    pub fn builder() -> ApiKeyDeleteResponseVariant2Builder {
        ApiKeyDeleteResponseVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s008860";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ApiKeyDeleteResponseVariant2Builder {
    message: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ApiKeyDeleteResponseVariant2Builder {
    pub fn message(mut self, value: Optional<String>) -> Self {
        self.message = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApiKeyDeleteResponseVariant2> {
        Ok(ApiKeyDeleteResponseVariant2 {
            message: self.message,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ApiKeyDeleteResponseVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ApiKeyDeleteResponseVariant2::parse(value, mode)
    }
}
impl fmt::Debug for ApiKeyDeleteResponseVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyDeleteResponseVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for ApiKeyDeleteResponseVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyDeleteResponseVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008851`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApiKeyListResponse {
    #[serde(rename = "api_keys", default)]
    pub api_keys: Optional<Vec<ApiKey>>,
    #[serde(rename = "next_offset", default)]
    pub next_offset: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApiKeyListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["api_keys", "next_offset"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.api_keys.is_unset() {
            map.serialize_entry("api_keys", &self.api_keys)?;
        }
        if !self.next_offset.is_unset() {
            map.serialize_entry("next_offset", &self.next_offset)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApiKeyListResponse {
    pub fn builder() -> ApiKeyListResponseBuilder {
        ApiKeyListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008851";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ApiKeyListResponseBuilder {
    api_keys: Optional<Vec<ApiKey>>,
    next_offset: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ApiKeyListResponseBuilder {
    pub fn api_keys(mut self, value: Optional<Vec<ApiKey>>) -> Self {
        self.api_keys = value;
        self
    }
    pub fn next_offset(mut self, value: Optional<FiniteNumber>) -> Self {
        self.next_offset = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApiKeyListResponse> {
        Ok(ApiKeyListResponse {
            api_keys: self.api_keys,
            next_offset: self.next_offset,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ApiKeyListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ApiKeyListResponse::parse(value, mode)
    }
}
impl fmt::Debug for ApiKeyListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApiKeyListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008845`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApiKeyRegenerateRequest {
    #[serde(rename = "rotation_time_interval")]
    pub rotation_time_interval: FiniteNumber,
    #[serde(rename = "rotation_time_unit")]
    pub rotation_time_unit: String,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApiKeyRegenerateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rotation_time_interval", "rotation_time_unit", "updated_by"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("rotation_time_interval", &self.rotation_time_interval)?;
        map.serialize_entry("rotation_time_unit", &self.rotation_time_unit)?;
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApiKeyRegenerateRequest {
    pub fn builder() -> ApiKeyRegenerateRequestBuilder {
        ApiKeyRegenerateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008845";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ApiKeyRegenerateRequestBuilder {
    rotation_time_interval: Option<FiniteNumber>,
    rotation_time_unit: Option<String>,
    updated_by: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ApiKeyRegenerateRequestBuilder {
    pub fn rotation_time_interval(mut self, value: FiniteNumber) -> Self {
        self.rotation_time_interval = Some(value);
        self
    }
    pub fn rotation_time_unit(mut self, value: String) -> Self {
        self.rotation_time_unit = Some(value);
        self
    }
    pub fn updated_by(mut self, value: Optional<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApiKeyRegenerateRequest> {
        Ok(ApiKeyRegenerateRequest {
            rotation_time_interval: self
                .rotation_time_interval
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rotation_time_unit: self
                .rotation_time_unit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_by: self.updated_by,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ApiKeyRegenerateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ApiKeyRegenerateRequest::parse(value, mode)
    }
}
impl fmt::Debug for ApiKeyRegenerateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyRegenerateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApiKeyRegenerateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKeyRegenerateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009284`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ClientIdAndCustomerApp {
    #[serde(rename = "client_id")]
    pub client_id: String,
    #[serde(rename = "customer_app")]
    pub customer_app: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ClientIdAndCustomerApp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["client_id", "customer_app"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("client_id", &self.client_id)?;
        map.serialize_entry("customer_app", &self.customer_app)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ClientIdAndCustomerApp {
    pub fn builder() -> ClientIdAndCustomerAppBuilder {
        ClientIdAndCustomerAppBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009284";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ClientIdAndCustomerAppBuilder {
    client_id: Option<String>,
    customer_app: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ClientIdAndCustomerAppBuilder {
    pub fn client_id(mut self, value: String) -> Self {
        self.client_id = Some(value);
        self
    }
    pub fn customer_app(mut self, value: String) -> Self {
        self.customer_app = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ClientIdAndCustomerApp> {
        Ok(ClientIdAndCustomerApp {
            client_id: self
                .client_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            customer_app: self
                .customer_app
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ClientIdAndCustomerApp> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ClientIdAndCustomerApp::parse(value, mode)
    }
}
impl fmt::Debug for ClientIdAndCustomerAppBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClientIdAndCustomerAppBuilder([REDACTED])")
    }
}
impl fmt::Debug for ClientIdAndCustomerApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClientIdAndCustomerApp([REDACTED])")
    }
}

/// Native typed contract for TypeScript 0.35.0 supplemental schema `s_ts035_content_type_configuration`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ContentTypeConfiguration {
    #[serde(rename = "data-protection", default)]
    pub data_protection: Optional<DataProtection>,
    #[serde(rename = "app-protection", default)]
    pub app_protection: Optional<PolicyAppProtection>,
    #[serde(rename = "model-protection", default)]
    pub model_protection: Optional<Vec<ModelProtectionItem>>,
    #[serde(rename = "agent-protection", default)]
    pub agent_protection: Optional<Vec<AgentProtectionItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ContentTypeConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "data-protection",
            "app-protection",
            "model-protection",
            "agent-protection",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.data_protection.is_unset() {
            map.serialize_entry("data-protection", &self.data_protection)?;
        }
        if !self.app_protection.is_unset() {
            map.serialize_entry("app-protection", &self.app_protection)?;
        }
        if !self.model_protection.is_unset() {
            map.serialize_entry("model-protection", &self.model_protection)?;
        }
        if !self.agent_protection.is_unset() {
            map.serialize_entry("agent-protection", &self.agent_protection)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ContentTypeConfiguration {
    pub fn builder() -> ContentTypeConfigurationBuilder {
        ContentTypeConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_ts035_content_type_configuration";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ContentTypeConfigurationBuilder {
    data_protection: Optional<DataProtection>,
    app_protection: Optional<PolicyAppProtection>,
    model_protection: Optional<Vec<ModelProtectionItem>>,
    agent_protection: Optional<Vec<AgentProtectionItem>>,
    extensions: Extensions<JsonValue>,
}
impl ContentTypeConfigurationBuilder {
    pub fn data_protection(mut self, value: Optional<DataProtection>) -> Self {
        self.data_protection = value;
        self
    }
    pub fn app_protection(mut self, value: Optional<PolicyAppProtection>) -> Self {
        self.app_protection = value;
        self
    }
    pub fn model_protection(mut self, value: Optional<Vec<ModelProtectionItem>>) -> Self {
        self.model_protection = value;
        self
    }
    pub fn agent_protection(mut self, value: Optional<Vec<AgentProtectionItem>>) -> Self {
        self.agent_protection = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ContentTypeConfiguration> {
        Ok(ContentTypeConfiguration {
            data_protection: self.data_protection,
            app_protection: self.app_protection,
            model_protection: self.model_protection,
            agent_protection: self.agent_protection,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ContentTypeConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ContentTypeConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for ContentTypeConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentTypeConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for ContentTypeConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentTypeConfiguration([REDACTED])")
    }
}

/// Native typed contract for TypeScript 0.35.0 supplemental schema `s_ts035_content_type_configurations`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ContentTypeConfigurations {
    #[serde(rename = "prompt", default)]
    pub prompt: Optional<ContentTypeConfiguration>,
    #[serde(rename = "response", default)]
    pub response: Optional<ContentTypeConfiguration>,
    #[serde(rename = "tool-call", default)]
    pub tool_call: Optional<ContentTypeConfiguration>,
    #[serde(rename = "tool-response", default)]
    pub tool_response: Optional<ContentTypeConfiguration>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ContentTypeConfigurations {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["prompt", "response", "tool-call", "tool-response"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.prompt.is_unset() {
            map.serialize_entry("prompt", &self.prompt)?;
        }
        if !self.response.is_unset() {
            map.serialize_entry("response", &self.response)?;
        }
        if !self.tool_call.is_unset() {
            map.serialize_entry("tool-call", &self.tool_call)?;
        }
        if !self.tool_response.is_unset() {
            map.serialize_entry("tool-response", &self.tool_response)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ContentTypeConfigurations {
    pub fn builder() -> ContentTypeConfigurationsBuilder {
        ContentTypeConfigurationsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_ts035_content_type_configurations";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ContentTypeConfigurationsBuilder {
    prompt: Optional<ContentTypeConfiguration>,
    response: Optional<ContentTypeConfiguration>,
    tool_call: Optional<ContentTypeConfiguration>,
    tool_response: Optional<ContentTypeConfiguration>,
    extensions: Extensions<JsonValue>,
}
impl ContentTypeConfigurationsBuilder {
    pub fn prompt(mut self, value: Optional<ContentTypeConfiguration>) -> Self {
        self.prompt = value;
        self
    }
    pub fn response(mut self, value: Optional<ContentTypeConfiguration>) -> Self {
        self.response = value;
        self
    }
    pub fn tool_call(mut self, value: Optional<ContentTypeConfiguration>) -> Self {
        self.tool_call = value;
        self
    }
    pub fn tool_response(mut self, value: Optional<ContentTypeConfiguration>) -> Self {
        self.tool_response = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ContentTypeConfigurations> {
        Ok(ContentTypeConfigurations {
            prompt: self.prompt,
            response: self.response,
            tool_call: self.tool_call,
            tool_response: self.tool_response,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ContentTypeConfigurations> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ContentTypeConfigurations::parse(value, mode)
    }
}
impl fmt::Debug for ContentTypeConfigurationsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentTypeConfigurationsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ContentTypeConfigurations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentTypeConfigurations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008884`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateCustomTopicRequest {
    #[serde(rename = "topic_id", default)]
    pub topic_id: Optional<String>,
    #[serde(rename = "topic_name")]
    pub topic_name: String,
    #[serde(rename = "revision", default)]
    pub revision: Optional<FiniteNumber>,
    #[serde(rename = "active", default)]
    pub active: Optional<bool>,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "examples", default)]
    pub examples: Optional<Vec<String>>,
    #[serde(rename = "created_by", default)]
    pub created_by: Optional<String>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Optional<String>,
    #[serde(rename = "last_modified_ts", default)]
    pub last_modified_ts: Optional<String>,
    #[serde(rename = "created_ts", default)]
    pub created_ts: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateCustomTopicRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "topic_id",
            "topic_name",
            "revision",
            "active",
            "description",
            "examples",
            "created_by",
            "updated_by",
            "last_modified_ts",
            "created_ts",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.topic_id.is_unset() {
            map.serialize_entry("topic_id", &self.topic_id)?;
        }
        map.serialize_entry("topic_name", &self.topic_name)?;
        if !self.revision.is_unset() {
            map.serialize_entry("revision", &self.revision)?;
        }
        if !self.active.is_unset() {
            map.serialize_entry("active", &self.active)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.examples.is_unset() {
            map.serialize_entry("examples", &self.examples)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        if !self.last_modified_ts.is_unset() {
            map.serialize_entry("last_modified_ts", &self.last_modified_ts)?;
        }
        if !self.created_ts.is_unset() {
            map.serialize_entry("created_ts", &self.created_ts)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CreateCustomTopicRequest {
    pub fn builder() -> CreateCustomTopicRequestBuilder {
        CreateCustomTopicRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008884";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateCustomTopicRequestBuilder {
    topic_id: Optional<String>,
    topic_name: Option<String>,
    revision: Optional<FiniteNumber>,
    active: Optional<bool>,
    description: Optional<String>,
    examples: Optional<Vec<String>>,
    created_by: Optional<String>,
    updated_by: Optional<String>,
    last_modified_ts: Optional<String>,
    created_ts: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl CreateCustomTopicRequestBuilder {
    pub fn topic_id(mut self, value: Optional<String>) -> Self {
        self.topic_id = value;
        self
    }
    pub fn topic_name(mut self, value: String) -> Self {
        self.topic_name = Some(value);
        self
    }
    pub fn revision(mut self, value: Optional<FiniteNumber>) -> Self {
        self.revision = value;
        self
    }
    pub fn active(mut self, value: Optional<bool>) -> Self {
        self.active = value;
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn examples(mut self, value: Optional<Vec<String>>) -> Self {
        self.examples = value;
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn updated_by(mut self, value: Optional<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn last_modified_ts(mut self, value: Optional<String>) -> Self {
        self.last_modified_ts = value;
        self
    }
    pub fn created_ts(mut self, value: Optional<String>) -> Self {
        self.created_ts = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateCustomTopicRequest> {
        Ok(CreateCustomTopicRequest {
            topic_id: self.topic_id,
            topic_name: self
                .topic_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            revision: self.revision,
            active: self.active,
            description: self.description,
            examples: self.examples,
            created_by: self.created_by,
            updated_by: self.updated_by,
            last_modified_ts: self.last_modified_ts,
            created_ts: self.created_ts,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateCustomTopicRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateCustomTopicRequest::parse(value, mode)
    }
}
impl fmt::Debug for CreateCustomTopicRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateCustomTopicRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateCustomTopicRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateCustomTopicRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009632`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct CreateSecurityProfileRequest {
    pub profile_id: Optional<String>,
    pub profile_name: String,
    pub csp_id: Optional<String>,
    pub tsg_id: Optional<String>,
    pub revision: Optional<FiniteNumber>,
    pub active: Optional<bool>,
    pub policy: Policy,
    pub created_by: Optional<String>,
    pub updated_by: Optional<String>,
    pub last_modified_ts: Optional<String>,
    pub dlp_tenant_id: Optional<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for CreateSecurityProfileRequest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut dlp_tenant_id: Optional<String> = Default::default();
        if let Some(value) = raw.remove("dlp_tenant_id") {
            match crate::json_decode::from_value::<Optional<String>>(value.clone()) {
                Ok(value) => dlp_tenant_id = value,
                Err(_) => {
                    raw.insert("dlp_tenant_id".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "profile_id", default)]
            profile_id: Optional<String>,
            #[serde(rename = "profile_name")]
            profile_name: String,
            #[serde(rename = "csp_id", default)]
            csp_id: Optional<String>,
            #[serde(rename = "tsg_id", default)]
            tsg_id: Optional<String>,
            #[serde(rename = "revision", default)]
            revision: Optional<FiniteNumber>,
            #[serde(rename = "active", default)]
            active: Optional<bool>,
            #[serde(rename = "policy")]
            policy: Policy,
            #[serde(rename = "created_by", default)]
            created_by: Optional<String>,
            #[serde(rename = "updated_by", default)]
            updated_by: Optional<String>,
            #[serde(rename = "last_modified_ts", default)]
            last_modified_ts: Optional<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            profile_id: baseline.profile_id,
            profile_name: baseline.profile_name,
            csp_id: baseline.csp_id,
            tsg_id: baseline.tsg_id,
            revision: baseline.revision,
            active: baseline.active,
            policy: baseline.policy,
            created_by: baseline.created_by,
            updated_by: baseline.updated_by,
            last_modified_ts: baseline.last_modified_ts,
            dlp_tenant_id,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for CreateSecurityProfileRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "profile_id",
            "profile_name",
            "csp_id",
            "tsg_id",
            "revision",
            "active",
            "policy",
            "created_by",
            "updated_by",
            "last_modified_ts",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.profile_id.is_unset() {
            map.serialize_entry("profile_id", &self.profile_id)?;
        }
        map.serialize_entry("profile_name", &self.profile_name)?;
        if !self.csp_id.is_unset() {
            map.serialize_entry("csp_id", &self.csp_id)?;
        }
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        if !self.revision.is_unset() {
            map.serialize_entry("revision", &self.revision)?;
        }
        if !self.active.is_unset() {
            map.serialize_entry("active", &self.active)?;
        }
        map.serialize_entry("policy", &self.policy)?;
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        if !self.last_modified_ts.is_unset() {
            map.serialize_entry("last_modified_ts", &self.last_modified_ts)?;
        }
        if !self.dlp_tenant_id.is_unset() {
            map.serialize_entry("dlp_tenant_id", &self.dlp_tenant_id)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "dlp_tenant_id" && !self.dlp_tenant_id.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CreateSecurityProfileRequest {
    pub fn builder() -> CreateSecurityProfileRequestBuilder {
        CreateSecurityProfileRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009632";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateSecurityProfileRequestBuilder {
    profile_id: Optional<String>,
    profile_name: Option<String>,
    csp_id: Optional<String>,
    tsg_id: Optional<String>,
    revision: Optional<FiniteNumber>,
    active: Optional<bool>,
    policy: Option<Policy>,
    created_by: Optional<String>,
    updated_by: Optional<String>,
    last_modified_ts: Optional<String>,
    dlp_tenant_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl CreateSecurityProfileRequestBuilder {
    pub fn profile_id(mut self, value: Optional<String>) -> Self {
        self.profile_id = value;
        self
    }
    pub fn profile_name(mut self, value: String) -> Self {
        self.profile_name = Some(value);
        self
    }
    pub fn csp_id(mut self, value: Optional<String>) -> Self {
        self.csp_id = value;
        self
    }
    pub fn tsg_id(mut self, value: Optional<String>) -> Self {
        self.tsg_id = value;
        self
    }
    pub fn revision(mut self, value: Optional<FiniteNumber>) -> Self {
        self.revision = value;
        self
    }
    pub fn active(mut self, value: Optional<bool>) -> Self {
        self.active = value;
        self
    }
    pub fn policy(mut self, value: Policy) -> Self {
        self.policy = Some(value);
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn updated_by(mut self, value: Optional<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn last_modified_ts(mut self, value: Optional<String>) -> Self {
        self.last_modified_ts = value;
        self
    }
    pub fn dlp_tenant_id(mut self, value: Optional<String>) -> Self {
        self.dlp_tenant_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateSecurityProfileRequest> {
        Ok(CreateSecurityProfileRequest {
            profile_id: self.profile_id,
            profile_name: self
                .profile_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            csp_id: self.csp_id,
            tsg_id: self.tsg_id,
            revision: self.revision,
            active: self.active,
            policy: self
                .policy
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self.created_by,
            updated_by: self.updated_by,
            last_modified_ts: self.last_modified_ts,
            dlp_tenant_id: self.dlp_tenant_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateSecurityProfileRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateSecurityProfileRequest::parse(value, mode)
    }
}
impl fmt::Debug for CreateSecurityProfileRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateSecurityProfileRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateSecurityProfileRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateSecurityProfileRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008864`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomTopic {
    #[serde(rename = "topic_id", default)]
    pub topic_id: Optional<String>,
    #[serde(rename = "topic_name")]
    pub topic_name: String,
    #[serde(rename = "revision")]
    pub revision: FiniteNumber,
    #[serde(rename = "active", default)]
    pub active: Optional<bool>,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "examples", default)]
    pub examples: Optional<Vec<String>>,
    #[serde(rename = "created_by", default)]
    pub created_by: Optional<String>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Optional<String>,
    #[serde(rename = "last_modified_ts", default)]
    pub last_modified_ts: Optional<String>,
    #[serde(rename = "created_ts", default)]
    pub created_ts: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomTopic {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "topic_id",
            "topic_name",
            "revision",
            "active",
            "description",
            "examples",
            "created_by",
            "updated_by",
            "last_modified_ts",
            "created_ts",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.topic_id.is_unset() {
            map.serialize_entry("topic_id", &self.topic_id)?;
        }
        map.serialize_entry("topic_name", &self.topic_name)?;
        map.serialize_entry("revision", &self.revision)?;
        if !self.active.is_unset() {
            map.serialize_entry("active", &self.active)?;
        }
        map.serialize_entry("description", &self.description)?;
        if !self.examples.is_unset() {
            map.serialize_entry("examples", &self.examples)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        if !self.last_modified_ts.is_unset() {
            map.serialize_entry("last_modified_ts", &self.last_modified_ts)?;
        }
        if !self.created_ts.is_unset() {
            map.serialize_entry("created_ts", &self.created_ts)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomTopic {
    pub fn builder() -> CustomTopicBuilder {
        CustomTopicBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008864";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomTopicBuilder {
    topic_id: Optional<String>,
    topic_name: Option<String>,
    revision: Option<FiniteNumber>,
    active: Optional<bool>,
    description: Option<String>,
    examples: Optional<Vec<String>>,
    created_by: Optional<String>,
    updated_by: Optional<String>,
    last_modified_ts: Optional<String>,
    created_ts: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomTopicBuilder {
    pub fn topic_id(mut self, value: Optional<String>) -> Self {
        self.topic_id = value;
        self
    }
    pub fn topic_name(mut self, value: String) -> Self {
        self.topic_name = Some(value);
        self
    }
    pub fn revision(mut self, value: FiniteNumber) -> Self {
        self.revision = Some(value);
        self
    }
    pub fn active(mut self, value: Optional<bool>) -> Self {
        self.active = value;
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn examples(mut self, value: Optional<Vec<String>>) -> Self {
        self.examples = value;
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn updated_by(mut self, value: Optional<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn last_modified_ts(mut self, value: Optional<String>) -> Self {
        self.last_modified_ts = value;
        self
    }
    pub fn created_ts(mut self, value: Optional<String>) -> Self {
        self.created_ts = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomTopic> {
        Ok(CustomTopic {
            topic_id: self.topic_id,
            topic_name: self
                .topic_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            revision: self
                .revision
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self.active,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            examples: self.examples,
            created_by: self.created_by,
            updated_by: self.updated_by,
            last_modified_ts: self.last_modified_ts,
            created_ts: self.created_ts,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CustomTopic> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomTopic::parse(value, mode)
    }
}
impl fmt::Debug for CustomTopicBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomTopicBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomTopic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomTopic([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008906`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomTopicListResponse {
    #[serde(rename = "custom_topics", default)]
    pub custom_topics: Optional<Vec<CustomTopic>>,
    #[serde(rename = "next_offset", default)]
    pub next_offset: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomTopicListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["custom_topics", "next_offset"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.custom_topics.is_unset() {
            map.serialize_entry("custom_topics", &self.custom_topics)?;
        }
        if !self.next_offset.is_unset() {
            map.serialize_entry("next_offset", &self.next_offset)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomTopicListResponse {
    pub fn builder() -> CustomTopicListResponseBuilder {
        CustomTopicListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008906";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomTopicListResponseBuilder {
    custom_topics: Optional<Vec<CustomTopic>>,
    next_offset: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CustomTopicListResponseBuilder {
    pub fn custom_topics(mut self, value: Optional<Vec<CustomTopic>>) -> Self {
        self.custom_topics = value;
        self
    }
    pub fn next_offset(mut self, value: Optional<FiniteNumber>) -> Self {
        self.next_offset = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomTopicListResponse> {
        Ok(CustomTopicListResponse {
            custom_topics: self.custom_topics,
            next_offset: self.next_offset,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomTopicListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomTopicListResponse::parse(value, mode)
    }
}
impl fmt::Debug for CustomTopicListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomTopicListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomTopicListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomTopicListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008933`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomerApp {
    #[serde(rename = "customer_appId", default)]
    pub customer_app_id: Optional<String>,
    #[serde(rename = "tsg_id", default)]
    pub tsg_id: Optional<String>,
    #[serde(rename = "app_name")]
    pub app_name: String,
    #[serde(rename = "model_name", default)]
    pub model_name: Optional<String>,
    #[serde(rename = "cloud_provider")]
    pub cloud_provider: String,
    #[serde(rename = "environment")]
    pub environment: String,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "created_by", default)]
    pub created_by: Optional<String>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Optional<String>,
    #[serde(rename = "ai_agent_framework", default)]
    pub ai_agent_framework: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomerApp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "customer_appId",
            "tsg_id",
            "app_name",
            "model_name",
            "cloud_provider",
            "environment",
            "status",
            "created_by",
            "updated_by",
            "ai_agent_framework",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.customer_app_id.is_unset() {
            map.serialize_entry("customer_appId", &self.customer_app_id)?;
        }
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        map.serialize_entry("app_name", &self.app_name)?;
        if !self.model_name.is_unset() {
            map.serialize_entry("model_name", &self.model_name)?;
        }
        map.serialize_entry("cloud_provider", &self.cloud_provider)?;
        map.serialize_entry("environment", &self.environment)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        if !self.ai_agent_framework.is_unset() {
            map.serialize_entry("ai_agent_framework", &self.ai_agent_framework)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomerApp {
    pub fn builder() -> CustomerAppBuilder {
        CustomerAppBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008933";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomerAppBuilder {
    customer_app_id: Optional<String>,
    tsg_id: Optional<String>,
    app_name: Option<String>,
    model_name: Optional<String>,
    cloud_provider: Option<String>,
    environment: Option<String>,
    status: Optional<String>,
    created_by: Optional<String>,
    updated_by: Optional<String>,
    ai_agent_framework: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomerAppBuilder {
    pub fn customer_app_id(mut self, value: Optional<String>) -> Self {
        self.customer_app_id = value;
        self
    }
    pub fn tsg_id(mut self, value: Optional<String>) -> Self {
        self.tsg_id = value;
        self
    }
    pub fn app_name(mut self, value: String) -> Self {
        self.app_name = Some(value);
        self
    }
    pub fn model_name(mut self, value: Optional<String>) -> Self {
        self.model_name = value;
        self
    }
    pub fn cloud_provider(mut self, value: String) -> Self {
        self.cloud_provider = Some(value);
        self
    }
    pub fn environment(mut self, value: String) -> Self {
        self.environment = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn updated_by(mut self, value: Optional<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn ai_agent_framework(mut self, value: Optional<String>) -> Self {
        self.ai_agent_framework = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomerApp> {
        Ok(CustomerApp {
            customer_app_id: self.customer_app_id,
            tsg_id: self.tsg_id,
            app_name: self
                .app_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_name: self.model_name,
            cloud_provider: self
                .cloud_provider
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            environment: self
                .environment
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            created_by: self.created_by,
            updated_by: self.updated_by,
            ai_agent_framework: self.ai_agent_framework,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CustomerApp> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomerApp::parse(value, mode)
    }
}
impl fmt::Debug for CustomerAppBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomerApp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerApp([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008971`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CustomerAppDeleteResponse {
    Variant1(CustomerAppDeleteResponseVariant1),
    Variant2(CustomerAppDeleteResponseVariant2),
    Variant3(CustomerApp),
    Unknown(JsonValue),
}
impl fmt::Debug for CustomerAppDeleteResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppDeleteResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008972`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomerAppDeleteResponseVariant1 {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomerAppDeleteResponseVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomerAppDeleteResponseVariant1 {
    pub fn builder() -> CustomerAppDeleteResponseVariant1Builder {
        CustomerAppDeleteResponseVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s008972";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomerAppDeleteResponseVariant1Builder {
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomerAppDeleteResponseVariant1Builder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomerAppDeleteResponseVariant1> {
        Ok(CustomerAppDeleteResponseVariant1 {
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomerAppDeleteResponseVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomerAppDeleteResponseVariant1::parse(value, mode)
    }
}
impl fmt::Debug for CustomerAppDeleteResponseVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppDeleteResponseVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for CustomerAppDeleteResponseVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppDeleteResponseVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008974`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomerAppDeleteResponseVariant2 {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomerAppDeleteResponseVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomerAppDeleteResponseVariant2 {
    pub fn builder() -> CustomerAppDeleteResponseVariant2Builder {
        CustomerAppDeleteResponseVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s008974";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomerAppDeleteResponseVariant2Builder {
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomerAppDeleteResponseVariant2Builder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomerAppDeleteResponseVariant2> {
        Ok(CustomerAppDeleteResponseVariant2 {
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomerAppDeleteResponseVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomerAppDeleteResponseVariant2::parse(value, mode)
    }
}
impl fmt::Debug for CustomerAppDeleteResponseVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppDeleteResponseVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for CustomerAppDeleteResponseVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppDeleteResponseVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008965`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomerAppListResponse {
    #[serde(rename = "customer_apps", default)]
    pub customer_apps: Optional<Vec<CustomerAppWithKeys>>,
    #[serde(rename = "next_offset", default)]
    pub next_offset: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomerAppListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["customer_apps", "next_offset"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.customer_apps.is_unset() {
            map.serialize_entry("customer_apps", &self.customer_apps)?;
        }
        if !self.next_offset.is_unset() {
            map.serialize_entry("next_offset", &self.next_offset)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomerAppListResponse {
    pub fn builder() -> CustomerAppListResponseBuilder {
        CustomerAppListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008965";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomerAppListResponseBuilder {
    customer_apps: Optional<Vec<CustomerAppWithKeys>>,
    next_offset: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CustomerAppListResponseBuilder {
    pub fn customer_apps(mut self, value: Optional<Vec<CustomerAppWithKeys>>) -> Self {
        self.customer_apps = value;
        self
    }
    pub fn next_offset(mut self, value: Optional<FiniteNumber>) -> Self {
        self.next_offset = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomerAppListResponse> {
        Ok(CustomerAppListResponse {
            customer_apps: self.customer_apps,
            next_offset: self.next_offset,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomerAppListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomerAppListResponse::parse(value, mode)
    }
}
impl fmt::Debug for CustomerAppListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomerAppListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008952`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomerAppWithKeys {
    #[serde(rename = "customer_appId")]
    pub customer_app_id: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "app_name")]
    pub app_name: String,
    #[serde(rename = "model_name", default)]
    pub model_name: Optional<String>,
    #[serde(rename = "cloud_provider")]
    pub cloud_provider: String,
    #[serde(rename = "environment")]
    pub environment: String,
    #[serde(rename = "ai_agent_framework", default)]
    pub ai_agent_framework: Optional<String>,
    #[serde(rename = "api_keys_dp_info", default)]
    pub api_keys_dp_info: Optional<Vec<ApiKeyDPInfo>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomerAppWithKeys {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "customer_appId",
            "tsg_id",
            "app_name",
            "model_name",
            "cloud_provider",
            "environment",
            "ai_agent_framework",
            "api_keys_dp_info",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("customer_appId", &self.customer_app_id)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("app_name", &self.app_name)?;
        if !self.model_name.is_unset() {
            map.serialize_entry("model_name", &self.model_name)?;
        }
        map.serialize_entry("cloud_provider", &self.cloud_provider)?;
        map.serialize_entry("environment", &self.environment)?;
        if !self.ai_agent_framework.is_unset() {
            map.serialize_entry("ai_agent_framework", &self.ai_agent_framework)?;
        }
        if !self.api_keys_dp_info.is_unset() {
            map.serialize_entry("api_keys_dp_info", &self.api_keys_dp_info)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomerAppWithKeys {
    pub fn builder() -> CustomerAppWithKeysBuilder {
        CustomerAppWithKeysBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008952";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomerAppWithKeysBuilder {
    customer_app_id: Option<String>,
    tsg_id: Option<String>,
    app_name: Option<String>,
    model_name: Optional<String>,
    cloud_provider: Option<String>,
    environment: Option<String>,
    ai_agent_framework: Optional<String>,
    api_keys_dp_info: Optional<Vec<ApiKeyDPInfo>>,
    extensions: Extensions<JsonValue>,
}
impl CustomerAppWithKeysBuilder {
    pub fn customer_app_id(mut self, value: String) -> Self {
        self.customer_app_id = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn app_name(mut self, value: String) -> Self {
        self.app_name = Some(value);
        self
    }
    pub fn model_name(mut self, value: Optional<String>) -> Self {
        self.model_name = value;
        self
    }
    pub fn cloud_provider(mut self, value: String) -> Self {
        self.cloud_provider = Some(value);
        self
    }
    pub fn environment(mut self, value: String) -> Self {
        self.environment = Some(value);
        self
    }
    pub fn ai_agent_framework(mut self, value: Optional<String>) -> Self {
        self.ai_agent_framework = value;
        self
    }
    pub fn api_keys_dp_info(mut self, value: Optional<Vec<ApiKeyDPInfo>>) -> Self {
        self.api_keys_dp_info = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomerAppWithKeys> {
        Ok(CustomerAppWithKeys {
            customer_app_id: self
                .customer_app_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            app_name: self
                .app_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_name: self.model_name,
            cloud_provider: self
                .cloud_provider
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            environment: self
                .environment
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_agent_framework: self.ai_agent_framework,
            api_keys_dp_info: self.api_keys_dp_info,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomerAppWithKeys> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomerAppWithKeys::parse(value, mode)
    }
}
impl fmt::Debug for CustomerAppWithKeysBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppWithKeysBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomerAppWithKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomerAppWithKeys([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008978`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardAppListItem {
    #[serde(rename = "application_id")]
    pub application_id: String,
    #[serde(rename = "application_name")]
    pub application_name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardAppListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["application_id", "application_name"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("application_id", &self.application_id)?;
        map.serialize_entry("application_name", &self.application_name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardAppListItem {
    pub fn builder() -> DashboardAppListItemBuilder {
        DashboardAppListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008978";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardAppListItemBuilder {
    application_id: Option<String>,
    application_name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DashboardAppListItemBuilder {
    pub fn application_id(mut self, value: String) -> Self {
        self.application_id = Some(value);
        self
    }
    pub fn application_name(mut self, value: String) -> Self {
        self.application_name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardAppListItem> {
        Ok(DashboardAppListItem {
            application_id: self
                .application_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            application_name: self
                .application_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardAppListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardAppListItem::parse(value, mode)
    }
}
impl fmt::Debug for DashboardAppListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardAppListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardAppListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardAppListItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009146`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardApplication {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "cloud", default)]
    pub cloud: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "updated_at", default)]
    pub updated_at: Patch<String>,
    #[serde(rename = "has_webhook_sig", default)]
    pub has_webhook_sig: Optional<bool>,
    #[serde(rename = "profiles", default)]
    pub profiles: Patch<Vec<String>>,
    #[serde(rename = "token_stats")]
    pub token_stats: Nullable<TokenStats>,
    #[serde(rename = "session_stats")]
    pub session_stats: Nullable<DashboardSessionStats>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardApplication {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "cloud",
            "source",
            "created_at",
            "updated_at",
            "has_webhook_sig",
            "profiles",
            "token_stats",
            "session_stats",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.cloud.is_unset() {
            map.serialize_entry("cloud", &self.cloud)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.has_webhook_sig.is_unset() {
            map.serialize_entry("has_webhook_sig", &self.has_webhook_sig)?;
        }
        if !self.profiles.is_unset() {
            map.serialize_entry("profiles", &self.profiles)?;
        }
        map.serialize_entry("token_stats", &self.token_stats)?;
        map.serialize_entry("session_stats", &self.session_stats)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardApplication {
    pub fn builder() -> DashboardApplicationBuilder {
        DashboardApplicationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009146";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardApplicationBuilder {
    id: Patch<String>,
    name: Patch<String>,
    cloud: Patch<String>,
    source: Patch<String>,
    created_at: Patch<String>,
    updated_at: Patch<String>,
    has_webhook_sig: Optional<bool>,
    profiles: Patch<Vec<String>>,
    token_stats: Option<Nullable<TokenStats>>,
    session_stats: Option<Nullable<DashboardSessionStats>>,
    extensions: Extensions<JsonValue>,
}
impl DashboardApplicationBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn cloud(mut self, value: Patch<String>) -> Self {
        self.cloud = value;
        self
    }
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn has_webhook_sig(mut self, value: Optional<bool>) -> Self {
        self.has_webhook_sig = value;
        self
    }
    pub fn profiles(mut self, value: Patch<Vec<String>>) -> Self {
        self.profiles = value;
        self
    }
    pub fn token_stats(mut self, value: Nullable<TokenStats>) -> Self {
        self.token_stats = Some(value);
        self
    }
    pub fn session_stats(mut self, value: Nullable<DashboardSessionStats>) -> Self {
        self.session_stats = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardApplication> {
        Ok(DashboardApplication {
            id: self.id,
            name: self.name,
            cloud: self.cloud,
            source: self.source,
            created_at: self.created_at,
            updated_at: self.updated_at,
            has_webhook_sig: self.has_webhook_sig,
            profiles: self.profiles,
            token_stats: self
                .token_stats
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            session_stats: self
                .session_stats
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardApplication> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardApplication::parse(value, mode)
    }
}
impl fmt::Debug for DashboardApplicationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardApplication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplication([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009179`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardApplicationSessionsBucket {
    #[serde(rename = "bucket_number", default)]
    pub bucket_number: Optional<FiniteNumber>,
    #[serde(rename = "date", default)]
    pub date: Patch<String>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "violated", default)]
    pub violated: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardApplicationSessionsBucket {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bucket_number", "date", "total", "violated"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.bucket_number.is_unset() {
            map.serialize_entry("bucket_number", &self.bucket_number)?;
        }
        if !self.date.is_unset() {
            map.serialize_entry("date", &self.date)?;
        }
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.violated.is_unset() {
            map.serialize_entry("violated", &self.violated)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardApplicationSessionsBucket {
    pub fn builder() -> DashboardApplicationSessionsBucketBuilder {
        DashboardApplicationSessionsBucketBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009179";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardApplicationSessionsBucketBuilder {
    bucket_number: Optional<FiniteNumber>,
    date: Patch<String>,
    total: Optional<FiniteNumber>,
    violated: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DashboardApplicationSessionsBucketBuilder {
    pub fn bucket_number(mut self, value: Optional<FiniteNumber>) -> Self {
        self.bucket_number = value;
        self
    }
    pub fn date(mut self, value: Patch<String>) -> Self {
        self.date = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn violated(mut self, value: Optional<FiniteNumber>) -> Self {
        self.violated = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardApplicationSessionsBucket> {
        Ok(DashboardApplicationSessionsBucket {
            bucket_number: self.bucket_number,
            date: self.date,
            total: self.total,
            violated: self.violated,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardApplicationSessionsBucket> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardApplicationSessionsBucket::parse(value, mode)
    }
}
impl fmt::Debug for DashboardApplicationSessionsBucketBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationSessionsBucketBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardApplicationSessionsBucket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationSessionsBucket([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009174`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardApplicationViolationBreakdown {
    #[serde(rename = "detection_type_violation_breakdown")]
    pub detection_type_violation_breakdown: Vec<DetectorViolationBreakdownEntry>,
    #[serde(rename = "total_violating", default)]
    pub total_violating: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardApplicationViolationBreakdown {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["detection_type_violation_breakdown", "total_violating"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry(
            "detection_type_violation_breakdown",
            &self.detection_type_violation_breakdown,
        )?;
        if !self.total_violating.is_unset() {
            map.serialize_entry("total_violating", &self.total_violating)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardApplicationViolationBreakdown {
    pub fn builder() -> DashboardApplicationViolationBreakdownBuilder {
        DashboardApplicationViolationBreakdownBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009174";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardApplicationViolationBreakdownBuilder {
    detection_type_violation_breakdown: Option<Vec<DetectorViolationBreakdownEntry>>,
    total_violating: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DashboardApplicationViolationBreakdownBuilder {
    pub fn detection_type_violation_breakdown(
        mut self,
        value: Vec<DetectorViolationBreakdownEntry>,
    ) -> Self {
        self.detection_type_violation_breakdown = Some(value);
        self
    }
    pub fn total_violating(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_violating = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardApplicationViolationBreakdown> {
        Ok(DashboardApplicationViolationBreakdown {
            detection_type_violation_breakdown: self
                .detection_type_violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_violating: self.total_violating,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardApplicationViolationBreakdown> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardApplicationViolationBreakdown::parse(value, mode)
    }
}
impl fmt::Debug for DashboardApplicationViolationBreakdownBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationViolationBreakdownBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardApplicationViolationBreakdown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationViolationBreakdown([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009216`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardApplicationsOverview {
    #[serde(rename = "items")]
    pub items: Vec<DashboardApplicationsOverviewItem>,
    #[serde(rename = "pagination", default)]
    pub pagination: Optional<DashboardPagination>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardApplicationsOverview {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["items", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("items", &self.items)?;
        if !self.pagination.is_unset() {
            map.serialize_entry("pagination", &self.pagination)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardApplicationsOverview {
    pub fn builder() -> DashboardApplicationsOverviewBuilder {
        DashboardApplicationsOverviewBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009216";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardApplicationsOverviewBuilder {
    items: Option<Vec<DashboardApplicationsOverviewItem>>,
    pagination: Optional<DashboardPagination>,
    extensions: Extensions<JsonValue>,
}
impl DashboardApplicationsOverviewBuilder {
    pub fn items(mut self, value: Vec<DashboardApplicationsOverviewItem>) -> Self {
        self.items = Some(value);
        self
    }
    pub fn pagination(mut self, value: Optional<DashboardPagination>) -> Self {
        self.pagination = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardApplicationsOverview> {
        Ok(DashboardApplicationsOverview {
            items: self
                .items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pagination: self.pagination,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardApplicationsOverview> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardApplicationsOverview::parse(value, mode)
    }
}
impl fmt::Debug for DashboardApplicationsOverviewBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationsOverviewBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardApplicationsOverview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationsOverview([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009190`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardApplicationsOverviewItem {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "cloud", default)]
    pub cloud: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "sessions", default)]
    pub sessions: Patch<Vec<DashboardApplicationSessionsBucket>>,
    #[serde(rename = "sessions_total", default)]
    pub sessions_total: Patch<FiniteNumber>,
    #[serde(rename = "sessions_violated", default)]
    pub sessions_violated: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardApplicationsOverviewItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "cloud",
            "source",
            "created_at",
            "sessions",
            "sessions_total",
            "sessions_violated",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.cloud.is_unset() {
            map.serialize_entry("cloud", &self.cloud)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.sessions.is_unset() {
            map.serialize_entry("sessions", &self.sessions)?;
        }
        if !self.sessions_total.is_unset() {
            map.serialize_entry("sessions_total", &self.sessions_total)?;
        }
        if !self.sessions_violated.is_unset() {
            map.serialize_entry("sessions_violated", &self.sessions_violated)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardApplicationsOverviewItem {
    pub fn builder() -> DashboardApplicationsOverviewItemBuilder {
        DashboardApplicationsOverviewItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009190";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardApplicationsOverviewItemBuilder {
    id: Patch<String>,
    name: Patch<String>,
    cloud: Patch<String>,
    source: Patch<String>,
    created_at: Patch<String>,
    sessions: Patch<Vec<DashboardApplicationSessionsBucket>>,
    sessions_total: Patch<FiniteNumber>,
    sessions_violated: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DashboardApplicationsOverviewItemBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn cloud(mut self, value: Patch<String>) -> Self {
        self.cloud = value;
        self
    }
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn sessions(mut self, value: Patch<Vec<DashboardApplicationSessionsBucket>>) -> Self {
        self.sessions = value;
        self
    }
    pub fn sessions_total(mut self, value: Patch<FiniteNumber>) -> Self {
        self.sessions_total = value;
        self
    }
    pub fn sessions_violated(mut self, value: Patch<FiniteNumber>) -> Self {
        self.sessions_violated = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardApplicationsOverviewItem> {
        Ok(DashboardApplicationsOverviewItem {
            id: self.id,
            name: self.name,
            cloud: self.cloud,
            source: self.source,
            created_at: self.created_at,
            sessions: self.sessions,
            sessions_total: self.sessions_total,
            sessions_violated: self.sessions_violated,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardApplicationsOverviewItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardApplicationsOverviewItem::parse(value, mode)
    }
}
impl fmt::Debug for DashboardApplicationsOverviewItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationsOverviewItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardApplicationsOverviewItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationsOverviewItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009237`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardApplicationsViolationsTrend {
    #[serde(rename = "violations")]
    pub violations: Vec<DashboardViolationsTrendBucket>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardApplicationsViolationsTrend {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["violations"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("violations", &self.violations)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardApplicationsViolationsTrend {
    pub fn builder() -> DashboardApplicationsViolationsTrendBuilder {
        DashboardApplicationsViolationsTrendBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009237";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardApplicationsViolationsTrendBuilder {
    violations: Option<Vec<DashboardViolationsTrendBucket>>,
    extensions: Extensions<JsonValue>,
}
impl DashboardApplicationsViolationsTrendBuilder {
    pub fn violations(mut self, value: Vec<DashboardViolationsTrendBucket>) -> Self {
        self.violations = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardApplicationsViolationsTrend> {
        Ok(DashboardApplicationsViolationsTrend {
            violations: self
                .violations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardApplicationsViolationsTrend> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardApplicationsViolationsTrend::parse(value, mode)
    }
}
impl fmt::Debug for DashboardApplicationsViolationsTrendBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationsViolationsTrendBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardApplicationsViolationsTrend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardApplicationsViolationsTrend([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008982`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardAppsList {
    #[serde(rename = "applications")]
    pub applications: Vec<DashboardAppListItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardAppsList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["applications"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("applications", &self.applications)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardAppsList {
    pub fn builder() -> DashboardAppsListBuilder {
        DashboardAppsListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008982";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardAppsListBuilder {
    applications: Option<Vec<DashboardAppListItem>>,
    extensions: Extensions<JsonValue>,
}
impl DashboardAppsListBuilder {
    pub fn applications(mut self, value: Vec<DashboardAppListItem>) -> Self {
        self.applications = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardAppsList> {
        Ok(DashboardAppsList {
            applications: self
                .applications
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardAppsList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardAppsList::parse(value, mode)
    }
}
impl fmt::Debug for DashboardAppsListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardAppsListBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardAppsList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardAppsList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009020`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardPagination {
    #[serde(rename = "limit", default)]
    pub limit: Optional<FiniteNumber>,
    #[serde(rename = "skip", default)]
    pub skip: Optional<FiniteNumber>,
    #[serde(rename = "total_items", default)]
    pub total_items: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardPagination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["limit", "skip", "total_items"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        if !self.skip.is_unset() {
            map.serialize_entry("skip", &self.skip)?;
        }
        if !self.total_items.is_unset() {
            map.serialize_entry("total_items", &self.total_items)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardPagination {
    pub fn builder() -> DashboardPaginationBuilder {
        DashboardPaginationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009020";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardPaginationBuilder {
    limit: Optional<FiniteNumber>,
    skip: Optional<FiniteNumber>,
    total_items: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DashboardPaginationBuilder {
    pub fn limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.limit = value;
        self
    }
    pub fn skip(mut self, value: Optional<FiniteNumber>) -> Self {
        self.skip = value;
        self
    }
    pub fn total_items(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_items = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardPagination> {
        Ok(DashboardPagination {
            limit: self.limit,
            skip: self.skip,
            total_items: self.total_items,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardPagination> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardPagination::parse(value, mode)
    }
}
impl fmt::Debug for DashboardPaginationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardPaginationBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardPagination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardPagination([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009220`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardPolicyViolation {
    #[serde(rename = "detection_type")]
    pub detection_type: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardPolicyViolation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["detection_type", "total"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("detection_type", &self.detection_type)?;
        map.serialize_entry("total", &self.total)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardPolicyViolation {
    pub fn builder() -> DashboardPolicyViolationBuilder {
        DashboardPolicyViolationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009220";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardPolicyViolationBuilder {
    detection_type: Option<String>,
    total: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DashboardPolicyViolationBuilder {
    pub fn detection_type(mut self, value: String) -> Self {
        self.detection_type = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardPolicyViolation> {
        Ok(DashboardPolicyViolation {
            detection_type: self
                .detection_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardPolicyViolation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardPolicyViolation::parse(value, mode)
    }
}
impl fmt::Debug for DashboardPolicyViolationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardPolicyViolationBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardPolicyViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardPolicyViolation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009113`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardScanContent {
    #[serde(rename = "report_id")]
    pub report_id: String,
    #[serde(rename = "scan_id")]
    pub scan_id: String,
    #[serde(rename = "sub_scan_req_id")]
    pub sub_scan_req_id: FiniteNumber,
    #[serde(rename = "transaction_id")]
    pub transaction_id: String,
    #[serde(rename = "scan_contents")]
    pub scan_contents: Nullable<DashboardScanContents>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardScanContent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "report_id",
            "scan_id",
            "sub_scan_req_id",
            "transaction_id",
            "scan_contents",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("report_id", &self.report_id)?;
        map.serialize_entry("scan_id", &self.scan_id)?;
        map.serialize_entry("sub_scan_req_id", &self.sub_scan_req_id)?;
        map.serialize_entry("transaction_id", &self.transaction_id)?;
        map.serialize_entry("scan_contents", &self.scan_contents)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardScanContent {
    pub fn builder() -> DashboardScanContentBuilder {
        DashboardScanContentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009113";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardScanContentBuilder {
    report_id: Option<String>,
    scan_id: Option<String>,
    sub_scan_req_id: Option<FiniteNumber>,
    transaction_id: Option<String>,
    scan_contents: Option<Nullable<DashboardScanContents>>,
    extensions: Extensions<JsonValue>,
}
impl DashboardScanContentBuilder {
    pub fn report_id(mut self, value: String) -> Self {
        self.report_id = Some(value);
        self
    }
    pub fn scan_id(mut self, value: String) -> Self {
        self.scan_id = Some(value);
        self
    }
    pub fn sub_scan_req_id(mut self, value: FiniteNumber) -> Self {
        self.sub_scan_req_id = Some(value);
        self
    }
    pub fn transaction_id(mut self, value: String) -> Self {
        self.transaction_id = Some(value);
        self
    }
    pub fn scan_contents(mut self, value: Nullable<DashboardScanContents>) -> Self {
        self.scan_contents = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardScanContent> {
        Ok(DashboardScanContent {
            report_id: self
                .report_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_id: self
                .scan_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sub_scan_req_id: self
                .sub_scan_req_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transaction_id: self
                .transaction_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_contents: self
                .scan_contents
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardScanContent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardScanContent::parse(value, mode)
    }
}
impl fmt::Debug for DashboardScanContentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardScanContentBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardScanContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardScanContent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009105`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardScanContents {
    #[serde(rename = "prompt", default)]
    pub prompt: Patch<String>,
    #[serde(rename = "response", default)]
    pub response: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardScanContents {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["prompt", "response"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.prompt.is_unset() {
            map.serialize_entry("prompt", &self.prompt)?;
        }
        if !self.response.is_unset() {
            map.serialize_entry("response", &self.response)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardScanContents {
    pub fn builder() -> DashboardScanContentsBuilder {
        DashboardScanContentsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009105";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardScanContentsBuilder {
    prompt: Patch<String>,
    response: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DashboardScanContentsBuilder {
    pub fn prompt(mut self, value: Patch<String>) -> Self {
        self.prompt = value;
        self
    }
    pub fn response(mut self, value: Patch<String>) -> Self {
        self.response = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardScanContents> {
        Ok(DashboardScanContents {
            prompt: self.prompt,
            response: self.response,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardScanContents> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardScanContents::parse(value, mode)
    }
}
impl fmt::Debug for DashboardScanContentsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardScanContentsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardScanContents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardScanContents([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009052`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardSession {
    #[serde(rename = "application")]
    pub application: DashboardSessionApplication,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "session_actions")]
    pub session_actions: Vec<DashboardSessionAction>,
    #[serde(rename = "pagination")]
    pub pagination: DashboardPagination,
    #[serde(rename = "cloud", default)]
    pub cloud: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(rename = "start_time", default)]
    pub start_time: Patch<String>,
    #[serde(rename = "end_time", default)]
    pub end_time: Patch<String>,
    #[serde(rename = "last_session_activity", default)]
    pub last_session_activity: Patch<String>,
    #[serde(rename = "violation_status", default)]
    pub violation_status: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardSession {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "application",
            "id",
            "session_actions",
            "pagination",
            "cloud",
            "source",
            "start_time",
            "end_time",
            "last_session_activity",
            "violation_status",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("application", &self.application)?;
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("session_actions", &self.session_actions)?;
        map.serialize_entry("pagination", &self.pagination)?;
        if !self.cloud.is_unset() {
            map.serialize_entry("cloud", &self.cloud)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.start_time.is_unset() {
            map.serialize_entry("start_time", &self.start_time)?;
        }
        if !self.end_time.is_unset() {
            map.serialize_entry("end_time", &self.end_time)?;
        }
        if !self.last_session_activity.is_unset() {
            map.serialize_entry("last_session_activity", &self.last_session_activity)?;
        }
        if !self.violation_status.is_unset() {
            map.serialize_entry("violation_status", &self.violation_status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardSession {
    pub fn builder() -> DashboardSessionBuilder {
        DashboardSessionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009052";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardSessionBuilder {
    application: Option<DashboardSessionApplication>,
    id: Option<String>,
    session_actions: Option<Vec<DashboardSessionAction>>,
    pagination: Option<DashboardPagination>,
    cloud: Patch<String>,
    source: Patch<String>,
    start_time: Patch<String>,
    end_time: Patch<String>,
    last_session_activity: Patch<String>,
    violation_status: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DashboardSessionBuilder {
    pub fn application(mut self, value: DashboardSessionApplication) -> Self {
        self.application = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn session_actions(mut self, value: Vec<DashboardSessionAction>) -> Self {
        self.session_actions = Some(value);
        self
    }
    pub fn pagination(mut self, value: DashboardPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn cloud(mut self, value: Patch<String>) -> Self {
        self.cloud = value;
        self
    }
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn start_time(mut self, value: Patch<String>) -> Self {
        self.start_time = value;
        self
    }
    pub fn end_time(mut self, value: Patch<String>) -> Self {
        self.end_time = value;
        self
    }
    pub fn last_session_activity(mut self, value: Patch<String>) -> Self {
        self.last_session_activity = value;
        self
    }
    pub fn violation_status(mut self, value: Optional<String>) -> Self {
        self.violation_status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardSession> {
        Ok(DashboardSession {
            application: self
                .application
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            session_actions: self
                .session_actions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cloud: self.cloud,
            source: self.source,
            start_time: self.start_time,
            end_time: self.end_time,
            last_session_activity: self.last_session_activity,
            violation_status: self.violation_status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DashboardSession> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardSession::parse(value, mode)
    }
}
impl fmt::Debug for DashboardSessionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSession([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009028`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardSessionAction {
    #[serde(rename = "application_id")]
    pub application_id: String,
    #[serde(rename = "application_name")]
    pub application_name: String,
    #[serde(rename = "session_id")]
    pub session_id: String,
    #[serde(rename = "scan_id")]
    pub scan_id: String,
    #[serde(rename = "scan_sub_req_id")]
    pub scan_sub_req_id: FiniteNumber,
    #[serde(rename = "transaction_id", default)]
    pub transaction_id: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "start_time", default)]
    pub start_time: Optional<String>,
    #[serde(rename = "profile_name", default)]
    pub profile_name: Optional<String>,
    #[serde(rename = "kind", default)]
    pub kind: Optional<Vec<String>>,
    #[serde(rename = "correlation_type", default)]
    pub correlation_type: Patch<String>,
    #[serde(rename = "enable_full_conversation_inspection", default)]
    pub enable_full_conversation_inspection: Patch<bool>,
    #[serde(rename = "detection_type_violation_breakdown")]
    pub detection_type_violation_breakdown: Vec<DetectorViolationBreakdownEntry>,
    #[serde(rename = "violation_breakdown")]
    pub violation_breakdown: ViolationSeverityCounts,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardSessionAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "application_id",
            "application_name",
            "session_id",
            "scan_id",
            "scan_sub_req_id",
            "transaction_id",
            "status",
            "start_time",
            "profile_name",
            "kind",
            "correlation_type",
            "enable_full_conversation_inspection",
            "detection_type_violation_breakdown",
            "violation_breakdown",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("application_id", &self.application_id)?;
        map.serialize_entry("application_name", &self.application_name)?;
        map.serialize_entry("session_id", &self.session_id)?;
        map.serialize_entry("scan_id", &self.scan_id)?;
        map.serialize_entry("scan_sub_req_id", &self.scan_sub_req_id)?;
        if !self.transaction_id.is_unset() {
            map.serialize_entry("transaction_id", &self.transaction_id)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.start_time.is_unset() {
            map.serialize_entry("start_time", &self.start_time)?;
        }
        if !self.profile_name.is_unset() {
            map.serialize_entry("profile_name", &self.profile_name)?;
        }
        if !self.kind.is_unset() {
            map.serialize_entry("kind", &self.kind)?;
        }
        if !self.correlation_type.is_unset() {
            map.serialize_entry("correlation_type", &self.correlation_type)?;
        }
        if !self.enable_full_conversation_inspection.is_unset() {
            map.serialize_entry(
                "enable_full_conversation_inspection",
                &self.enable_full_conversation_inspection,
            )?;
        }
        map.serialize_entry(
            "detection_type_violation_breakdown",
            &self.detection_type_violation_breakdown,
        )?;
        map.serialize_entry("violation_breakdown", &self.violation_breakdown)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardSessionAction {
    pub fn builder() -> DashboardSessionActionBuilder {
        DashboardSessionActionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009028";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardSessionActionBuilder {
    application_id: Option<String>,
    application_name: Option<String>,
    session_id: Option<String>,
    scan_id: Option<String>,
    scan_sub_req_id: Option<FiniteNumber>,
    transaction_id: Optional<String>,
    status: Optional<String>,
    start_time: Optional<String>,
    profile_name: Optional<String>,
    kind: Optional<Vec<String>>,
    correlation_type: Patch<String>,
    enable_full_conversation_inspection: Patch<bool>,
    detection_type_violation_breakdown: Option<Vec<DetectorViolationBreakdownEntry>>,
    violation_breakdown: Option<ViolationSeverityCounts>,
    extensions: Extensions<JsonValue>,
}
impl DashboardSessionActionBuilder {
    pub fn application_id(mut self, value: String) -> Self {
        self.application_id = Some(value);
        self
    }
    pub fn application_name(mut self, value: String) -> Self {
        self.application_name = Some(value);
        self
    }
    pub fn session_id(mut self, value: String) -> Self {
        self.session_id = Some(value);
        self
    }
    pub fn scan_id(mut self, value: String) -> Self {
        self.scan_id = Some(value);
        self
    }
    pub fn scan_sub_req_id(mut self, value: FiniteNumber) -> Self {
        self.scan_sub_req_id = Some(value);
        self
    }
    pub fn transaction_id(mut self, value: Optional<String>) -> Self {
        self.transaction_id = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn start_time(mut self, value: Optional<String>) -> Self {
        self.start_time = value;
        self
    }
    pub fn profile_name(mut self, value: Optional<String>) -> Self {
        self.profile_name = value;
        self
    }
    pub fn kind(mut self, value: Optional<Vec<String>>) -> Self {
        self.kind = value;
        self
    }
    pub fn correlation_type(mut self, value: Patch<String>) -> Self {
        self.correlation_type = value;
        self
    }
    pub fn enable_full_conversation_inspection(mut self, value: Patch<bool>) -> Self {
        self.enable_full_conversation_inspection = value;
        self
    }
    pub fn detection_type_violation_breakdown(
        mut self,
        value: Vec<DetectorViolationBreakdownEntry>,
    ) -> Self {
        self.detection_type_violation_breakdown = Some(value);
        self
    }
    pub fn violation_breakdown(mut self, value: ViolationSeverityCounts) -> Self {
        self.violation_breakdown = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardSessionAction> {
        Ok(DashboardSessionAction {
            application_id: self
                .application_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            application_name: self
                .application_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            session_id: self
                .session_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_id: self
                .scan_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_sub_req_id: self
                .scan_sub_req_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transaction_id: self.transaction_id,
            status: self.status,
            start_time: self.start_time,
            profile_name: self.profile_name,
            kind: self.kind,
            correlation_type: self.correlation_type,
            enable_full_conversation_inspection: self.enable_full_conversation_inspection,
            detection_type_violation_breakdown: self
                .detection_type_violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_breakdown: self
                .violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardSessionAction> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardSessionAction::parse(value, mode)
    }
}
impl fmt::Debug for DashboardSessionActionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionActionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardSessionAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionAction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009054`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardSessionApplication {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardSessionApplication {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "name"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardSessionApplication {
    pub fn builder() -> DashboardSessionApplicationBuilder {
        DashboardSessionApplicationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009054";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardSessionApplicationBuilder {
    id: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DashboardSessionApplicationBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardSessionApplication> {
        Ok(DashboardSessionApplication {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardSessionApplication> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardSessionApplication::parse(value, mode)
    }
}
impl fmt::Debug for DashboardSessionApplicationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionApplicationBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardSessionApplication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionApplication([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009010`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardSessionOverviewItem {
    #[serde(rename = "application_id")]
    pub application_id: String,
    #[serde(rename = "application_name")]
    pub application_name: String,
    #[serde(rename = "session_id")]
    pub session_id: String,
    #[serde(rename = "last_session_activity", default)]
    pub last_session_activity: Patch<String>,
    #[serde(rename = "violation_status")]
    pub violation_status: String,
    #[serde(rename = "violation_breakdown")]
    pub violation_breakdown: ViolationSeverityCounts,
    #[serde(rename = "detection_type_violation_breakdown")]
    pub detection_type_violation_breakdown: Vec<DetectorViolationBreakdownEntry>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardSessionOverviewItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "application_id",
            "application_name",
            "session_id",
            "last_session_activity",
            "violation_status",
            "violation_breakdown",
            "detection_type_violation_breakdown",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("application_id", &self.application_id)?;
        map.serialize_entry("application_name", &self.application_name)?;
        map.serialize_entry("session_id", &self.session_id)?;
        if !self.last_session_activity.is_unset() {
            map.serialize_entry("last_session_activity", &self.last_session_activity)?;
        }
        map.serialize_entry("violation_status", &self.violation_status)?;
        map.serialize_entry("violation_breakdown", &self.violation_breakdown)?;
        map.serialize_entry(
            "detection_type_violation_breakdown",
            &self.detection_type_violation_breakdown,
        )?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardSessionOverviewItem {
    pub fn builder() -> DashboardSessionOverviewItemBuilder {
        DashboardSessionOverviewItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009010";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardSessionOverviewItemBuilder {
    application_id: Option<String>,
    application_name: Option<String>,
    session_id: Option<String>,
    last_session_activity: Patch<String>,
    violation_status: Option<String>,
    violation_breakdown: Option<ViolationSeverityCounts>,
    detection_type_violation_breakdown: Option<Vec<DetectorViolationBreakdownEntry>>,
    extensions: Extensions<JsonValue>,
}
impl DashboardSessionOverviewItemBuilder {
    pub fn application_id(mut self, value: String) -> Self {
        self.application_id = Some(value);
        self
    }
    pub fn application_name(mut self, value: String) -> Self {
        self.application_name = Some(value);
        self
    }
    pub fn session_id(mut self, value: String) -> Self {
        self.session_id = Some(value);
        self
    }
    pub fn last_session_activity(mut self, value: Patch<String>) -> Self {
        self.last_session_activity = value;
        self
    }
    pub fn violation_status(mut self, value: String) -> Self {
        self.violation_status = Some(value);
        self
    }
    pub fn violation_breakdown(mut self, value: ViolationSeverityCounts) -> Self {
        self.violation_breakdown = Some(value);
        self
    }
    pub fn detection_type_violation_breakdown(
        mut self,
        value: Vec<DetectorViolationBreakdownEntry>,
    ) -> Self {
        self.detection_type_violation_breakdown = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardSessionOverviewItem> {
        Ok(DashboardSessionOverviewItem {
            application_id: self
                .application_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            application_name: self
                .application_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            session_id: self
                .session_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_session_activity: self.last_session_activity,
            violation_status: self
                .violation_status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_breakdown: self
                .violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            detection_type_violation_breakdown: self
                .detection_type_violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardSessionOverviewItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardSessionOverviewItem::parse(value, mode)
    }
}
impl fmt::Debug for DashboardSessionOverviewItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionOverviewItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardSessionOverviewItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionOverviewItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009133`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardSessionStats {
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "violating", default)]
    pub violating: Optional<FiniteNumber>,
    #[serde(rename = "violation_breakdown", default)]
    pub violation_breakdown: Optional<ViolationSeverityCounts>,
    #[serde(rename = "last_session_id", default)]
    pub last_session_id: Patch<String>,
    #[serde(rename = "most_recent_session_time", default)]
    pub most_recent_session_time: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardSessionStats {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "total",
            "violating",
            "violation_breakdown",
            "last_session_id",
            "most_recent_session_time",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.violating.is_unset() {
            map.serialize_entry("violating", &self.violating)?;
        }
        if !self.violation_breakdown.is_unset() {
            map.serialize_entry("violation_breakdown", &self.violation_breakdown)?;
        }
        if !self.last_session_id.is_unset() {
            map.serialize_entry("last_session_id", &self.last_session_id)?;
        }
        if !self.most_recent_session_time.is_unset() {
            map.serialize_entry("most_recent_session_time", &self.most_recent_session_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardSessionStats {
    pub fn builder() -> DashboardSessionStatsBuilder {
        DashboardSessionStatsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009133";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardSessionStatsBuilder {
    total: Optional<FiniteNumber>,
    violating: Optional<FiniteNumber>,
    violation_breakdown: Optional<ViolationSeverityCounts>,
    last_session_id: Patch<String>,
    most_recent_session_time: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DashboardSessionStatsBuilder {
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn violating(mut self, value: Optional<FiniteNumber>) -> Self {
        self.violating = value;
        self
    }
    pub fn violation_breakdown(mut self, value: Optional<ViolationSeverityCounts>) -> Self {
        self.violation_breakdown = value;
        self
    }
    pub fn last_session_id(mut self, value: Patch<String>) -> Self {
        self.last_session_id = value;
        self
    }
    pub fn most_recent_session_time(mut self, value: Patch<String>) -> Self {
        self.most_recent_session_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardSessionStats> {
        Ok(DashboardSessionStats {
            total: self.total,
            violating: self.violating,
            violation_breakdown: self.violation_breakdown,
            last_session_id: self.last_session_id,
            most_recent_session_time: self.most_recent_session_time,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardSessionStats> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardSessionStats::parse(value, mode)
    }
}
impl fmt::Debug for DashboardSessionStatsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionStatsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardSessionStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionStats([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009095`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardSessionTransaction {
    #[serde(rename = "application_id")]
    pub application_id: String,
    #[serde(rename = "application_name")]
    pub application_name: String,
    #[serde(rename = "session_id")]
    pub session_id: String,
    #[serde(rename = "scan_id")]
    pub scan_id: String,
    #[serde(rename = "scan_sub_req_id")]
    pub scan_sub_req_id: FiniteNumber,
    #[serde(rename = "transaction_id", default)]
    pub transaction_id: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "start_time", default)]
    pub start_time: Optional<String>,
    #[serde(rename = "profile_name", default)]
    pub profile_name: Optional<String>,
    #[serde(rename = "kind", default)]
    pub kind: Optional<Vec<String>>,
    #[serde(rename = "correlation_type", default)]
    pub correlation_type: Patch<String>,
    #[serde(rename = "enable_full_conversation_inspection", default)]
    pub enable_full_conversation_inspection: Patch<bool>,
    #[serde(rename = "detection_type_violation_breakdown")]
    pub detection_type_violation_breakdown: Vec<DetectorViolationBreakdownEntry>,
    #[serde(rename = "violation_breakdown")]
    pub violation_breakdown: ViolationSeverityCounts,
    #[serde(rename = "ai_traffic_latency_ms", default)]
    pub ai_traffic_latency_ms: Optional<FiniteNumber>,
    #[serde(rename = "attributes", default)]
    pub attributes: Optional<DashboardTransactionAttributes>,
    #[serde(rename = "end_time", default)]
    pub end_time: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<bool>,
    #[serde(rename = "tokens", default)]
    pub tokens: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardSessionTransaction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "application_id",
            "application_name",
            "session_id",
            "scan_id",
            "scan_sub_req_id",
            "transaction_id",
            "status",
            "start_time",
            "profile_name",
            "kind",
            "correlation_type",
            "enable_full_conversation_inspection",
            "detection_type_violation_breakdown",
            "violation_breakdown",
            "ai_traffic_latency_ms",
            "attributes",
            "end_time",
            "timeout",
            "tokens",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("application_id", &self.application_id)?;
        map.serialize_entry("application_name", &self.application_name)?;
        map.serialize_entry("session_id", &self.session_id)?;
        map.serialize_entry("scan_id", &self.scan_id)?;
        map.serialize_entry("scan_sub_req_id", &self.scan_sub_req_id)?;
        if !self.transaction_id.is_unset() {
            map.serialize_entry("transaction_id", &self.transaction_id)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.start_time.is_unset() {
            map.serialize_entry("start_time", &self.start_time)?;
        }
        if !self.profile_name.is_unset() {
            map.serialize_entry("profile_name", &self.profile_name)?;
        }
        if !self.kind.is_unset() {
            map.serialize_entry("kind", &self.kind)?;
        }
        if !self.correlation_type.is_unset() {
            map.serialize_entry("correlation_type", &self.correlation_type)?;
        }
        if !self.enable_full_conversation_inspection.is_unset() {
            map.serialize_entry(
                "enable_full_conversation_inspection",
                &self.enable_full_conversation_inspection,
            )?;
        }
        map.serialize_entry(
            "detection_type_violation_breakdown",
            &self.detection_type_violation_breakdown,
        )?;
        map.serialize_entry("violation_breakdown", &self.violation_breakdown)?;
        if !self.ai_traffic_latency_ms.is_unset() {
            map.serialize_entry("ai_traffic_latency_ms", &self.ai_traffic_latency_ms)?;
        }
        if !self.attributes.is_unset() {
            map.serialize_entry("attributes", &self.attributes)?;
        }
        if !self.end_time.is_unset() {
            map.serialize_entry("end_time", &self.end_time)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.tokens.is_unset() {
            map.serialize_entry("tokens", &self.tokens)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardSessionTransaction {
    pub fn builder() -> DashboardSessionTransactionBuilder {
        DashboardSessionTransactionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009095";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardSessionTransactionBuilder {
    application_id: Option<String>,
    application_name: Option<String>,
    session_id: Option<String>,
    scan_id: Option<String>,
    scan_sub_req_id: Option<FiniteNumber>,
    transaction_id: Optional<String>,
    status: Optional<String>,
    start_time: Optional<String>,
    profile_name: Optional<String>,
    kind: Optional<Vec<String>>,
    correlation_type: Patch<String>,
    enable_full_conversation_inspection: Patch<bool>,
    detection_type_violation_breakdown: Option<Vec<DetectorViolationBreakdownEntry>>,
    violation_breakdown: Option<ViolationSeverityCounts>,
    ai_traffic_latency_ms: Optional<FiniteNumber>,
    attributes: Optional<DashboardTransactionAttributes>,
    end_time: Patch<String>,
    timeout: Optional<bool>,
    tokens: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DashboardSessionTransactionBuilder {
    pub fn application_id(mut self, value: String) -> Self {
        self.application_id = Some(value);
        self
    }
    pub fn application_name(mut self, value: String) -> Self {
        self.application_name = Some(value);
        self
    }
    pub fn session_id(mut self, value: String) -> Self {
        self.session_id = Some(value);
        self
    }
    pub fn scan_id(mut self, value: String) -> Self {
        self.scan_id = Some(value);
        self
    }
    pub fn scan_sub_req_id(mut self, value: FiniteNumber) -> Self {
        self.scan_sub_req_id = Some(value);
        self
    }
    pub fn transaction_id(mut self, value: Optional<String>) -> Self {
        self.transaction_id = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn start_time(mut self, value: Optional<String>) -> Self {
        self.start_time = value;
        self
    }
    pub fn profile_name(mut self, value: Optional<String>) -> Self {
        self.profile_name = value;
        self
    }
    pub fn kind(mut self, value: Optional<Vec<String>>) -> Self {
        self.kind = value;
        self
    }
    pub fn correlation_type(mut self, value: Patch<String>) -> Self {
        self.correlation_type = value;
        self
    }
    pub fn enable_full_conversation_inspection(mut self, value: Patch<bool>) -> Self {
        self.enable_full_conversation_inspection = value;
        self
    }
    pub fn detection_type_violation_breakdown(
        mut self,
        value: Vec<DetectorViolationBreakdownEntry>,
    ) -> Self {
        self.detection_type_violation_breakdown = Some(value);
        self
    }
    pub fn violation_breakdown(mut self, value: ViolationSeverityCounts) -> Self {
        self.violation_breakdown = Some(value);
        self
    }
    pub fn ai_traffic_latency_ms(mut self, value: Optional<FiniteNumber>) -> Self {
        self.ai_traffic_latency_ms = value;
        self
    }
    pub fn attributes(mut self, value: Optional<DashboardTransactionAttributes>) -> Self {
        self.attributes = value;
        self
    }
    pub fn end_time(mut self, value: Patch<String>) -> Self {
        self.end_time = value;
        self
    }
    pub fn timeout(mut self, value: Optional<bool>) -> Self {
        self.timeout = value;
        self
    }
    pub fn tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardSessionTransaction> {
        Ok(DashboardSessionTransaction {
            application_id: self
                .application_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            application_name: self
                .application_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            session_id: self
                .session_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_id: self
                .scan_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_sub_req_id: self
                .scan_sub_req_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transaction_id: self.transaction_id,
            status: self.status,
            start_time: self.start_time,
            profile_name: self.profile_name,
            kind: self.kind,
            correlation_type: self.correlation_type,
            enable_full_conversation_inspection: self.enable_full_conversation_inspection,
            detection_type_violation_breakdown: self
                .detection_type_violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_breakdown: self
                .violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ai_traffic_latency_ms: self.ai_traffic_latency_ms,
            attributes: self.attributes,
            end_time: self.end_time,
            timeout: self.timeout,
            tokens: self.tokens,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardSessionTransaction> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardSessionTransaction::parse(value, mode)
    }
}
impl fmt::Debug for DashboardSessionTransactionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionTransactionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardSessionTransaction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionTransaction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009006`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardSessionsChart {
    #[serde(rename = "bucket_size_seconds")]
    pub bucket_size_seconds: FiniteNumber,
    #[serde(rename = "buckets")]
    pub buckets: Vec<DashboardSessionsChartBucket>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardSessionsChart {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bucket_size_seconds", "buckets"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("bucket_size_seconds", &self.bucket_size_seconds)?;
        map.serialize_entry("buckets", &self.buckets)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardSessionsChart {
    pub fn builder() -> DashboardSessionsChartBuilder {
        DashboardSessionsChartBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009006";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardSessionsChartBuilder {
    bucket_size_seconds: Option<FiniteNumber>,
    buckets: Option<Vec<DashboardSessionsChartBucket>>,
    extensions: Extensions<JsonValue>,
}
impl DashboardSessionsChartBuilder {
    pub fn bucket_size_seconds(mut self, value: FiniteNumber) -> Self {
        self.bucket_size_seconds = Some(value);
        self
    }
    pub fn buckets(mut self, value: Vec<DashboardSessionsChartBucket>) -> Self {
        self.buckets = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardSessionsChart> {
        Ok(DashboardSessionsChart {
            bucket_size_seconds: self
                .bucket_size_seconds
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            buckets: self
                .buckets
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardSessionsChart> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardSessionsChart::parse(value, mode)
    }
}
impl fmt::Debug for DashboardSessionsChartBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionsChartBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardSessionsChart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionsChart([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008985`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardSessionsChartBucket {
    #[serde(rename = "bucket_number")]
    pub bucket_number: FiniteNumber,
    #[serde(rename = "time")]
    pub time: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "violating")]
    pub violating: FiniteNumber,
    #[serde(rename = "detection_type_violation_breakdown")]
    pub detection_type_violation_breakdown: Vec<DetectorViolationBreakdownEntry>,
    #[serde(rename = "violation_breakdown")]
    pub violation_breakdown: ViolationSeverityCounts,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardSessionsChartBucket {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "bucket_number",
            "time",
            "total",
            "violating",
            "detection_type_violation_breakdown",
            "violation_breakdown",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("bucket_number", &self.bucket_number)?;
        map.serialize_entry("time", &self.time)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("violating", &self.violating)?;
        map.serialize_entry(
            "detection_type_violation_breakdown",
            &self.detection_type_violation_breakdown,
        )?;
        map.serialize_entry("violation_breakdown", &self.violation_breakdown)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardSessionsChartBucket {
    pub fn builder() -> DashboardSessionsChartBucketBuilder {
        DashboardSessionsChartBucketBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008985";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardSessionsChartBucketBuilder {
    bucket_number: Option<FiniteNumber>,
    time: Option<String>,
    total: Option<FiniteNumber>,
    violating: Option<FiniteNumber>,
    detection_type_violation_breakdown: Option<Vec<DetectorViolationBreakdownEntry>>,
    violation_breakdown: Option<ViolationSeverityCounts>,
    extensions: Extensions<JsonValue>,
}
impl DashboardSessionsChartBucketBuilder {
    pub fn bucket_number(mut self, value: FiniteNumber) -> Self {
        self.bucket_number = Some(value);
        self
    }
    pub fn time(mut self, value: String) -> Self {
        self.time = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn violating(mut self, value: FiniteNumber) -> Self {
        self.violating = Some(value);
        self
    }
    pub fn detection_type_violation_breakdown(
        mut self,
        value: Vec<DetectorViolationBreakdownEntry>,
    ) -> Self {
        self.detection_type_violation_breakdown = Some(value);
        self
    }
    pub fn violation_breakdown(mut self, value: ViolationSeverityCounts) -> Self {
        self.violation_breakdown = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardSessionsChartBucket> {
        Ok(DashboardSessionsChartBucket {
            bucket_number: self
                .bucket_number
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            time: self
                .time
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violating: self
                .violating
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            detection_type_violation_breakdown: self
                .detection_type_violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_breakdown: self
                .violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardSessionsChartBucket> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardSessionsChartBucket::parse(value, mode)
    }
}
impl fmt::Debug for DashboardSessionsChartBucketBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionsChartBucketBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardSessionsChartBucket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionsChartBucket([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009017`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardSessionsOverview {
    #[serde(rename = "items")]
    pub items: Vec<DashboardSessionOverviewItem>,
    #[serde(rename = "pagination")]
    pub pagination: DashboardPagination,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardSessionsOverview {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["items", "pagination"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("items", &self.items)?;
        map.serialize_entry("pagination", &self.pagination)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardSessionsOverview {
    pub fn builder() -> DashboardSessionsOverviewBuilder {
        DashboardSessionsOverviewBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009017";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardSessionsOverviewBuilder {
    items: Option<Vec<DashboardSessionOverviewItem>>,
    pagination: Option<DashboardPagination>,
    extensions: Extensions<JsonValue>,
}
impl DashboardSessionsOverviewBuilder {
    pub fn items(mut self, value: Vec<DashboardSessionOverviewItem>) -> Self {
        self.items = Some(value);
        self
    }
    pub fn pagination(mut self, value: DashboardPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardSessionsOverview> {
        Ok(DashboardSessionsOverview {
            items: self
                .items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardSessionsOverview> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardSessionsOverview::parse(value, mode)
    }
}
impl fmt::Debug for DashboardSessionsOverviewBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionsOverviewBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardSessionsOverview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardSessionsOverview([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009224`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardTopApplicationViolations {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "policy_violations")]
    pub policy_violations: Vec<DashboardPolicyViolation>,
    #[serde(rename = "total_violations")]
    pub total_violations: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardTopApplicationViolations {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "name", "policy_violations", "total_violations"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("policy_violations", &self.policy_violations)?;
        map.serialize_entry("total_violations", &self.total_violations)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardTopApplicationViolations {
    pub fn builder() -> DashboardTopApplicationViolationsBuilder {
        DashboardTopApplicationViolationsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009224";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardTopApplicationViolationsBuilder {
    id: Option<String>,
    name: Option<String>,
    policy_violations: Option<Vec<DashboardPolicyViolation>>,
    total_violations: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DashboardTopApplicationViolationsBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn policy_violations(mut self, value: Vec<DashboardPolicyViolation>) -> Self {
        self.policy_violations = Some(value);
        self
    }
    pub fn total_violations(mut self, value: FiniteNumber) -> Self {
        self.total_violations = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardTopApplicationViolations> {
        Ok(DashboardTopApplicationViolations {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            policy_violations: self
                .policy_violations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_violations: self
                .total_violations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardTopApplicationViolations> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardTopApplicationViolations::parse(value, mode)
    }
}
impl fmt::Debug for DashboardTopApplicationViolationsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardTopApplicationViolationsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardTopApplicationViolations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardTopApplicationViolations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009230`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardTopApplicationsViolations {
    #[serde(rename = "applications")]
    pub applications: Vec<DashboardTopApplicationViolations>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardTopApplicationsViolations {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["applications"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("applications", &self.applications)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardTopApplicationsViolations {
    pub fn builder() -> DashboardTopApplicationsViolationsBuilder {
        DashboardTopApplicationsViolationsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009230";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardTopApplicationsViolationsBuilder {
    applications: Option<Vec<DashboardTopApplicationViolations>>,
    extensions: Extensions<JsonValue>,
}
impl DashboardTopApplicationsViolationsBuilder {
    pub fn applications(mut self, value: Vec<DashboardTopApplicationViolations>) -> Self {
        self.applications = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardTopApplicationsViolations> {
        Ok(DashboardTopApplicationsViolations {
            applications: self
                .applications
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardTopApplicationsViolations> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardTopApplicationsViolations::parse(value, mode)
    }
}
impl fmt::Debug for DashboardTopApplicationsViolationsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardTopApplicationsViolationsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardTopApplicationsViolations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardTopApplicationsViolations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009077`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardTransactionAttributes {
    #[serde(rename = "environment", default)]
    pub environment: Patch<String>,
    #[serde(rename = "model_name", default)]
    pub model_name: Patch<String>,
    #[serde(rename = "profile", default)]
    pub profile: Patch<String>,
    #[serde(rename = "text_records", default)]
    pub text_records: Optional<FiniteNumber>,
    #[serde(rename = "user_id", default)]
    pub user_id: Patch<String>,
    #[serde(rename = "user_ip", default)]
    pub user_ip: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardTransactionAttributes {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "environment",
            "model_name",
            "profile",
            "text_records",
            "user_id",
            "user_ip",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.environment.is_unset() {
            map.serialize_entry("environment", &self.environment)?;
        }
        if !self.model_name.is_unset() {
            map.serialize_entry("model_name", &self.model_name)?;
        }
        if !self.profile.is_unset() {
            map.serialize_entry("profile", &self.profile)?;
        }
        if !self.text_records.is_unset() {
            map.serialize_entry("text_records", &self.text_records)?;
        }
        if !self.user_id.is_unset() {
            map.serialize_entry("user_id", &self.user_id)?;
        }
        if !self.user_ip.is_unset() {
            map.serialize_entry("user_ip", &self.user_ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardTransactionAttributes {
    pub fn builder() -> DashboardTransactionAttributesBuilder {
        DashboardTransactionAttributesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009077";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardTransactionAttributesBuilder {
    environment: Patch<String>,
    model_name: Patch<String>,
    profile: Patch<String>,
    text_records: Optional<FiniteNumber>,
    user_id: Patch<String>,
    user_ip: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DashboardTransactionAttributesBuilder {
    pub fn environment(mut self, value: Patch<String>) -> Self {
        self.environment = value;
        self
    }
    pub fn model_name(mut self, value: Patch<String>) -> Self {
        self.model_name = value;
        self
    }
    pub fn profile(mut self, value: Patch<String>) -> Self {
        self.profile = value;
        self
    }
    pub fn text_records(mut self, value: Optional<FiniteNumber>) -> Self {
        self.text_records = value;
        self
    }
    pub fn user_id(mut self, value: Patch<String>) -> Self {
        self.user_id = value;
        self
    }
    pub fn user_ip(mut self, value: Patch<String>) -> Self {
        self.user_ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardTransactionAttributes> {
        Ok(DashboardTransactionAttributes {
            environment: self.environment,
            model_name: self.model_name,
            profile: self.profile,
            text_records: self.text_records,
            user_id: self.user_id,
            user_ip: self.user_ip,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardTransactionAttributes> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardTransactionAttributes::parse(value, mode)
    }
}
impl fmt::Debug for DashboardTransactionAttributesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardTransactionAttributesBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardTransactionAttributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardTransactionAttributes([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009233`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardViolationsTrendBucket {
    #[serde(rename = "bucket_number")]
    pub bucket_number: FiniteNumber,
    #[serde(rename = "date")]
    pub date: String,
    #[serde(rename = "violation_breakdown")]
    pub violation_breakdown: ViolationSeverityCounts,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardViolationsTrendBucket {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bucket_number", "date", "violation_breakdown"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("bucket_number", &self.bucket_number)?;
        map.serialize_entry("date", &self.date)?;
        map.serialize_entry("violation_breakdown", &self.violation_breakdown)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardViolationsTrendBucket {
    pub fn builder() -> DashboardViolationsTrendBucketBuilder {
        DashboardViolationsTrendBucketBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009233";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardViolationsTrendBucketBuilder {
    bucket_number: Option<FiniteNumber>,
    date: Option<String>,
    violation_breakdown: Option<ViolationSeverityCounts>,
    extensions: Extensions<JsonValue>,
}
impl DashboardViolationsTrendBucketBuilder {
    pub fn bucket_number(mut self, value: FiniteNumber) -> Self {
        self.bucket_number = Some(value);
        self
    }
    pub fn date(mut self, value: String) -> Self {
        self.date = Some(value);
        self
    }
    pub fn violation_breakdown(mut self, value: ViolationSeverityCounts) -> Self {
        self.violation_breakdown = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardViolationsTrendBucket> {
        Ok(DashboardViolationsTrendBucket {
            bucket_number: self
                .bucket_number
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            date: self
                .date
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            violation_breakdown: self
                .violation_breakdown
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardViolationsTrendBucket> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardViolationsTrendBucket::parse(value, mode)
    }
}
impl fmt::Debug for DashboardViolationsTrendBucketBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardViolationsTrendBucketBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardViolationsTrendBucket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardViolationsTrendBucket([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009464`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataLeakDetectionMember {
    #[serde(rename = "text")]
    pub text: String,
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "version", default)]
    pub version: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataLeakDetectionMember {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["text", "id", "version"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("text", &self.text)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataLeakDetectionMember {
    pub fn builder() -> DataLeakDetectionMemberBuilder {
        DataLeakDetectionMemberBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009464";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataLeakDetectionMemberBuilder {
    text: Option<String>,
    id: Optional<String>,
    version: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DataLeakDetectionMemberBuilder {
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn version(mut self, value: Optional<String>) -> Self {
        self.version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataLeakDetectionMember> {
        Ok(DataLeakDetectionMember {
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self.id,
            version: self.version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataLeakDetectionMember> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataLeakDetectionMember::parse(value, mode)
    }
}
impl fmt::Debug for DataLeakDetectionMemberBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataLeakDetectionMemberBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataLeakDetectionMember {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataLeakDetectionMember([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009489`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataProtection {
    #[serde(rename = "data-leak-detection", default)]
    pub data_leak_detection: Optional<DataProtectionDataLeakDetection>,
    #[serde(rename = "database-security", default)]
    pub database_security: Patch<Vec<DatabaseSecurityItem>>,
    #[serde(rename = "source-code-detection", default)]
    pub source_code_detection: Optional<SourceCodeDetection>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataProtection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "data-leak-detection",
            "database-security",
            "source-code-detection",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.data_leak_detection.is_unset() {
            map.serialize_entry("data-leak-detection", &self.data_leak_detection)?;
        }
        if !self.database_security.is_unset() {
            map.serialize_entry("database-security", &self.database_security)?;
        }
        if !self.source_code_detection.is_unset() {
            map.serialize_entry("source-code-detection", &self.source_code_detection)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataProtection {
    pub fn builder() -> DataProtectionBuilder {
        DataProtectionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009489";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataProtectionBuilder {
    data_leak_detection: Optional<DataProtectionDataLeakDetection>,
    database_security: Patch<Vec<DatabaseSecurityItem>>,
    source_code_detection: Optional<SourceCodeDetection>,
    extensions: Extensions<JsonValue>,
}
impl DataProtectionBuilder {
    pub fn data_leak_detection(mut self, value: Optional<DataProtectionDataLeakDetection>) -> Self {
        self.data_leak_detection = value;
        self
    }
    pub fn database_security(mut self, value: Patch<Vec<DatabaseSecurityItem>>) -> Self {
        self.database_security = value;
        self
    }
    pub fn source_code_detection(mut self, value: Optional<SourceCodeDetection>) -> Self {
        self.source_code_detection = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataProtection> {
        Ok(DataProtection {
            data_leak_detection: self.data_leak_detection,
            database_security: self.database_security,
            source_code_detection: self.source_code_detection,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DataProtection> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataProtection::parse(value, mode)
    }
}
impl fmt::Debug for DataProtectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProtectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataProtection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProtection([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009492`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DataProtectionDataLeakDetection {
    #[serde(rename = "member", default)]
    pub member: Patch<Vec<DataLeakDetectionMember>>,
    #[serde(rename = "action")]
    pub action: String,
    #[serde(rename = "mask-data-inline", default)]
    pub mask_data_inline: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DataProtectionDataLeakDetection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["member", "action", "mask-data-inline"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.member.is_unset() {
            map.serialize_entry("member", &self.member)?;
        }
        map.serialize_entry("action", &self.action)?;
        if !self.mask_data_inline.is_unset() {
            map.serialize_entry("mask-data-inline", &self.mask_data_inline)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DataProtectionDataLeakDetection {
    pub fn builder() -> DataProtectionDataLeakDetectionBuilder {
        DataProtectionDataLeakDetectionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009492";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DataProtectionDataLeakDetectionBuilder {
    member: Patch<Vec<DataLeakDetectionMember>>,
    action: Option<String>,
    mask_data_inline: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl DataProtectionDataLeakDetectionBuilder {
    pub fn member(mut self, value: Patch<Vec<DataLeakDetectionMember>>) -> Self {
        self.member = value;
        self
    }
    pub fn action(mut self, value: String) -> Self {
        self.action = Some(value);
        self
    }
    pub fn mask_data_inline(mut self, value: Optional<bool>) -> Self {
        self.mask_data_inline = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DataProtectionDataLeakDetection> {
        Ok(DataProtectionDataLeakDetection {
            member: self.member,
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            mask_data_inline: self.mask_data_inline,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DataProtectionDataLeakDetection> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DataProtectionDataLeakDetection::parse(value, mode)
    }
}
impl fmt::Debug for DataProtectionDataLeakDetectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProtectionDataLeakDetectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DataProtectionDataLeakDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DataProtectionDataLeakDetection([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009471`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DatabaseSecurityItem {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "action")]
    pub action: String,
    #[serde(rename = "severity", default)]
    pub severity: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DatabaseSecurityItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "action", "severity"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("action", &self.action)?;
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DatabaseSecurityItem {
    pub fn builder() -> DatabaseSecurityItemBuilder {
        DatabaseSecurityItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009471";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DatabaseSecurityItemBuilder {
    name: Option<String>,
    action: Option<String>,
    severity: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DatabaseSecurityItemBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn action(mut self, value: String) -> Self {
        self.action = Some(value);
        self
    }
    pub fn severity(mut self, value: Optional<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DatabaseSecurityItem> {
        Ok(DatabaseSecurityItem {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            severity: self.severity,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DatabaseSecurityItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DatabaseSecurityItem::parse(value, mode)
    }
}
impl fmt::Debug for DatabaseSecurityItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DatabaseSecurityItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for DatabaseSecurityItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DatabaseSecurityItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009664`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeleteProfileConflict {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "payload")]
    pub payload: Vec<DeleteProfileConflictPayloadItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeleteProfileConflict {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message", "payload"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("message", &self.message)?;
        map.serialize_entry("payload", &self.payload)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeleteProfileConflict {
    pub fn builder() -> DeleteProfileConflictBuilder {
        DeleteProfileConflictBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009664";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeleteProfileConflictBuilder {
    message: Option<String>,
    payload: Option<Vec<DeleteProfileConflictPayloadItem>>,
    extensions: Extensions<JsonValue>,
}
impl DeleteProfileConflictBuilder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn payload(mut self, value: Vec<DeleteProfileConflictPayloadItem>) -> Self {
        self.payload = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeleteProfileConflict> {
        Ok(DeleteProfileConflict {
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            payload: self
                .payload
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeleteProfileConflict> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeleteProfileConflict::parse(value, mode)
    }
}
impl fmt::Debug for DeleteProfileConflictBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteProfileConflictBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeleteProfileConflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteProfileConflict([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009668`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeleteProfileConflictPayloadItem {
    #[serde(rename = "policy_id")]
    pub policy_id: String,
    #[serde(rename = "policy_name")]
    pub policy_name: String,
    #[serde(rename = "priority")]
    pub priority: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeleteProfileConflictPayloadItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["policy_id", "policy_name", "priority"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("policy_id", &self.policy_id)?;
        map.serialize_entry("policy_name", &self.policy_name)?;
        map.serialize_entry("priority", &self.priority)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeleteProfileConflictPayloadItem {
    pub fn builder() -> DeleteProfileConflictPayloadItemBuilder {
        DeleteProfileConflictPayloadItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009668";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeleteProfileConflictPayloadItemBuilder {
    policy_id: Option<String>,
    policy_name: Option<String>,
    priority: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DeleteProfileConflictPayloadItemBuilder {
    pub fn policy_id(mut self, value: String) -> Self {
        self.policy_id = Some(value);
        self
    }
    pub fn policy_name(mut self, value: String) -> Self {
        self.policy_name = Some(value);
        self
    }
    pub fn priority(mut self, value: FiniteNumber) -> Self {
        self.priority = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeleteProfileConflictPayloadItem> {
        Ok(DeleteProfileConflictPayloadItem {
            policy_id: self
                .policy_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            policy_name: self
                .policy_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            priority: self
                .priority
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeleteProfileConflictPayloadItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeleteProfileConflictPayloadItem::parse(value, mode)
    }
}
impl fmt::Debug for DeleteProfileConflictPayloadItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteProfileConflictPayloadItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeleteProfileConflictPayloadItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteProfileConflictPayloadItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009657`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DeleteProfileResponse {
    Variant1(DeleteProfileResponseVariant1),
    Variant2(DeleteProfileResponseVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for DeleteProfileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteProfileResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009658`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeleteProfileResponseVariant1 {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeleteProfileResponseVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeleteProfileResponseVariant1 {
    pub fn builder() -> DeleteProfileResponseVariant1Builder {
        DeleteProfileResponseVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s009658";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeleteProfileResponseVariant1Builder {
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DeleteProfileResponseVariant1Builder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeleteProfileResponseVariant1> {
        Ok(DeleteProfileResponseVariant1 {
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeleteProfileResponseVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeleteProfileResponseVariant1::parse(value, mode)
    }
}
impl fmt::Debug for DeleteProfileResponseVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteProfileResponseVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for DeleteProfileResponseVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteProfileResponseVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009660`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeleteProfileResponseVariant2 {
    #[serde(rename = "message", default)]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeleteProfileResponseVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.message.is_unset() {
            map.serialize_entry("message", &self.message)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeleteProfileResponseVariant2 {
    pub fn builder() -> DeleteProfileResponseVariant2Builder {
        DeleteProfileResponseVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s009660";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeleteProfileResponseVariant2Builder {
    message: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DeleteProfileResponseVariant2Builder {
    pub fn message(mut self, value: Optional<String>) -> Self {
        self.message = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeleteProfileResponseVariant2> {
        Ok(DeleteProfileResponseVariant2 {
            message: self.message,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeleteProfileResponseVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeleteProfileResponseVariant2::parse(value, mode)
    }
}
impl fmt::Debug for DeleteProfileResponseVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteProfileResponseVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for DeleteProfileResponseVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteProfileResponseVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008919`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeleteTopicConflict {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "payload")]
    pub payload: Vec<DeleteTopicConflictPayloadItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeleteTopicConflict {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message", "payload"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("message", &self.message)?;
        map.serialize_entry("payload", &self.payload)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeleteTopicConflict {
    pub fn builder() -> DeleteTopicConflictBuilder {
        DeleteTopicConflictBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008919";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeleteTopicConflictBuilder {
    message: Option<String>,
    payload: Option<Vec<DeleteTopicConflictPayloadItem>>,
    extensions: Extensions<JsonValue>,
}
impl DeleteTopicConflictBuilder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn payload(mut self, value: Vec<DeleteTopicConflictPayloadItem>) -> Self {
        self.payload = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeleteTopicConflict> {
        Ok(DeleteTopicConflict {
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            payload: self
                .payload
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeleteTopicConflict> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeleteTopicConflict::parse(value, mode)
    }
}
impl fmt::Debug for DeleteTopicConflictBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteTopicConflictBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeleteTopicConflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteTopicConflict([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008923`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeleteTopicConflictPayloadItem {
    #[serde(rename = "profile_id")]
    pub profile_id: String,
    #[serde(rename = "profile_name")]
    pub profile_name: String,
    #[serde(rename = "revision")]
    pub revision: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeleteTopicConflictPayloadItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["profile_id", "profile_name", "revision"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("profile_id", &self.profile_id)?;
        map.serialize_entry("profile_name", &self.profile_name)?;
        map.serialize_entry("revision", &self.revision)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeleteTopicConflictPayloadItem {
    pub fn builder() -> DeleteTopicConflictPayloadItemBuilder {
        DeleteTopicConflictPayloadItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008923";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeleteTopicConflictPayloadItemBuilder {
    profile_id: Option<String>,
    profile_name: Option<String>,
    revision: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DeleteTopicConflictPayloadItemBuilder {
    pub fn profile_id(mut self, value: String) -> Self {
        self.profile_id = Some(value);
        self
    }
    pub fn profile_name(mut self, value: String) -> Self {
        self.profile_name = Some(value);
        self
    }
    pub fn revision(mut self, value: FiniteNumber) -> Self {
        self.revision = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeleteTopicConflictPayloadItem> {
        Ok(DeleteTopicConflictPayloadItem {
            profile_id: self
                .profile_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            profile_name: self
                .profile_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            revision: self
                .revision
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeleteTopicConflictPayloadItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeleteTopicConflictPayloadItem::parse(value, mode)
    }
}
impl fmt::Debug for DeleteTopicConflictPayloadItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteTopicConflictPayloadItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeleteTopicConflictPayloadItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteTopicConflictPayloadItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008912`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DeleteTopicResponse {
    Variant1(DeleteTopicResponseVariant1),
    Variant2(DeleteTopicResponseVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for DeleteTopicResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteTopicResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008913`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeleteTopicResponseVariant1 {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeleteTopicResponseVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeleteTopicResponseVariant1 {
    pub fn builder() -> DeleteTopicResponseVariant1Builder {
        DeleteTopicResponseVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s008913";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeleteTopicResponseVariant1Builder {
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DeleteTopicResponseVariant1Builder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeleteTopicResponseVariant1> {
        Ok(DeleteTopicResponseVariant1 {
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeleteTopicResponseVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeleteTopicResponseVariant1::parse(value, mode)
    }
}
impl fmt::Debug for DeleteTopicResponseVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteTopicResponseVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for DeleteTopicResponseVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteTopicResponseVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008915`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeleteTopicResponseVariant2 {
    #[serde(rename = "message", default)]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeleteTopicResponseVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.message.is_unset() {
            map.serialize_entry("message", &self.message)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeleteTopicResponseVariant2 {
    pub fn builder() -> DeleteTopicResponseVariant2Builder {
        DeleteTopicResponseVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s008915";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeleteTopicResponseVariant2Builder {
    message: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DeleteTopicResponseVariant2Builder {
    pub fn message(mut self, value: Optional<String>) -> Self {
        self.message = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeleteTopicResponseVariant2> {
        Ok(DeleteTopicResponseVariant2 {
            message: self.message,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeleteTopicResponseVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeleteTopicResponseVariant2::parse(value, mode)
    }
}
impl fmt::Debug for DeleteTopicResponseVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteTopicResponseVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for DeleteTopicResponseVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeleteTopicResponseVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009240`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeploymentProfileEntry {
    #[serde(rename = "dp_name")]
    pub dp_name: String,
    #[serde(rename = "auth_code")]
    pub auth_code: String,
    #[serde(rename = "tsg_id", default)]
    pub tsg_id: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "expiration_date", default)]
    pub expiration_date: Optional<String>,
    #[serde(rename = "ave_text_records", default)]
    pub ave_text_records: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeploymentProfileEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dp_name",
            "auth_code",
            "tsg_id",
            "status",
            "expiration_date",
            "ave_text_records",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("dp_name", &self.dp_name)?;
        map.serialize_entry("auth_code", &self.auth_code)?;
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.expiration_date.is_unset() {
            map.serialize_entry("expiration_date", &self.expiration_date)?;
        }
        if !self.ave_text_records.is_unset() {
            map.serialize_entry("ave_text_records", &self.ave_text_records)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeploymentProfileEntry {
    pub fn builder() -> DeploymentProfileEntryBuilder {
        DeploymentProfileEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009240";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeploymentProfileEntryBuilder {
    dp_name: Option<String>,
    auth_code: Option<String>,
    tsg_id: Optional<String>,
    status: Optional<String>,
    expiration_date: Optional<String>,
    ave_text_records: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DeploymentProfileEntryBuilder {
    pub fn dp_name(mut self, value: String) -> Self {
        self.dp_name = Some(value);
        self
    }
    pub fn auth_code(mut self, value: String) -> Self {
        self.auth_code = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: Optional<String>) -> Self {
        self.tsg_id = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn expiration_date(mut self, value: Optional<String>) -> Self {
        self.expiration_date = value;
        self
    }
    pub fn ave_text_records(mut self, value: Optional<FiniteNumber>) -> Self {
        self.ave_text_records = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeploymentProfileEntry> {
        Ok(DeploymentProfileEntry {
            dp_name: self
                .dp_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            auth_code: self
                .auth_code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self.tsg_id,
            status: self.status,
            expiration_date: self.expiration_date,
            ave_text_records: self.ave_text_records,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeploymentProfileEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeploymentProfileEntry::parse(value, mode)
    }
}
impl fmt::Debug for DeploymentProfileEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeploymentProfileEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeploymentProfileEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeploymentProfileEntry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009252`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeploymentProfilesResponse {
    #[serde(rename = "deployment_profiles")]
    pub deployment_profiles: Vec<DeploymentProfileEntry>,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeploymentProfilesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["deployment_profiles", "status"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("deployment_profiles", &self.deployment_profiles)?;
        map.serialize_entry("status", &self.status)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeploymentProfilesResponse {
    pub fn builder() -> DeploymentProfilesResponseBuilder {
        DeploymentProfilesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009252";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeploymentProfilesResponseBuilder {
    deployment_profiles: Option<Vec<DeploymentProfileEntry>>,
    status: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DeploymentProfilesResponseBuilder {
    pub fn deployment_profiles(mut self, value: Vec<DeploymentProfileEntry>) -> Self {
        self.deployment_profiles = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeploymentProfilesResponse> {
        Ok(DeploymentProfilesResponse {
            deployment_profiles: self
                .deployment_profiles
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeploymentProfilesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeploymentProfilesResponse::parse(value, mode)
    }
}
impl fmt::Debug for DeploymentProfilesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeploymentProfilesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeploymentProfilesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeploymentProfilesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008989`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DetectorViolationBreakdownEntry {
    #[serde(rename = "detection_type", default)]
    pub detection_type: Optional<String>,
    #[serde(rename = "violation_breakdown", default)]
    pub violation_breakdown: Optional<ViolationSeverityCounts>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DetectorViolationBreakdownEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["detection_type", "violation_breakdown"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.detection_type.is_unset() {
            map.serialize_entry("detection_type", &self.detection_type)?;
        }
        if !self.violation_breakdown.is_unset() {
            map.serialize_entry("violation_breakdown", &self.violation_breakdown)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DetectorViolationBreakdownEntry {
    pub fn builder() -> DetectorViolationBreakdownEntryBuilder {
        DetectorViolationBreakdownEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008989";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DetectorViolationBreakdownEntryBuilder {
    detection_type: Optional<String>,
    violation_breakdown: Optional<ViolationSeverityCounts>,
    extensions: Extensions<JsonValue>,
}
impl DetectorViolationBreakdownEntryBuilder {
    pub fn detection_type(mut self, value: Optional<String>) -> Self {
        self.detection_type = value;
        self
    }
    pub fn violation_breakdown(mut self, value: Optional<ViolationSeverityCounts>) -> Self {
        self.violation_breakdown = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DetectorViolationBreakdownEntry> {
        Ok(DetectorViolationBreakdownEntry {
            detection_type: self.detection_type,
            violation_breakdown: self.violation_breakdown,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DetectorViolationBreakdownEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DetectorViolationBreakdownEntry::parse(value, mode)
    }
}
impl fmt::Debug for DetectorViolationBreakdownEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DetectorViolationBreakdownEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for DetectorViolationBreakdownEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DetectorViolationBreakdownEntry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009256`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DlpDataProfile {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "version", default)]
    pub version: Optional<String>,
    #[serde(rename = "rule1", default)]
    pub rule1: Optional<DlpDataProfileRule1>,
    #[serde(rename = "rule2", default)]
    pub rule2: Optional<DlpDataProfileRule2>,
    #[serde(rename = "log-severity", default)]
    pub log_severity: Optional<String>,
    #[serde(rename = "non-file-based", default)]
    pub non_file_based: Optional<String>,
    #[serde(rename = "file-based", default)]
    pub file_based: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DlpDataProfile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "uuid",
            "id",
            "version",
            "rule1",
            "rule2",
            "log-severity",
            "non-file-based",
            "file-based",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("uuid", &self.uuid)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.rule1.is_unset() {
            map.serialize_entry("rule1", &self.rule1)?;
        }
        if !self.rule2.is_unset() {
            map.serialize_entry("rule2", &self.rule2)?;
        }
        if !self.log_severity.is_unset() {
            map.serialize_entry("log-severity", &self.log_severity)?;
        }
        if !self.non_file_based.is_unset() {
            map.serialize_entry("non-file-based", &self.non_file_based)?;
        }
        if !self.file_based.is_unset() {
            map.serialize_entry("file-based", &self.file_based)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DlpDataProfile {
    pub fn builder() -> DlpDataProfileBuilder {
        DlpDataProfileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009256";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DlpDataProfileBuilder {
    name: Option<String>,
    uuid: Option<String>,
    id: Optional<String>,
    version: Optional<String>,
    rule1: Optional<DlpDataProfileRule1>,
    rule2: Optional<DlpDataProfileRule2>,
    log_severity: Optional<String>,
    non_file_based: Optional<String>,
    file_based: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DlpDataProfileBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn version(mut self, value: Optional<String>) -> Self {
        self.version = value;
        self
    }
    pub fn rule1(mut self, value: Optional<DlpDataProfileRule1>) -> Self {
        self.rule1 = value;
        self
    }
    pub fn rule2(mut self, value: Optional<DlpDataProfileRule2>) -> Self {
        self.rule2 = value;
        self
    }
    pub fn log_severity(mut self, value: Optional<String>) -> Self {
        self.log_severity = value;
        self
    }
    pub fn non_file_based(mut self, value: Optional<String>) -> Self {
        self.non_file_based = value;
        self
    }
    pub fn file_based(mut self, value: Optional<String>) -> Self {
        self.file_based = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DlpDataProfile> {
        Ok(DlpDataProfile {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self.id,
            version: self.version,
            rule1: self.rule1,
            rule2: self.rule2,
            log_severity: self.log_severity,
            non_file_based: self.non_file_based,
            file_based: self.file_based,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DlpDataProfile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DlpDataProfile::parse(value, mode)
    }
}
impl fmt::Debug for DlpDataProfileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpDataProfileBuilder([REDACTED])")
    }
}
impl fmt::Debug for DlpDataProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpDataProfile([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009570`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DlpDataProfilePolicy {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "version", default)]
    pub version: Optional<String>,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "rule1", default)]
    pub rule1: Optional<DlpRule>,
    #[serde(rename = "rule2", default)]
    pub rule2: Optional<DlpRule>,
    #[serde(rename = "log-severity", default)]
    pub log_severity: Optional<String>,
    #[serde(rename = "non-file-based", default)]
    pub non_file_based: Optional<String>,
    #[serde(rename = "file-based", default)]
    pub file_based: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DlpDataProfilePolicy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "uuid",
            "id",
            "version",
            "description",
            "rule1",
            "rule2",
            "log-severity",
            "non-file-based",
            "file-based",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("uuid", &self.uuid)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.rule1.is_unset() {
            map.serialize_entry("rule1", &self.rule1)?;
        }
        if !self.rule2.is_unset() {
            map.serialize_entry("rule2", &self.rule2)?;
        }
        if !self.log_severity.is_unset() {
            map.serialize_entry("log-severity", &self.log_severity)?;
        }
        if !self.non_file_based.is_unset() {
            map.serialize_entry("non-file-based", &self.non_file_based)?;
        }
        if !self.file_based.is_unset() {
            map.serialize_entry("file-based", &self.file_based)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DlpDataProfilePolicy {
    pub fn builder() -> DlpDataProfilePolicyBuilder {
        DlpDataProfilePolicyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009570";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DlpDataProfilePolicyBuilder {
    name: Option<String>,
    uuid: Option<String>,
    id: Optional<String>,
    version: Optional<String>,
    description: Optional<String>,
    rule1: Optional<DlpRule>,
    rule2: Optional<DlpRule>,
    log_severity: Optional<String>,
    non_file_based: Optional<String>,
    file_based: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DlpDataProfilePolicyBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn version(mut self, value: Optional<String>) -> Self {
        self.version = value;
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn rule1(mut self, value: Optional<DlpRule>) -> Self {
        self.rule1 = value;
        self
    }
    pub fn rule2(mut self, value: Optional<DlpRule>) -> Self {
        self.rule2 = value;
        self
    }
    pub fn log_severity(mut self, value: Optional<String>) -> Self {
        self.log_severity = value;
        self
    }
    pub fn non_file_based(mut self, value: Optional<String>) -> Self {
        self.non_file_based = value;
        self
    }
    pub fn file_based(mut self, value: Optional<String>) -> Self {
        self.file_based = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DlpDataProfilePolicy> {
        Ok(DlpDataProfilePolicy {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self.id,
            version: self.version,
            description: self.description,
            rule1: self.rule1,
            rule2: self.rule2,
            log_severity: self.log_severity,
            non_file_based: self.non_file_based,
            file_based: self.file_based,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DlpDataProfilePolicy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DlpDataProfilePolicy::parse(value, mode)
    }
}
impl fmt::Debug for DlpDataProfilePolicyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpDataProfilePolicyBuilder([REDACTED])")
    }
}
impl fmt::Debug for DlpDataProfilePolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpDataProfilePolicy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009265`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DlpDataProfileRule1 {
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DlpDataProfileRule1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DlpDataProfileRule1 {
    pub fn builder() -> DlpDataProfileRule1Builder {
        DlpDataProfileRule1Builder::default()
    }
    pub const SCHEMA: &'static str = "s009265";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DlpDataProfileRule1Builder {
    action: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DlpDataProfileRule1Builder {
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DlpDataProfileRule1> {
        Ok(DlpDataProfileRule1 {
            action: self.action,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DlpDataProfileRule1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DlpDataProfileRule1::parse(value, mode)
    }
}
impl fmt::Debug for DlpDataProfileRule1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpDataProfileRule1Builder([REDACTED])")
    }
}
impl fmt::Debug for DlpDataProfileRule1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpDataProfileRule1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009270`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DlpDataProfileRule2 {
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DlpDataProfileRule2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DlpDataProfileRule2 {
    pub fn builder() -> DlpDataProfileRule2Builder {
        DlpDataProfileRule2Builder::default()
    }
    pub const SCHEMA: &'static str = "s009270";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DlpDataProfileRule2Builder {
    action: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DlpDataProfileRule2Builder {
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DlpDataProfileRule2> {
        Ok(DlpDataProfileRule2 {
            action: self.action,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DlpDataProfileRule2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DlpDataProfileRule2::parse(value, mode)
    }
}
impl fmt::Debug for DlpDataProfileRule2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpDataProfileRule2Builder([REDACTED])")
    }
}
impl fmt::Debug for DlpDataProfileRule2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpDataProfileRule2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009280`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DlpProfileListResponse {
    #[serde(rename = "dlp_profiles", default)]
    pub dlp_profiles: Optional<Vec<DlpDataProfile>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DlpProfileListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dlp_profiles"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.dlp_profiles.is_unset() {
            map.serialize_entry("dlp_profiles", &self.dlp_profiles)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DlpProfileListResponse {
    pub fn builder() -> DlpProfileListResponseBuilder {
        DlpProfileListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009280";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DlpProfileListResponseBuilder {
    dlp_profiles: Optional<Vec<DlpDataProfile>>,
    extensions: Extensions<JsonValue>,
}
impl DlpProfileListResponseBuilder {
    pub fn dlp_profiles(mut self, value: Optional<Vec<DlpDataProfile>>) -> Self {
        self.dlp_profiles = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DlpProfileListResponse> {
        Ok(DlpProfileListResponse {
            dlp_profiles: self.dlp_profiles,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DlpProfileListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DlpProfileListResponse::parse(value, mode)
    }
}
impl fmt::Debug for DlpProfileListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpProfileListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DlpProfileListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpProfileListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009566`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DlpRule {
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DlpRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DlpRule {
    pub fn builder() -> DlpRuleBuilder {
        DlpRuleBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009566";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DlpRuleBuilder {
    action: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DlpRuleBuilder {
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DlpRule> {
        Ok(DlpRule {
            action: self.action,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DlpRule> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DlpRule::parse(value, mode)
    }
}
impl fmt::Debug for DlpRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for DlpRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DlpRule([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009510`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MaliciousCodeProtection {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "action")]
    pub action: String,
    #[serde(rename = "severity", default)]
    pub severity: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MaliciousCodeProtection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "action", "severity"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("action", &self.action)?;
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MaliciousCodeProtection {
    pub fn builder() -> MaliciousCodeProtectionBuilder {
        MaliciousCodeProtectionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009510";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MaliciousCodeProtectionBuilder {
    name: Option<String>,
    action: Option<String>,
    severity: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl MaliciousCodeProtectionBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn action(mut self, value: String) -> Self {
        self.action = Some(value);
        self
    }
    pub fn severity(mut self, value: Optional<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MaliciousCodeProtection> {
        Ok(MaliciousCodeProtection {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            severity: self.severity,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MaliciousCodeProtection> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MaliciousCodeProtection::parse(value, mode)
    }
}
impl fmt::Debug for MaliciousCodeProtectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MaliciousCodeProtectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for MaliciousCodeProtection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MaliciousCodeProtection([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009588`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ModelConfiguration {
    pub mask_data_in_storage: Optional<bool>,
    pub latency: Optional<PolicyLatency>,
    pub data_protection: Optional<DataProtection>,
    pub app_protection: Optional<PolicyAppProtection>,
    pub model_protection: Optional<Vec<ModelProtectionItem>>,
    pub agent_protection: Optional<Vec<AgentProtectionItem>>,
    pub enable_full_conversation_inspection: Optional<bool>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for ModelConfiguration {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut enable_full_conversation_inspection: Optional<bool> = Default::default();
        if let Some(value) = raw.remove("enable-full-conversation-inspection") {
            match crate::json_decode::from_value::<Optional<bool>>(value.clone()) {
                Ok(value) => enable_full_conversation_inspection = value,
                Err(_) => {
                    raw.insert("enable-full-conversation-inspection".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "mask-data-in-storage", default)]
            mask_data_in_storage: Optional<bool>,
            #[serde(rename = "latency", default)]
            latency: Optional<PolicyLatency>,
            #[serde(rename = "data-protection", default)]
            data_protection: Optional<DataProtection>,
            #[serde(rename = "app-protection", default)]
            app_protection: Optional<PolicyAppProtection>,
            #[serde(rename = "model-protection", default)]
            model_protection: Optional<Vec<ModelProtectionItem>>,
            #[serde(rename = "agent-protection", default)]
            agent_protection: Optional<Vec<AgentProtectionItem>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            mask_data_in_storage: baseline.mask_data_in_storage,
            latency: baseline.latency,
            data_protection: baseline.data_protection,
            app_protection: baseline.app_protection,
            model_protection: baseline.model_protection,
            agent_protection: baseline.agent_protection,
            enable_full_conversation_inspection,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for ModelConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "mask-data-in-storage",
            "latency",
            "data-protection",
            "app-protection",
            "model-protection",
            "agent-protection",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.mask_data_in_storage.is_unset() {
            map.serialize_entry("mask-data-in-storage", &self.mask_data_in_storage)?;
        }
        if !self.latency.is_unset() {
            map.serialize_entry("latency", &self.latency)?;
        }
        if !self.data_protection.is_unset() {
            map.serialize_entry("data-protection", &self.data_protection)?;
        }
        if !self.app_protection.is_unset() {
            map.serialize_entry("app-protection", &self.app_protection)?;
        }
        if !self.model_protection.is_unset() {
            map.serialize_entry("model-protection", &self.model_protection)?;
        }
        if !self.agent_protection.is_unset() {
            map.serialize_entry("agent-protection", &self.agent_protection)?;
        }
        if !self.enable_full_conversation_inspection.is_unset() {
            map.serialize_entry(
                "enable-full-conversation-inspection",
                &self.enable_full_conversation_inspection,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "enable-full-conversation-inspection"
                && !self.enable_full_conversation_inspection.is_unset()
            {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelConfiguration {
    pub fn builder() -> ModelConfigurationBuilder {
        ModelConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009588";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelConfigurationBuilder {
    mask_data_in_storage: Optional<bool>,
    latency: Optional<PolicyLatency>,
    data_protection: Optional<DataProtection>,
    app_protection: Optional<PolicyAppProtection>,
    model_protection: Optional<Vec<ModelProtectionItem>>,
    agent_protection: Optional<Vec<AgentProtectionItem>>,
    enable_full_conversation_inspection: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl ModelConfigurationBuilder {
    pub fn mask_data_in_storage(mut self, value: Optional<bool>) -> Self {
        self.mask_data_in_storage = value;
        self
    }
    pub fn latency(mut self, value: Optional<PolicyLatency>) -> Self {
        self.latency = value;
        self
    }
    pub fn data_protection(mut self, value: Optional<DataProtection>) -> Self {
        self.data_protection = value;
        self
    }
    pub fn app_protection(mut self, value: Optional<PolicyAppProtection>) -> Self {
        self.app_protection = value;
        self
    }
    pub fn model_protection(mut self, value: Optional<Vec<ModelProtectionItem>>) -> Self {
        self.model_protection = value;
        self
    }
    pub fn agent_protection(mut self, value: Optional<Vec<AgentProtectionItem>>) -> Self {
        self.agent_protection = value;
        self
    }
    pub fn enable_full_conversation_inspection(mut self, value: Optional<bool>) -> Self {
        self.enable_full_conversation_inspection = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelConfiguration> {
        Ok(ModelConfiguration {
            mask_data_in_storage: self.mask_data_in_storage,
            latency: self.latency,
            data_protection: self.data_protection,
            app_protection: self.app_protection,
            model_protection: self.model_protection,
            agent_protection: self.agent_protection,
            enable_full_conversation_inspection: self.enable_full_conversation_inspection,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for ModelConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009544`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ModelProtectionItem {
    #[serde(rename = "severity", default)]
    pub severity: Optional<String>,
    #[serde(rename = "severity-by-confidence", default)]
    pub severity_by_confidence: Optional<SeverityByConfidence>,
    #[serde(rename = "toxic-category-list", default)]
    pub toxic_category_list: Optional<Vec<ToxicCategory>>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(rename = "topic-list", default)]
    pub topic_list: Optional<Vec<TopicArray>>,
    #[serde(rename = "options", default)]
    pub options: Optional<Vec<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ModelProtectionItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "severity",
            "severity-by-confidence",
            "toxic-category-list",
            "name",
            "action",
            "topic-list",
            "options",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.severity_by_confidence.is_unset() {
            map.serialize_entry("severity-by-confidence", &self.severity_by_confidence)?;
        }
        if !self.toxic_category_list.is_unset() {
            map.serialize_entry("toxic-category-list", &self.toxic_category_list)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.topic_list.is_unset() {
            map.serialize_entry("topic-list", &self.topic_list)?;
        }
        if !self.options.is_unset() {
            map.serialize_entry("options", &self.options)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ModelProtectionItem {
    pub fn builder() -> ModelProtectionItemBuilder {
        ModelProtectionItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009544";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ModelProtectionItemBuilder {
    severity: Optional<String>,
    severity_by_confidence: Optional<SeverityByConfidence>,
    toxic_category_list: Optional<Vec<ToxicCategory>>,
    name: Optional<String>,
    action: Optional<String>,
    topic_list: Optional<Vec<TopicArray>>,
    options: Optional<Vec<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl ModelProtectionItemBuilder {
    pub fn severity(mut self, value: Optional<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn severity_by_confidence(mut self, value: Optional<SeverityByConfidence>) -> Self {
        self.severity_by_confidence = value;
        self
    }
    pub fn toxic_category_list(mut self, value: Optional<Vec<ToxicCategory>>) -> Self {
        self.toxic_category_list = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn topic_list(mut self, value: Optional<Vec<TopicArray>>) -> Self {
        self.topic_list = value;
        self
    }
    pub fn options(mut self, value: Optional<Vec<JsonValue>>) -> Self {
        self.options = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ModelProtectionItem> {
        Ok(ModelProtectionItem {
            severity: self.severity,
            severity_by_confidence: self.severity_by_confidence,
            toxic_category_list: self.toxic_category_list,
            name: self.name,
            action: self.action,
            topic_list: self.topic_list,
            options: self.options,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ModelProtectionItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ModelProtectionItem::parse(value, mode)
    }
}
impl fmt::Debug for ModelProtectionItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelProtectionItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for ModelProtectionItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ModelProtectionItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009288`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Oauth2Token {
    #[serde(rename = "token_type", default)]
    pub token_type: Optional<String>,
    #[serde(rename = "issued_at", default)]
    pub issued_at: Optional<String>,
    #[serde(rename = "client_id", default)]
    pub client_id: Optional<String>,
    #[serde(rename = "access_token")]
    pub access_token: String,
    #[serde(rename = "expires_in", default)]
    pub expires_in: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Oauth2Token {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "token_type",
            "issued_at",
            "client_id",
            "access_token",
            "expires_in",
            "status",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.token_type.is_unset() {
            map.serialize_entry("token_type", &self.token_type)?;
        }
        if !self.issued_at.is_unset() {
            map.serialize_entry("issued_at", &self.issued_at)?;
        }
        if !self.client_id.is_unset() {
            map.serialize_entry("client_id", &self.client_id)?;
        }
        map.serialize_entry("access_token", &self.access_token)?;
        if !self.expires_in.is_unset() {
            map.serialize_entry("expires_in", &self.expires_in)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Oauth2Token {
    pub fn builder() -> Oauth2TokenBuilder {
        Oauth2TokenBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009288";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct Oauth2TokenBuilder {
    token_type: Optional<String>,
    issued_at: Optional<String>,
    client_id: Optional<String>,
    access_token: Option<String>,
    expires_in: Optional<String>,
    status: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl Oauth2TokenBuilder {
    pub fn token_type(mut self, value: Optional<String>) -> Self {
        self.token_type = value;
        self
    }
    pub fn issued_at(mut self, value: Optional<String>) -> Self {
        self.issued_at = value;
        self
    }
    pub fn client_id(mut self, value: Optional<String>) -> Self {
        self.client_id = value;
        self
    }
    pub fn access_token(mut self, value: String) -> Self {
        self.access_token = Some(value);
        self
    }
    pub fn expires_in(mut self, value: Optional<String>) -> Self {
        self.expires_in = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Oauth2Token> {
        Ok(Oauth2Token {
            token_type: self.token_type,
            issued_at: self.issued_at,
            client_id: self.client_id,
            access_token: self
                .access_token
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            expires_in: self.expires_in,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Oauth2Token> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Oauth2Token::parse(value, mode)
    }
}
impl fmt::Debug for Oauth2TokenBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Oauth2TokenBuilder([REDACTED])")
    }
}
impl fmt::Debug for Oauth2Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Oauth2Token([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009445`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PaginatedScanResults {
    #[serde(rename = "scan_result_for_dashboard", default)]
    pub scan_result_for_dashboard: Optional<ScanResultForDashboard>,
    #[serde(rename = "total_pages", default)]
    pub total_pages: Optional<FiniteNumber>,
    #[serde(rename = "page_number", default)]
    pub page_number: Optional<FiniteNumber>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "page_token", default)]
    pub page_token: Optional<String>,
    #[serde(rename = "revision", default)]
    pub revision: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PaginatedScanResults {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "scan_result_for_dashboard",
            "total_pages",
            "page_number",
            "page_size",
            "page_token",
            "revision",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.scan_result_for_dashboard.is_unset() {
            map.serialize_entry("scan_result_for_dashboard", &self.scan_result_for_dashboard)?;
        }
        if !self.total_pages.is_unset() {
            map.serialize_entry("total_pages", &self.total_pages)?;
        }
        if !self.page_number.is_unset() {
            map.serialize_entry("page_number", &self.page_number)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.page_token.is_unset() {
            map.serialize_entry("page_token", &self.page_token)?;
        }
        if !self.revision.is_unset() {
            map.serialize_entry("revision", &self.revision)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PaginatedScanResults {
    pub fn builder() -> PaginatedScanResultsBuilder {
        PaginatedScanResultsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009445";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PaginatedScanResultsBuilder {
    scan_result_for_dashboard: Optional<ScanResultForDashboard>,
    total_pages: Optional<FiniteNumber>,
    page_number: Optional<FiniteNumber>,
    page_size: Optional<FiniteNumber>,
    page_token: Optional<String>,
    revision: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PaginatedScanResultsBuilder {
    pub fn scan_result_for_dashboard(mut self, value: Optional<ScanResultForDashboard>) -> Self {
        self.scan_result_for_dashboard = value;
        self
    }
    pub fn total_pages(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn page_number(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_number = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn page_token(mut self, value: Optional<String>) -> Self {
        self.page_token = value;
        self
    }
    pub fn revision(mut self, value: Optional<FiniteNumber>) -> Self {
        self.revision = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PaginatedScanResults> {
        Ok(PaginatedScanResults {
            scan_result_for_dashboard: self.scan_result_for_dashboard,
            total_pages: self.total_pages,
            page_number: self.page_number,
            page_size: self.page_size,
            page_token: self.page_token,
            revision: self.revision,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PaginatedScanResults> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PaginatedScanResults::parse(value, mode)
    }
}
impl fmt::Debug for PaginatedScanResultsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PaginatedScanResultsBuilder([REDACTED])")
    }
}
impl fmt::Debug for PaginatedScanResults {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PaginatedScanResults([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009606`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Policy {
    #[serde(rename = "ai-security-profiles", default)]
    pub ai_security_profiles: Optional<Vec<AiSecurityProfile>>,
    #[serde(rename = "dlp-data-profiles", default)]
    pub dlp_data_profiles: Optional<Vec<DlpDataProfilePolicy>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Policy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ai-security-profiles", "dlp-data-profiles"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.ai_security_profiles.is_unset() {
            map.serialize_entry("ai-security-profiles", &self.ai_security_profiles)?;
        }
        if !self.dlp_data_profiles.is_unset() {
            map.serialize_entry("dlp-data-profiles", &self.dlp_data_profiles)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Policy {
    pub fn builder() -> PolicyBuilder {
        PolicyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009606";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PolicyBuilder {
    ai_security_profiles: Optional<Vec<AiSecurityProfile>>,
    dlp_data_profiles: Optional<Vec<DlpDataProfilePolicy>>,
    extensions: Extensions<JsonValue>,
}
impl PolicyBuilder {
    pub fn ai_security_profiles(mut self, value: Optional<Vec<AiSecurityProfile>>) -> Self {
        self.ai_security_profiles = value;
        self
    }
    pub fn dlp_data_profiles(mut self, value: Optional<Vec<DlpDataProfilePolicy>>) -> Self {
        self.dlp_data_profiles = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Policy> {
        Ok(Policy {
            ai_security_profiles: self.ai_security_profiles,
            dlp_data_profiles: self.dlp_data_profiles,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Policy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Policy::parse(value, mode)
    }
}
impl fmt::Debug for PolicyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyBuilder([REDACTED])")
    }
}
impl fmt::Debug for Policy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Policy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009516`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PolicyAppProtection {
    #[serde(rename = "alert-url-category", default)]
    pub alert_url_category: Optional<UrlCategory>,
    #[serde(rename = "block-url-category", default)]
    pub block_url_category: Optional<UrlCategory>,
    #[serde(rename = "allow-url-category", default)]
    pub allow_url_category: Optional<UrlCategory>,
    #[serde(rename = "default-url-category", default)]
    pub default_url_category: Optional<UrlCategory>,
    #[serde(rename = "url-detected-action", default)]
    pub url_detected_action: Optional<String>,
    #[serde(rename = "url-detected-severity", default)]
    pub url_detected_severity: Optional<String>,
    #[serde(rename = "malicious-code-protection", default)]
    pub malicious_code_protection: Optional<MaliciousCodeProtection>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PolicyAppProtection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "alert-url-category",
            "block-url-category",
            "allow-url-category",
            "default-url-category",
            "url-detected-action",
            "url-detected-severity",
            "malicious-code-protection",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.alert_url_category.is_unset() {
            map.serialize_entry("alert-url-category", &self.alert_url_category)?;
        }
        if !self.block_url_category.is_unset() {
            map.serialize_entry("block-url-category", &self.block_url_category)?;
        }
        if !self.allow_url_category.is_unset() {
            map.serialize_entry("allow-url-category", &self.allow_url_category)?;
        }
        if !self.default_url_category.is_unset() {
            map.serialize_entry("default-url-category", &self.default_url_category)?;
        }
        if !self.url_detected_action.is_unset() {
            map.serialize_entry("url-detected-action", &self.url_detected_action)?;
        }
        if !self.url_detected_severity.is_unset() {
            map.serialize_entry("url-detected-severity", &self.url_detected_severity)?;
        }
        if !self.malicious_code_protection.is_unset() {
            map.serialize_entry("malicious-code-protection", &self.malicious_code_protection)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PolicyAppProtection {
    pub fn builder() -> PolicyAppProtectionBuilder {
        PolicyAppProtectionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009516";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PolicyAppProtectionBuilder {
    alert_url_category: Optional<UrlCategory>,
    block_url_category: Optional<UrlCategory>,
    allow_url_category: Optional<UrlCategory>,
    default_url_category: Optional<UrlCategory>,
    url_detected_action: Optional<String>,
    url_detected_severity: Optional<String>,
    malicious_code_protection: Optional<MaliciousCodeProtection>,
    extensions: Extensions<JsonValue>,
}
impl PolicyAppProtectionBuilder {
    pub fn alert_url_category(mut self, value: Optional<UrlCategory>) -> Self {
        self.alert_url_category = value;
        self
    }
    pub fn block_url_category(mut self, value: Optional<UrlCategory>) -> Self {
        self.block_url_category = value;
        self
    }
    pub fn allow_url_category(mut self, value: Optional<UrlCategory>) -> Self {
        self.allow_url_category = value;
        self
    }
    pub fn default_url_category(mut self, value: Optional<UrlCategory>) -> Self {
        self.default_url_category = value;
        self
    }
    pub fn url_detected_action(mut self, value: Optional<String>) -> Self {
        self.url_detected_action = value;
        self
    }
    pub fn url_detected_severity(mut self, value: Optional<String>) -> Self {
        self.url_detected_severity = value;
        self
    }
    pub fn malicious_code_protection(mut self, value: Optional<MaliciousCodeProtection>) -> Self {
        self.malicious_code_protection = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PolicyAppProtection> {
        Ok(PolicyAppProtection {
            alert_url_category: self.alert_url_category,
            block_url_category: self.block_url_category,
            allow_url_category: self.allow_url_category,
            default_url_category: self.default_url_category,
            url_detected_action: self.url_detected_action,
            url_detected_severity: self.url_detected_severity,
            malicious_code_protection: self.malicious_code_protection,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PolicyAppProtection> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PolicyAppProtection::parse(value, mode)
    }
}
impl fmt::Debug for PolicyAppProtectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyAppProtectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for PolicyAppProtection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyAppProtection([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009458`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PolicyLatency {
    #[serde(rename = "inline-timeout-action", default)]
    pub inline_timeout_action: Optional<String>,
    #[serde(rename = "max-inline-latency", default)]
    pub max_inline_latency: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PolicyLatency {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["inline-timeout-action", "max-inline-latency"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.inline_timeout_action.is_unset() {
            map.serialize_entry("inline-timeout-action", &self.inline_timeout_action)?;
        }
        if !self.max_inline_latency.is_unset() {
            map.serialize_entry("max-inline-latency", &self.max_inline_latency)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PolicyLatency {
    pub fn builder() -> PolicyLatencyBuilder {
        PolicyLatencyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009458";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PolicyLatencyBuilder {
    inline_timeout_action: Optional<String>,
    max_inline_latency: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PolicyLatencyBuilder {
    pub fn inline_timeout_action(mut self, value: Optional<String>) -> Self {
        self.inline_timeout_action = value;
        self
    }
    pub fn max_inline_latency(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_inline_latency = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PolicyLatency> {
        Ok(PolicyLatency {
            inline_timeout_action: self.inline_timeout_action,
            max_inline_latency: self.max_inline_latency,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PolicyLatency> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PolicyLatency::parse(value, mode)
    }
}
impl fmt::Debug for PolicyLatencyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyLatencyBuilder([REDACTED])")
    }
}
impl fmt::Debug for PolicyLatency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyLatency([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009301`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanResultEntry {
    #[serde(rename = "csp_id")]
    pub csp_id: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "scan_id")]
    pub scan_id: String,
    #[serde(rename = "scan_sub_req_id")]
    pub scan_sub_req_id: FiniteNumber,
    #[serde(rename = "api_key_name")]
    pub api_key_name: String,
    #[serde(rename = "app_name")]
    pub app_name: String,
    #[serde(rename = "tokens")]
    pub tokens: FiniteNumber,
    #[serde(rename = "text_records")]
    pub text_records: FiniteNumber,
    #[serde(rename = "transaction_id", default)]
    pub transaction_id: Optional<String>,
    #[serde(rename = "profile_id", default)]
    pub profile_id: Optional<String>,
    #[serde(rename = "profile_name", default)]
    pub profile_name: Optional<String>,
    #[serde(rename = "model_name", default)]
    pub model_name: Optional<String>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(rename = "environment", default)]
    pub environment: Optional<String>,
    #[serde(rename = "cloud_provider", default)]
    pub cloud_provider: Optional<String>,
    #[serde(rename = "agent_framework", default)]
    pub agent_framework: Optional<String>,
    #[serde(rename = "report_id", default)]
    pub report_id: Optional<String>,
    #[serde(rename = "received_ts", default)]
    pub received_ts: Optional<String>,
    #[serde(rename = "completed_ts", default)]
    pub completed_ts: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "verdict", default)]
    pub verdict: Optional<String>,
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(rename = "is_prompt", default)]
    pub is_prompt: Optional<bool>,
    #[serde(rename = "is_response", default)]
    pub is_response: Optional<bool>,
    #[serde(rename = "pi_final_verdict", default)]
    pub pi_final_verdict: Optional<String>,
    #[serde(rename = "uf_final_verdict", default)]
    pub uf_final_verdict: Optional<String>,
    #[serde(rename = "dlp_final_verdict", default)]
    pub dlp_final_verdict: Optional<String>,
    #[serde(rename = "dbs_final_verdict", default)]
    pub dbs_final_verdict: Optional<String>,
    #[serde(rename = "tc_final_verdict", default)]
    pub tc_final_verdict: Optional<String>,
    #[serde(rename = "mc_final_verdict", default)]
    pub mc_final_verdict: Optional<String>,
    #[serde(rename = "agent_final_verdict", default)]
    pub agent_final_verdict: Optional<String>,
    #[serde(rename = "cg_final_verdict", default)]
    pub cg_final_verdict: Optional<String>,
    #[serde(rename = "tg_final_verdict", default)]
    pub tg_final_verdict: Optional<String>,
    #[serde(rename = "prompt_pi_verdict", default)]
    pub prompt_pi_verdict: Optional<String>,
    #[serde(rename = "prompt_uf_verdict", default)]
    pub prompt_uf_verdict: Optional<String>,
    #[serde(rename = "prompt_dlp_verdict", default)]
    pub prompt_dlp_verdict: Optional<String>,
    #[serde(rename = "prompt_tc_verdict", default)]
    pub prompt_tc_verdict: Optional<String>,
    #[serde(rename = "prompt_mc_verdict", default)]
    pub prompt_mc_verdict: Optional<String>,
    #[serde(rename = "prompt_agent_verdict", default)]
    pub prompt_agent_verdict: Optional<String>,
    #[serde(rename = "prompt_tg_verdict", default)]
    pub prompt_tg_verdict: Optional<String>,
    #[serde(rename = "prompt_verdict", default)]
    pub prompt_verdict: Optional<String>,
    #[serde(rename = "prompt_pi_action", default)]
    pub prompt_pi_action: Optional<String>,
    #[serde(rename = "prompt_uf_action", default)]
    pub prompt_uf_action: Optional<String>,
    #[serde(rename = "prompt_dlp_action", default)]
    pub prompt_dlp_action: Optional<String>,
    #[serde(rename = "prompt_tc_action", default)]
    pub prompt_tc_action: Optional<String>,
    #[serde(rename = "prompt_mc_action", default)]
    pub prompt_mc_action: Optional<String>,
    #[serde(rename = "prompt_agent_action", default)]
    pub prompt_agent_action: Optional<String>,
    #[serde(rename = "prompt_tg_action", default)]
    pub prompt_tg_action: Optional<String>,
    #[serde(rename = "response_uf_verdict", default)]
    pub response_uf_verdict: Optional<String>,
    #[serde(rename = "response_dlp_verdict", default)]
    pub response_dlp_verdict: Optional<String>,
    #[serde(rename = "response_dbs_verdict", default)]
    pub response_dbs_verdict: Optional<String>,
    #[serde(rename = "response_tc_verdict", default)]
    pub response_tc_verdict: Optional<String>,
    #[serde(rename = "response_mc_verdict", default)]
    pub response_mc_verdict: Optional<String>,
    #[serde(rename = "response_agent_verdict", default)]
    pub response_agent_verdict: Optional<String>,
    #[serde(rename = "response_cg_verdict", default)]
    pub response_cg_verdict: Optional<String>,
    #[serde(rename = "response_tg_verdict", default)]
    pub response_tg_verdict: Optional<String>,
    #[serde(rename = "response_uf_action", default)]
    pub response_uf_action: Optional<String>,
    #[serde(rename = "response_dlp_action", default)]
    pub response_dlp_action: Optional<String>,
    #[serde(rename = "response_dbs_action", default)]
    pub response_dbs_action: Optional<String>,
    #[serde(rename = "response_tc_action", default)]
    pub response_tc_action: Optional<String>,
    #[serde(rename = "response_mc_action", default)]
    pub response_mc_action: Optional<String>,
    #[serde(rename = "response_agent_action", default)]
    pub response_agent_action: Optional<String>,
    #[serde(rename = "response_cg_action", default)]
    pub response_cg_action: Optional<String>,
    #[serde(rename = "response_tg_action", default)]
    pub response_tg_action: Optional<String>,
    #[serde(rename = "response_verdict", default)]
    pub response_verdict: Optional<String>,
    #[serde(rename = "detection_service_flags", default)]
    pub detection_service_flags: Optional<FiniteNumber>,
    #[serde(rename = "content_masked", default)]
    pub content_masked: Optional<bool>,
    #[serde(rename = "user_ip", default)]
    pub user_ip: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanResultEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "csp_id",
            "tsg_id",
            "scan_id",
            "scan_sub_req_id",
            "api_key_name",
            "app_name",
            "tokens",
            "text_records",
            "transaction_id",
            "profile_id",
            "profile_name",
            "model_name",
            "user",
            "environment",
            "cloud_provider",
            "agent_framework",
            "report_id",
            "received_ts",
            "completed_ts",
            "status",
            "verdict",
            "action",
            "is_prompt",
            "is_response",
            "pi_final_verdict",
            "uf_final_verdict",
            "dlp_final_verdict",
            "dbs_final_verdict",
            "tc_final_verdict",
            "mc_final_verdict",
            "agent_final_verdict",
            "cg_final_verdict",
            "tg_final_verdict",
            "prompt_pi_verdict",
            "prompt_uf_verdict",
            "prompt_dlp_verdict",
            "prompt_tc_verdict",
            "prompt_mc_verdict",
            "prompt_agent_verdict",
            "prompt_tg_verdict",
            "prompt_verdict",
            "prompt_pi_action",
            "prompt_uf_action",
            "prompt_dlp_action",
            "prompt_tc_action",
            "prompt_mc_action",
            "prompt_agent_action",
            "prompt_tg_action",
            "response_uf_verdict",
            "response_dlp_verdict",
            "response_dbs_verdict",
            "response_tc_verdict",
            "response_mc_verdict",
            "response_agent_verdict",
            "response_cg_verdict",
            "response_tg_verdict",
            "response_uf_action",
            "response_dlp_action",
            "response_dbs_action",
            "response_tc_action",
            "response_mc_action",
            "response_agent_action",
            "response_cg_action",
            "response_tg_action",
            "response_verdict",
            "detection_service_flags",
            "content_masked",
            "user_ip",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("csp_id", &self.csp_id)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("scan_id", &self.scan_id)?;
        map.serialize_entry("scan_sub_req_id", &self.scan_sub_req_id)?;
        map.serialize_entry("api_key_name", &self.api_key_name)?;
        map.serialize_entry("app_name", &self.app_name)?;
        map.serialize_entry("tokens", &self.tokens)?;
        map.serialize_entry("text_records", &self.text_records)?;
        if !self.transaction_id.is_unset() {
            map.serialize_entry("transaction_id", &self.transaction_id)?;
        }
        if !self.profile_id.is_unset() {
            map.serialize_entry("profile_id", &self.profile_id)?;
        }
        if !self.profile_name.is_unset() {
            map.serialize_entry("profile_name", &self.profile_name)?;
        }
        if !self.model_name.is_unset() {
            map.serialize_entry("model_name", &self.model_name)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        if !self.environment.is_unset() {
            map.serialize_entry("environment", &self.environment)?;
        }
        if !self.cloud_provider.is_unset() {
            map.serialize_entry("cloud_provider", &self.cloud_provider)?;
        }
        if !self.agent_framework.is_unset() {
            map.serialize_entry("agent_framework", &self.agent_framework)?;
        }
        if !self.report_id.is_unset() {
            map.serialize_entry("report_id", &self.report_id)?;
        }
        if !self.received_ts.is_unset() {
            map.serialize_entry("received_ts", &self.received_ts)?;
        }
        if !self.completed_ts.is_unset() {
            map.serialize_entry("completed_ts", &self.completed_ts)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.verdict.is_unset() {
            map.serialize_entry("verdict", &self.verdict)?;
        }
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.is_prompt.is_unset() {
            map.serialize_entry("is_prompt", &self.is_prompt)?;
        }
        if !self.is_response.is_unset() {
            map.serialize_entry("is_response", &self.is_response)?;
        }
        if !self.pi_final_verdict.is_unset() {
            map.serialize_entry("pi_final_verdict", &self.pi_final_verdict)?;
        }
        if !self.uf_final_verdict.is_unset() {
            map.serialize_entry("uf_final_verdict", &self.uf_final_verdict)?;
        }
        if !self.dlp_final_verdict.is_unset() {
            map.serialize_entry("dlp_final_verdict", &self.dlp_final_verdict)?;
        }
        if !self.dbs_final_verdict.is_unset() {
            map.serialize_entry("dbs_final_verdict", &self.dbs_final_verdict)?;
        }
        if !self.tc_final_verdict.is_unset() {
            map.serialize_entry("tc_final_verdict", &self.tc_final_verdict)?;
        }
        if !self.mc_final_verdict.is_unset() {
            map.serialize_entry("mc_final_verdict", &self.mc_final_verdict)?;
        }
        if !self.agent_final_verdict.is_unset() {
            map.serialize_entry("agent_final_verdict", &self.agent_final_verdict)?;
        }
        if !self.cg_final_verdict.is_unset() {
            map.serialize_entry("cg_final_verdict", &self.cg_final_verdict)?;
        }
        if !self.tg_final_verdict.is_unset() {
            map.serialize_entry("tg_final_verdict", &self.tg_final_verdict)?;
        }
        if !self.prompt_pi_verdict.is_unset() {
            map.serialize_entry("prompt_pi_verdict", &self.prompt_pi_verdict)?;
        }
        if !self.prompt_uf_verdict.is_unset() {
            map.serialize_entry("prompt_uf_verdict", &self.prompt_uf_verdict)?;
        }
        if !self.prompt_dlp_verdict.is_unset() {
            map.serialize_entry("prompt_dlp_verdict", &self.prompt_dlp_verdict)?;
        }
        if !self.prompt_tc_verdict.is_unset() {
            map.serialize_entry("prompt_tc_verdict", &self.prompt_tc_verdict)?;
        }
        if !self.prompt_mc_verdict.is_unset() {
            map.serialize_entry("prompt_mc_verdict", &self.prompt_mc_verdict)?;
        }
        if !self.prompt_agent_verdict.is_unset() {
            map.serialize_entry("prompt_agent_verdict", &self.prompt_agent_verdict)?;
        }
        if !self.prompt_tg_verdict.is_unset() {
            map.serialize_entry("prompt_tg_verdict", &self.prompt_tg_verdict)?;
        }
        if !self.prompt_verdict.is_unset() {
            map.serialize_entry("prompt_verdict", &self.prompt_verdict)?;
        }
        if !self.prompt_pi_action.is_unset() {
            map.serialize_entry("prompt_pi_action", &self.prompt_pi_action)?;
        }
        if !self.prompt_uf_action.is_unset() {
            map.serialize_entry("prompt_uf_action", &self.prompt_uf_action)?;
        }
        if !self.prompt_dlp_action.is_unset() {
            map.serialize_entry("prompt_dlp_action", &self.prompt_dlp_action)?;
        }
        if !self.prompt_tc_action.is_unset() {
            map.serialize_entry("prompt_tc_action", &self.prompt_tc_action)?;
        }
        if !self.prompt_mc_action.is_unset() {
            map.serialize_entry("prompt_mc_action", &self.prompt_mc_action)?;
        }
        if !self.prompt_agent_action.is_unset() {
            map.serialize_entry("prompt_agent_action", &self.prompt_agent_action)?;
        }
        if !self.prompt_tg_action.is_unset() {
            map.serialize_entry("prompt_tg_action", &self.prompt_tg_action)?;
        }
        if !self.response_uf_verdict.is_unset() {
            map.serialize_entry("response_uf_verdict", &self.response_uf_verdict)?;
        }
        if !self.response_dlp_verdict.is_unset() {
            map.serialize_entry("response_dlp_verdict", &self.response_dlp_verdict)?;
        }
        if !self.response_dbs_verdict.is_unset() {
            map.serialize_entry("response_dbs_verdict", &self.response_dbs_verdict)?;
        }
        if !self.response_tc_verdict.is_unset() {
            map.serialize_entry("response_tc_verdict", &self.response_tc_verdict)?;
        }
        if !self.response_mc_verdict.is_unset() {
            map.serialize_entry("response_mc_verdict", &self.response_mc_verdict)?;
        }
        if !self.response_agent_verdict.is_unset() {
            map.serialize_entry("response_agent_verdict", &self.response_agent_verdict)?;
        }
        if !self.response_cg_verdict.is_unset() {
            map.serialize_entry("response_cg_verdict", &self.response_cg_verdict)?;
        }
        if !self.response_tg_verdict.is_unset() {
            map.serialize_entry("response_tg_verdict", &self.response_tg_verdict)?;
        }
        if !self.response_uf_action.is_unset() {
            map.serialize_entry("response_uf_action", &self.response_uf_action)?;
        }
        if !self.response_dlp_action.is_unset() {
            map.serialize_entry("response_dlp_action", &self.response_dlp_action)?;
        }
        if !self.response_dbs_action.is_unset() {
            map.serialize_entry("response_dbs_action", &self.response_dbs_action)?;
        }
        if !self.response_tc_action.is_unset() {
            map.serialize_entry("response_tc_action", &self.response_tc_action)?;
        }
        if !self.response_mc_action.is_unset() {
            map.serialize_entry("response_mc_action", &self.response_mc_action)?;
        }
        if !self.response_agent_action.is_unset() {
            map.serialize_entry("response_agent_action", &self.response_agent_action)?;
        }
        if !self.response_cg_action.is_unset() {
            map.serialize_entry("response_cg_action", &self.response_cg_action)?;
        }
        if !self.response_tg_action.is_unset() {
            map.serialize_entry("response_tg_action", &self.response_tg_action)?;
        }
        if !self.response_verdict.is_unset() {
            map.serialize_entry("response_verdict", &self.response_verdict)?;
        }
        if !self.detection_service_flags.is_unset() {
            map.serialize_entry("detection_service_flags", &self.detection_service_flags)?;
        }
        if !self.content_masked.is_unset() {
            map.serialize_entry("content_masked", &self.content_masked)?;
        }
        if !self.user_ip.is_unset() {
            map.serialize_entry("user_ip", &self.user_ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanResultEntry {
    pub fn builder() -> ScanResultEntryBuilder {
        ScanResultEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009301";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanResultEntryBuilder {
    csp_id: Option<String>,
    tsg_id: Option<String>,
    scan_id: Option<String>,
    scan_sub_req_id: Option<FiniteNumber>,
    api_key_name: Option<String>,
    app_name: Option<String>,
    tokens: Option<FiniteNumber>,
    text_records: Option<FiniteNumber>,
    transaction_id: Optional<String>,
    profile_id: Optional<String>,
    profile_name: Optional<String>,
    model_name: Optional<String>,
    user: Optional<String>,
    environment: Optional<String>,
    cloud_provider: Optional<String>,
    agent_framework: Optional<String>,
    report_id: Optional<String>,
    received_ts: Optional<String>,
    completed_ts: Optional<String>,
    status: Optional<String>,
    verdict: Optional<String>,
    action: Optional<String>,
    is_prompt: Optional<bool>,
    is_response: Optional<bool>,
    pi_final_verdict: Optional<String>,
    uf_final_verdict: Optional<String>,
    dlp_final_verdict: Optional<String>,
    dbs_final_verdict: Optional<String>,
    tc_final_verdict: Optional<String>,
    mc_final_verdict: Optional<String>,
    agent_final_verdict: Optional<String>,
    cg_final_verdict: Optional<String>,
    tg_final_verdict: Optional<String>,
    prompt_pi_verdict: Optional<String>,
    prompt_uf_verdict: Optional<String>,
    prompt_dlp_verdict: Optional<String>,
    prompt_tc_verdict: Optional<String>,
    prompt_mc_verdict: Optional<String>,
    prompt_agent_verdict: Optional<String>,
    prompt_tg_verdict: Optional<String>,
    prompt_verdict: Optional<String>,
    prompt_pi_action: Optional<String>,
    prompt_uf_action: Optional<String>,
    prompt_dlp_action: Optional<String>,
    prompt_tc_action: Optional<String>,
    prompt_mc_action: Optional<String>,
    prompt_agent_action: Optional<String>,
    prompt_tg_action: Optional<String>,
    response_uf_verdict: Optional<String>,
    response_dlp_verdict: Optional<String>,
    response_dbs_verdict: Optional<String>,
    response_tc_verdict: Optional<String>,
    response_mc_verdict: Optional<String>,
    response_agent_verdict: Optional<String>,
    response_cg_verdict: Optional<String>,
    response_tg_verdict: Optional<String>,
    response_uf_action: Optional<String>,
    response_dlp_action: Optional<String>,
    response_dbs_action: Optional<String>,
    response_tc_action: Optional<String>,
    response_mc_action: Optional<String>,
    response_agent_action: Optional<String>,
    response_cg_action: Optional<String>,
    response_tg_action: Optional<String>,
    response_verdict: Optional<String>,
    detection_service_flags: Optional<FiniteNumber>,
    content_masked: Optional<bool>,
    user_ip: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl ScanResultEntryBuilder {
    pub fn csp_id(mut self, value: String) -> Self {
        self.csp_id = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn scan_id(mut self, value: String) -> Self {
        self.scan_id = Some(value);
        self
    }
    pub fn scan_sub_req_id(mut self, value: FiniteNumber) -> Self {
        self.scan_sub_req_id = Some(value);
        self
    }
    pub fn api_key_name(mut self, value: String) -> Self {
        self.api_key_name = Some(value);
        self
    }
    pub fn app_name(mut self, value: String) -> Self {
        self.app_name = Some(value);
        self
    }
    pub fn tokens(mut self, value: FiniteNumber) -> Self {
        self.tokens = Some(value);
        self
    }
    pub fn text_records(mut self, value: FiniteNumber) -> Self {
        self.text_records = Some(value);
        self
    }
    pub fn transaction_id(mut self, value: Optional<String>) -> Self {
        self.transaction_id = value;
        self
    }
    pub fn profile_id(mut self, value: Optional<String>) -> Self {
        self.profile_id = value;
        self
    }
    pub fn profile_name(mut self, value: Optional<String>) -> Self {
        self.profile_name = value;
        self
    }
    pub fn model_name(mut self, value: Optional<String>) -> Self {
        self.model_name = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn environment(mut self, value: Optional<String>) -> Self {
        self.environment = value;
        self
    }
    pub fn cloud_provider(mut self, value: Optional<String>) -> Self {
        self.cloud_provider = value;
        self
    }
    pub fn agent_framework(mut self, value: Optional<String>) -> Self {
        self.agent_framework = value;
        self
    }
    pub fn report_id(mut self, value: Optional<String>) -> Self {
        self.report_id = value;
        self
    }
    pub fn received_ts(mut self, value: Optional<String>) -> Self {
        self.received_ts = value;
        self
    }
    pub fn completed_ts(mut self, value: Optional<String>) -> Self {
        self.completed_ts = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn verdict(mut self, value: Optional<String>) -> Self {
        self.verdict = value;
        self
    }
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn is_prompt(mut self, value: Optional<bool>) -> Self {
        self.is_prompt = value;
        self
    }
    pub fn is_response(mut self, value: Optional<bool>) -> Self {
        self.is_response = value;
        self
    }
    pub fn pi_final_verdict(mut self, value: Optional<String>) -> Self {
        self.pi_final_verdict = value;
        self
    }
    pub fn uf_final_verdict(mut self, value: Optional<String>) -> Self {
        self.uf_final_verdict = value;
        self
    }
    pub fn dlp_final_verdict(mut self, value: Optional<String>) -> Self {
        self.dlp_final_verdict = value;
        self
    }
    pub fn dbs_final_verdict(mut self, value: Optional<String>) -> Self {
        self.dbs_final_verdict = value;
        self
    }
    pub fn tc_final_verdict(mut self, value: Optional<String>) -> Self {
        self.tc_final_verdict = value;
        self
    }
    pub fn mc_final_verdict(mut self, value: Optional<String>) -> Self {
        self.mc_final_verdict = value;
        self
    }
    pub fn agent_final_verdict(mut self, value: Optional<String>) -> Self {
        self.agent_final_verdict = value;
        self
    }
    pub fn cg_final_verdict(mut self, value: Optional<String>) -> Self {
        self.cg_final_verdict = value;
        self
    }
    pub fn tg_final_verdict(mut self, value: Optional<String>) -> Self {
        self.tg_final_verdict = value;
        self
    }
    pub fn prompt_pi_verdict(mut self, value: Optional<String>) -> Self {
        self.prompt_pi_verdict = value;
        self
    }
    pub fn prompt_uf_verdict(mut self, value: Optional<String>) -> Self {
        self.prompt_uf_verdict = value;
        self
    }
    pub fn prompt_dlp_verdict(mut self, value: Optional<String>) -> Self {
        self.prompt_dlp_verdict = value;
        self
    }
    pub fn prompt_tc_verdict(mut self, value: Optional<String>) -> Self {
        self.prompt_tc_verdict = value;
        self
    }
    pub fn prompt_mc_verdict(mut self, value: Optional<String>) -> Self {
        self.prompt_mc_verdict = value;
        self
    }
    pub fn prompt_agent_verdict(mut self, value: Optional<String>) -> Self {
        self.prompt_agent_verdict = value;
        self
    }
    pub fn prompt_tg_verdict(mut self, value: Optional<String>) -> Self {
        self.prompt_tg_verdict = value;
        self
    }
    pub fn prompt_verdict(mut self, value: Optional<String>) -> Self {
        self.prompt_verdict = value;
        self
    }
    pub fn prompt_pi_action(mut self, value: Optional<String>) -> Self {
        self.prompt_pi_action = value;
        self
    }
    pub fn prompt_uf_action(mut self, value: Optional<String>) -> Self {
        self.prompt_uf_action = value;
        self
    }
    pub fn prompt_dlp_action(mut self, value: Optional<String>) -> Self {
        self.prompt_dlp_action = value;
        self
    }
    pub fn prompt_tc_action(mut self, value: Optional<String>) -> Self {
        self.prompt_tc_action = value;
        self
    }
    pub fn prompt_mc_action(mut self, value: Optional<String>) -> Self {
        self.prompt_mc_action = value;
        self
    }
    pub fn prompt_agent_action(mut self, value: Optional<String>) -> Self {
        self.prompt_agent_action = value;
        self
    }
    pub fn prompt_tg_action(mut self, value: Optional<String>) -> Self {
        self.prompt_tg_action = value;
        self
    }
    pub fn response_uf_verdict(mut self, value: Optional<String>) -> Self {
        self.response_uf_verdict = value;
        self
    }
    pub fn response_dlp_verdict(mut self, value: Optional<String>) -> Self {
        self.response_dlp_verdict = value;
        self
    }
    pub fn response_dbs_verdict(mut self, value: Optional<String>) -> Self {
        self.response_dbs_verdict = value;
        self
    }
    pub fn response_tc_verdict(mut self, value: Optional<String>) -> Self {
        self.response_tc_verdict = value;
        self
    }
    pub fn response_mc_verdict(mut self, value: Optional<String>) -> Self {
        self.response_mc_verdict = value;
        self
    }
    pub fn response_agent_verdict(mut self, value: Optional<String>) -> Self {
        self.response_agent_verdict = value;
        self
    }
    pub fn response_cg_verdict(mut self, value: Optional<String>) -> Self {
        self.response_cg_verdict = value;
        self
    }
    pub fn response_tg_verdict(mut self, value: Optional<String>) -> Self {
        self.response_tg_verdict = value;
        self
    }
    pub fn response_uf_action(mut self, value: Optional<String>) -> Self {
        self.response_uf_action = value;
        self
    }
    pub fn response_dlp_action(mut self, value: Optional<String>) -> Self {
        self.response_dlp_action = value;
        self
    }
    pub fn response_dbs_action(mut self, value: Optional<String>) -> Self {
        self.response_dbs_action = value;
        self
    }
    pub fn response_tc_action(mut self, value: Optional<String>) -> Self {
        self.response_tc_action = value;
        self
    }
    pub fn response_mc_action(mut self, value: Optional<String>) -> Self {
        self.response_mc_action = value;
        self
    }
    pub fn response_agent_action(mut self, value: Optional<String>) -> Self {
        self.response_agent_action = value;
        self
    }
    pub fn response_cg_action(mut self, value: Optional<String>) -> Self {
        self.response_cg_action = value;
        self
    }
    pub fn response_tg_action(mut self, value: Optional<String>) -> Self {
        self.response_tg_action = value;
        self
    }
    pub fn response_verdict(mut self, value: Optional<String>) -> Self {
        self.response_verdict = value;
        self
    }
    pub fn detection_service_flags(mut self, value: Optional<FiniteNumber>) -> Self {
        self.detection_service_flags = value;
        self
    }
    pub fn content_masked(mut self, value: Optional<bool>) -> Self {
        self.content_masked = value;
        self
    }
    pub fn user_ip(mut self, value: Optional<String>) -> Self {
        self.user_ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanResultEntry> {
        Ok(ScanResultEntry {
            csp_id: self
                .csp_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_id: self
                .scan_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scan_sub_req_id: self
                .scan_sub_req_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            api_key_name: self
                .api_key_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            app_name: self
                .app_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tokens: self
                .tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text_records: self
                .text_records
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transaction_id: self.transaction_id,
            profile_id: self.profile_id,
            profile_name: self.profile_name,
            model_name: self.model_name,
            user: self.user,
            environment: self.environment,
            cloud_provider: self.cloud_provider,
            agent_framework: self.agent_framework,
            report_id: self.report_id,
            received_ts: self.received_ts,
            completed_ts: self.completed_ts,
            status: self.status,
            verdict: self.verdict,
            action: self.action,
            is_prompt: self.is_prompt,
            is_response: self.is_response,
            pi_final_verdict: self.pi_final_verdict,
            uf_final_verdict: self.uf_final_verdict,
            dlp_final_verdict: self.dlp_final_verdict,
            dbs_final_verdict: self.dbs_final_verdict,
            tc_final_verdict: self.tc_final_verdict,
            mc_final_verdict: self.mc_final_verdict,
            agent_final_verdict: self.agent_final_verdict,
            cg_final_verdict: self.cg_final_verdict,
            tg_final_verdict: self.tg_final_verdict,
            prompt_pi_verdict: self.prompt_pi_verdict,
            prompt_uf_verdict: self.prompt_uf_verdict,
            prompt_dlp_verdict: self.prompt_dlp_verdict,
            prompt_tc_verdict: self.prompt_tc_verdict,
            prompt_mc_verdict: self.prompt_mc_verdict,
            prompt_agent_verdict: self.prompt_agent_verdict,
            prompt_tg_verdict: self.prompt_tg_verdict,
            prompt_verdict: self.prompt_verdict,
            prompt_pi_action: self.prompt_pi_action,
            prompt_uf_action: self.prompt_uf_action,
            prompt_dlp_action: self.prompt_dlp_action,
            prompt_tc_action: self.prompt_tc_action,
            prompt_mc_action: self.prompt_mc_action,
            prompt_agent_action: self.prompt_agent_action,
            prompt_tg_action: self.prompt_tg_action,
            response_uf_verdict: self.response_uf_verdict,
            response_dlp_verdict: self.response_dlp_verdict,
            response_dbs_verdict: self.response_dbs_verdict,
            response_tc_verdict: self.response_tc_verdict,
            response_mc_verdict: self.response_mc_verdict,
            response_agent_verdict: self.response_agent_verdict,
            response_cg_verdict: self.response_cg_verdict,
            response_tg_verdict: self.response_tg_verdict,
            response_uf_action: self.response_uf_action,
            response_dlp_action: self.response_dlp_action,
            response_dbs_action: self.response_dbs_action,
            response_tc_action: self.response_tc_action,
            response_mc_action: self.response_mc_action,
            response_agent_action: self.response_agent_action,
            response_cg_action: self.response_cg_action,
            response_tg_action: self.response_tg_action,
            response_verdict: self.response_verdict,
            detection_service_flags: self.detection_service_flags,
            content_masked: self.content_masked,
            user_ip: self.user_ip,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScanResultEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanResultEntry::parse(value, mode)
    }
}
impl fmt::Debug for ScanResultEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanResultEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanResultEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanResultEntry([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009431`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanResultForDashboard {
    #[serde(rename = "text_records_count", default)]
    pub text_records_count: Optional<FiniteNumber>,
    #[serde(rename = "api_calls_count", default)]
    pub api_calls_count: Optional<FiniteNumber>,
    #[serde(rename = "threats_count", default)]
    pub threats_count: Optional<FiniteNumber>,
    #[serde(rename = "all_transactions_count", default)]
    pub all_transactions_count: Optional<FiniteNumber>,
    #[serde(rename = "benign_transaction_count", default)]
    pub benign_transaction_count: Optional<FiniteNumber>,
    #[serde(rename = "scan_result_entries", default)]
    pub scan_result_entries: Optional<Vec<ScanResultEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanResultForDashboard {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "text_records_count",
            "api_calls_count",
            "threats_count",
            "all_transactions_count",
            "benign_transaction_count",
            "scan_result_entries",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.text_records_count.is_unset() {
            map.serialize_entry("text_records_count", &self.text_records_count)?;
        }
        if !self.api_calls_count.is_unset() {
            map.serialize_entry("api_calls_count", &self.api_calls_count)?;
        }
        if !self.threats_count.is_unset() {
            map.serialize_entry("threats_count", &self.threats_count)?;
        }
        if !self.all_transactions_count.is_unset() {
            map.serialize_entry("all_transactions_count", &self.all_transactions_count)?;
        }
        if !self.benign_transaction_count.is_unset() {
            map.serialize_entry("benign_transaction_count", &self.benign_transaction_count)?;
        }
        if !self.scan_result_entries.is_unset() {
            map.serialize_entry("scan_result_entries", &self.scan_result_entries)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanResultForDashboard {
    pub fn builder() -> ScanResultForDashboardBuilder {
        ScanResultForDashboardBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009431";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanResultForDashboardBuilder {
    text_records_count: Optional<FiniteNumber>,
    api_calls_count: Optional<FiniteNumber>,
    threats_count: Optional<FiniteNumber>,
    all_transactions_count: Optional<FiniteNumber>,
    benign_transaction_count: Optional<FiniteNumber>,
    scan_result_entries: Optional<Vec<ScanResultEntry>>,
    extensions: Extensions<JsonValue>,
}
impl ScanResultForDashboardBuilder {
    pub fn text_records_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.text_records_count = value;
        self
    }
    pub fn api_calls_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.api_calls_count = value;
        self
    }
    pub fn threats_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.threats_count = value;
        self
    }
    pub fn all_transactions_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.all_transactions_count = value;
        self
    }
    pub fn benign_transaction_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.benign_transaction_count = value;
        self
    }
    pub fn scan_result_entries(mut self, value: Optional<Vec<ScanResultEntry>>) -> Self {
        self.scan_result_entries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanResultForDashboard> {
        Ok(ScanResultForDashboard {
            text_records_count: self.text_records_count,
            api_calls_count: self.api_calls_count,
            threats_count: self.threats_count,
            all_transactions_count: self.all_transactions_count,
            benign_transaction_count: self.benign_transaction_count,
            scan_result_entries: self.scan_result_entries,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScanResultForDashboard> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanResultForDashboard::parse(value, mode)
    }
}
impl fmt::Debug for ScanResultForDashboardBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanResultForDashboardBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanResultForDashboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanResultForDashboard([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009612`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct SecurityProfile {
    pub profile_id: Optional<String>,
    pub profile_name: String,
    pub csp_id: Optional<String>,
    pub tsg_id: Optional<String>,
    pub revision: Optional<FiniteNumber>,
    pub active: Optional<bool>,
    pub policy: Optional<Policy>,
    pub created_by: Optional<String>,
    pub updated_by: Optional<String>,
    pub last_modified_ts: Optional<String>,
    pub dlp_tenant_id: Optional<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for SecurityProfile {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut dlp_tenant_id: Optional<String> = Default::default();
        if let Some(value) = raw.remove("dlp_tenant_id") {
            match crate::json_decode::from_value::<Optional<String>>(value.clone()) {
                Ok(value) => dlp_tenant_id = value,
                Err(_) => {
                    raw.insert("dlp_tenant_id".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "profile_id", default)]
            profile_id: Optional<String>,
            #[serde(rename = "profile_name")]
            profile_name: String,
            #[serde(rename = "csp_id", default)]
            csp_id: Optional<String>,
            #[serde(rename = "tsg_id", default)]
            tsg_id: Optional<String>,
            #[serde(rename = "revision", default)]
            revision: Optional<FiniteNumber>,
            #[serde(rename = "active", default)]
            active: Optional<bool>,
            #[serde(rename = "policy", default)]
            policy: Optional<Policy>,
            #[serde(rename = "created_by", default)]
            created_by: Optional<String>,
            #[serde(rename = "updated_by", default)]
            updated_by: Optional<String>,
            #[serde(rename = "last_modified_ts", default)]
            last_modified_ts: Optional<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            profile_id: baseline.profile_id,
            profile_name: baseline.profile_name,
            csp_id: baseline.csp_id,
            tsg_id: baseline.tsg_id,
            revision: baseline.revision,
            active: baseline.active,
            policy: baseline.policy,
            created_by: baseline.created_by,
            updated_by: baseline.updated_by,
            last_modified_ts: baseline.last_modified_ts,
            dlp_tenant_id,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for SecurityProfile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "profile_id",
            "profile_name",
            "csp_id",
            "tsg_id",
            "revision",
            "active",
            "policy",
            "created_by",
            "updated_by",
            "last_modified_ts",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.profile_id.is_unset() {
            map.serialize_entry("profile_id", &self.profile_id)?;
        }
        map.serialize_entry("profile_name", &self.profile_name)?;
        if !self.csp_id.is_unset() {
            map.serialize_entry("csp_id", &self.csp_id)?;
        }
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        if !self.revision.is_unset() {
            map.serialize_entry("revision", &self.revision)?;
        }
        if !self.active.is_unset() {
            map.serialize_entry("active", &self.active)?;
        }
        if !self.policy.is_unset() {
            map.serialize_entry("policy", &self.policy)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        if !self.last_modified_ts.is_unset() {
            map.serialize_entry("last_modified_ts", &self.last_modified_ts)?;
        }
        if !self.dlp_tenant_id.is_unset() {
            map.serialize_entry("dlp_tenant_id", &self.dlp_tenant_id)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "dlp_tenant_id" && !self.dlp_tenant_id.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityProfile {
    pub fn builder() -> SecurityProfileBuilder {
        SecurityProfileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009612";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SecurityProfileBuilder {
    profile_id: Optional<String>,
    profile_name: Option<String>,
    csp_id: Optional<String>,
    tsg_id: Optional<String>,
    revision: Optional<FiniteNumber>,
    active: Optional<bool>,
    policy: Optional<Policy>,
    created_by: Optional<String>,
    updated_by: Optional<String>,
    last_modified_ts: Optional<String>,
    dlp_tenant_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl SecurityProfileBuilder {
    pub fn profile_id(mut self, value: Optional<String>) -> Self {
        self.profile_id = value;
        self
    }
    pub fn profile_name(mut self, value: String) -> Self {
        self.profile_name = Some(value);
        self
    }
    pub fn csp_id(mut self, value: Optional<String>) -> Self {
        self.csp_id = value;
        self
    }
    pub fn tsg_id(mut self, value: Optional<String>) -> Self {
        self.tsg_id = value;
        self
    }
    pub fn revision(mut self, value: Optional<FiniteNumber>) -> Self {
        self.revision = value;
        self
    }
    pub fn active(mut self, value: Optional<bool>) -> Self {
        self.active = value;
        self
    }
    pub fn policy(mut self, value: Optional<Policy>) -> Self {
        self.policy = value;
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn updated_by(mut self, value: Optional<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn last_modified_ts(mut self, value: Optional<String>) -> Self {
        self.last_modified_ts = value;
        self
    }
    pub fn dlp_tenant_id(mut self, value: Optional<String>) -> Self {
        self.dlp_tenant_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityProfile> {
        Ok(SecurityProfile {
            profile_id: self.profile_id,
            profile_name: self
                .profile_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            csp_id: self.csp_id,
            tsg_id: self.tsg_id,
            revision: self.revision,
            active: self.active,
            policy: self.policy,
            created_by: self.created_by,
            updated_by: self.updated_by,
            last_modified_ts: self.last_modified_ts,
            dlp_tenant_id: self.dlp_tenant_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SecurityProfile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SecurityProfile::parse(value, mode)
    }
}
impl fmt::Debug for SecurityProfileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityProfileBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityProfile([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009651`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityProfileListResponse {
    #[serde(rename = "ai_profiles", default)]
    pub ai_profiles: Optional<Vec<SecurityProfile>>,
    #[serde(rename = "next_offset", default)]
    pub next_offset: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityProfileListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ai_profiles", "next_offset"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.ai_profiles.is_unset() {
            map.serialize_entry("ai_profiles", &self.ai_profiles)?;
        }
        if !self.next_offset.is_unset() {
            map.serialize_entry("next_offset", &self.next_offset)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityProfileListResponse {
    pub fn builder() -> SecurityProfileListResponseBuilder {
        SecurityProfileListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009651";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SecurityProfileListResponseBuilder {
    ai_profiles: Optional<Vec<SecurityProfile>>,
    next_offset: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl SecurityProfileListResponseBuilder {
    pub fn ai_profiles(mut self, value: Optional<Vec<SecurityProfile>>) -> Self {
        self.ai_profiles = value;
        self
    }
    pub fn next_offset(mut self, value: Optional<FiniteNumber>) -> Self {
        self.next_offset = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityProfileListResponse> {
        Ok(SecurityProfileListResponse {
            ai_profiles: self.ai_profiles,
            next_offset: self.next_offset,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SecurityProfileListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SecurityProfileListResponse::parse(value, mode)
    }
}
impl fmt::Debug for SecurityProfileListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityProfileListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityProfileListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityProfileListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009483`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SeverityByConfidence {
    #[serde(rename = "high", default)]
    pub high: Optional<String>,
    #[serde(rename = "moderate", default)]
    pub moderate: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SeverityByConfidence {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["high", "moderate"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.high.is_unset() {
            map.serialize_entry("high", &self.high)?;
        }
        if !self.moderate.is_unset() {
            map.serialize_entry("moderate", &self.moderate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SeverityByConfidence {
    pub fn builder() -> SeverityByConfidenceBuilder {
        SeverityByConfidenceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009483";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SeverityByConfidenceBuilder {
    high: Optional<String>,
    moderate: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl SeverityByConfidenceBuilder {
    pub fn high(mut self, value: Optional<String>) -> Self {
        self.high = value;
        self
    }
    pub fn moderate(mut self, value: Optional<String>) -> Self {
        self.moderate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SeverityByConfidence> {
        Ok(SeverityByConfidence {
            high: self.high,
            moderate: self.moderate,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SeverityByConfidence> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SeverityByConfidence::parse(value, mode)
    }
}
impl fmt::Debug for SeverityByConfidenceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SeverityByConfidenceBuilder([REDACTED])")
    }
}
impl fmt::Debug for SeverityByConfidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SeverityByConfidence([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009477`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SourceCodeDetection {
    #[serde(rename = "action", default)]
    pub action: Optional<String>,
    #[serde(rename = "severity", default)]
    pub severity: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SourceCodeDetection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "severity"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SourceCodeDetection {
    pub fn builder() -> SourceCodeDetectionBuilder {
        SourceCodeDetectionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009477";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SourceCodeDetectionBuilder {
    action: Optional<String>,
    severity: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl SourceCodeDetectionBuilder {
    pub fn action(mut self, value: Optional<String>) -> Self {
        self.action = value;
        self
    }
    pub fn severity(mut self, value: Optional<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SourceCodeDetection> {
        Ok(SourceCodeDetection {
            action: self.action,
            severity: self.severity,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<SourceCodeDetection> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SourceCodeDetection::parse(value, mode)
    }
}
impl fmt::Debug for SourceCodeDetectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceCodeDetectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for SourceCodeDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceCodeDetection([REDACTED])")
    }
}

/// Native typed contract for frozen schema `ts_t004383`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TokenInfo {
    #[serde(rename = "expiresAt")]
    pub expires_at: FiniteNumber,
    #[serde(rename = "expiresInMs")]
    pub expires_in_ms: FiniteNumber,
    #[serde(rename = "hasToken")]
    pub has_token: GatewayInferenceInputParallelToolCalls,
    #[serde(rename = "isExpired")]
    pub is_expired: GatewayInferenceInputParallelToolCalls,
    #[serde(rename = "isExpiringSoon")]
    pub is_expiring_soon: GatewayInferenceInputParallelToolCalls,
    #[serde(rename = "isValid")]
    pub is_valid: GatewayInferenceInputParallelToolCalls,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TokenInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "expiresAt",
            "expiresInMs",
            "hasToken",
            "isExpired",
            "isExpiringSoon",
            "isValid",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("expiresAt", &self.expires_at)?;
        map.serialize_entry("expiresInMs", &self.expires_in_ms)?;
        map.serialize_entry("hasToken", &self.has_token)?;
        map.serialize_entry("isExpired", &self.is_expired)?;
        map.serialize_entry("isExpiringSoon", &self.is_expiring_soon)?;
        map.serialize_entry("isValid", &self.is_valid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TokenInfo {
    pub fn builder() -> TokenInfoBuilder {
        TokenInfoBuilder::default()
    }
}
#[derive(Default)]
pub struct TokenInfoBuilder {
    expires_at: Option<FiniteNumber>,
    expires_in_ms: Option<FiniteNumber>,
    has_token: Option<GatewayInferenceInputParallelToolCalls>,
    is_expired: Option<GatewayInferenceInputParallelToolCalls>,
    is_expiring_soon: Option<GatewayInferenceInputParallelToolCalls>,
    is_valid: Option<GatewayInferenceInputParallelToolCalls>,
    extensions: Extensions<JsonValue>,
}
impl TokenInfoBuilder {
    pub fn expires_at(mut self, value: FiniteNumber) -> Self {
        self.expires_at = Some(value);
        self
    }
    pub fn expires_in_ms(mut self, value: FiniteNumber) -> Self {
        self.expires_in_ms = Some(value);
        self
    }
    pub fn has_token(mut self, value: GatewayInferenceInputParallelToolCalls) -> Self {
        self.has_token = Some(value);
        self
    }
    pub fn is_expired(mut self, value: GatewayInferenceInputParallelToolCalls) -> Self {
        self.is_expired = Some(value);
        self
    }
    pub fn is_expiring_soon(mut self, value: GatewayInferenceInputParallelToolCalls) -> Self {
        self.is_expiring_soon = Some(value);
        self
    }
    pub fn is_valid(mut self, value: GatewayInferenceInputParallelToolCalls) -> Self {
        self.is_valid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TokenInfo> {
        Ok(TokenInfo {
            expires_at: self
                .expires_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            expires_in_ms: self
                .expires_in_ms
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            has_token: self
                .has_token
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_expired: self
                .is_expired
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_expiring_soon: self
                .is_expiring_soon
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_valid: self
                .is_valid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TokenInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for TokenInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenInfo([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009119`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TokenStats {
    #[serde(rename = "average_daily_tokens", default)]
    pub average_daily_tokens: Patch<FiniteNumber>,
    #[serde(rename = "average_daily_tokens_scale", default)]
    pub average_daily_tokens_scale: Patch<String>,
    #[serde(rename = "monthly_total_tokens", default)]
    pub monthly_total_tokens: Patch<FiniteNumber>,
    #[serde(rename = "monthly_total_tokens_scale", default)]
    pub monthly_total_tokens_scale: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TokenStats {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "average_daily_tokens",
            "average_daily_tokens_scale",
            "monthly_total_tokens",
            "monthly_total_tokens_scale",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.average_daily_tokens.is_unset() {
            map.serialize_entry("average_daily_tokens", &self.average_daily_tokens)?;
        }
        if !self.average_daily_tokens_scale.is_unset() {
            map.serialize_entry(
                "average_daily_tokens_scale",
                &self.average_daily_tokens_scale,
            )?;
        }
        if !self.monthly_total_tokens.is_unset() {
            map.serialize_entry("monthly_total_tokens", &self.monthly_total_tokens)?;
        }
        if !self.monthly_total_tokens_scale.is_unset() {
            map.serialize_entry(
                "monthly_total_tokens_scale",
                &self.monthly_total_tokens_scale,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TokenStats {
    pub fn builder() -> TokenStatsBuilder {
        TokenStatsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009119";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TokenStatsBuilder {
    average_daily_tokens: Patch<FiniteNumber>,
    average_daily_tokens_scale: Patch<String>,
    monthly_total_tokens: Patch<FiniteNumber>,
    monthly_total_tokens_scale: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TokenStatsBuilder {
    pub fn average_daily_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.average_daily_tokens = value;
        self
    }
    pub fn average_daily_tokens_scale(mut self, value: Patch<String>) -> Self {
        self.average_daily_tokens_scale = value;
        self
    }
    pub fn monthly_total_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.monthly_total_tokens = value;
        self
    }
    pub fn monthly_total_tokens_scale(mut self, value: Patch<String>) -> Self {
        self.monthly_total_tokens_scale = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TokenStats> {
        Ok(TokenStats {
            average_daily_tokens: self.average_daily_tokens,
            average_daily_tokens_scale: self.average_daily_tokens_scale,
            monthly_total_tokens: self.monthly_total_tokens,
            monthly_total_tokens_scale: self.monthly_total_tokens_scale,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TokenStats> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TokenStats::parse(value, mode)
    }
}
impl fmt::Debug for TokenStatsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenStatsBuilder([REDACTED])")
    }
}
impl fmt::Debug for TokenStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokenStats([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009534`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TopicArray {
    #[serde(rename = "action")]
    pub action: String,
    #[serde(rename = "topic")]
    pub topic: Nullable<Vec<TopicObject>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TopicArray {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "topic"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("action", &self.action)?;
        map.serialize_entry("topic", &self.topic)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TopicArray {
    pub fn builder() -> TopicArrayBuilder {
        TopicArrayBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009534";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TopicArrayBuilder {
    action: Option<String>,
    topic: Option<Nullable<Vec<TopicObject>>>,
    extensions: Extensions<JsonValue>,
}
impl TopicArrayBuilder {
    pub fn action(mut self, value: String) -> Self {
        self.action = Some(value);
        self
    }
    pub fn topic(mut self, value: Nullable<Vec<TopicObject>>) -> Self {
        self.topic = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TopicArray> {
        Ok(TopicArray {
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            topic: self
                .topic
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TopicArray> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TopicArray::parse(value, mode)
    }
}
impl fmt::Debug for TopicArrayBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TopicArrayBuilder([REDACTED])")
    }
}
impl fmt::Debug for TopicArray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TopicArray([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009527`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TopicObject {
    #[serde(rename = "topic_name")]
    pub topic_name: String,
    #[serde(rename = "topic_id")]
    pub topic_id: String,
    #[serde(rename = "revision")]
    pub revision: FiniteNumber,
    #[serde(rename = "severity", default)]
    pub severity: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TopicObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["topic_name", "topic_id", "revision", "severity"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("topic_name", &self.topic_name)?;
        map.serialize_entry("topic_id", &self.topic_id)?;
        map.serialize_entry("revision", &self.revision)?;
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TopicObject {
    pub fn builder() -> TopicObjectBuilder {
        TopicObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009527";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TopicObjectBuilder {
    topic_name: Option<String>,
    topic_id: Option<String>,
    revision: Option<FiniteNumber>,
    severity: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl TopicObjectBuilder {
    pub fn topic_name(mut self, value: String) -> Self {
        self.topic_name = Some(value);
        self
    }
    pub fn topic_id(mut self, value: String) -> Self {
        self.topic_id = Some(value);
        self
    }
    pub fn revision(mut self, value: FiniteNumber) -> Self {
        self.revision = Some(value);
        self
    }
    pub fn severity(mut self, value: Optional<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TopicObject> {
        Ok(TopicObject {
            topic_name: self
                .topic_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            topic_id: self
                .topic_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            revision: self
                .revision
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            severity: self.severity,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<TopicObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TopicObject::parse(value, mode)
    }
}
impl fmt::Debug for TopicObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TopicObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for TopicObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TopicObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009539`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ToxicCategory {
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "action")]
    pub action: String,
    #[serde(rename = "severity-by-confidence", default)]
    pub severity_by_confidence: Optional<SeverityByConfidence>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ToxicCategory {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["category", "action", "severity-by-confidence"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("category", &self.category)?;
        map.serialize_entry("action", &self.action)?;
        if !self.severity_by_confidence.is_unset() {
            map.serialize_entry("severity-by-confidence", &self.severity_by_confidence)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ToxicCategory {
    pub fn builder() -> ToxicCategoryBuilder {
        ToxicCategoryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009539";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ToxicCategoryBuilder {
    category: Option<String>,
    action: Option<String>,
    severity_by_confidence: Optional<SeverityByConfidence>,
    extensions: Extensions<JsonValue>,
}
impl ToxicCategoryBuilder {
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn action(mut self, value: String) -> Self {
        self.action = Some(value);
        self
    }
    pub fn severity_by_confidence(mut self, value: Optional<SeverityByConfidence>) -> Self {
        self.severity_by_confidence = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ToxicCategory> {
        Ok(ToxicCategory {
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            severity_by_confidence: self.severity_by_confidence,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ToxicCategory> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ToxicCategory::parse(value, mode)
    }
}
impl fmt::Debug for ToxicCategoryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToxicCategoryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ToxicCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ToxicCategory([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s009504`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UrlCategory {
    #[serde(rename = "member", default)]
    pub member: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UrlCategory {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["member"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.member.is_unset() {
            map.serialize_entry("member", &self.member)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UrlCategory {
    pub fn builder() -> UrlCategoryBuilder {
        UrlCategoryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s009504";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UrlCategoryBuilder {
    member: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl UrlCategoryBuilder {
    pub fn member(mut self, value: Patch<Vec<String>>) -> Self {
        self.member = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UrlCategory> {
        Ok(UrlCategory {
            member: self.member,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<UrlCategory> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UrlCategory::parse(value, mode)
    }
}
impl fmt::Debug for UrlCategoryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlCategoryBuilder([REDACTED])")
    }
}
impl fmt::Debug for UrlCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UrlCategory([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008994`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ViolationSeverityCounts {
    #[serde(rename = "critical", default)]
    pub critical: Optional<FiniteNumber>,
    #[serde(rename = "high", default)]
    pub high: Optional<FiniteNumber>,
    #[serde(rename = "medium", default)]
    pub medium: Optional<FiniteNumber>,
    #[serde(rename = "low", default)]
    pub low: Optional<FiniteNumber>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ViolationSeverityCounts {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["critical", "high", "medium", "low", "total"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.critical.is_unset() {
            map.serialize_entry("critical", &self.critical)?;
        }
        if !self.high.is_unset() {
            map.serialize_entry("high", &self.high)?;
        }
        if !self.medium.is_unset() {
            map.serialize_entry("medium", &self.medium)?;
        }
        if !self.low.is_unset() {
            map.serialize_entry("low", &self.low)?;
        }
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ViolationSeverityCounts {
    pub fn builder() -> ViolationSeverityCountsBuilder {
        ViolationSeverityCountsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008994";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ViolationSeverityCountsBuilder {
    critical: Optional<FiniteNumber>,
    high: Optional<FiniteNumber>,
    medium: Optional<FiniteNumber>,
    low: Optional<FiniteNumber>,
    total: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ViolationSeverityCountsBuilder {
    pub fn critical(mut self, value: Optional<FiniteNumber>) -> Self {
        self.critical = value;
        self
    }
    pub fn high(mut self, value: Optional<FiniteNumber>) -> Self {
        self.high = value;
        self
    }
    pub fn medium(mut self, value: Optional<FiniteNumber>) -> Self {
        self.medium = value;
        self
    }
    pub fn low(mut self, value: Optional<FiniteNumber>) -> Self {
        self.low = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ViolationSeverityCounts> {
        Ok(ViolationSeverityCounts {
            critical: self.critical,
            high: self.high,
            medium: self.medium,
            low: self.low,
            total: self.total,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ViolationSeverityCounts> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ViolationSeverityCounts::parse(value, mode)
    }
}
impl fmt::Debug for ViolationSeverityCountsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationSeverityCountsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ViolationSeverityCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ViolationSeverityCounts([REDACTED])")
    }
}
