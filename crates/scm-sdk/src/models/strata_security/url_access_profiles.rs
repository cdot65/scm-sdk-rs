//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.url_access_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_access_profiles.CredentialEnforcement`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CredentialEnforcement {
    #[serde(rename = "alert", default)]
    pub alert: Patch<Vec<String>>,
    #[serde(rename = "allow", default)]
    pub allow: Patch<Vec<String>>,
    #[serde(rename = "block", default)]
    pub block: Patch<Vec<String>>,
    #[serde(rename = "continue", default)]
    pub r#continue: Patch<Vec<String>>,
    #[serde(rename = "log_severity", default)]
    pub log_severity: Patch<String>,
    #[serde(rename = "mode", default)]
    pub mode: Patch<CredentialEnforcementMode>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CredentialEnforcement {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "alert",
            "allow",
            "block",
            "continue",
            "log_severity",
            "mode",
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
        if !self.alert.is_unset() {
            map.serialize_entry("alert", &self.alert)?;
        }
        if !self.allow.is_unset() {
            map.serialize_entry("allow", &self.allow)?;
        }
        if !self.block.is_unset() {
            map.serialize_entry("block", &self.block)?;
        }
        if !self.r#continue.is_unset() {
            map.serialize_entry("continue", &self.r#continue)?;
        }
        if !self.log_severity.is_unset() {
            map.serialize_entry("log_severity", &self.log_severity)?;
        }
        if !self.mode.is_unset() {
            map.serialize_entry("mode", &self.mode)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CredentialEnforcement {
    pub fn builder() -> CredentialEnforcementBuilder {
        <CredentialEnforcementBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CredentialEnforcementBuilder {
    alert: Patch<Vec<String>>,
    allow: Patch<Vec<String>>,
    block: Patch<Vec<String>>,
    r#continue: Patch<Vec<String>>,
    log_severity: Patch<String>,
    mode: Patch<CredentialEnforcementMode>,
    extensions: Extensions<JsonValue>,
}
impl CredentialEnforcementBuilder {
    pub fn alert(mut self, value: Patch<Vec<String>>) -> Self {
        self.alert = value;
        self
    }
    pub fn allow(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow = value;
        self
    }
    pub fn block(mut self, value: Patch<Vec<String>>) -> Self {
        self.block = value;
        self
    }
    pub fn r#continue(mut self, value: Patch<Vec<String>>) -> Self {
        self.r#continue = value;
        self
    }
    pub fn log_severity(mut self, value: Patch<String>) -> Self {
        self.log_severity = value;
        self
    }
    pub fn mode(mut self, value: Patch<CredentialEnforcementMode>) -> Self {
        self.mode = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CredentialEnforcement> {
        Ok(CredentialEnforcement {
            alert: self.alert,
            allow: self.allow,
            block: self.block,
            r#continue: self.r#continue,
            log_severity: self.log_severity,
            mode: self.mode,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CredentialEnforcementBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CredentialEnforcementBuilder([REDACTED])")
    }
}
impl fmt::Debug for CredentialEnforcement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CredentialEnforcement([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_access_profiles.CredentialEnforcementMode`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CredentialEnforcementMode {
    #[serde(rename = "disabled", default)]
    pub disabled: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "domain_credentials", default)]
    pub domain_credentials: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "group_mapping", default)]
    pub group_mapping: Patch<String>,
    #[serde(rename = "ip_user", default)]
    pub ip_user: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CredentialEnforcementMode {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["disabled", "domain_credentials", "group_mapping", "ip_user"];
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
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.domain_credentials.is_unset() {
            map.serialize_entry("domain_credentials", &self.domain_credentials)?;
        }
        if !self.group_mapping.is_unset() {
            map.serialize_entry("group_mapping", &self.group_mapping)?;
        }
        if !self.ip_user.is_unset() {
            map.serialize_entry("ip_user", &self.ip_user)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CredentialEnforcementMode {
    pub fn builder() -> CredentialEnforcementModeBuilder {
        <CredentialEnforcementModeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CredentialEnforcementModeBuilder {
    disabled: Patch<TypedMap<JsonValue>>,
    domain_credentials: Patch<TypedMap<JsonValue>>,
    group_mapping: Patch<String>,
    ip_user: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl CredentialEnforcementModeBuilder {
    pub fn disabled(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.disabled = value;
        self
    }
    pub fn domain_credentials(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.domain_credentials = value;
        self
    }
    pub fn group_mapping(mut self, value: Patch<String>) -> Self {
        self.group_mapping = value;
        self
    }
    pub fn ip_user(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ip_user = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CredentialEnforcementMode> {
        Ok(CredentialEnforcementMode {
            disabled: self.disabled,
            domain_credentials: self.domain_credentials,
            group_mapping: self.group_mapping,
            ip_user: self.ip_user,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CredentialEnforcementModeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CredentialEnforcementModeBuilder([REDACTED])")
    }
}
impl fmt::Debug for CredentialEnforcementMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CredentialEnforcementMode([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_access_profiles.URLAccessProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct URLAccessProfileBaseModel {
    #[serde(rename = "alert", default)]
    pub alert: Patch<Vec<String>>,
    #[serde(rename = "allow", default)]
    pub allow: Patch<Vec<String>>,
    #[serde(rename = "block", default)]
    pub block: Patch<Vec<String>>,
    #[serde(rename = "cloud_inline_cat", default)]
    pub cloud_inline_cat: Patch<bool>,
    #[serde(rename = "continue", default)]
    pub r#continue: Patch<Vec<String>>,
    #[serde(rename = "credential_enforcement", default)]
    pub credential_enforcement: Patch<CredentialEnforcement>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "local_inline_cat", default)]
    pub local_inline_cat: Patch<bool>,
    #[serde(rename = "log_container_page_only", default)]
    pub log_container_page_only: Patch<bool>,
    #[serde(rename = "log_http_hdr_referer", default)]
    pub log_http_hdr_referer: Patch<bool>,
    #[serde(rename = "log_http_hdr_user_agent", default)]
    pub log_http_hdr_user_agent: Patch<bool>,
    #[serde(rename = "log_http_hdr_xff", default)]
    pub log_http_hdr_xff: Patch<bool>,
    #[serde(rename = "mlav_category_exception", default)]
    pub mlav_category_exception: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "redirect", default)]
    pub redirect: Patch<Vec<String>>,
    #[serde(rename = "safe_search_enforcement", default)]
    pub safe_search_enforcement: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for URLAccessProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "alert",
            "allow",
            "block",
            "cloud_inline_cat",
            "continue",
            "credential_enforcement",
            "description",
            "device",
            "folder",
            "local_inline_cat",
            "log_container_page_only",
            "log_http_hdr_referer",
            "log_http_hdr_user_agent",
            "log_http_hdr_xff",
            "mlav_category_exception",
            "name",
            "redirect",
            "safe_search_enforcement",
            "snippet",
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
        if !self.alert.is_unset() {
            map.serialize_entry("alert", &self.alert)?;
        }
        if !self.allow.is_unset() {
            map.serialize_entry("allow", &self.allow)?;
        }
        if !self.block.is_unset() {
            map.serialize_entry("block", &self.block)?;
        }
        if !self.cloud_inline_cat.is_unset() {
            map.serialize_entry("cloud_inline_cat", &self.cloud_inline_cat)?;
        }
        if !self.r#continue.is_unset() {
            map.serialize_entry("continue", &self.r#continue)?;
        }
        if !self.credential_enforcement.is_unset() {
            map.serialize_entry("credential_enforcement", &self.credential_enforcement)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.local_inline_cat.is_unset() {
            map.serialize_entry("local_inline_cat", &self.local_inline_cat)?;
        }
        if !self.log_container_page_only.is_unset() {
            map.serialize_entry("log_container_page_only", &self.log_container_page_only)?;
        }
        if !self.log_http_hdr_referer.is_unset() {
            map.serialize_entry("log_http_hdr_referer", &self.log_http_hdr_referer)?;
        }
        if !self.log_http_hdr_user_agent.is_unset() {
            map.serialize_entry("log_http_hdr_user_agent", &self.log_http_hdr_user_agent)?;
        }
        if !self.log_http_hdr_xff.is_unset() {
            map.serialize_entry("log_http_hdr_xff", &self.log_http_hdr_xff)?;
        }
        if !self.mlav_category_exception.is_unset() {
            map.serialize_entry("mlav_category_exception", &self.mlav_category_exception)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.redirect.is_unset() {
            map.serialize_entry("redirect", &self.redirect)?;
        }
        if !self.safe_search_enforcement.is_unset() {
            map.serialize_entry("safe_search_enforcement", &self.safe_search_enforcement)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl URLAccessProfileBaseModel {
    pub fn builder() -> URLAccessProfileBaseModelBuilder {
        <URLAccessProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct URLAccessProfileBaseModelBuilder {
    alert: Patch<Vec<String>>,
    allow: Patch<Vec<String>>,
    block: Patch<Vec<String>>,
    cloud_inline_cat: Patch<bool>,
    r#continue: Patch<Vec<String>>,
    credential_enforcement: Patch<CredentialEnforcement>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    local_inline_cat: Patch<bool>,
    log_container_page_only: Patch<bool>,
    log_http_hdr_referer: Patch<bool>,
    log_http_hdr_user_agent: Patch<bool>,
    log_http_hdr_xff: Patch<bool>,
    mlav_category_exception: Patch<Vec<String>>,
    name: Option<String>,
    redirect: Patch<Vec<String>>,
    safe_search_enforcement: Patch<bool>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl URLAccessProfileBaseModelBuilder {
    pub fn alert(mut self, value: Patch<Vec<String>>) -> Self {
        self.alert = value;
        self
    }
    pub fn allow(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow = value;
        self
    }
    pub fn block(mut self, value: Patch<Vec<String>>) -> Self {
        self.block = value;
        self
    }
    pub fn cloud_inline_cat(mut self, value: Patch<bool>) -> Self {
        self.cloud_inline_cat = value;
        self
    }
    pub fn r#continue(mut self, value: Patch<Vec<String>>) -> Self {
        self.r#continue = value;
        self
    }
    pub fn credential_enforcement(mut self, value: Patch<CredentialEnforcement>) -> Self {
        self.credential_enforcement = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn local_inline_cat(mut self, value: Patch<bool>) -> Self {
        self.local_inline_cat = value;
        self
    }
    pub fn log_container_page_only(mut self, value: Patch<bool>) -> Self {
        self.log_container_page_only = value;
        self
    }
    pub fn log_http_hdr_referer(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_referer = value;
        self
    }
    pub fn log_http_hdr_user_agent(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_user_agent = value;
        self
    }
    pub fn log_http_hdr_xff(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_xff = value;
        self
    }
    pub fn mlav_category_exception(mut self, value: Patch<Vec<String>>) -> Self {
        self.mlav_category_exception = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn redirect(mut self, value: Patch<Vec<String>>) -> Self {
        self.redirect = value;
        self
    }
    pub fn safe_search_enforcement(mut self, value: Patch<bool>) -> Self {
        self.safe_search_enforcement = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<URLAccessProfileBaseModel> {
        Ok(URLAccessProfileBaseModel {
            alert: self.alert,
            allow: self.allow,
            block: self.block,
            cloud_inline_cat: self.cloud_inline_cat,
            r#continue: self.r#continue,
            credential_enforcement: self.credential_enforcement,
            description: self.description,
            device: self.device,
            folder: self.folder,
            local_inline_cat: self.local_inline_cat,
            log_container_page_only: self.log_container_page_only,
            log_http_hdr_referer: self.log_http_hdr_referer,
            log_http_hdr_user_agent: self.log_http_hdr_user_agent,
            log_http_hdr_xff: self.log_http_hdr_xff,
            mlav_category_exception: self.mlav_category_exception,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            redirect: self.redirect,
            safe_search_enforcement: self.safe_search_enforcement,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for URLAccessProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLAccessProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for URLAccessProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLAccessProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_access_profiles.URLAccessProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct URLAccessProfileCreateModel {
    #[serde(rename = "alert", default)]
    pub alert: Patch<Vec<String>>,
    #[serde(rename = "allow", default)]
    pub allow: Patch<Vec<String>>,
    #[serde(rename = "block", default)]
    pub block: Patch<Vec<String>>,
    #[serde(rename = "cloud_inline_cat", default)]
    pub cloud_inline_cat: Patch<bool>,
    #[serde(rename = "continue", default)]
    pub r#continue: Patch<Vec<String>>,
    #[serde(rename = "credential_enforcement", default)]
    pub credential_enforcement: Patch<CredentialEnforcement>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "local_inline_cat", default)]
    pub local_inline_cat: Patch<bool>,
    #[serde(rename = "log_container_page_only", default)]
    pub log_container_page_only: Patch<bool>,
    #[serde(rename = "log_http_hdr_referer", default)]
    pub log_http_hdr_referer: Patch<bool>,
    #[serde(rename = "log_http_hdr_user_agent", default)]
    pub log_http_hdr_user_agent: Patch<bool>,
    #[serde(rename = "log_http_hdr_xff", default)]
    pub log_http_hdr_xff: Patch<bool>,
    #[serde(rename = "mlav_category_exception", default)]
    pub mlav_category_exception: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "redirect", default)]
    pub redirect: Patch<Vec<String>>,
    #[serde(rename = "safe_search_enforcement", default)]
    pub safe_search_enforcement: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for URLAccessProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "alert",
            "allow",
            "block",
            "cloud_inline_cat",
            "continue",
            "credential_enforcement",
            "description",
            "device",
            "folder",
            "local_inline_cat",
            "log_container_page_only",
            "log_http_hdr_referer",
            "log_http_hdr_user_agent",
            "log_http_hdr_xff",
            "mlav_category_exception",
            "name",
            "redirect",
            "safe_search_enforcement",
            "snippet",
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
        if !self.alert.is_unset() {
            map.serialize_entry("alert", &self.alert)?;
        }
        if !self.allow.is_unset() {
            map.serialize_entry("allow", &self.allow)?;
        }
        if !self.block.is_unset() {
            map.serialize_entry("block", &self.block)?;
        }
        if !self.cloud_inline_cat.is_unset() {
            map.serialize_entry("cloud_inline_cat", &self.cloud_inline_cat)?;
        }
        if !self.r#continue.is_unset() {
            map.serialize_entry("continue", &self.r#continue)?;
        }
        if !self.credential_enforcement.is_unset() {
            map.serialize_entry("credential_enforcement", &self.credential_enforcement)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.local_inline_cat.is_unset() {
            map.serialize_entry("local_inline_cat", &self.local_inline_cat)?;
        }
        if !self.log_container_page_only.is_unset() {
            map.serialize_entry("log_container_page_only", &self.log_container_page_only)?;
        }
        if !self.log_http_hdr_referer.is_unset() {
            map.serialize_entry("log_http_hdr_referer", &self.log_http_hdr_referer)?;
        }
        if !self.log_http_hdr_user_agent.is_unset() {
            map.serialize_entry("log_http_hdr_user_agent", &self.log_http_hdr_user_agent)?;
        }
        if !self.log_http_hdr_xff.is_unset() {
            map.serialize_entry("log_http_hdr_xff", &self.log_http_hdr_xff)?;
        }
        if !self.mlav_category_exception.is_unset() {
            map.serialize_entry("mlav_category_exception", &self.mlav_category_exception)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.redirect.is_unset() {
            map.serialize_entry("redirect", &self.redirect)?;
        }
        if !self.safe_search_enforcement.is_unset() {
            map.serialize_entry("safe_search_enforcement", &self.safe_search_enforcement)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl URLAccessProfileCreateModel {
    pub fn builder() -> URLAccessProfileCreateModelBuilder {
        <URLAccessProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct URLAccessProfileCreateModelBuilder {
    alert: Patch<Vec<String>>,
    allow: Patch<Vec<String>>,
    block: Patch<Vec<String>>,
    cloud_inline_cat: Patch<bool>,
    r#continue: Patch<Vec<String>>,
    credential_enforcement: Patch<CredentialEnforcement>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    local_inline_cat: Patch<bool>,
    log_container_page_only: Patch<bool>,
    log_http_hdr_referer: Patch<bool>,
    log_http_hdr_user_agent: Patch<bool>,
    log_http_hdr_xff: Patch<bool>,
    mlav_category_exception: Patch<Vec<String>>,
    name: Option<String>,
    redirect: Patch<Vec<String>>,
    safe_search_enforcement: Patch<bool>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl URLAccessProfileCreateModelBuilder {
    pub fn alert(mut self, value: Patch<Vec<String>>) -> Self {
        self.alert = value;
        self
    }
    pub fn allow(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow = value;
        self
    }
    pub fn block(mut self, value: Patch<Vec<String>>) -> Self {
        self.block = value;
        self
    }
    pub fn cloud_inline_cat(mut self, value: Patch<bool>) -> Self {
        self.cloud_inline_cat = value;
        self
    }
    pub fn r#continue(mut self, value: Patch<Vec<String>>) -> Self {
        self.r#continue = value;
        self
    }
    pub fn credential_enforcement(mut self, value: Patch<CredentialEnforcement>) -> Self {
        self.credential_enforcement = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn local_inline_cat(mut self, value: Patch<bool>) -> Self {
        self.local_inline_cat = value;
        self
    }
    pub fn log_container_page_only(mut self, value: Patch<bool>) -> Self {
        self.log_container_page_only = value;
        self
    }
    pub fn log_http_hdr_referer(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_referer = value;
        self
    }
    pub fn log_http_hdr_user_agent(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_user_agent = value;
        self
    }
    pub fn log_http_hdr_xff(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_xff = value;
        self
    }
    pub fn mlav_category_exception(mut self, value: Patch<Vec<String>>) -> Self {
        self.mlav_category_exception = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn redirect(mut self, value: Patch<Vec<String>>) -> Self {
        self.redirect = value;
        self
    }
    pub fn safe_search_enforcement(mut self, value: Patch<bool>) -> Self {
        self.safe_search_enforcement = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<URLAccessProfileCreateModel> {
        Ok(URLAccessProfileCreateModel {
            alert: self.alert,
            allow: self.allow,
            block: self.block,
            cloud_inline_cat: self.cloud_inline_cat,
            r#continue: self.r#continue,
            credential_enforcement: self.credential_enforcement,
            description: self.description,
            device: self.device,
            folder: self.folder,
            local_inline_cat: self.local_inline_cat,
            log_container_page_only: self.log_container_page_only,
            log_http_hdr_referer: self.log_http_hdr_referer,
            log_http_hdr_user_agent: self.log_http_hdr_user_agent,
            log_http_hdr_xff: self.log_http_hdr_xff,
            mlav_category_exception: self.mlav_category_exception,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            redirect: self.redirect,
            safe_search_enforcement: self.safe_search_enforcement,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for URLAccessProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLAccessProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for URLAccessProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLAccessProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_access_profiles.URLAccessProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct URLAccessProfileResponseModel {
    #[serde(rename = "alert", default)]
    pub alert: Patch<Vec<String>>,
    #[serde(rename = "allow", default)]
    pub allow: Patch<Vec<String>>,
    #[serde(rename = "block", default)]
    pub block: Patch<Vec<String>>,
    #[serde(rename = "cloud_inline_cat", default)]
    pub cloud_inline_cat: Patch<bool>,
    #[serde(rename = "continue", default)]
    pub r#continue: Patch<Vec<String>>,
    #[serde(rename = "credential_enforcement", default)]
    pub credential_enforcement: Patch<CredentialEnforcement>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "local_inline_cat", default)]
    pub local_inline_cat: Patch<bool>,
    #[serde(rename = "log_container_page_only", default)]
    pub log_container_page_only: Patch<bool>,
    #[serde(rename = "log_http_hdr_referer", default)]
    pub log_http_hdr_referer: Patch<bool>,
    #[serde(rename = "log_http_hdr_user_agent", default)]
    pub log_http_hdr_user_agent: Patch<bool>,
    #[serde(rename = "log_http_hdr_xff", default)]
    pub log_http_hdr_xff: Patch<bool>,
    #[serde(rename = "mlav_category_exception", default)]
    pub mlav_category_exception: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "redirect", default)]
    pub redirect: Patch<Vec<String>>,
    #[serde(rename = "safe_search_enforcement", default)]
    pub safe_search_enforcement: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for URLAccessProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "alert",
            "allow",
            "block",
            "cloud_inline_cat",
            "continue",
            "credential_enforcement",
            "description",
            "device",
            "folder",
            "id",
            "local_inline_cat",
            "log_container_page_only",
            "log_http_hdr_referer",
            "log_http_hdr_user_agent",
            "log_http_hdr_xff",
            "mlav_category_exception",
            "name",
            "redirect",
            "safe_search_enforcement",
            "snippet",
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
        if !self.alert.is_unset() {
            map.serialize_entry("alert", &self.alert)?;
        }
        if !self.allow.is_unset() {
            map.serialize_entry("allow", &self.allow)?;
        }
        if !self.block.is_unset() {
            map.serialize_entry("block", &self.block)?;
        }
        if !self.cloud_inline_cat.is_unset() {
            map.serialize_entry("cloud_inline_cat", &self.cloud_inline_cat)?;
        }
        if !self.r#continue.is_unset() {
            map.serialize_entry("continue", &self.r#continue)?;
        }
        if !self.credential_enforcement.is_unset() {
            map.serialize_entry("credential_enforcement", &self.credential_enforcement)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.local_inline_cat.is_unset() {
            map.serialize_entry("local_inline_cat", &self.local_inline_cat)?;
        }
        if !self.log_container_page_only.is_unset() {
            map.serialize_entry("log_container_page_only", &self.log_container_page_only)?;
        }
        if !self.log_http_hdr_referer.is_unset() {
            map.serialize_entry("log_http_hdr_referer", &self.log_http_hdr_referer)?;
        }
        if !self.log_http_hdr_user_agent.is_unset() {
            map.serialize_entry("log_http_hdr_user_agent", &self.log_http_hdr_user_agent)?;
        }
        if !self.log_http_hdr_xff.is_unset() {
            map.serialize_entry("log_http_hdr_xff", &self.log_http_hdr_xff)?;
        }
        if !self.mlav_category_exception.is_unset() {
            map.serialize_entry("mlav_category_exception", &self.mlav_category_exception)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.redirect.is_unset() {
            map.serialize_entry("redirect", &self.redirect)?;
        }
        if !self.safe_search_enforcement.is_unset() {
            map.serialize_entry("safe_search_enforcement", &self.safe_search_enforcement)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl URLAccessProfileResponseModel {
    pub fn builder() -> URLAccessProfileResponseModelBuilder {
        <URLAccessProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct URLAccessProfileResponseModelBuilder {
    alert: Patch<Vec<String>>,
    allow: Patch<Vec<String>>,
    block: Patch<Vec<String>>,
    cloud_inline_cat: Patch<bool>,
    r#continue: Patch<Vec<String>>,
    credential_enforcement: Patch<CredentialEnforcement>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    local_inline_cat: Patch<bool>,
    log_container_page_only: Patch<bool>,
    log_http_hdr_referer: Patch<bool>,
    log_http_hdr_user_agent: Patch<bool>,
    log_http_hdr_xff: Patch<bool>,
    mlav_category_exception: Patch<Vec<String>>,
    name: Option<String>,
    redirect: Patch<Vec<String>>,
    safe_search_enforcement: Patch<bool>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl URLAccessProfileResponseModelBuilder {
    pub fn alert(mut self, value: Patch<Vec<String>>) -> Self {
        self.alert = value;
        self
    }
    pub fn allow(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow = value;
        self
    }
    pub fn block(mut self, value: Patch<Vec<String>>) -> Self {
        self.block = value;
        self
    }
    pub fn cloud_inline_cat(mut self, value: Patch<bool>) -> Self {
        self.cloud_inline_cat = value;
        self
    }
    pub fn r#continue(mut self, value: Patch<Vec<String>>) -> Self {
        self.r#continue = value;
        self
    }
    pub fn credential_enforcement(mut self, value: Patch<CredentialEnforcement>) -> Self {
        self.credential_enforcement = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn local_inline_cat(mut self, value: Patch<bool>) -> Self {
        self.local_inline_cat = value;
        self
    }
    pub fn log_container_page_only(mut self, value: Patch<bool>) -> Self {
        self.log_container_page_only = value;
        self
    }
    pub fn log_http_hdr_referer(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_referer = value;
        self
    }
    pub fn log_http_hdr_user_agent(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_user_agent = value;
        self
    }
    pub fn log_http_hdr_xff(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_xff = value;
        self
    }
    pub fn mlav_category_exception(mut self, value: Patch<Vec<String>>) -> Self {
        self.mlav_category_exception = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn redirect(mut self, value: Patch<Vec<String>>) -> Self {
        self.redirect = value;
        self
    }
    pub fn safe_search_enforcement(mut self, value: Patch<bool>) -> Self {
        self.safe_search_enforcement = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<URLAccessProfileResponseModel> {
        Ok(URLAccessProfileResponseModel {
            alert: self.alert,
            allow: self.allow,
            block: self.block,
            cloud_inline_cat: self.cloud_inline_cat,
            r#continue: self.r#continue,
            credential_enforcement: self.credential_enforcement,
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            local_inline_cat: self.local_inline_cat,
            log_container_page_only: self.log_container_page_only,
            log_http_hdr_referer: self.log_http_hdr_referer,
            log_http_hdr_user_agent: self.log_http_hdr_user_agent,
            log_http_hdr_xff: self.log_http_hdr_xff,
            mlav_category_exception: self.mlav_category_exception,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            redirect: self.redirect,
            safe_search_enforcement: self.safe_search_enforcement,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for URLAccessProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLAccessProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for URLAccessProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLAccessProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_access_profiles.URLAccessProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct URLAccessProfileUpdateModel {
    #[serde(rename = "alert", default)]
    pub alert: Patch<Vec<String>>,
    #[serde(rename = "allow", default)]
    pub allow: Patch<Vec<String>>,
    #[serde(rename = "block", default)]
    pub block: Patch<Vec<String>>,
    #[serde(rename = "cloud_inline_cat", default)]
    pub cloud_inline_cat: Patch<bool>,
    #[serde(rename = "continue", default)]
    pub r#continue: Patch<Vec<String>>,
    #[serde(rename = "credential_enforcement", default)]
    pub credential_enforcement: Patch<CredentialEnforcement>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "local_inline_cat", default)]
    pub local_inline_cat: Patch<bool>,
    #[serde(rename = "log_container_page_only", default)]
    pub log_container_page_only: Patch<bool>,
    #[serde(rename = "log_http_hdr_referer", default)]
    pub log_http_hdr_referer: Patch<bool>,
    #[serde(rename = "log_http_hdr_user_agent", default)]
    pub log_http_hdr_user_agent: Patch<bool>,
    #[serde(rename = "log_http_hdr_xff", default)]
    pub log_http_hdr_xff: Patch<bool>,
    #[serde(rename = "mlav_category_exception", default)]
    pub mlav_category_exception: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "redirect", default)]
    pub redirect: Patch<Vec<String>>,
    #[serde(rename = "safe_search_enforcement", default)]
    pub safe_search_enforcement: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for URLAccessProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "alert",
            "allow",
            "block",
            "cloud_inline_cat",
            "continue",
            "credential_enforcement",
            "description",
            "device",
            "folder",
            "id",
            "local_inline_cat",
            "log_container_page_only",
            "log_http_hdr_referer",
            "log_http_hdr_user_agent",
            "log_http_hdr_xff",
            "mlav_category_exception",
            "name",
            "redirect",
            "safe_search_enforcement",
            "snippet",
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
        if !self.alert.is_unset() {
            map.serialize_entry("alert", &self.alert)?;
        }
        if !self.allow.is_unset() {
            map.serialize_entry("allow", &self.allow)?;
        }
        if !self.block.is_unset() {
            map.serialize_entry("block", &self.block)?;
        }
        if !self.cloud_inline_cat.is_unset() {
            map.serialize_entry("cloud_inline_cat", &self.cloud_inline_cat)?;
        }
        if !self.r#continue.is_unset() {
            map.serialize_entry("continue", &self.r#continue)?;
        }
        if !self.credential_enforcement.is_unset() {
            map.serialize_entry("credential_enforcement", &self.credential_enforcement)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.local_inline_cat.is_unset() {
            map.serialize_entry("local_inline_cat", &self.local_inline_cat)?;
        }
        if !self.log_container_page_only.is_unset() {
            map.serialize_entry("log_container_page_only", &self.log_container_page_only)?;
        }
        if !self.log_http_hdr_referer.is_unset() {
            map.serialize_entry("log_http_hdr_referer", &self.log_http_hdr_referer)?;
        }
        if !self.log_http_hdr_user_agent.is_unset() {
            map.serialize_entry("log_http_hdr_user_agent", &self.log_http_hdr_user_agent)?;
        }
        if !self.log_http_hdr_xff.is_unset() {
            map.serialize_entry("log_http_hdr_xff", &self.log_http_hdr_xff)?;
        }
        if !self.mlav_category_exception.is_unset() {
            map.serialize_entry("mlav_category_exception", &self.mlav_category_exception)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.redirect.is_unset() {
            map.serialize_entry("redirect", &self.redirect)?;
        }
        if !self.safe_search_enforcement.is_unset() {
            map.serialize_entry("safe_search_enforcement", &self.safe_search_enforcement)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl URLAccessProfileUpdateModel {
    pub fn builder() -> URLAccessProfileUpdateModelBuilder {
        <URLAccessProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct URLAccessProfileUpdateModelBuilder {
    alert: Patch<Vec<String>>,
    allow: Patch<Vec<String>>,
    block: Patch<Vec<String>>,
    cloud_inline_cat: Patch<bool>,
    r#continue: Patch<Vec<String>>,
    credential_enforcement: Patch<CredentialEnforcement>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    local_inline_cat: Patch<bool>,
    log_container_page_only: Patch<bool>,
    log_http_hdr_referer: Patch<bool>,
    log_http_hdr_user_agent: Patch<bool>,
    log_http_hdr_xff: Patch<bool>,
    mlav_category_exception: Patch<Vec<String>>,
    name: Option<String>,
    redirect: Patch<Vec<String>>,
    safe_search_enforcement: Patch<bool>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl URLAccessProfileUpdateModelBuilder {
    pub fn alert(mut self, value: Patch<Vec<String>>) -> Self {
        self.alert = value;
        self
    }
    pub fn allow(mut self, value: Patch<Vec<String>>) -> Self {
        self.allow = value;
        self
    }
    pub fn block(mut self, value: Patch<Vec<String>>) -> Self {
        self.block = value;
        self
    }
    pub fn cloud_inline_cat(mut self, value: Patch<bool>) -> Self {
        self.cloud_inline_cat = value;
        self
    }
    pub fn r#continue(mut self, value: Patch<Vec<String>>) -> Self {
        self.r#continue = value;
        self
    }
    pub fn credential_enforcement(mut self, value: Patch<CredentialEnforcement>) -> Self {
        self.credential_enforcement = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn local_inline_cat(mut self, value: Patch<bool>) -> Self {
        self.local_inline_cat = value;
        self
    }
    pub fn log_container_page_only(mut self, value: Patch<bool>) -> Self {
        self.log_container_page_only = value;
        self
    }
    pub fn log_http_hdr_referer(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_referer = value;
        self
    }
    pub fn log_http_hdr_user_agent(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_user_agent = value;
        self
    }
    pub fn log_http_hdr_xff(mut self, value: Patch<bool>) -> Self {
        self.log_http_hdr_xff = value;
        self
    }
    pub fn mlav_category_exception(mut self, value: Patch<Vec<String>>) -> Self {
        self.mlav_category_exception = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn redirect(mut self, value: Patch<Vec<String>>) -> Self {
        self.redirect = value;
        self
    }
    pub fn safe_search_enforcement(mut self, value: Patch<bool>) -> Self {
        self.safe_search_enforcement = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<URLAccessProfileUpdateModel> {
        Ok(URLAccessProfileUpdateModel {
            alert: self.alert,
            allow: self.allow,
            block: self.block,
            cloud_inline_cat: self.cloud_inline_cat,
            r#continue: self.r#continue,
            credential_enforcement: self.credential_enforcement,
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            local_inline_cat: self.local_inline_cat,
            log_container_page_only: self.log_container_page_only,
            log_http_hdr_referer: self.log_http_hdr_referer,
            log_http_hdr_user_agent: self.log_http_hdr_user_agent,
            log_http_hdr_xff: self.log_http_hdr_xff,
            mlav_category_exception: self.mlav_category_exception,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            redirect: self.redirect,
            safe_search_enforcement: self.safe_search_enforcement,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for URLAccessProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLAccessProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for URLAccessProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLAccessProfileUpdateModel([REDACTED])")
    }
}
