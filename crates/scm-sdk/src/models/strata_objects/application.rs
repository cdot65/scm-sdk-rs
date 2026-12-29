//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.application`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, OpenValue, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationDefault {
    #[serde(rename = "ident_by_icmp6_type", default)]
    pub ident_by_icmp6_type: Patch<ApplicationIcmpType>,
    #[serde(rename = "ident_by_icmp_type", default)]
    pub ident_by_icmp_type: Patch<ApplicationIcmpType>,
    #[serde(rename = "ident_by_ip_protocol", default)]
    pub ident_by_ip_protocol: Patch<String>,
    #[serde(rename = "port", default)]
    pub port: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationDefault {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ident_by_icmp6_type",
            "ident_by_icmp_type",
            "ident_by_ip_protocol",
            "port",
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
        if !self.ident_by_icmp6_type.is_unset() {
            map.serialize_entry("ident_by_icmp6_type", &self.ident_by_icmp6_type)?;
        }
        if !self.ident_by_icmp_type.is_unset() {
            map.serialize_entry("ident_by_icmp_type", &self.ident_by_icmp_type)?;
        }
        if !self.ident_by_ip_protocol.is_unset() {
            map.serialize_entry("ident_by_ip_protocol", &self.ident_by_ip_protocol)?;
        }
        if !self.port.is_unset() {
            map.serialize_entry("port", &self.port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationDefault {
    pub fn builder() -> ApplicationDefaultBuilder {
        <ApplicationDefaultBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationDefaultBuilder {
    ident_by_icmp6_type: Patch<ApplicationIcmpType>,
    ident_by_icmp_type: Patch<ApplicationIcmpType>,
    ident_by_ip_protocol: Patch<String>,
    port: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationDefaultBuilder {
    pub fn ident_by_icmp6_type(mut self, value: Patch<ApplicationIcmpType>) -> Self {
        self.ident_by_icmp6_type = value;
        self
    }
    pub fn ident_by_icmp_type(mut self, value: Patch<ApplicationIcmpType>) -> Self {
        self.ident_by_icmp_type = value;
        self
    }
    pub fn ident_by_ip_protocol(mut self, value: Patch<String>) -> Self {
        self.ident_by_ip_protocol = value;
        self
    }
    pub fn port(mut self, value: Patch<Vec<String>>) -> Self {
        self.port = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationDefault> {
        Ok(ApplicationDefault {
            ident_by_icmp6_type: self.ident_by_icmp6_type,
            ident_by_icmp_type: self.ident_by_icmp_type,
            ident_by_ip_protocol: self.ident_by_ip_protocol,
            port: self.port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationDefaultBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationDefaultBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationDefault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationDefault([REDACTED])")
    }
}

/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationIcmpType {
    #[serde(rename = "code", default)]
    pub code: Patch<String>,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationIcmpType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["code", "type"];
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
        if !self.code.is_unset() {
            map.serialize_entry("code", &self.code)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationIcmpType {
    pub fn builder() -> ApplicationIcmpTypeBuilder {
        <ApplicationIcmpTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationIcmpTypeBuilder {
    code: Patch<String>,
    r#type: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationIcmpTypeBuilder {
    pub fn code(mut self, value: Patch<String>) -> Self {
        self.code = value;
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationIcmpType> {
        Ok(ApplicationIcmpType {
            code: self.code,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationIcmpTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationIcmpTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationIcmpType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationIcmpType([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationSignature.scope`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApplicationSignatureScope {
    ProtocolDataUnit,
    Session,
    Unknown(String),
}
impl ApplicationSignatureScope {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ProtocolDataUnit => "protocol-data-unit",
            Self::Session => "session",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for ApplicationSignatureScope {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ApplicationSignatureScope {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "protocol-data-unit" => Self::ProtocolDataUnit,
            "session" => Self::Session,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ApplicationSignatureScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationSignatureScope([REDACTED])")
    }
}

/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationSignature {
    #[serde(rename = "and_condition", default)]
    pub and_condition: Patch<Vec<ApplicationSignatureAndCondition>>,
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "order_free", default)]
    pub order_free: Patch<bool>,
    #[serde(rename = "scope", default)]
    pub scope: Patch<ApplicationSignatureScope>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationSignature {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["and_condition", "comment", "name", "order_free", "scope"];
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
        if !self.and_condition.is_unset() {
            map.serialize_entry("and_condition", &self.and_condition)?;
        }
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.order_free.is_unset() {
            map.serialize_entry("order_free", &self.order_free)?;
        }
        if !self.scope.is_unset() {
            map.serialize_entry("scope", &self.scope)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationSignature {
    pub fn builder() -> ApplicationSignatureBuilder {
        <ApplicationSignatureBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationSignatureBuilder {
    and_condition: Patch<Vec<ApplicationSignatureAndCondition>>,
    comment: Patch<String>,
    name: Option<String>,
    order_free: Patch<bool>,
    scope: Patch<ApplicationSignatureScope>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationSignatureBuilder {
    pub fn and_condition(mut self, value: Patch<Vec<ApplicationSignatureAndCondition>>) -> Self {
        self.and_condition = value;
        self
    }
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn order_free(mut self, value: Patch<bool>) -> Self {
        self.order_free = value;
        self
    }
    pub fn scope(mut self, value: Patch<ApplicationSignatureScope>) -> Self {
        self.scope = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationSignature> {
        Ok(ApplicationSignature {
            and_condition: self.and_condition,
            comment: self.comment,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            order_free: self.order_free,
            scope: self.scope,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationSignatureBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationSignatureBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationSignature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationSignature([REDACTED])")
    }
}

/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationSignatureAndCondition {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "or_condition", default)]
    pub or_condition: Patch<Vec<ApplicationSignatureOrCondition>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationSignatureAndCondition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "or_condition"];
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
        if !self.or_condition.is_unset() {
            map.serialize_entry("or_condition", &self.or_condition)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationSignatureAndCondition {
    pub fn builder() -> ApplicationSignatureAndConditionBuilder {
        <ApplicationSignatureAndConditionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationSignatureAndConditionBuilder {
    name: Option<String>,
    or_condition: Patch<Vec<ApplicationSignatureOrCondition>>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationSignatureAndConditionBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn or_condition(mut self, value: Patch<Vec<ApplicationSignatureOrCondition>>) -> Self {
        self.or_condition = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationSignatureAndCondition> {
        Ok(ApplicationSignatureAndCondition {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            or_condition: self.or_condition,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationSignatureAndConditionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationSignatureAndConditionBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationSignatureAndCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationSignatureAndCondition([REDACTED])")
    }
}

/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationSignatureOrCondition {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "operator")]
    pub operator: TypedMap<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationSignatureOrCondition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "operator"];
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
        map.serialize_entry("operator", &self.operator)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationSignatureOrCondition {
    pub fn builder() -> ApplicationSignatureOrConditionBuilder {
        <ApplicationSignatureOrConditionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationSignatureOrConditionBuilder {
    name: Option<String>,
    operator: Option<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationSignatureOrConditionBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn operator(mut self, value: TypedMap<JsonValue>) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationSignatureOrCondition> {
        Ok(ApplicationSignatureOrCondition {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            operator: self
                .operator
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationSignatureOrConditionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationSignatureOrConditionBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationSignatureOrCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationSignatureOrCondition([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationBaseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationBaseModel {
    #[serde(rename = "able_to_transfer_file", default)]
    pub able_to_transfer_file: Patch<bool>,
    #[serde(rename = "alg_disable_capability", default)]
    pub alg_disable_capability: Patch<String>,
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "consume_big_bandwidth", default)]
    pub consume_big_bandwidth: Patch<bool>,
    #[serde(rename = "data_ident", default)]
    pub data_ident: Patch<bool>,
    #[serde(rename = "default", default)]
    pub default: Patch<ApplicationDefault>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "evasive_behavior", default)]
    pub evasive_behavior: Patch<bool>,
    #[serde(rename = "file_type_ident", default)]
    pub file_type_ident: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerability", default)]
    pub has_known_vulnerability: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_appid_caching", default)]
    pub no_appid_caching: Patch<bool>,
    #[serde(rename = "parent_app", default)]
    pub parent_app: Patch<String>,
    #[serde(rename = "pervasive_use", default)]
    pub pervasive_use: Patch<bool>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk")]
    pub risk: i64,
    #[serde(rename = "signature", default)]
    pub signature: Patch<Vec<ApplicationSignature>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory")]
    pub subcategory: String,
    #[serde(rename = "tcp_half_closed_timeout", default)]
    pub tcp_half_closed_timeout: Patch<i64>,
    #[serde(rename = "tcp_time_wait_timeout", default)]
    pub tcp_time_wait_timeout: Patch<i64>,
    #[serde(rename = "tcp_timeout", default)]
    pub tcp_timeout: Patch<i64>,
    #[serde(rename = "technology")]
    pub technology: String,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "tunnel_applications", default)]
    pub tunnel_applications: Patch<bool>,
    #[serde(rename = "tunnel_other_application", default)]
    pub tunnel_other_application: Patch<bool>,
    #[serde(rename = "udp_timeout", default)]
    pub udp_timeout: Patch<i64>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(rename = "virus_ident", default)]
    pub virus_ident: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "able_to_transfer_file",
            "alg_disable_capability",
            "category",
            "consume_big_bandwidth",
            "data_ident",
            "default",
            "description",
            "device",
            "evasive_behavior",
            "file_type_ident",
            "folder",
            "has_known_vulnerability",
            "name",
            "no_appid_caching",
            "parent_app",
            "pervasive_use",
            "prone_to_misuse",
            "risk",
            "signature",
            "snippet",
            "subcategory",
            "tcp_half_closed_timeout",
            "tcp_time_wait_timeout",
            "tcp_timeout",
            "technology",
            "timeout",
            "tunnel_applications",
            "tunnel_other_application",
            "udp_timeout",
            "used_by_malware",
            "virus_ident",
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
        if !self.able_to_transfer_file.is_unset() {
            map.serialize_entry("able_to_transfer_file", &self.able_to_transfer_file)?;
        }
        if !self.alg_disable_capability.is_unset() {
            map.serialize_entry("alg_disable_capability", &self.alg_disable_capability)?;
        }
        map.serialize_entry("category", &self.category)?;
        if !self.consume_big_bandwidth.is_unset() {
            map.serialize_entry("consume_big_bandwidth", &self.consume_big_bandwidth)?;
        }
        if !self.data_ident.is_unset() {
            map.serialize_entry("data_ident", &self.data_ident)?;
        }
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.evasive_behavior.is_unset() {
            map.serialize_entry("evasive_behavior", &self.evasive_behavior)?;
        }
        if !self.file_type_ident.is_unset() {
            map.serialize_entry("file_type_ident", &self.file_type_ident)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.has_known_vulnerability.is_unset() {
            map.serialize_entry("has_known_vulnerability", &self.has_known_vulnerability)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.no_appid_caching.is_unset() {
            map.serialize_entry("no_appid_caching", &self.no_appid_caching)?;
        }
        if !self.parent_app.is_unset() {
            map.serialize_entry("parent_app", &self.parent_app)?;
        }
        if !self.pervasive_use.is_unset() {
            map.serialize_entry("pervasive_use", &self.pervasive_use)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        map.serialize_entry("risk", &self.risk)?;
        if !self.signature.is_unset() {
            map.serialize_entry("signature", &self.signature)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("subcategory", &self.subcategory)?;
        if !self.tcp_half_closed_timeout.is_unset() {
            map.serialize_entry("tcp_half_closed_timeout", &self.tcp_half_closed_timeout)?;
        }
        if !self.tcp_time_wait_timeout.is_unset() {
            map.serialize_entry("tcp_time_wait_timeout", &self.tcp_time_wait_timeout)?;
        }
        if !self.tcp_timeout.is_unset() {
            map.serialize_entry("tcp_timeout", &self.tcp_timeout)?;
        }
        map.serialize_entry("technology", &self.technology)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.tunnel_applications.is_unset() {
            map.serialize_entry("tunnel_applications", &self.tunnel_applications)?;
        }
        if !self.tunnel_other_application.is_unset() {
            map.serialize_entry("tunnel_other_application", &self.tunnel_other_application)?;
        }
        if !self.udp_timeout.is_unset() {
            map.serialize_entry("udp_timeout", &self.udp_timeout)?;
        }
        if !self.used_by_malware.is_unset() {
            map.serialize_entry("used_by_malware", &self.used_by_malware)?;
        }
        if !self.virus_ident.is_unset() {
            map.serialize_entry("virus_ident", &self.virus_ident)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationBaseModel {
    pub fn builder() -> ApplicationBaseModelBuilder {
        <ApplicationBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationBaseModelBuilder {
    able_to_transfer_file: Patch<bool>,
    alg_disable_capability: Patch<String>,
    category: Option<String>,
    consume_big_bandwidth: Patch<bool>,
    data_ident: Patch<bool>,
    default: Patch<ApplicationDefault>,
    description: Patch<String>,
    device: Patch<String>,
    evasive_behavior: Patch<bool>,
    file_type_ident: Patch<bool>,
    folder: Patch<String>,
    has_known_vulnerability: Patch<bool>,
    name: Option<String>,
    no_appid_caching: Patch<bool>,
    parent_app: Patch<String>,
    pervasive_use: Patch<bool>,
    prone_to_misuse: Patch<bool>,
    risk: Option<i64>,
    signature: Patch<Vec<ApplicationSignature>>,
    snippet: Patch<String>,
    subcategory: Option<String>,
    tcp_half_closed_timeout: Patch<i64>,
    tcp_time_wait_timeout: Patch<i64>,
    tcp_timeout: Patch<i64>,
    technology: Option<String>,
    timeout: Patch<i64>,
    tunnel_applications: Patch<bool>,
    tunnel_other_application: Patch<bool>,
    udp_timeout: Patch<i64>,
    used_by_malware: Patch<bool>,
    virus_ident: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationBaseModelBuilder {
    pub fn able_to_transfer_file(mut self, value: Patch<bool>) -> Self {
        self.able_to_transfer_file = value;
        self
    }
    pub fn alg_disable_capability(mut self, value: Patch<String>) -> Self {
        self.alg_disable_capability = value;
        self
    }
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn consume_big_bandwidth(mut self, value: Patch<bool>) -> Self {
        self.consume_big_bandwidth = value;
        self
    }
    pub fn data_ident(mut self, value: Patch<bool>) -> Self {
        self.data_ident = value;
        self
    }
    pub fn default(mut self, value: Patch<ApplicationDefault>) -> Self {
        self.default = value;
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
    pub fn evasive_behavior(mut self, value: Patch<bool>) -> Self {
        self.evasive_behavior = value;
        self
    }
    pub fn file_type_ident(mut self, value: Patch<bool>) -> Self {
        self.file_type_ident = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn has_known_vulnerability(mut self, value: Patch<bool>) -> Self {
        self.has_known_vulnerability = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn no_appid_caching(mut self, value: Patch<bool>) -> Self {
        self.no_appid_caching = value;
        self
    }
    pub fn parent_app(mut self, value: Patch<String>) -> Self {
        self.parent_app = value;
        self
    }
    pub fn pervasive_use(mut self, value: Patch<bool>) -> Self {
        self.pervasive_use = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: i64) -> Self {
        self.risk = Some(value);
        self
    }
    pub fn signature(mut self, value: Patch<Vec<ApplicationSignature>>) -> Self {
        self.signature = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: String) -> Self {
        self.subcategory = Some(value);
        self
    }
    pub fn tcp_half_closed_timeout(mut self, value: Patch<i64>) -> Self {
        self.tcp_half_closed_timeout = value;
        self
    }
    pub fn tcp_time_wait_timeout(mut self, value: Patch<i64>) -> Self {
        self.tcp_time_wait_timeout = value;
        self
    }
    pub fn tcp_timeout(mut self, value: Patch<i64>) -> Self {
        self.tcp_timeout = value;
        self
    }
    pub fn technology(mut self, value: String) -> Self {
        self.technology = Some(value);
        self
    }
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn tunnel_applications(mut self, value: Patch<bool>) -> Self {
        self.tunnel_applications = value;
        self
    }
    pub fn tunnel_other_application(mut self, value: Patch<bool>) -> Self {
        self.tunnel_other_application = value;
        self
    }
    pub fn udp_timeout(mut self, value: Patch<i64>) -> Self {
        self.udp_timeout = value;
        self
    }
    pub fn used_by_malware(mut self, value: Patch<bool>) -> Self {
        self.used_by_malware = value;
        self
    }
    pub fn virus_ident(mut self, value: Patch<bool>) -> Self {
        self.virus_ident = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationBaseModel> {
        Ok(ApplicationBaseModel {
            able_to_transfer_file: self.able_to_transfer_file,
            alg_disable_capability: self.alg_disable_capability,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            consume_big_bandwidth: self.consume_big_bandwidth,
            data_ident: self.data_ident,
            default: self.default,
            description: self.description,
            device: self.device,
            evasive_behavior: self.evasive_behavior,
            file_type_ident: self.file_type_ident,
            folder: self.folder,
            has_known_vulnerability: self.has_known_vulnerability,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_appid_caching: self.no_appid_caching,
            parent_app: self.parent_app,
            pervasive_use: self.pervasive_use,
            prone_to_misuse: self.prone_to_misuse,
            risk: self
                .risk
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            signature: self.signature,
            snippet: self.snippet,
            subcategory: self
                .subcategory
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tcp_half_closed_timeout: self.tcp_half_closed_timeout,
            tcp_time_wait_timeout: self.tcp_time_wait_timeout,
            tcp_timeout: self.tcp_timeout,
            technology: self
                .technology
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            tunnel_applications: self.tunnel_applications,
            tunnel_other_application: self.tunnel_other_application,
            udp_timeout: self.udp_timeout,
            used_by_malware: self.used_by_malware,
            virus_ident: self.virus_ident,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationCreateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationCreateModel {
    #[serde(rename = "able_to_transfer_file", default)]
    pub able_to_transfer_file: Patch<bool>,
    #[serde(rename = "alg_disable_capability", default)]
    pub alg_disable_capability: Patch<String>,
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "consume_big_bandwidth", default)]
    pub consume_big_bandwidth: Patch<bool>,
    #[serde(rename = "data_ident", default)]
    pub data_ident: Patch<bool>,
    #[serde(rename = "default", default)]
    pub default: Patch<ApplicationDefault>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "evasive_behavior", default)]
    pub evasive_behavior: Patch<bool>,
    #[serde(rename = "file_type_ident", default)]
    pub file_type_ident: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerability", default)]
    pub has_known_vulnerability: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_appid_caching", default)]
    pub no_appid_caching: Patch<bool>,
    #[serde(rename = "parent_app", default)]
    pub parent_app: Patch<String>,
    #[serde(rename = "pervasive_use", default)]
    pub pervasive_use: Patch<bool>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk")]
    pub risk: i64,
    #[serde(rename = "signature", default)]
    pub signature: Patch<Vec<ApplicationSignature>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory")]
    pub subcategory: String,
    #[serde(rename = "tcp_half_closed_timeout", default)]
    pub tcp_half_closed_timeout: Patch<i64>,
    #[serde(rename = "tcp_time_wait_timeout", default)]
    pub tcp_time_wait_timeout: Patch<i64>,
    #[serde(rename = "tcp_timeout", default)]
    pub tcp_timeout: Patch<i64>,
    #[serde(rename = "technology")]
    pub technology: String,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "tunnel_applications", default)]
    pub tunnel_applications: Patch<bool>,
    #[serde(rename = "tunnel_other_application", default)]
    pub tunnel_other_application: Patch<bool>,
    #[serde(rename = "udp_timeout", default)]
    pub udp_timeout: Patch<i64>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(rename = "virus_ident", default)]
    pub virus_ident: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "able_to_transfer_file",
            "alg_disable_capability",
            "category",
            "consume_big_bandwidth",
            "data_ident",
            "default",
            "description",
            "device",
            "evasive_behavior",
            "file_type_ident",
            "folder",
            "has_known_vulnerability",
            "name",
            "no_appid_caching",
            "parent_app",
            "pervasive_use",
            "prone_to_misuse",
            "risk",
            "signature",
            "snippet",
            "subcategory",
            "tcp_half_closed_timeout",
            "tcp_time_wait_timeout",
            "tcp_timeout",
            "technology",
            "timeout",
            "tunnel_applications",
            "tunnel_other_application",
            "udp_timeout",
            "used_by_malware",
            "virus_ident",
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
        if !self.able_to_transfer_file.is_unset() {
            map.serialize_entry("able_to_transfer_file", &self.able_to_transfer_file)?;
        }
        if !self.alg_disable_capability.is_unset() {
            map.serialize_entry("alg_disable_capability", &self.alg_disable_capability)?;
        }
        map.serialize_entry("category", &self.category)?;
        if !self.consume_big_bandwidth.is_unset() {
            map.serialize_entry("consume_big_bandwidth", &self.consume_big_bandwidth)?;
        }
        if !self.data_ident.is_unset() {
            map.serialize_entry("data_ident", &self.data_ident)?;
        }
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.evasive_behavior.is_unset() {
            map.serialize_entry("evasive_behavior", &self.evasive_behavior)?;
        }
        if !self.file_type_ident.is_unset() {
            map.serialize_entry("file_type_ident", &self.file_type_ident)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.has_known_vulnerability.is_unset() {
            map.serialize_entry("has_known_vulnerability", &self.has_known_vulnerability)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.no_appid_caching.is_unset() {
            map.serialize_entry("no_appid_caching", &self.no_appid_caching)?;
        }
        if !self.parent_app.is_unset() {
            map.serialize_entry("parent_app", &self.parent_app)?;
        }
        if !self.pervasive_use.is_unset() {
            map.serialize_entry("pervasive_use", &self.pervasive_use)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        map.serialize_entry("risk", &self.risk)?;
        if !self.signature.is_unset() {
            map.serialize_entry("signature", &self.signature)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("subcategory", &self.subcategory)?;
        if !self.tcp_half_closed_timeout.is_unset() {
            map.serialize_entry("tcp_half_closed_timeout", &self.tcp_half_closed_timeout)?;
        }
        if !self.tcp_time_wait_timeout.is_unset() {
            map.serialize_entry("tcp_time_wait_timeout", &self.tcp_time_wait_timeout)?;
        }
        if !self.tcp_timeout.is_unset() {
            map.serialize_entry("tcp_timeout", &self.tcp_timeout)?;
        }
        map.serialize_entry("technology", &self.technology)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.tunnel_applications.is_unset() {
            map.serialize_entry("tunnel_applications", &self.tunnel_applications)?;
        }
        if !self.tunnel_other_application.is_unset() {
            map.serialize_entry("tunnel_other_application", &self.tunnel_other_application)?;
        }
        if !self.udp_timeout.is_unset() {
            map.serialize_entry("udp_timeout", &self.udp_timeout)?;
        }
        if !self.used_by_malware.is_unset() {
            map.serialize_entry("used_by_malware", &self.used_by_malware)?;
        }
        if !self.virus_ident.is_unset() {
            map.serialize_entry("virus_ident", &self.virus_ident)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationCreateModel {
    pub fn builder() -> ApplicationCreateModelBuilder {
        <ApplicationCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationCreateModelBuilder {
    able_to_transfer_file: Patch<bool>,
    alg_disable_capability: Patch<String>,
    category: Option<String>,
    consume_big_bandwidth: Patch<bool>,
    data_ident: Patch<bool>,
    default: Patch<ApplicationDefault>,
    description: Patch<String>,
    device: Patch<String>,
    evasive_behavior: Patch<bool>,
    file_type_ident: Patch<bool>,
    folder: Patch<String>,
    has_known_vulnerability: Patch<bool>,
    name: Option<String>,
    no_appid_caching: Patch<bool>,
    parent_app: Patch<String>,
    pervasive_use: Patch<bool>,
    prone_to_misuse: Patch<bool>,
    risk: Option<i64>,
    signature: Patch<Vec<ApplicationSignature>>,
    snippet: Patch<String>,
    subcategory: Option<String>,
    tcp_half_closed_timeout: Patch<i64>,
    tcp_time_wait_timeout: Patch<i64>,
    tcp_timeout: Patch<i64>,
    technology: Option<String>,
    timeout: Patch<i64>,
    tunnel_applications: Patch<bool>,
    tunnel_other_application: Patch<bool>,
    udp_timeout: Patch<i64>,
    used_by_malware: Patch<bool>,
    virus_ident: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationCreateModelBuilder {
    pub fn able_to_transfer_file(mut self, value: Patch<bool>) -> Self {
        self.able_to_transfer_file = value;
        self
    }
    pub fn alg_disable_capability(mut self, value: Patch<String>) -> Self {
        self.alg_disable_capability = value;
        self
    }
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn consume_big_bandwidth(mut self, value: Patch<bool>) -> Self {
        self.consume_big_bandwidth = value;
        self
    }
    pub fn data_ident(mut self, value: Patch<bool>) -> Self {
        self.data_ident = value;
        self
    }
    pub fn default(mut self, value: Patch<ApplicationDefault>) -> Self {
        self.default = value;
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
    pub fn evasive_behavior(mut self, value: Patch<bool>) -> Self {
        self.evasive_behavior = value;
        self
    }
    pub fn file_type_ident(mut self, value: Patch<bool>) -> Self {
        self.file_type_ident = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn has_known_vulnerability(mut self, value: Patch<bool>) -> Self {
        self.has_known_vulnerability = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn no_appid_caching(mut self, value: Patch<bool>) -> Self {
        self.no_appid_caching = value;
        self
    }
    pub fn parent_app(mut self, value: Patch<String>) -> Self {
        self.parent_app = value;
        self
    }
    pub fn pervasive_use(mut self, value: Patch<bool>) -> Self {
        self.pervasive_use = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: i64) -> Self {
        self.risk = Some(value);
        self
    }
    pub fn signature(mut self, value: Patch<Vec<ApplicationSignature>>) -> Self {
        self.signature = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: String) -> Self {
        self.subcategory = Some(value);
        self
    }
    pub fn tcp_half_closed_timeout(mut self, value: Patch<i64>) -> Self {
        self.tcp_half_closed_timeout = value;
        self
    }
    pub fn tcp_time_wait_timeout(mut self, value: Patch<i64>) -> Self {
        self.tcp_time_wait_timeout = value;
        self
    }
    pub fn tcp_timeout(mut self, value: Patch<i64>) -> Self {
        self.tcp_timeout = value;
        self
    }
    pub fn technology(mut self, value: String) -> Self {
        self.technology = Some(value);
        self
    }
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn tunnel_applications(mut self, value: Patch<bool>) -> Self {
        self.tunnel_applications = value;
        self
    }
    pub fn tunnel_other_application(mut self, value: Patch<bool>) -> Self {
        self.tunnel_other_application = value;
        self
    }
    pub fn udp_timeout(mut self, value: Patch<i64>) -> Self {
        self.udp_timeout = value;
        self
    }
    pub fn used_by_malware(mut self, value: Patch<bool>) -> Self {
        self.used_by_malware = value;
        self
    }
    pub fn virus_ident(mut self, value: Patch<bool>) -> Self {
        self.virus_ident = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationCreateModel> {
        Ok(ApplicationCreateModel {
            able_to_transfer_file: self.able_to_transfer_file,
            alg_disable_capability: self.alg_disable_capability,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            consume_big_bandwidth: self.consume_big_bandwidth,
            data_ident: self.data_ident,
            default: self.default,
            description: self.description,
            device: self.device,
            evasive_behavior: self.evasive_behavior,
            file_type_ident: self.file_type_ident,
            folder: self.folder,
            has_known_vulnerability: self.has_known_vulnerability,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_appid_caching: self.no_appid_caching,
            parent_app: self.parent_app,
            pervasive_use: self.pervasive_use,
            prone_to_misuse: self.prone_to_misuse,
            risk: self
                .risk
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            signature: self.signature,
            snippet: self.snippet,
            subcategory: self
                .subcategory
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tcp_half_closed_timeout: self.tcp_half_closed_timeout,
            tcp_time_wait_timeout: self.tcp_time_wait_timeout,
            tcp_timeout: self.tcp_timeout,
            technology: self
                .technology
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            tunnel_applications: self.tunnel_applications,
            tunnel_other_application: self.tunnel_other_application,
            udp_timeout: self.udp_timeout,
            used_by_malware: self.used_by_malware,
            virus_ident: self.virus_ident,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationCreateModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationResponseModel.tag`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ApplicationResponseModelTag {
    Map(TypedMap<JsonValue>),
    List(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for ApplicationResponseModelTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationResponseModelTag([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationResponseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationResponseModel {
    #[serde(rename = "able_to_transfer_file", default)]
    pub able_to_transfer_file: Patch<OpenValue<bool>>,
    #[serde(rename = "alg_disable_capability", default)]
    pub alg_disable_capability: Patch<OpenValue<String>>,
    #[serde(rename = "base_appid", default)]
    pub base_appid: Patch<String>,
    #[serde(rename = "can_disable", default)]
    pub can_disable: Patch<bool>,
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "consume_big_bandwidth", default)]
    pub consume_big_bandwidth: Patch<OpenValue<bool>>,
    #[serde(rename = "container", default)]
    pub container: Patch<String>,
    #[serde(rename = "data_ident", default)]
    pub data_ident: Patch<OpenValue<bool>>,
    #[serde(rename = "default", default)]
    pub default: Patch<OpenValue<ApplicationDefault>>,
    #[serde(rename = "depends_on", default)]
    pub depends_on: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "evasive", default)]
    pub evasive: Patch<OpenValue<bool>>,
    #[serde(rename = "evasive_behavior", default)]
    pub evasive_behavior: Patch<OpenValue<bool>>,
    #[serde(rename = "excessive_bandwidth_use", default)]
    pub excessive_bandwidth_use: Patch<OpenValue<bool>>,
    #[serde(rename = "file_type_ident", default)]
    pub file_type_ident: Patch<OpenValue<bool>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "functional_appids", default)]
    pub functional_appids: Patch<Vec<String>>,
    #[serde(rename = "functional_type", default)]
    pub functional_type: Patch<String>,
    #[serde(rename = "has_known_vulnerabilities", default)]
    pub has_known_vulnerabilities: Patch<OpenValue<bool>>,
    #[serde(rename = "has_known_vulnerability", default)]
    pub has_known_vulnerability: Patch<OpenValue<bool>>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "ident_by_ip_protocol", default)]
    pub ident_by_ip_protocol: Patch<OpenValue<String>>,
    #[serde(rename = "implicit_use_applications", default)]
    pub implicit_use_applications: Patch<Vec<String>>,
    #[serde(rename = "is_data_breaches", default)]
    pub is_data_breaches: Patch<bool>,
    #[serde(rename = "is_hipaa", default)]
    pub is_hipaa: Patch<bool>,
    #[serde(rename = "is_ip_based_restrictions", default)]
    pub is_ip_based_restrictions: Patch<bool>,
    #[serde(rename = "is_poor_financial_viability", default)]
    pub is_poor_financial_viability: Patch<bool>,
    #[serde(rename = "is_poor_terms_of_service", default)]
    pub is_poor_terms_of_service: Patch<bool>,
    #[serde(rename = "is_saas", default)]
    pub is_saas: Patch<bool>,
    #[serde(rename = "is_soc1", default)]
    pub is_soc1: Patch<bool>,
    #[serde(rename = "is_soc2", default)]
    pub is_soc2: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "new_appid", default)]
    pub new_appid: Patch<String>,
    #[serde(rename = "no_appid_caching", default)]
    pub no_appid_caching: Patch<OpenValue<bool>>,
    #[serde(rename = "no_certifications", default)]
    pub no_certifications: Patch<OpenValue<bool>>,
    #[serde(rename = "parent_app", default)]
    pub parent_app: Patch<OpenValue<String>>,
    #[serde(rename = "pervasive", default)]
    pub pervasive: Patch<OpenValue<bool>>,
    #[serde(rename = "pervasive_use", default)]
    pub pervasive_use: Patch<OpenValue<bool>>,
    #[serde(rename = "ports", default)]
    pub ports: Patch<OpenValue<Vec<String>>>,
    #[serde(rename = "product_name", default)]
    pub product_name: Patch<String>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(
        rename = "risk",
        deserialize_with = "super::super::support::deserialize_i64_or_string"
    )]
    pub risk: i64,
    #[serde(rename = "signature", default)]
    pub signature: Patch<OpenValue<Vec<ApplicationSignature>>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory", default)]
    pub subcategory: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<ApplicationResponseModelTag>,
    #[serde(rename = "tcp_half_closed_timeout", default)]
    pub tcp_half_closed_timeout: Patch<OpenValue<i64>>,
    #[serde(rename = "tcp_time_wait_timeout", default)]
    pub tcp_time_wait_timeout: Patch<OpenValue<i64>>,
    #[serde(rename = "tcp_timeout", default)]
    pub tcp_timeout: Patch<OpenValue<i64>>,
    #[serde(rename = "technology", default)]
    pub technology: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<OpenValue<i64>>,
    #[serde(rename = "transfers_files", default)]
    pub transfers_files: Patch<OpenValue<bool>>,
    #[serde(rename = "tunnel_applications", default)]
    pub tunnel_applications: Patch<OpenValue<bool>>,
    #[serde(rename = "tunnel_other_application", default)]
    pub tunnel_other_application: Patch<OpenValue<bool>>,
    #[serde(rename = "tunnels_other_apps", default)]
    pub tunnels_other_apps: Patch<OpenValue<bool>>,
    #[serde(rename = "udp_timeout", default)]
    pub udp_timeout: Patch<OpenValue<i64>>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(rename = "virus_ident", default)]
    pub virus_ident: Patch<OpenValue<bool>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "able_to_transfer_file",
            "alg_disable_capability",
            "base_appid",
            "can_disable",
            "category",
            "consume_big_bandwidth",
            "container",
            "data_ident",
            "default",
            "depends_on",
            "description",
            "device",
            "evasive",
            "evasive_behavior",
            "excessive_bandwidth_use",
            "file_type_ident",
            "folder",
            "functional_appids",
            "functional_type",
            "has_known_vulnerabilities",
            "has_known_vulnerability",
            "id",
            "ident_by_ip_protocol",
            "implicit_use_applications",
            "is_data_breaches",
            "is_hipaa",
            "is_ip_based_restrictions",
            "is_poor_financial_viability",
            "is_poor_terms_of_service",
            "is_saas",
            "is_soc1",
            "is_soc2",
            "name",
            "new_appid",
            "no_appid_caching",
            "no_certifications",
            "parent_app",
            "pervasive",
            "pervasive_use",
            "ports",
            "product_name",
            "prone_to_misuse",
            "risk",
            "signature",
            "snippet",
            "subcategory",
            "tag",
            "tcp_half_closed_timeout",
            "tcp_time_wait_timeout",
            "tcp_timeout",
            "technology",
            "timeout",
            "transfers_files",
            "tunnel_applications",
            "tunnel_other_application",
            "tunnels_other_apps",
            "udp_timeout",
            "used_by_malware",
            "virus_ident",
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
        if !self.able_to_transfer_file.is_unset() {
            map.serialize_entry("able_to_transfer_file", &self.able_to_transfer_file)?;
        }
        if !self.alg_disable_capability.is_unset() {
            map.serialize_entry("alg_disable_capability", &self.alg_disable_capability)?;
        }
        if !self.base_appid.is_unset() {
            map.serialize_entry("base_appid", &self.base_appid)?;
        }
        if !self.can_disable.is_unset() {
            map.serialize_entry("can_disable", &self.can_disable)?;
        }
        map.serialize_entry("category", &self.category)?;
        if !self.consume_big_bandwidth.is_unset() {
            map.serialize_entry("consume_big_bandwidth", &self.consume_big_bandwidth)?;
        }
        if !self.container.is_unset() {
            map.serialize_entry("container", &self.container)?;
        }
        if !self.data_ident.is_unset() {
            map.serialize_entry("data_ident", &self.data_ident)?;
        }
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.depends_on.is_unset() {
            map.serialize_entry("depends_on", &self.depends_on)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.evasive.is_unset() {
            map.serialize_entry("evasive", &self.evasive)?;
        }
        if !self.evasive_behavior.is_unset() {
            map.serialize_entry("evasive_behavior", &self.evasive_behavior)?;
        }
        if !self.excessive_bandwidth_use.is_unset() {
            map.serialize_entry("excessive_bandwidth_use", &self.excessive_bandwidth_use)?;
        }
        if !self.file_type_ident.is_unset() {
            map.serialize_entry("file_type_ident", &self.file_type_ident)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.functional_appids.is_unset() {
            map.serialize_entry("functional_appids", &self.functional_appids)?;
        }
        if !self.functional_type.is_unset() {
            map.serialize_entry("functional_type", &self.functional_type)?;
        }
        if !self.has_known_vulnerabilities.is_unset() {
            map.serialize_entry("has_known_vulnerabilities", &self.has_known_vulnerabilities)?;
        }
        if !self.has_known_vulnerability.is_unset() {
            map.serialize_entry("has_known_vulnerability", &self.has_known_vulnerability)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.ident_by_ip_protocol.is_unset() {
            map.serialize_entry("ident_by_ip_protocol", &self.ident_by_ip_protocol)?;
        }
        if !self.implicit_use_applications.is_unset() {
            map.serialize_entry("implicit_use_applications", &self.implicit_use_applications)?;
        }
        if !self.is_data_breaches.is_unset() {
            map.serialize_entry("is_data_breaches", &self.is_data_breaches)?;
        }
        if !self.is_hipaa.is_unset() {
            map.serialize_entry("is_hipaa", &self.is_hipaa)?;
        }
        if !self.is_ip_based_restrictions.is_unset() {
            map.serialize_entry("is_ip_based_restrictions", &self.is_ip_based_restrictions)?;
        }
        if !self.is_poor_financial_viability.is_unset() {
            map.serialize_entry(
                "is_poor_financial_viability",
                &self.is_poor_financial_viability,
            )?;
        }
        if !self.is_poor_terms_of_service.is_unset() {
            map.serialize_entry("is_poor_terms_of_service", &self.is_poor_terms_of_service)?;
        }
        if !self.is_saas.is_unset() {
            map.serialize_entry("is_saas", &self.is_saas)?;
        }
        if !self.is_soc1.is_unset() {
            map.serialize_entry("is_soc1", &self.is_soc1)?;
        }
        if !self.is_soc2.is_unset() {
            map.serialize_entry("is_soc2", &self.is_soc2)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.new_appid.is_unset() {
            map.serialize_entry("new_appid", &self.new_appid)?;
        }
        if !self.no_appid_caching.is_unset() {
            map.serialize_entry("no_appid_caching", &self.no_appid_caching)?;
        }
        if !self.no_certifications.is_unset() {
            map.serialize_entry("no_certifications", &self.no_certifications)?;
        }
        if !self.parent_app.is_unset() {
            map.serialize_entry("parent_app", &self.parent_app)?;
        }
        if !self.pervasive.is_unset() {
            map.serialize_entry("pervasive", &self.pervasive)?;
        }
        if !self.pervasive_use.is_unset() {
            map.serialize_entry("pervasive_use", &self.pervasive_use)?;
        }
        if !self.ports.is_unset() {
            map.serialize_entry("ports", &self.ports)?;
        }
        if !self.product_name.is_unset() {
            map.serialize_entry("product_name", &self.product_name)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        map.serialize_entry("risk", &self.risk)?;
        if !self.signature.is_unset() {
            map.serialize_entry("signature", &self.signature)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.subcategory.is_unset() {
            map.serialize_entry("subcategory", &self.subcategory)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.tcp_half_closed_timeout.is_unset() {
            map.serialize_entry("tcp_half_closed_timeout", &self.tcp_half_closed_timeout)?;
        }
        if !self.tcp_time_wait_timeout.is_unset() {
            map.serialize_entry("tcp_time_wait_timeout", &self.tcp_time_wait_timeout)?;
        }
        if !self.tcp_timeout.is_unset() {
            map.serialize_entry("tcp_timeout", &self.tcp_timeout)?;
        }
        if !self.technology.is_unset() {
            map.serialize_entry("technology", &self.technology)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.transfers_files.is_unset() {
            map.serialize_entry("transfers_files", &self.transfers_files)?;
        }
        if !self.tunnel_applications.is_unset() {
            map.serialize_entry("tunnel_applications", &self.tunnel_applications)?;
        }
        if !self.tunnel_other_application.is_unset() {
            map.serialize_entry("tunnel_other_application", &self.tunnel_other_application)?;
        }
        if !self.tunnels_other_apps.is_unset() {
            map.serialize_entry("tunnels_other_apps", &self.tunnels_other_apps)?;
        }
        if !self.udp_timeout.is_unset() {
            map.serialize_entry("udp_timeout", &self.udp_timeout)?;
        }
        if !self.used_by_malware.is_unset() {
            map.serialize_entry("used_by_malware", &self.used_by_malware)?;
        }
        if !self.virus_ident.is_unset() {
            map.serialize_entry("virus_ident", &self.virus_ident)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationResponseModel {
    pub fn builder() -> ApplicationResponseModelBuilder {
        <ApplicationResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationResponseModelBuilder {
    able_to_transfer_file: Patch<OpenValue<bool>>,
    alg_disable_capability: Patch<OpenValue<String>>,
    base_appid: Patch<String>,
    can_disable: Patch<bool>,
    category: Option<String>,
    consume_big_bandwidth: Patch<OpenValue<bool>>,
    container: Patch<String>,
    data_ident: Patch<OpenValue<bool>>,
    default: Patch<OpenValue<ApplicationDefault>>,
    depends_on: Patch<Vec<String>>,
    description: Patch<String>,
    device: Patch<String>,
    evasive: Patch<OpenValue<bool>>,
    evasive_behavior: Patch<OpenValue<bool>>,
    excessive_bandwidth_use: Patch<OpenValue<bool>>,
    file_type_ident: Patch<OpenValue<bool>>,
    folder: Patch<String>,
    functional_appids: Patch<Vec<String>>,
    functional_type: Patch<String>,
    has_known_vulnerabilities: Patch<OpenValue<bool>>,
    has_known_vulnerability: Patch<OpenValue<bool>>,
    id: Patch<String>,
    ident_by_ip_protocol: Patch<OpenValue<String>>,
    implicit_use_applications: Patch<Vec<String>>,
    is_data_breaches: Patch<bool>,
    is_hipaa: Patch<bool>,
    is_ip_based_restrictions: Patch<bool>,
    is_poor_financial_viability: Patch<bool>,
    is_poor_terms_of_service: Patch<bool>,
    is_saas: Patch<bool>,
    is_soc1: Patch<bool>,
    is_soc2: Patch<bool>,
    name: Option<String>,
    new_appid: Patch<String>,
    no_appid_caching: Patch<OpenValue<bool>>,
    no_certifications: Patch<OpenValue<bool>>,
    parent_app: Patch<OpenValue<String>>,
    pervasive: Patch<OpenValue<bool>>,
    pervasive_use: Patch<OpenValue<bool>>,
    ports: Patch<OpenValue<Vec<String>>>,
    product_name: Patch<String>,
    prone_to_misuse: Patch<bool>,
    risk: Option<i64>,
    signature: Patch<OpenValue<Vec<ApplicationSignature>>>,
    snippet: Patch<String>,
    subcategory: Patch<String>,
    tag: Patch<ApplicationResponseModelTag>,
    tcp_half_closed_timeout: Patch<OpenValue<i64>>,
    tcp_time_wait_timeout: Patch<OpenValue<i64>>,
    tcp_timeout: Patch<OpenValue<i64>>,
    technology: Patch<String>,
    timeout: Patch<OpenValue<i64>>,
    transfers_files: Patch<OpenValue<bool>>,
    tunnel_applications: Patch<OpenValue<bool>>,
    tunnel_other_application: Patch<OpenValue<bool>>,
    tunnels_other_apps: Patch<OpenValue<bool>>,
    udp_timeout: Patch<OpenValue<i64>>,
    used_by_malware: Patch<bool>,
    virus_ident: Patch<OpenValue<bool>>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationResponseModelBuilder {
    pub fn able_to_transfer_file(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.able_to_transfer_file = value;
        self
    }
    pub fn alg_disable_capability(mut self, value: Patch<OpenValue<String>>) -> Self {
        self.alg_disable_capability = value;
        self
    }
    pub fn base_appid(mut self, value: Patch<String>) -> Self {
        self.base_appid = value;
        self
    }
    pub fn can_disable(mut self, value: Patch<bool>) -> Self {
        self.can_disable = value;
        self
    }
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn consume_big_bandwidth(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.consume_big_bandwidth = value;
        self
    }
    pub fn container(mut self, value: Patch<String>) -> Self {
        self.container = value;
        self
    }
    pub fn data_ident(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.data_ident = value;
        self
    }
    pub fn default(mut self, value: Patch<OpenValue<ApplicationDefault>>) -> Self {
        self.default = value;
        self
    }
    pub fn depends_on(mut self, value: Patch<Vec<String>>) -> Self {
        self.depends_on = value;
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
    pub fn evasive(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.evasive = value;
        self
    }
    pub fn evasive_behavior(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.evasive_behavior = value;
        self
    }
    pub fn excessive_bandwidth_use(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.excessive_bandwidth_use = value;
        self
    }
    pub fn file_type_ident(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.file_type_ident = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn functional_appids(mut self, value: Patch<Vec<String>>) -> Self {
        self.functional_appids = value;
        self
    }
    pub fn functional_type(mut self, value: Patch<String>) -> Self {
        self.functional_type = value;
        self
    }
    pub fn has_known_vulnerabilities(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.has_known_vulnerabilities = value;
        self
    }
    pub fn has_known_vulnerability(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.has_known_vulnerability = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn ident_by_ip_protocol(mut self, value: Patch<OpenValue<String>>) -> Self {
        self.ident_by_ip_protocol = value;
        self
    }
    pub fn implicit_use_applications(mut self, value: Patch<Vec<String>>) -> Self {
        self.implicit_use_applications = value;
        self
    }
    pub fn is_data_breaches(mut self, value: Patch<bool>) -> Self {
        self.is_data_breaches = value;
        self
    }
    pub fn is_hipaa(mut self, value: Patch<bool>) -> Self {
        self.is_hipaa = value;
        self
    }
    pub fn is_ip_based_restrictions(mut self, value: Patch<bool>) -> Self {
        self.is_ip_based_restrictions = value;
        self
    }
    pub fn is_poor_financial_viability(mut self, value: Patch<bool>) -> Self {
        self.is_poor_financial_viability = value;
        self
    }
    pub fn is_poor_terms_of_service(mut self, value: Patch<bool>) -> Self {
        self.is_poor_terms_of_service = value;
        self
    }
    pub fn is_saas(mut self, value: Patch<bool>) -> Self {
        self.is_saas = value;
        self
    }
    pub fn is_soc1(mut self, value: Patch<bool>) -> Self {
        self.is_soc1 = value;
        self
    }
    pub fn is_soc2(mut self, value: Patch<bool>) -> Self {
        self.is_soc2 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn new_appid(mut self, value: Patch<String>) -> Self {
        self.new_appid = value;
        self
    }
    pub fn no_appid_caching(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.no_appid_caching = value;
        self
    }
    pub fn no_certifications(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.no_certifications = value;
        self
    }
    pub fn parent_app(mut self, value: Patch<OpenValue<String>>) -> Self {
        self.parent_app = value;
        self
    }
    pub fn pervasive(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.pervasive = value;
        self
    }
    pub fn pervasive_use(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.pervasive_use = value;
        self
    }
    pub fn ports(mut self, value: Patch<OpenValue<Vec<String>>>) -> Self {
        self.ports = value;
        self
    }
    pub fn product_name(mut self, value: Patch<String>) -> Self {
        self.product_name = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: i64) -> Self {
        self.risk = Some(value);
        self
    }
    pub fn signature(mut self, value: Patch<OpenValue<Vec<ApplicationSignature>>>) -> Self {
        self.signature = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: Patch<String>) -> Self {
        self.subcategory = value;
        self
    }
    pub fn tag(mut self, value: Patch<ApplicationResponseModelTag>) -> Self {
        self.tag = value;
        self
    }
    pub fn tcp_half_closed_timeout(mut self, value: Patch<OpenValue<i64>>) -> Self {
        self.tcp_half_closed_timeout = value;
        self
    }
    pub fn tcp_time_wait_timeout(mut self, value: Patch<OpenValue<i64>>) -> Self {
        self.tcp_time_wait_timeout = value;
        self
    }
    pub fn tcp_timeout(mut self, value: Patch<OpenValue<i64>>) -> Self {
        self.tcp_timeout = value;
        self
    }
    pub fn technology(mut self, value: Patch<String>) -> Self {
        self.technology = value;
        self
    }
    pub fn timeout(mut self, value: Patch<OpenValue<i64>>) -> Self {
        self.timeout = value;
        self
    }
    pub fn transfers_files(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.transfers_files = value;
        self
    }
    pub fn tunnel_applications(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.tunnel_applications = value;
        self
    }
    pub fn tunnel_other_application(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.tunnel_other_application = value;
        self
    }
    pub fn tunnels_other_apps(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.tunnels_other_apps = value;
        self
    }
    pub fn udp_timeout(mut self, value: Patch<OpenValue<i64>>) -> Self {
        self.udp_timeout = value;
        self
    }
    pub fn used_by_malware(mut self, value: Patch<bool>) -> Self {
        self.used_by_malware = value;
        self
    }
    pub fn virus_ident(mut self, value: Patch<OpenValue<bool>>) -> Self {
        self.virus_ident = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationResponseModel> {
        Ok(ApplicationResponseModel {
            able_to_transfer_file: self.able_to_transfer_file,
            alg_disable_capability: self.alg_disable_capability,
            base_appid: self.base_appid,
            can_disable: self.can_disable,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            consume_big_bandwidth: self.consume_big_bandwidth,
            container: self.container,
            data_ident: self.data_ident,
            default: self.default,
            depends_on: self.depends_on,
            description: self.description,
            device: self.device,
            evasive: self.evasive,
            evasive_behavior: self.evasive_behavior,
            excessive_bandwidth_use: self.excessive_bandwidth_use,
            file_type_ident: self.file_type_ident,
            folder: self.folder,
            functional_appids: self.functional_appids,
            functional_type: self.functional_type,
            has_known_vulnerabilities: self.has_known_vulnerabilities,
            has_known_vulnerability: self.has_known_vulnerability,
            id: self.id,
            ident_by_ip_protocol: self.ident_by_ip_protocol,
            implicit_use_applications: self.implicit_use_applications,
            is_data_breaches: self.is_data_breaches,
            is_hipaa: self.is_hipaa,
            is_ip_based_restrictions: self.is_ip_based_restrictions,
            is_poor_financial_viability: self.is_poor_financial_viability,
            is_poor_terms_of_service: self.is_poor_terms_of_service,
            is_saas: self.is_saas,
            is_soc1: self.is_soc1,
            is_soc2: self.is_soc2,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            new_appid: self.new_appid,
            no_appid_caching: self.no_appid_caching,
            no_certifications: self.no_certifications,
            parent_app: self.parent_app,
            pervasive: self.pervasive,
            pervasive_use: self.pervasive_use,
            ports: self.ports,
            product_name: self.product_name,
            prone_to_misuse: self.prone_to_misuse,
            risk: self
                .risk
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            signature: self.signature,
            snippet: self.snippet,
            subcategory: self.subcategory,
            tag: self.tag,
            tcp_half_closed_timeout: self.tcp_half_closed_timeout,
            tcp_time_wait_timeout: self.tcp_time_wait_timeout,
            tcp_timeout: self.tcp_timeout,
            technology: self.technology,
            timeout: self.timeout,
            transfers_files: self.transfers_files,
            tunnel_applications: self.tunnel_applications,
            tunnel_other_application: self.tunnel_other_application,
            tunnels_other_apps: self.tunnels_other_apps,
            udp_timeout: self.udp_timeout,
            used_by_malware: self.used_by_malware,
            virus_ident: self.virus_ident,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationUpdateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationUpdateModel {
    #[serde(rename = "able_to_transfer_file", default)]
    pub able_to_transfer_file: Patch<bool>,
    #[serde(rename = "alg_disable_capability", default)]
    pub alg_disable_capability: Patch<String>,
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "consume_big_bandwidth", default)]
    pub consume_big_bandwidth: Patch<bool>,
    #[serde(rename = "data_ident", default)]
    pub data_ident: Patch<bool>,
    #[serde(rename = "default", default)]
    pub default: Patch<ApplicationDefault>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "evasive_behavior", default)]
    pub evasive_behavior: Patch<bool>,
    #[serde(rename = "file_type_ident", default)]
    pub file_type_ident: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerability", default)]
    pub has_known_vulnerability: Patch<bool>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_appid_caching", default)]
    pub no_appid_caching: Patch<bool>,
    #[serde(rename = "parent_app", default)]
    pub parent_app: Patch<String>,
    #[serde(rename = "pervasive_use", default)]
    pub pervasive_use: Patch<bool>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk")]
    pub risk: i64,
    #[serde(rename = "signature", default)]
    pub signature: Patch<Vec<ApplicationSignature>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory")]
    pub subcategory: String,
    #[serde(rename = "tcp_half_closed_timeout", default)]
    pub tcp_half_closed_timeout: Patch<i64>,
    #[serde(rename = "tcp_time_wait_timeout", default)]
    pub tcp_time_wait_timeout: Patch<i64>,
    #[serde(rename = "tcp_timeout", default)]
    pub tcp_timeout: Patch<i64>,
    #[serde(rename = "technology")]
    pub technology: String,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "tunnel_applications", default)]
    pub tunnel_applications: Patch<bool>,
    #[serde(rename = "tunnel_other_application", default)]
    pub tunnel_other_application: Patch<bool>,
    #[serde(rename = "udp_timeout", default)]
    pub udp_timeout: Patch<i64>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(rename = "virus_ident", default)]
    pub virus_ident: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "able_to_transfer_file",
            "alg_disable_capability",
            "category",
            "consume_big_bandwidth",
            "data_ident",
            "default",
            "description",
            "device",
            "evasive_behavior",
            "file_type_ident",
            "folder",
            "has_known_vulnerability",
            "id",
            "name",
            "no_appid_caching",
            "parent_app",
            "pervasive_use",
            "prone_to_misuse",
            "risk",
            "signature",
            "snippet",
            "subcategory",
            "tcp_half_closed_timeout",
            "tcp_time_wait_timeout",
            "tcp_timeout",
            "technology",
            "timeout",
            "tunnel_applications",
            "tunnel_other_application",
            "udp_timeout",
            "used_by_malware",
            "virus_ident",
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
        if !self.able_to_transfer_file.is_unset() {
            map.serialize_entry("able_to_transfer_file", &self.able_to_transfer_file)?;
        }
        if !self.alg_disable_capability.is_unset() {
            map.serialize_entry("alg_disable_capability", &self.alg_disable_capability)?;
        }
        map.serialize_entry("category", &self.category)?;
        if !self.consume_big_bandwidth.is_unset() {
            map.serialize_entry("consume_big_bandwidth", &self.consume_big_bandwidth)?;
        }
        if !self.data_ident.is_unset() {
            map.serialize_entry("data_ident", &self.data_ident)?;
        }
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.evasive_behavior.is_unset() {
            map.serialize_entry("evasive_behavior", &self.evasive_behavior)?;
        }
        if !self.file_type_ident.is_unset() {
            map.serialize_entry("file_type_ident", &self.file_type_ident)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.has_known_vulnerability.is_unset() {
            map.serialize_entry("has_known_vulnerability", &self.has_known_vulnerability)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.no_appid_caching.is_unset() {
            map.serialize_entry("no_appid_caching", &self.no_appid_caching)?;
        }
        if !self.parent_app.is_unset() {
            map.serialize_entry("parent_app", &self.parent_app)?;
        }
        if !self.pervasive_use.is_unset() {
            map.serialize_entry("pervasive_use", &self.pervasive_use)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        map.serialize_entry("risk", &self.risk)?;
        if !self.signature.is_unset() {
            map.serialize_entry("signature", &self.signature)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("subcategory", &self.subcategory)?;
        if !self.tcp_half_closed_timeout.is_unset() {
            map.serialize_entry("tcp_half_closed_timeout", &self.tcp_half_closed_timeout)?;
        }
        if !self.tcp_time_wait_timeout.is_unset() {
            map.serialize_entry("tcp_time_wait_timeout", &self.tcp_time_wait_timeout)?;
        }
        if !self.tcp_timeout.is_unset() {
            map.serialize_entry("tcp_timeout", &self.tcp_timeout)?;
        }
        map.serialize_entry("technology", &self.technology)?;
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.tunnel_applications.is_unset() {
            map.serialize_entry("tunnel_applications", &self.tunnel_applications)?;
        }
        if !self.tunnel_other_application.is_unset() {
            map.serialize_entry("tunnel_other_application", &self.tunnel_other_application)?;
        }
        if !self.udp_timeout.is_unset() {
            map.serialize_entry("udp_timeout", &self.udp_timeout)?;
        }
        if !self.used_by_malware.is_unset() {
            map.serialize_entry("used_by_malware", &self.used_by_malware)?;
        }
        if !self.virus_ident.is_unset() {
            map.serialize_entry("virus_ident", &self.virus_ident)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationUpdateModel {
    pub fn builder() -> ApplicationUpdateModelBuilder {
        <ApplicationUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationUpdateModelBuilder {
    able_to_transfer_file: Patch<bool>,
    alg_disable_capability: Patch<String>,
    category: Option<String>,
    consume_big_bandwidth: Patch<bool>,
    data_ident: Patch<bool>,
    default: Patch<ApplicationDefault>,
    description: Patch<String>,
    device: Patch<String>,
    evasive_behavior: Patch<bool>,
    file_type_ident: Patch<bool>,
    folder: Patch<String>,
    has_known_vulnerability: Patch<bool>,
    id: Patch<String>,
    name: Option<String>,
    no_appid_caching: Patch<bool>,
    parent_app: Patch<String>,
    pervasive_use: Patch<bool>,
    prone_to_misuse: Patch<bool>,
    risk: Option<i64>,
    signature: Patch<Vec<ApplicationSignature>>,
    snippet: Patch<String>,
    subcategory: Option<String>,
    tcp_half_closed_timeout: Patch<i64>,
    tcp_time_wait_timeout: Patch<i64>,
    tcp_timeout: Patch<i64>,
    technology: Option<String>,
    timeout: Patch<i64>,
    tunnel_applications: Patch<bool>,
    tunnel_other_application: Patch<bool>,
    udp_timeout: Patch<i64>,
    used_by_malware: Patch<bool>,
    virus_ident: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationUpdateModelBuilder {
    pub fn able_to_transfer_file(mut self, value: Patch<bool>) -> Self {
        self.able_to_transfer_file = value;
        self
    }
    pub fn alg_disable_capability(mut self, value: Patch<String>) -> Self {
        self.alg_disable_capability = value;
        self
    }
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn consume_big_bandwidth(mut self, value: Patch<bool>) -> Self {
        self.consume_big_bandwidth = value;
        self
    }
    pub fn data_ident(mut self, value: Patch<bool>) -> Self {
        self.data_ident = value;
        self
    }
    pub fn default(mut self, value: Patch<ApplicationDefault>) -> Self {
        self.default = value;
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
    pub fn evasive_behavior(mut self, value: Patch<bool>) -> Self {
        self.evasive_behavior = value;
        self
    }
    pub fn file_type_ident(mut self, value: Patch<bool>) -> Self {
        self.file_type_ident = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn has_known_vulnerability(mut self, value: Patch<bool>) -> Self {
        self.has_known_vulnerability = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn no_appid_caching(mut self, value: Patch<bool>) -> Self {
        self.no_appid_caching = value;
        self
    }
    pub fn parent_app(mut self, value: Patch<String>) -> Self {
        self.parent_app = value;
        self
    }
    pub fn pervasive_use(mut self, value: Patch<bool>) -> Self {
        self.pervasive_use = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: i64) -> Self {
        self.risk = Some(value);
        self
    }
    pub fn signature(mut self, value: Patch<Vec<ApplicationSignature>>) -> Self {
        self.signature = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: String) -> Self {
        self.subcategory = Some(value);
        self
    }
    pub fn tcp_half_closed_timeout(mut self, value: Patch<i64>) -> Self {
        self.tcp_half_closed_timeout = value;
        self
    }
    pub fn tcp_time_wait_timeout(mut self, value: Patch<i64>) -> Self {
        self.tcp_time_wait_timeout = value;
        self
    }
    pub fn tcp_timeout(mut self, value: Patch<i64>) -> Self {
        self.tcp_timeout = value;
        self
    }
    pub fn technology(mut self, value: String) -> Self {
        self.technology = Some(value);
        self
    }
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn tunnel_applications(mut self, value: Patch<bool>) -> Self {
        self.tunnel_applications = value;
        self
    }
    pub fn tunnel_other_application(mut self, value: Patch<bool>) -> Self {
        self.tunnel_other_application = value;
        self
    }
    pub fn udp_timeout(mut self, value: Patch<i64>) -> Self {
        self.udp_timeout = value;
        self
    }
    pub fn used_by_malware(mut self, value: Patch<bool>) -> Self {
        self.used_by_malware = value;
        self
    }
    pub fn virus_ident(mut self, value: Patch<bool>) -> Self {
        self.virus_ident = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationUpdateModel> {
        Ok(ApplicationUpdateModel {
            able_to_transfer_file: self.able_to_transfer_file,
            alg_disable_capability: self.alg_disable_capability,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            consume_big_bandwidth: self.consume_big_bandwidth,
            data_ident: self.data_ident,
            default: self.default,
            description: self.description,
            device: self.device,
            evasive_behavior: self.evasive_behavior,
            file_type_ident: self.file_type_ident,
            folder: self.folder,
            has_known_vulnerability: self.has_known_vulnerability,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_appid_caching: self.no_appid_caching,
            parent_app: self.parent_app,
            pervasive_use: self.pervasive_use,
            prone_to_misuse: self.prone_to_misuse,
            risk: self
                .risk
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            signature: self.signature,
            snippet: self.snippet,
            subcategory: self
                .subcategory
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tcp_half_closed_timeout: self.tcp_half_closed_timeout,
            tcp_time_wait_timeout: self.tcp_time_wait_timeout,
            tcp_timeout: self.tcp_timeout,
            technology: self
                .technology
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timeout: self.timeout,
            tunnel_applications: self.tunnel_applications,
            tunnel_other_application: self.tunnel_other_application,
            udp_timeout: self.udp_timeout,
            used_by_malware: self.used_by_malware,
            virus_ident: self.virus_ident,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationUpdateModel([REDACTED])")
    }
}
