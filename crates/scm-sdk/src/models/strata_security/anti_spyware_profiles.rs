//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.anti_spyware_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareCategory`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AntiSpywareCategory {
    AdnsAdtracking,
    AdnsBenign,
    AdnsC2,
    AdnsDdns,
    AdnsDnsmisconfig,
    AdnsGrayware,
    AdnsHijacking,
    AdnsMalware,
    AdnsNewDomain,
    AdnsParked,
    AdnsPhishing,
    AdnsProxy,
    Adware,
    Any,
    Autogen,
    Backdoor,
    Botnet,
    BrowserHijack,
    CommandAndControl,
    Cryptominer,
    DataTheft,
    Dns,
    DnsAdtracking,
    DnsBenign,
    DnsC2,
    DnsDdns,
    DnsGrayware,
    DnsMalware,
    DnsNewDomain,
    DnsParked,
    DnsPhishing,
    DnsProxy,
    DnsSecurity,
    DnsWildfire,
    DomainEdl,
    Downloader,
    Fraud,
    Hacktool,
    InlineCloudC2,
    Keylogger,
    NetWorm,
    P2pCommunication,
    PhishingKit,
    PostExploitation,
    Spyware,
    TlsFingerprint,
    Webshell,
    Unknown(String),
}
impl AntiSpywareCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::AdnsAdtracking => "adns-adtracking",
            Self::AdnsBenign => "adns-benign",
            Self::AdnsC2 => "adns-c2",
            Self::AdnsDdns => "adns-ddns",
            Self::AdnsDnsmisconfig => "adns-dnsmisconfig",
            Self::AdnsGrayware => "adns-grayware",
            Self::AdnsHijacking => "adns-hijacking",
            Self::AdnsMalware => "adns-malware",
            Self::AdnsNewDomain => "adns-new-domain",
            Self::AdnsParked => "adns-parked",
            Self::AdnsPhishing => "adns-phishing",
            Self::AdnsProxy => "adns-proxy",
            Self::Adware => "adware",
            Self::Any => "any",
            Self::Autogen => "autogen",
            Self::Backdoor => "backdoor",
            Self::Botnet => "botnet",
            Self::BrowserHijack => "browser-hijack",
            Self::CommandAndControl => "command-and-control",
            Self::Cryptominer => "cryptominer",
            Self::DataTheft => "data-theft",
            Self::Dns => "dns",
            Self::DnsAdtracking => "dns-adtracking",
            Self::DnsBenign => "dns-benign",
            Self::DnsC2 => "dns-c2",
            Self::DnsDdns => "dns-ddns",
            Self::DnsGrayware => "dns-grayware",
            Self::DnsMalware => "dns-malware",
            Self::DnsNewDomain => "dns-new-domain",
            Self::DnsParked => "dns-parked",
            Self::DnsPhishing => "dns-phishing",
            Self::DnsProxy => "dns-proxy",
            Self::DnsSecurity => "dns-security",
            Self::DnsWildfire => "dns-wildfire",
            Self::DomainEdl => "domain-edl",
            Self::Downloader => "downloader",
            Self::Fraud => "fraud",
            Self::Hacktool => "hacktool",
            Self::InlineCloudC2 => "inline-cloud-c2",
            Self::Keylogger => "keylogger",
            Self::NetWorm => "net-worm",
            Self::P2pCommunication => "p2p-communication",
            Self::PhishingKit => "phishing-kit",
            Self::PostExploitation => "post-exploitation",
            Self::Spyware => "spyware",
            Self::TlsFingerprint => "tls-fingerprint",
            Self::Webshell => "webshell",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for AntiSpywareCategory {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AntiSpywareCategory {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "adns-adtracking" => Self::AdnsAdtracking,
            "adns-benign" => Self::AdnsBenign,
            "adns-c2" => Self::AdnsC2,
            "adns-ddns" => Self::AdnsDdns,
            "adns-dnsmisconfig" => Self::AdnsDnsmisconfig,
            "adns-grayware" => Self::AdnsGrayware,
            "adns-hijacking" => Self::AdnsHijacking,
            "adns-malware" => Self::AdnsMalware,
            "adns-new-domain" => Self::AdnsNewDomain,
            "adns-parked" => Self::AdnsParked,
            "adns-phishing" => Self::AdnsPhishing,
            "adns-proxy" => Self::AdnsProxy,
            "adware" => Self::Adware,
            "any" => Self::Any,
            "autogen" => Self::Autogen,
            "backdoor" => Self::Backdoor,
            "botnet" => Self::Botnet,
            "browser-hijack" => Self::BrowserHijack,
            "command-and-control" => Self::CommandAndControl,
            "cryptominer" => Self::Cryptominer,
            "data-theft" => Self::DataTheft,
            "dns" => Self::Dns,
            "dns-adtracking" => Self::DnsAdtracking,
            "dns-benign" => Self::DnsBenign,
            "dns-c2" => Self::DnsC2,
            "dns-ddns" => Self::DnsDdns,
            "dns-grayware" => Self::DnsGrayware,
            "dns-malware" => Self::DnsMalware,
            "dns-new-domain" => Self::DnsNewDomain,
            "dns-parked" => Self::DnsParked,
            "dns-phishing" => Self::DnsPhishing,
            "dns-proxy" => Self::DnsProxy,
            "dns-security" => Self::DnsSecurity,
            "dns-wildfire" => Self::DnsWildfire,
            "domain-edl" => Self::DomainEdl,
            "downloader" => Self::Downloader,
            "fraud" => Self::Fraud,
            "hacktool" => Self::Hacktool,
            "inline-cloud-c2" => Self::InlineCloudC2,
            "keylogger" => Self::Keylogger,
            "net-worm" => Self::NetWorm,
            "p2p-communication" => Self::P2pCommunication,
            "phishing-kit" => Self::PhishingKit,
            "post-exploitation" => Self::PostExploitation,
            "spyware" => Self::Spyware,
            "tls-fingerprint" => Self::TlsFingerprint,
            "webshell" => Self::Webshell,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AntiSpywareCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareCategory([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareInlinePolicyAction`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AntiSpywareInlinePolicyAction {
    Alert,
    Allow,
    Drop,
    ResetBoth,
    ResetClient,
    ResetServer,
    Unknown(String),
}
impl AntiSpywareInlinePolicyAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Alert => "alert",
            Self::Allow => "allow",
            Self::Drop => "drop",
            Self::ResetBoth => "reset-both",
            Self::ResetClient => "reset-client",
            Self::ResetServer => "reset-server",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for AntiSpywareInlinePolicyAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AntiSpywareInlinePolicyAction {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "alert" => Self::Alert,
            "allow" => Self::Allow,
            "drop" => Self::Drop,
            "reset-both" => Self::ResetBoth,
            "reset-client" => Self::ResetClient,
            "reset-server" => Self::ResetServer,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AntiSpywareInlinePolicyAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareInlinePolicyAction([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywarePacketCapture`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AntiSpywarePacketCapture {
    Disable,
    SinglePacket,
    ExtendedCapture,
    Unknown(String),
}
impl AntiSpywarePacketCapture {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Disable => "disable",
            Self::SinglePacket => "single-packet",
            Self::ExtendedCapture => "extended-capture",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for AntiSpywarePacketCapture {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AntiSpywarePacketCapture {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "disable" => Self::Disable,
            "single-packet" => Self::SinglePacket,
            "extended-capture" => Self::ExtendedCapture,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AntiSpywarePacketCapture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywarePacketCapture([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareSeverity`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AntiSpywareSeverity {
    Critical,
    High,
    Medium,
    Low,
    Informational,
    Any,
    Unknown(String),
}
impl AntiSpywareSeverity {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Critical => "critical",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::Informational => "informational",
            Self::Any => "any",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for AntiSpywareSeverity {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AntiSpywareSeverity {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "critical" => Self::Critical,
            "high" => Self::High,
            "medium" => Self::Medium,
            "low" => Self::Low,
            "informational" => Self::Informational,
            "any" => Self::Any,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AntiSpywareSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareSeverity([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareActionRequest`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareActionRequest {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareActionRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareActionRequest {
    pub fn builder() -> AntiSpywareActionRequestBuilder {
        <AntiSpywareActionRequestBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareActionRequestBuilder {
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareActionRequestBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareActionRequest> {
        Ok(AntiSpywareActionRequest {
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareActionRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareActionRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareActionRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareActionRequest([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareActionResponse`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareActionResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareActionResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareActionResponse {
    pub fn builder() -> AntiSpywareActionResponseBuilder {
        <AntiSpywareActionResponseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareActionResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareActionResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareActionResponse> {
        Ok(AntiSpywareActionResponse {
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareActionResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareActionResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareActionResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareActionResponse([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareBlockIpAction`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareBlockIpAction {
    #[serde(rename = "duration")]
    pub duration: i64,
    #[serde(rename = "track_by")]
    pub track_by: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareBlockIpAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["duration", "track_by"];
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
        map.serialize_entry("duration", &self.duration)?;
        map.serialize_entry("track_by", &self.track_by)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareBlockIpAction {
    pub fn builder() -> AntiSpywareBlockIpActionBuilder {
        <AntiSpywareBlockIpActionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareBlockIpActionBuilder {
    duration: Option<i64>,
    track_by: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareBlockIpActionBuilder {
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }
    pub fn track_by(mut self, value: String) -> Self {
        self.track_by = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareBlockIpAction> {
        Ok(AntiSpywareBlockIpAction {
            duration: self
                .duration
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            track_by: self
                .track_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareBlockIpActionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareBlockIpActionBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareBlockIpAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareBlockIpAction([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareExemptIpEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareExemptIpEntry {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareExemptIpEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareExemptIpEntry {
    pub fn builder() -> AntiSpywareExemptIpEntryBuilder {
        <AntiSpywareExemptIpEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareExemptIpEntryBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareExemptIpEntryBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareExemptIpEntry> {
        Ok(AntiSpywareExemptIpEntry {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareExemptIpEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareExemptIpEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareExemptIpEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareExemptIpEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareMicaEngineSpywareEnabledEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareMicaEngineSpywareEnabledEntry {
    #[serde(rename = "inline_policy_action", default)]
    pub inline_policy_action: Optional<AntiSpywareInlinePolicyAction>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareMicaEngineSpywareEnabledEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["inline_policy_action", "name"];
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
        if !self.inline_policy_action.is_unset() {
            map.serialize_entry("inline_policy_action", &self.inline_policy_action)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareMicaEngineSpywareEnabledEntry {
    pub fn builder() -> AntiSpywareMicaEngineSpywareEnabledEntryBuilder {
        <AntiSpywareMicaEngineSpywareEnabledEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareMicaEngineSpywareEnabledEntryBuilder {
    inline_policy_action: Optional<AntiSpywareInlinePolicyAction>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareMicaEngineSpywareEnabledEntryBuilder {
    pub fn inline_policy_action(mut self, value: Optional<AntiSpywareInlinePolicyAction>) -> Self {
        self.inline_policy_action = value;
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
    pub fn build(self) -> crate::Result<AntiSpywareMicaEngineSpywareEnabledEntry> {
        Ok(AntiSpywareMicaEngineSpywareEnabledEntry {
            inline_policy_action: self.inline_policy_action,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareMicaEngineSpywareEnabledEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareMicaEngineSpywareEnabledEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareMicaEngineSpywareEnabledEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareMicaEngineSpywareEnabledEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareProfileBase`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareProfileBase {
    #[serde(rename = "cloud_inline_analysis", default)]
    pub cloud_inline_analysis: Patch<bool>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "inline_exception_edl_url", default)]
    pub inline_exception_edl_url: Patch<Vec<String>>,
    #[serde(rename = "inline_exception_ip_address", default)]
    pub inline_exception_ip_address: Patch<Vec<String>>,
    #[serde(rename = "mica_engine_spyware_enabled", default)]
    pub mica_engine_spyware_enabled: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rules", default)]
    pub rules: Patch<Vec<AntiSpywareRuleBaseModel>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "threat_exception", default)]
    pub threat_exception: Patch<Vec<AntiSpywareThreatExceptionBase>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareProfileBase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cloud_inline_analysis",
            "description",
            "device",
            "folder",
            "inline_exception_edl_url",
            "inline_exception_ip_address",
            "mica_engine_spyware_enabled",
            "name",
            "rules",
            "snippet",
            "threat_exception",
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
        if !self.cloud_inline_analysis.is_unset() {
            map.serialize_entry("cloud_inline_analysis", &self.cloud_inline_analysis)?;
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
        if !self.inline_exception_edl_url.is_unset() {
            map.serialize_entry("inline_exception_edl_url", &self.inline_exception_edl_url)?;
        }
        if !self.inline_exception_ip_address.is_unset() {
            map.serialize_entry(
                "inline_exception_ip_address",
                &self.inline_exception_ip_address,
            )?;
        }
        if !self.mica_engine_spyware_enabled.is_unset() {
            map.serialize_entry(
                "mica_engine_spyware_enabled",
                &self.mica_engine_spyware_enabled,
            )?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.threat_exception.is_unset() {
            map.serialize_entry("threat_exception", &self.threat_exception)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareProfileBase {
    pub fn builder() -> AntiSpywareProfileBaseBuilder {
        <AntiSpywareProfileBaseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareProfileBaseBuilder {
    cloud_inline_analysis: Patch<bool>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    inline_exception_edl_url: Patch<Vec<String>>,
    inline_exception_ip_address: Patch<Vec<String>>,
    mica_engine_spyware_enabled: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    name: Option<String>,
    rules: Patch<Vec<AntiSpywareRuleBaseModel>>,
    snippet: Patch<String>,
    threat_exception: Patch<Vec<AntiSpywareThreatExceptionBase>>,
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareProfileBaseBuilder {
    pub fn cloud_inline_analysis(mut self, value: Patch<bool>) -> Self {
        self.cloud_inline_analysis = value;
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
    pub fn inline_exception_edl_url(mut self, value: Patch<Vec<String>>) -> Self {
        self.inline_exception_edl_url = value;
        self
    }
    pub fn inline_exception_ip_address(mut self, value: Patch<Vec<String>>) -> Self {
        self.inline_exception_ip_address = value;
        self
    }
    pub fn mica_engine_spyware_enabled(
        mut self,
        value: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    ) -> Self {
        self.mica_engine_spyware_enabled = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rules(mut self, value: Patch<Vec<AntiSpywareRuleBaseModel>>) -> Self {
        self.rules = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn threat_exception(mut self, value: Patch<Vec<AntiSpywareThreatExceptionBase>>) -> Self {
        self.threat_exception = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareProfileBase> {
        Ok(AntiSpywareProfileBase {
            cloud_inline_analysis: self.cloud_inline_analysis,
            description: self.description,
            device: self.device,
            folder: self.folder,
            inline_exception_edl_url: self.inline_exception_edl_url,
            inline_exception_ip_address: self.inline_exception_ip_address,
            mica_engine_spyware_enabled: self.mica_engine_spyware_enabled,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self.rules,
            snippet: self.snippet,
            threat_exception: self.threat_exception,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareProfileBaseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareProfileBaseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareProfileBase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareProfileBase([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareProfileCreateModel {
    #[serde(rename = "cloud_inline_analysis", default)]
    pub cloud_inline_analysis: Patch<bool>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "inline_exception_edl_url", default)]
    pub inline_exception_edl_url: Patch<Vec<String>>,
    #[serde(rename = "inline_exception_ip_address", default)]
    pub inline_exception_ip_address: Patch<Vec<String>>,
    #[serde(rename = "mica_engine_spyware_enabled", default)]
    pub mica_engine_spyware_enabled: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rules", default)]
    pub rules: Patch<Vec<AntiSpywareRuleBaseModel>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "threat_exception", default)]
    pub threat_exception: Patch<Vec<AntiSpywareThreatExceptionBase>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cloud_inline_analysis",
            "description",
            "device",
            "folder",
            "inline_exception_edl_url",
            "inline_exception_ip_address",
            "mica_engine_spyware_enabled",
            "name",
            "rules",
            "snippet",
            "threat_exception",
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
        if !self.cloud_inline_analysis.is_unset() {
            map.serialize_entry("cloud_inline_analysis", &self.cloud_inline_analysis)?;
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
        if !self.inline_exception_edl_url.is_unset() {
            map.serialize_entry("inline_exception_edl_url", &self.inline_exception_edl_url)?;
        }
        if !self.inline_exception_ip_address.is_unset() {
            map.serialize_entry(
                "inline_exception_ip_address",
                &self.inline_exception_ip_address,
            )?;
        }
        if !self.mica_engine_spyware_enabled.is_unset() {
            map.serialize_entry(
                "mica_engine_spyware_enabled",
                &self.mica_engine_spyware_enabled,
            )?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.threat_exception.is_unset() {
            map.serialize_entry("threat_exception", &self.threat_exception)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareProfileCreateModel {
    pub fn builder() -> AntiSpywareProfileCreateModelBuilder {
        <AntiSpywareProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareProfileCreateModelBuilder {
    cloud_inline_analysis: Patch<bool>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    inline_exception_edl_url: Patch<Vec<String>>,
    inline_exception_ip_address: Patch<Vec<String>>,
    mica_engine_spyware_enabled: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    name: Option<String>,
    rules: Patch<Vec<AntiSpywareRuleBaseModel>>,
    snippet: Patch<String>,
    threat_exception: Patch<Vec<AntiSpywareThreatExceptionBase>>,
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareProfileCreateModelBuilder {
    pub fn cloud_inline_analysis(mut self, value: Patch<bool>) -> Self {
        self.cloud_inline_analysis = value;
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
    pub fn inline_exception_edl_url(mut self, value: Patch<Vec<String>>) -> Self {
        self.inline_exception_edl_url = value;
        self
    }
    pub fn inline_exception_ip_address(mut self, value: Patch<Vec<String>>) -> Self {
        self.inline_exception_ip_address = value;
        self
    }
    pub fn mica_engine_spyware_enabled(
        mut self,
        value: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    ) -> Self {
        self.mica_engine_spyware_enabled = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rules(mut self, value: Patch<Vec<AntiSpywareRuleBaseModel>>) -> Self {
        self.rules = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn threat_exception(mut self, value: Patch<Vec<AntiSpywareThreatExceptionBase>>) -> Self {
        self.threat_exception = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareProfileCreateModel> {
        Ok(AntiSpywareProfileCreateModel {
            cloud_inline_analysis: self.cloud_inline_analysis,
            description: self.description,
            device: self.device,
            folder: self.folder,
            inline_exception_edl_url: self.inline_exception_edl_url,
            inline_exception_ip_address: self.inline_exception_ip_address,
            mica_engine_spyware_enabled: self.mica_engine_spyware_enabled,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self.rules,
            snippet: self.snippet,
            threat_exception: self.threat_exception,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareProfileResponseModel {
    #[serde(rename = "cloud_inline_analysis", default)]
    pub cloud_inline_analysis: Patch<bool>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "inline_exception_edl_url", default)]
    pub inline_exception_edl_url: Patch<Vec<String>>,
    #[serde(rename = "inline_exception_ip_address", default)]
    pub inline_exception_ip_address: Patch<Vec<String>>,
    #[serde(rename = "mica_engine_spyware_enabled", default)]
    pub mica_engine_spyware_enabled: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rules", default)]
    pub rules: Patch<Vec<AntiSpywareRuleBaseModel>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "threat_exception", default)]
    pub threat_exception: Patch<Vec<AntiSpywareThreatExceptionBase>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cloud_inline_analysis",
            "description",
            "device",
            "folder",
            "id",
            "inline_exception_edl_url",
            "inline_exception_ip_address",
            "mica_engine_spyware_enabled",
            "name",
            "rules",
            "snippet",
            "threat_exception",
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
        if !self.cloud_inline_analysis.is_unset() {
            map.serialize_entry("cloud_inline_analysis", &self.cloud_inline_analysis)?;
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
        if !self.inline_exception_edl_url.is_unset() {
            map.serialize_entry("inline_exception_edl_url", &self.inline_exception_edl_url)?;
        }
        if !self.inline_exception_ip_address.is_unset() {
            map.serialize_entry(
                "inline_exception_ip_address",
                &self.inline_exception_ip_address,
            )?;
        }
        if !self.mica_engine_spyware_enabled.is_unset() {
            map.serialize_entry(
                "mica_engine_spyware_enabled",
                &self.mica_engine_spyware_enabled,
            )?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.threat_exception.is_unset() {
            map.serialize_entry("threat_exception", &self.threat_exception)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareProfileResponseModel {
    pub fn builder() -> AntiSpywareProfileResponseModelBuilder {
        <AntiSpywareProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareProfileResponseModelBuilder {
    cloud_inline_analysis: Patch<bool>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    inline_exception_edl_url: Patch<Vec<String>>,
    inline_exception_ip_address: Patch<Vec<String>>,
    mica_engine_spyware_enabled: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    name: Option<String>,
    rules: Patch<Vec<AntiSpywareRuleBaseModel>>,
    snippet: Patch<String>,
    threat_exception: Patch<Vec<AntiSpywareThreatExceptionBase>>,
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareProfileResponseModelBuilder {
    pub fn cloud_inline_analysis(mut self, value: Patch<bool>) -> Self {
        self.cloud_inline_analysis = value;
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
    pub fn inline_exception_edl_url(mut self, value: Patch<Vec<String>>) -> Self {
        self.inline_exception_edl_url = value;
        self
    }
    pub fn inline_exception_ip_address(mut self, value: Patch<Vec<String>>) -> Self {
        self.inline_exception_ip_address = value;
        self
    }
    pub fn mica_engine_spyware_enabled(
        mut self,
        value: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    ) -> Self {
        self.mica_engine_spyware_enabled = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rules(mut self, value: Patch<Vec<AntiSpywareRuleBaseModel>>) -> Self {
        self.rules = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn threat_exception(mut self, value: Patch<Vec<AntiSpywareThreatExceptionBase>>) -> Self {
        self.threat_exception = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareProfileResponseModel> {
        Ok(AntiSpywareProfileResponseModel {
            cloud_inline_analysis: self.cloud_inline_analysis,
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            inline_exception_edl_url: self.inline_exception_edl_url,
            inline_exception_ip_address: self.inline_exception_ip_address,
            mica_engine_spyware_enabled: self.mica_engine_spyware_enabled,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self.rules,
            snippet: self.snippet,
            threat_exception: self.threat_exception,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareProfileUpdateModel {
    #[serde(rename = "cloud_inline_analysis", default)]
    pub cloud_inline_analysis: Patch<bool>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "inline_exception_edl_url", default)]
    pub inline_exception_edl_url: Patch<Vec<String>>,
    #[serde(rename = "inline_exception_ip_address", default)]
    pub inline_exception_ip_address: Patch<Vec<String>>,
    #[serde(rename = "mica_engine_spyware_enabled", default)]
    pub mica_engine_spyware_enabled: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rules", default)]
    pub rules: Patch<Vec<AntiSpywareRuleBaseModel>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "threat_exception", default)]
    pub threat_exception: Patch<Vec<AntiSpywareThreatExceptionBase>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cloud_inline_analysis",
            "description",
            "device",
            "folder",
            "id",
            "inline_exception_edl_url",
            "inline_exception_ip_address",
            "mica_engine_spyware_enabled",
            "name",
            "rules",
            "snippet",
            "threat_exception",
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
        if !self.cloud_inline_analysis.is_unset() {
            map.serialize_entry("cloud_inline_analysis", &self.cloud_inline_analysis)?;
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
        if !self.inline_exception_edl_url.is_unset() {
            map.serialize_entry("inline_exception_edl_url", &self.inline_exception_edl_url)?;
        }
        if !self.inline_exception_ip_address.is_unset() {
            map.serialize_entry(
                "inline_exception_ip_address",
                &self.inline_exception_ip_address,
            )?;
        }
        if !self.mica_engine_spyware_enabled.is_unset() {
            map.serialize_entry(
                "mica_engine_spyware_enabled",
                &self.mica_engine_spyware_enabled,
            )?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.threat_exception.is_unset() {
            map.serialize_entry("threat_exception", &self.threat_exception)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareProfileUpdateModel {
    pub fn builder() -> AntiSpywareProfileUpdateModelBuilder {
        <AntiSpywareProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareProfileUpdateModelBuilder {
    cloud_inline_analysis: Patch<bool>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    inline_exception_edl_url: Patch<Vec<String>>,
    inline_exception_ip_address: Patch<Vec<String>>,
    mica_engine_spyware_enabled: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    name: Option<String>,
    rules: Patch<Vec<AntiSpywareRuleBaseModel>>,
    snippet: Patch<String>,
    threat_exception: Patch<Vec<AntiSpywareThreatExceptionBase>>,
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareProfileUpdateModelBuilder {
    pub fn cloud_inline_analysis(mut self, value: Patch<bool>) -> Self {
        self.cloud_inline_analysis = value;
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
    pub fn inline_exception_edl_url(mut self, value: Patch<Vec<String>>) -> Self {
        self.inline_exception_edl_url = value;
        self
    }
    pub fn inline_exception_ip_address(mut self, value: Patch<Vec<String>>) -> Self {
        self.inline_exception_ip_address = value;
        self
    }
    pub fn mica_engine_spyware_enabled(
        mut self,
        value: Patch<Vec<AntiSpywareMicaEngineSpywareEnabledEntry>>,
    ) -> Self {
        self.mica_engine_spyware_enabled = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rules(mut self, value: Patch<Vec<AntiSpywareRuleBaseModel>>) -> Self {
        self.rules = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn threat_exception(mut self, value: Patch<Vec<AntiSpywareThreatExceptionBase>>) -> Self {
        self.threat_exception = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareProfileUpdateModel> {
        Ok(AntiSpywareProfileUpdateModel {
            cloud_inline_analysis: self.cloud_inline_analysis,
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            inline_exception_edl_url: self.inline_exception_edl_url,
            inline_exception_ip_address: self.inline_exception_ip_address,
            mica_engine_spyware_enabled: self.mica_engine_spyware_enabled,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self.rules,
            snippet: self.snippet,
            threat_exception: self.threat_exception,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareRuleBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareRuleBaseModel {
    #[serde(rename = "action", default)]
    pub action: Patch<AntiSpywareActionResponse>,
    #[serde(rename = "category")]
    pub category: AntiSpywareCategory,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "packet_capture", default)]
    pub packet_capture: Patch<AntiSpywarePacketCapture>,
    #[serde(rename = "severity")]
    pub severity: Vec<AntiSpywareSeverity>,
    #[serde(rename = "threat_name", default)]
    pub threat_name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareRuleBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "category",
            "name",
            "packet_capture",
            "severity",
            "threat_name",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        map.serialize_entry("category", &self.category)?;
        map.serialize_entry("name", &self.name)?;
        if !self.packet_capture.is_unset() {
            map.serialize_entry("packet_capture", &self.packet_capture)?;
        }
        map.serialize_entry("severity", &self.severity)?;
        if !self.threat_name.is_unset() {
            map.serialize_entry("threat_name", &self.threat_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareRuleBaseModel {
    pub fn builder() -> AntiSpywareRuleBaseModelBuilder {
        <AntiSpywareRuleBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareRuleBaseModelBuilder {
    action: Patch<AntiSpywareActionResponse>,
    category: Option<AntiSpywareCategory>,
    name: Option<String>,
    packet_capture: Patch<AntiSpywarePacketCapture>,
    severity: Option<Vec<AntiSpywareSeverity>>,
    threat_name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareRuleBaseModelBuilder {
    pub fn action(mut self, value: Patch<AntiSpywareActionResponse>) -> Self {
        self.action = value;
        self
    }
    pub fn category(mut self, value: AntiSpywareCategory) -> Self {
        self.category = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn packet_capture(mut self, value: Patch<AntiSpywarePacketCapture>) -> Self {
        self.packet_capture = value;
        self
    }
    pub fn severity(mut self, value: Vec<AntiSpywareSeverity>) -> Self {
        self.severity = Some(value);
        self
    }
    pub fn threat_name(mut self, value: Patch<String>) -> Self {
        self.threat_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareRuleBaseModel> {
        Ok(AntiSpywareRuleBaseModel {
            action: self.action,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            packet_capture: self.packet_capture,
            severity: self
                .severity
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            threat_name: self.threat_name,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareRuleBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareRuleBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareRuleBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareRuleBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.anti_spyware_profiles.AntiSpywareThreatExceptionBase`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AntiSpywareThreatExceptionBase {
    #[serde(rename = "action", default)]
    pub action: Patch<AntiSpywareActionResponse>,
    #[serde(rename = "exempt_ip", default)]
    pub exempt_ip: Patch<Vec<AntiSpywareExemptIpEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "notes", default)]
    pub notes: Patch<String>,
    #[serde(rename = "packet_capture")]
    pub packet_capture: AntiSpywarePacketCapture,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AntiSpywareThreatExceptionBase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "exempt_ip", "name", "notes", "packet_capture"];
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
        if !self.exempt_ip.is_unset() {
            map.serialize_entry("exempt_ip", &self.exempt_ip)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.notes.is_unset() {
            map.serialize_entry("notes", &self.notes)?;
        }
        map.serialize_entry("packet_capture", &self.packet_capture)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AntiSpywareThreatExceptionBase {
    pub fn builder() -> AntiSpywareThreatExceptionBaseBuilder {
        <AntiSpywareThreatExceptionBaseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AntiSpywareThreatExceptionBaseBuilder {
    action: Patch<AntiSpywareActionResponse>,
    exempt_ip: Patch<Vec<AntiSpywareExemptIpEntry>>,
    name: Option<String>,
    notes: Patch<String>,
    packet_capture: Option<AntiSpywarePacketCapture>,
    extensions: Extensions<JsonValue>,
}
impl AntiSpywareThreatExceptionBaseBuilder {
    pub fn action(mut self, value: Patch<AntiSpywareActionResponse>) -> Self {
        self.action = value;
        self
    }
    pub fn exempt_ip(mut self, value: Patch<Vec<AntiSpywareExemptIpEntry>>) -> Self {
        self.exempt_ip = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn notes(mut self, value: Patch<String>) -> Self {
        self.notes = value;
        self
    }
    pub fn packet_capture(mut self, value: AntiSpywarePacketCapture) -> Self {
        self.packet_capture = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AntiSpywareThreatExceptionBase> {
        Ok(AntiSpywareThreatExceptionBase {
            action: self.action,
            exempt_ip: self.exempt_ip,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            notes: self.notes,
            packet_capture: self
                .packet_capture
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AntiSpywareThreatExceptionBaseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareThreatExceptionBaseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AntiSpywareThreatExceptionBase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AntiSpywareThreatExceptionBase([REDACTED])")
    }
}
