//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.syslog_server_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.EscapingModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EscapingModel {
    #[serde(rename = "escape_character", default)]
    pub escape_character: Patch<String>,
    #[serde(rename = "escaped_characters", default)]
    pub escaped_characters: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EscapingModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["escape_character", "escaped_characters"];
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
        if !self.escape_character.is_unset() {
            map.serialize_entry("escape_character", &self.escape_character)?;
        }
        if !self.escaped_characters.is_unset() {
            map.serialize_entry("escaped_characters", &self.escaped_characters)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EscapingModel {
    pub fn builder() -> EscapingModelBuilder {
        <EscapingModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EscapingModelBuilder {
    escape_character: Patch<String>,
    escaped_characters: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl EscapingModelBuilder {
    pub fn escape_character(mut self, value: Patch<String>) -> Self {
        self.escape_character = value;
        self
    }
    pub fn escaped_characters(mut self, value: Patch<String>) -> Self {
        self.escaped_characters = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EscapingModel> {
        Ok(EscapingModel {
            escape_character: self.escape_character,
            escaped_characters: self.escaped_characters,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EscapingModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EscapingModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for EscapingModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EscapingModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.FormatModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FormatModel {
    #[serde(rename = "auth", default)]
    pub auth: Patch<String>,
    #[serde(rename = "config", default)]
    pub config: Patch<String>,
    #[serde(rename = "correlation", default)]
    pub correlation: Patch<String>,
    #[serde(rename = "data", default)]
    pub data: Patch<String>,
    #[serde(rename = "decryption", default)]
    pub decryption: Patch<String>,
    #[serde(rename = "escaping", default)]
    pub escaping: Patch<EscapingModel>,
    #[serde(rename = "globalprotect", default)]
    pub globalprotect: Patch<String>,
    #[serde(rename = "gtp", default)]
    pub gtp: Patch<String>,
    #[serde(rename = "hip_match", default)]
    pub hip_match: Patch<String>,
    #[serde(rename = "iptag", default)]
    pub iptag: Patch<String>,
    #[serde(rename = "sctp", default)]
    pub sctp: Patch<String>,
    #[serde(rename = "system", default)]
    pub system: Patch<String>,
    #[serde(rename = "threat", default)]
    pub threat: Patch<String>,
    #[serde(rename = "traffic", default)]
    pub traffic: Patch<String>,
    #[serde(rename = "tunnel", default)]
    pub tunnel: Patch<String>,
    #[serde(rename = "url", default)]
    pub url: Patch<String>,
    #[serde(rename = "userid", default)]
    pub userid: Patch<String>,
    #[serde(rename = "wildfire", default)]
    pub wildfire: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FormatModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth",
            "config",
            "correlation",
            "data",
            "decryption",
            "escaping",
            "globalprotect",
            "gtp",
            "hip_match",
            "iptag",
            "sctp",
            "system",
            "threat",
            "traffic",
            "tunnel",
            "url",
            "userid",
            "wildfire",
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
        if !self.auth.is_unset() {
            map.serialize_entry("auth", &self.auth)?;
        }
        if !self.config.is_unset() {
            map.serialize_entry("config", &self.config)?;
        }
        if !self.correlation.is_unset() {
            map.serialize_entry("correlation", &self.correlation)?;
        }
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        if !self.decryption.is_unset() {
            map.serialize_entry("decryption", &self.decryption)?;
        }
        if !self.escaping.is_unset() {
            map.serialize_entry("escaping", &self.escaping)?;
        }
        if !self.globalprotect.is_unset() {
            map.serialize_entry("globalprotect", &self.globalprotect)?;
        }
        if !self.gtp.is_unset() {
            map.serialize_entry("gtp", &self.gtp)?;
        }
        if !self.hip_match.is_unset() {
            map.serialize_entry("hip_match", &self.hip_match)?;
        }
        if !self.iptag.is_unset() {
            map.serialize_entry("iptag", &self.iptag)?;
        }
        if !self.sctp.is_unset() {
            map.serialize_entry("sctp", &self.sctp)?;
        }
        if !self.system.is_unset() {
            map.serialize_entry("system", &self.system)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.traffic.is_unset() {
            map.serialize_entry("traffic", &self.traffic)?;
        }
        if !self.tunnel.is_unset() {
            map.serialize_entry("tunnel", &self.tunnel)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.userid.is_unset() {
            map.serialize_entry("userid", &self.userid)?;
        }
        if !self.wildfire.is_unset() {
            map.serialize_entry("wildfire", &self.wildfire)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FormatModel {
    pub fn builder() -> FormatModelBuilder {
        <FormatModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FormatModelBuilder {
    auth: Patch<String>,
    config: Patch<String>,
    correlation: Patch<String>,
    data: Patch<String>,
    decryption: Patch<String>,
    escaping: Patch<EscapingModel>,
    globalprotect: Patch<String>,
    gtp: Patch<String>,
    hip_match: Patch<String>,
    iptag: Patch<String>,
    sctp: Patch<String>,
    system: Patch<String>,
    threat: Patch<String>,
    traffic: Patch<String>,
    tunnel: Patch<String>,
    url: Patch<String>,
    userid: Patch<String>,
    wildfire: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FormatModelBuilder {
    pub fn auth(mut self, value: Patch<String>) -> Self {
        self.auth = value;
        self
    }
    pub fn config(mut self, value: Patch<String>) -> Self {
        self.config = value;
        self
    }
    pub fn correlation(mut self, value: Patch<String>) -> Self {
        self.correlation = value;
        self
    }
    pub fn data(mut self, value: Patch<String>) -> Self {
        self.data = value;
        self
    }
    pub fn decryption(mut self, value: Patch<String>) -> Self {
        self.decryption = value;
        self
    }
    pub fn escaping(mut self, value: Patch<EscapingModel>) -> Self {
        self.escaping = value;
        self
    }
    pub fn globalprotect(mut self, value: Patch<String>) -> Self {
        self.globalprotect = value;
        self
    }
    pub fn gtp(mut self, value: Patch<String>) -> Self {
        self.gtp = value;
        self
    }
    pub fn hip_match(mut self, value: Patch<String>) -> Self {
        self.hip_match = value;
        self
    }
    pub fn iptag(mut self, value: Patch<String>) -> Self {
        self.iptag = value;
        self
    }
    pub fn sctp(mut self, value: Patch<String>) -> Self {
        self.sctp = value;
        self
    }
    pub fn system(mut self, value: Patch<String>) -> Self {
        self.system = value;
        self
    }
    pub fn threat(mut self, value: Patch<String>) -> Self {
        self.threat = value;
        self
    }
    pub fn traffic(mut self, value: Patch<String>) -> Self {
        self.traffic = value;
        self
    }
    pub fn tunnel(mut self, value: Patch<String>) -> Self {
        self.tunnel = value;
        self
    }
    pub fn url(mut self, value: Patch<String>) -> Self {
        self.url = value;
        self
    }
    pub fn userid(mut self, value: Patch<String>) -> Self {
        self.userid = value;
        self
    }
    pub fn wildfire(mut self, value: Patch<String>) -> Self {
        self.wildfire = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FormatModel> {
        Ok(FormatModel {
            auth: self.auth,
            config: self.config,
            correlation: self.correlation,
            data: self.data,
            decryption: self.decryption,
            escaping: self.escaping,
            globalprotect: self.globalprotect,
            gtp: self.gtp,
            hip_match: self.hip_match,
            iptag: self.iptag,
            sctp: self.sctp,
            system: self.system,
            threat: self.threat,
            traffic: self.traffic,
            tunnel: self.tunnel,
            url: self.url,
            userid: self.userid,
            wildfire: self.wildfire,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FormatModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FormatModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FormatModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FormatModel([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.SyslogServerModel.facility`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SyslogServerModelFacility {
    LogUser,
    LogLocal0,
    LogLocal1,
    LogLocal2,
    LogLocal3,
    LogLocal4,
    LogLocal5,
    LogLocal6,
    LogLocal7,
    Unknown(String),
}
impl SyslogServerModelFacility {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LogUser => "LOG_USER",
            Self::LogLocal0 => "LOG_LOCAL0",
            Self::LogLocal1 => "LOG_LOCAL1",
            Self::LogLocal2 => "LOG_LOCAL2",
            Self::LogLocal3 => "LOG_LOCAL3",
            Self::LogLocal4 => "LOG_LOCAL4",
            Self::LogLocal5 => "LOG_LOCAL5",
            Self::LogLocal6 => "LOG_LOCAL6",
            Self::LogLocal7 => "LOG_LOCAL7",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SyslogServerModelFacility {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SyslogServerModelFacility {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "LOG_USER" => Self::LogUser,
            "LOG_LOCAL0" => Self::LogLocal0,
            "LOG_LOCAL1" => Self::LogLocal1,
            "LOG_LOCAL2" => Self::LogLocal2,
            "LOG_LOCAL3" => Self::LogLocal3,
            "LOG_LOCAL4" => Self::LogLocal4,
            "LOG_LOCAL5" => Self::LogLocal5,
            "LOG_LOCAL6" => Self::LogLocal6,
            "LOG_LOCAL7" => Self::LogLocal7,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SyslogServerModelFacility {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerModelFacility([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.SyslogServerModel.format`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SyslogServerModelFormat {
    Bsd,
    Ietf,
    Unknown(String),
}
impl SyslogServerModelFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Bsd => "BSD",
            Self::Ietf => "IETF",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SyslogServerModelFormat {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SyslogServerModelFormat {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "BSD" => Self::Bsd,
            "IETF" => Self::Ietf,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SyslogServerModelFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerModelFormat([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.SyslogServerModel.transport`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SyslogServerModelTransport {
    Udp,
    Tcp,
    Unknown(String),
}
impl SyslogServerModelTransport {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Udp => "UDP",
            Self::Tcp => "TCP",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SyslogServerModelTransport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SyslogServerModelTransport {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "UDP" => Self::Udp,
            "TCP" => Self::Tcp,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SyslogServerModelTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerModelTransport([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.SyslogServerModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SyslogServerModel {
    #[serde(rename = "facility")]
    pub facility: SyslogServerModelFacility,
    #[serde(rename = "format")]
    pub format: SyslogServerModelFormat,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "port")]
    pub port: i64,
    #[serde(rename = "server")]
    pub server: String,
    #[serde(rename = "transport")]
    pub transport: SyslogServerModelTransport,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SyslogServerModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["facility", "format", "name", "port", "server", "transport"];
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
        map.serialize_entry("facility", &self.facility)?;
        map.serialize_entry("format", &self.format)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("port", &self.port)?;
        map.serialize_entry("server", &self.server)?;
        map.serialize_entry("transport", &self.transport)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SyslogServerModel {
    pub fn builder() -> SyslogServerModelBuilder {
        <SyslogServerModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SyslogServerModelBuilder {
    facility: Option<SyslogServerModelFacility>,
    format: Option<SyslogServerModelFormat>,
    name: Option<String>,
    port: Option<i64>,
    server: Option<String>,
    transport: Option<SyslogServerModelTransport>,
    extensions: Extensions<JsonValue>,
}
impl SyslogServerModelBuilder {
    pub fn facility(mut self, value: SyslogServerModelFacility) -> Self {
        self.facility = Some(value);
        self
    }
    pub fn format(mut self, value: SyslogServerModelFormat) -> Self {
        self.format = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn port(mut self, value: i64) -> Self {
        self.port = Some(value);
        self
    }
    pub fn server(mut self, value: String) -> Self {
        self.server = Some(value);
        self
    }
    pub fn transport(mut self, value: SyslogServerModelTransport) -> Self {
        self.transport = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SyslogServerModel> {
        Ok(SyslogServerModel {
            facility: self
                .facility
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            format: self
                .format
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            port: self
                .port
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transport: self
                .transport
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SyslogServerModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SyslogServerModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.SyslogServerProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SyslogServerProfileBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "format", default)]
    pub format: Patch<FormatModel>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "server")]
    pub server: Vec<SyslogServerModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SyslogServerProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "format", "name", "server", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("server", &self.server)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SyslogServerProfileBaseModel {
    pub fn builder() -> SyslogServerProfileBaseModelBuilder {
        <SyslogServerProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SyslogServerProfileBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    format: Patch<FormatModel>,
    name: Option<String>,
    server: Option<Vec<SyslogServerModel>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl SyslogServerProfileBaseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn format(mut self, value: Patch<FormatModel>) -> Self {
        self.format = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn server(mut self, value: Vec<SyslogServerModel>) -> Self {
        self.server = Some(value);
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
    pub fn build(self) -> crate::Result<SyslogServerProfileBaseModel> {
        Ok(SyslogServerProfileBaseModel {
            device: self.device,
            folder: self.folder,
            format: self.format,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SyslogServerProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SyslogServerProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.SyslogServerProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SyslogServerProfileCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "format", default)]
    pub format: Patch<FormatModel>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "server")]
    pub server: Vec<SyslogServerModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SyslogServerProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "format", "name", "server", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("server", &self.server)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SyslogServerProfileCreateModel {
    pub fn builder() -> SyslogServerProfileCreateModelBuilder {
        <SyslogServerProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SyslogServerProfileCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    format: Patch<FormatModel>,
    name: Option<String>,
    server: Option<Vec<SyslogServerModel>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl SyslogServerProfileCreateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn format(mut self, value: Patch<FormatModel>) -> Self {
        self.format = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn server(mut self, value: Vec<SyslogServerModel>) -> Self {
        self.server = Some(value);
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
    pub fn build(self) -> crate::Result<SyslogServerProfileCreateModel> {
        Ok(SyslogServerProfileCreateModel {
            device: self.device,
            folder: self.folder,
            format: self.format,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SyslogServerProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SyslogServerProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.SyslogServerProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SyslogServerProfileResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "format", default)]
    pub format: Patch<FormatModel>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "server")]
    pub server: Vec<SyslogServerModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SyslogServerProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "format", "id", "name", "server", "snippet",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("server", &self.server)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SyslogServerProfileResponseModel {
    pub fn builder() -> SyslogServerProfileResponseModelBuilder {
        <SyslogServerProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SyslogServerProfileResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    format: Patch<FormatModel>,
    id: Option<String>,
    name: Option<String>,
    server: Option<Vec<SyslogServerModel>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl SyslogServerProfileResponseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn format(mut self, value: Patch<FormatModel>) -> Self {
        self.format = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn server(mut self, value: Vec<SyslogServerModel>) -> Self {
        self.server = Some(value);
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
    pub fn build(self) -> crate::Result<SyslogServerProfileResponseModel> {
        Ok(SyslogServerProfileResponseModel {
            device: self.device,
            folder: self.folder,
            format: self.format,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SyslogServerProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SyslogServerProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.syslog_server_profiles.SyslogServerProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SyslogServerProfileUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "format", default)]
    pub format: Patch<FormatModel>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "server")]
    pub server: Vec<SyslogServerModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SyslogServerProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "format", "id", "name", "server", "snippet",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.format.is_unset() {
            map.serialize_entry("format", &self.format)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("server", &self.server)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SyslogServerProfileUpdateModel {
    pub fn builder() -> SyslogServerProfileUpdateModelBuilder {
        <SyslogServerProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SyslogServerProfileUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    format: Patch<FormatModel>,
    id: Option<String>,
    name: Option<String>,
    server: Option<Vec<SyslogServerModel>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl SyslogServerProfileUpdateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn format(mut self, value: Patch<FormatModel>) -> Self {
        self.format = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn server(mut self, value: Vec<SyslogServerModel>) -> Self {
        self.server = Some(value);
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
    pub fn build(self) -> crate::Result<SyslogServerProfileUpdateModel> {
        Ok(SyslogServerProfileUpdateModel {
            device: self.device,
            folder: self.folder,
            format: self.format,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SyslogServerProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SyslogServerProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SyslogServerProfileUpdateModel([REDACTED])")
    }
}
