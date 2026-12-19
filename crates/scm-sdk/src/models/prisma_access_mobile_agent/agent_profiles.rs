//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.agent_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.AgentProfileOperatingSystem`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AgentProfileOperatingSystem {
    Android,
    Chrome,
    IoT,
    Linux,
    Mac,
    Windows,
    WindowsUwp,
    IOs,
    Unknown(String),
}
impl AgentProfileOperatingSystem {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Android => "Android",
            Self::Chrome => "Chrome",
            Self::IoT => "IoT",
            Self::Linux => "Linux",
            Self::Mac => "Mac",
            Self::Windows => "Windows",
            Self::WindowsUwp => "WindowsUWP",
            Self::IOs => "iOS",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for AgentProfileOperatingSystem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AgentProfileOperatingSystem {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "Android" => Self::Android,
            "Chrome" => Self::Chrome,
            "IoT" => Self::IoT,
            "Linux" => Self::Linux,
            "Mac" => Self::Mac,
            "Windows" => Self::Windows,
            "WindowsUWP" => Self::WindowsUwp,
            "iOS" => Self::IOs,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AgentProfileOperatingSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfileOperatingSystem([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.ConnectMethodValue`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConnectMethodValue {
    UserLogon,
    PreLogon,
    OnDemand,
    PreLogonThenOnDemand,
    Unknown(String),
}
impl ConnectMethodValue {
    pub fn as_str(&self) -> &str {
        match self {
            Self::UserLogon => "user-logon",
            Self::PreLogon => "pre-logon",
            Self::OnDemand => "on-demand",
            Self::PreLogonThenOnDemand => "pre-logon-then-on-demand",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for ConnectMethodValue {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ConnectMethodValue {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "user-logon" => Self::UserLogon,
            "pre-logon" => Self::PreLogon,
            "on-demand" => Self::OnDemand,
            "pre-logon-then-on-demand" => Self::PreLogonThenOnDemand,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ConnectMethodValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectMethodValue([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.GatewayPriority`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayPriority {
    V0,
    V1,
    V2,
    V3,
    V4,
    V5,
    Unknown(String),
}
impl GatewayPriority {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V0 => "0",
            Self::V1 => "1",
            Self::V2 => "2",
            Self::V3 => "3",
            Self::V4 => "4",
            Self::V5 => "5",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for GatewayPriority {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayPriority {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "0" => Self::V0,
            "1" => Self::V1,
            "2" => Self::V2,
            "3" => Self::V3,
            "4" => Self::V4,
            "5" => Self::V5,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayPriority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPriority([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.SaveUserCredentials`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SaveUserCredentials {
    V0,
    V1,
    V2,
    V3,
    Unknown(String),
}
impl SaveUserCredentials {
    pub fn as_str(&self) -> &str {
        match self {
            Self::V0 => "0",
            Self::V1 => "1",
            Self::V2 => "2",
            Self::V3 => "3",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SaveUserCredentials {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SaveUserCredentials {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "0" => Self::V0,
            "1" => Self::V1,
            "2" => Self::V2,
            "3" => Self::V3,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SaveUserCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SaveUserCredentials([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.ThirdPartyVpnClient`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ThirdPartyVpnClient {
    PanVirtualEthernetAdapter,
    JuniperNetworkVirtualAdapter,
    CiscoSystemsVpnAdapter,
    Unknown(String),
}
impl ThirdPartyVpnClient {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PanVirtualEthernetAdapter => "PAN Virtual Ethernet Adapter",
            Self::JuniperNetworkVirtualAdapter => "Juniper Network Virtual Adapter",
            Self::CiscoSystemsVpnAdapter => "Cisco Systems VPN Adapter",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for ThirdPartyVpnClient {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ThirdPartyVpnClient {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "PAN Virtual Ethernet Adapter" => Self::PanVirtualEthernetAdapter,
            "Juniper Network Virtual Adapter" => Self::JuniperNetworkVirtualAdapter,
            "Cisco Systems VPN Adapter" => Self::CiscoSystemsVpnAdapter,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ThirdPartyVpnClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ThirdPartyVpnClient([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.AcceptCookie`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AcceptCookie {
    #[serde(rename = "cookie_lifetime", default)]
    pub cookie_lifetime: Patch<CookieLifetime>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AcceptCookie {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["cookie_lifetime"];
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
        if !self.cookie_lifetime.is_unset() {
            map.serialize_entry("cookie_lifetime", &self.cookie_lifetime)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AcceptCookie {
    pub fn builder() -> AcceptCookieBuilder {
        <AcceptCookieBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AcceptCookieBuilder {
    cookie_lifetime: Patch<CookieLifetime>,
    extensions: Extensions<JsonValue>,
}
impl AcceptCookieBuilder {
    pub fn cookie_lifetime(mut self, value: Patch<CookieLifetime>) -> Self {
        self.cookie_lifetime = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AcceptCookie> {
        Ok(AcceptCookie {
            cookie_lifetime: self.cookie_lifetime,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AcceptCookieBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AcceptCookieBuilder([REDACTED])")
    }
}
impl fmt::Debug for AcceptCookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AcceptCookie([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.AgentProfileCertificate`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentProfileCertificate {
    #[serde(rename = "criteria", default)]
    pub criteria: Patch<CertificateCriteria>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentProfileCertificate {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria"];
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
        if !self.criteria.is_unset() {
            map.serialize_entry("criteria", &self.criteria)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentProfileCertificate {
    pub fn builder() -> AgentProfileCertificateBuilder {
        <AgentProfileCertificateBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AgentProfileCertificateBuilder {
    criteria: Patch<CertificateCriteria>,
    extensions: Extensions<JsonValue>,
}
impl AgentProfileCertificateBuilder {
    pub fn criteria(mut self, value: Patch<CertificateCriteria>) -> Self {
        self.criteria = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentProfileCertificate> {
        Ok(AgentProfileCertificate {
            criteria: self.criteria,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AgentProfileCertificateBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfileCertificateBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentProfileCertificate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfileCertificate([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.AgentProfilesBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentProfilesBaseModel {
    #[serde(rename = "agent_ui", default)]
    pub agent_ui: Patch<AgentUI>,
    #[serde(rename = "authentication_override", default)]
    pub authentication_override: Patch<AuthenticationOverride>,
    #[serde(rename = "certificate", default)]
    pub certificate: Patch<AgentProfileCertificate>,
    #[serde(rename = "client_certificate", default)]
    pub client_certificate: Patch<ClientCertificate>,
    #[serde(rename = "custom_checks", default)]
    pub custom_checks: Patch<CustomChecks>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "gateways", default)]
    pub gateways: Patch<Gateways>,
    #[serde(rename = "gp_app_config", default)]
    pub gp_app_config: Patch<GPAppConfig>,
    #[serde(rename = "hip_collection", default)]
    pub hip_collection: Patch<HipCollection>,
    #[serde(rename = "internal_host_detection", default)]
    pub internal_host_detection: Patch<InternalHostDetection>,
    #[serde(rename = "internal_host_detection_v6", default)]
    pub internal_host_detection_v6: Patch<InternalHostDetectionV6>,
    #[serde(rename = "machine_account_exists_with_serialno", default)]
    pub machine_account_exists_with_serialno: Patch<MachineAccountExistsWithSerialno>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "os", default)]
    pub os: Patch<Vec<AgentProfileOperatingSystem>>,
    #[serde(rename = "save_user_credentials", default)]
    pub save_user_credentials: Patch<SaveUserCredentials>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "third_party_vpn_clients", default)]
    pub third_party_vpn_clients: Patch<Vec<ThirdPartyVpnClient>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentProfilesBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "agent_ui",
            "authentication_override",
            "certificate",
            "client_certificate",
            "custom_checks",
            "folder",
            "gateways",
            "gp_app_config",
            "hip_collection",
            "internal_host_detection",
            "internal_host_detection_v6",
            "machine_account_exists_with_serialno",
            "name",
            "os",
            "save_user_credentials",
            "source_user",
            "third_party_vpn_clients",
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
        if !self.agent_ui.is_unset() {
            map.serialize_entry("agent_ui", &self.agent_ui)?;
        }
        if !self.authentication_override.is_unset() {
            map.serialize_entry("authentication_override", &self.authentication_override)?;
        }
        if !self.certificate.is_unset() {
            map.serialize_entry("certificate", &self.certificate)?;
        }
        if !self.client_certificate.is_unset() {
            map.serialize_entry("client_certificate", &self.client_certificate)?;
        }
        if !self.custom_checks.is_unset() {
            map.serialize_entry("custom_checks", &self.custom_checks)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.gateways.is_unset() {
            map.serialize_entry("gateways", &self.gateways)?;
        }
        if !self.gp_app_config.is_unset() {
            map.serialize_entry("gp_app_config", &self.gp_app_config)?;
        }
        if !self.hip_collection.is_unset() {
            map.serialize_entry("hip_collection", &self.hip_collection)?;
        }
        if !self.internal_host_detection.is_unset() {
            map.serialize_entry("internal_host_detection", &self.internal_host_detection)?;
        }
        if !self.internal_host_detection_v6.is_unset() {
            map.serialize_entry(
                "internal_host_detection_v6",
                &self.internal_host_detection_v6,
            )?;
        }
        if !self.machine_account_exists_with_serialno.is_unset() {
            map.serialize_entry(
                "machine_account_exists_with_serialno",
                &self.machine_account_exists_with_serialno,
            )?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.save_user_credentials.is_unset() {
            map.serialize_entry("save_user_credentials", &self.save_user_credentials)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
        }
        if !self.third_party_vpn_clients.is_unset() {
            map.serialize_entry("third_party_vpn_clients", &self.third_party_vpn_clients)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentProfilesBaseModel {
    pub fn builder() -> AgentProfilesBaseModelBuilder {
        <AgentProfilesBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AgentProfilesBaseModelBuilder {
    agent_ui: Patch<AgentUI>,
    authentication_override: Patch<AuthenticationOverride>,
    certificate: Patch<AgentProfileCertificate>,
    client_certificate: Patch<ClientCertificate>,
    custom_checks: Patch<CustomChecks>,
    folder: Patch<String>,
    gateways: Patch<Gateways>,
    gp_app_config: Patch<GPAppConfig>,
    hip_collection: Patch<HipCollection>,
    internal_host_detection: Patch<InternalHostDetection>,
    internal_host_detection_v6: Patch<InternalHostDetectionV6>,
    machine_account_exists_with_serialno: Patch<MachineAccountExistsWithSerialno>,
    name: Option<String>,
    os: Patch<Vec<AgentProfileOperatingSystem>>,
    save_user_credentials: Patch<SaveUserCredentials>,
    source_user: Patch<Vec<String>>,
    third_party_vpn_clients: Patch<Vec<ThirdPartyVpnClient>>,
    extensions: Extensions<JsonValue>,
}
impl AgentProfilesBaseModelBuilder {
    pub fn agent_ui(mut self, value: Patch<AgentUI>) -> Self {
        self.agent_ui = value;
        self
    }
    pub fn authentication_override(mut self, value: Patch<AuthenticationOverride>) -> Self {
        self.authentication_override = value;
        self
    }
    pub fn certificate(mut self, value: Patch<AgentProfileCertificate>) -> Self {
        self.certificate = value;
        self
    }
    pub fn client_certificate(mut self, value: Patch<ClientCertificate>) -> Self {
        self.client_certificate = value;
        self
    }
    pub fn custom_checks(mut self, value: Patch<CustomChecks>) -> Self {
        self.custom_checks = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn gateways(mut self, value: Patch<Gateways>) -> Self {
        self.gateways = value;
        self
    }
    pub fn gp_app_config(mut self, value: Patch<GPAppConfig>) -> Self {
        self.gp_app_config = value;
        self
    }
    pub fn hip_collection(mut self, value: Patch<HipCollection>) -> Self {
        self.hip_collection = value;
        self
    }
    pub fn internal_host_detection(mut self, value: Patch<InternalHostDetection>) -> Self {
        self.internal_host_detection = value;
        self
    }
    pub fn internal_host_detection_v6(mut self, value: Patch<InternalHostDetectionV6>) -> Self {
        self.internal_host_detection_v6 = value;
        self
    }
    pub fn machine_account_exists_with_serialno(
        mut self,
        value: Patch<MachineAccountExistsWithSerialno>,
    ) -> Self {
        self.machine_account_exists_with_serialno = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn os(mut self, value: Patch<Vec<AgentProfileOperatingSystem>>) -> Self {
        self.os = value;
        self
    }
    pub fn save_user_credentials(mut self, value: Patch<SaveUserCredentials>) -> Self {
        self.save_user_credentials = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn third_party_vpn_clients(mut self, value: Patch<Vec<ThirdPartyVpnClient>>) -> Self {
        self.third_party_vpn_clients = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentProfilesBaseModel> {
        Ok(AgentProfilesBaseModel {
            agent_ui: self.agent_ui,
            authentication_override: self.authentication_override,
            certificate: self.certificate,
            client_certificate: self.client_certificate,
            custom_checks: self.custom_checks,
            folder: self.folder,
            gateways: self.gateways,
            gp_app_config: self.gp_app_config,
            hip_collection: self.hip_collection,
            internal_host_detection: self.internal_host_detection,
            internal_host_detection_v6: self.internal_host_detection_v6,
            machine_account_exists_with_serialno: self.machine_account_exists_with_serialno,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            os: self.os,
            save_user_credentials: self.save_user_credentials,
            source_user: self.source_user,
            third_party_vpn_clients: self.third_party_vpn_clients,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AgentProfilesBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfilesBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentProfilesBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfilesBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.AgentProfilesCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentProfilesCreateModel {
    #[serde(rename = "agent_ui", default)]
    pub agent_ui: Patch<AgentUI>,
    #[serde(rename = "authentication_override", default)]
    pub authentication_override: Patch<AuthenticationOverride>,
    #[serde(rename = "certificate", default)]
    pub certificate: Patch<AgentProfileCertificate>,
    #[serde(rename = "client_certificate", default)]
    pub client_certificate: Patch<ClientCertificate>,
    #[serde(rename = "custom_checks", default)]
    pub custom_checks: Patch<CustomChecks>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "gateways", default)]
    pub gateways: Patch<Gateways>,
    #[serde(rename = "gp_app_config", default)]
    pub gp_app_config: Patch<GPAppConfig>,
    #[serde(rename = "hip_collection", default)]
    pub hip_collection: Patch<HipCollection>,
    #[serde(rename = "internal_host_detection", default)]
    pub internal_host_detection: Patch<InternalHostDetection>,
    #[serde(rename = "internal_host_detection_v6", default)]
    pub internal_host_detection_v6: Patch<InternalHostDetectionV6>,
    #[serde(rename = "machine_account_exists_with_serialno", default)]
    pub machine_account_exists_with_serialno: Patch<MachineAccountExistsWithSerialno>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "os", default)]
    pub os: Patch<Vec<AgentProfileOperatingSystem>>,
    #[serde(rename = "save_user_credentials", default)]
    pub save_user_credentials: Patch<SaveUserCredentials>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "third_party_vpn_clients", default)]
    pub third_party_vpn_clients: Patch<Vec<ThirdPartyVpnClient>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentProfilesCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "agent_ui",
            "authentication_override",
            "certificate",
            "client_certificate",
            "custom_checks",
            "folder",
            "gateways",
            "gp_app_config",
            "hip_collection",
            "internal_host_detection",
            "internal_host_detection_v6",
            "machine_account_exists_with_serialno",
            "name",
            "os",
            "save_user_credentials",
            "source_user",
            "third_party_vpn_clients",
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
        if !self.agent_ui.is_unset() {
            map.serialize_entry("agent_ui", &self.agent_ui)?;
        }
        if !self.authentication_override.is_unset() {
            map.serialize_entry("authentication_override", &self.authentication_override)?;
        }
        if !self.certificate.is_unset() {
            map.serialize_entry("certificate", &self.certificate)?;
        }
        if !self.client_certificate.is_unset() {
            map.serialize_entry("client_certificate", &self.client_certificate)?;
        }
        if !self.custom_checks.is_unset() {
            map.serialize_entry("custom_checks", &self.custom_checks)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.gateways.is_unset() {
            map.serialize_entry("gateways", &self.gateways)?;
        }
        if !self.gp_app_config.is_unset() {
            map.serialize_entry("gp_app_config", &self.gp_app_config)?;
        }
        if !self.hip_collection.is_unset() {
            map.serialize_entry("hip_collection", &self.hip_collection)?;
        }
        if !self.internal_host_detection.is_unset() {
            map.serialize_entry("internal_host_detection", &self.internal_host_detection)?;
        }
        if !self.internal_host_detection_v6.is_unset() {
            map.serialize_entry(
                "internal_host_detection_v6",
                &self.internal_host_detection_v6,
            )?;
        }
        if !self.machine_account_exists_with_serialno.is_unset() {
            map.serialize_entry(
                "machine_account_exists_with_serialno",
                &self.machine_account_exists_with_serialno,
            )?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.save_user_credentials.is_unset() {
            map.serialize_entry("save_user_credentials", &self.save_user_credentials)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
        }
        if !self.third_party_vpn_clients.is_unset() {
            map.serialize_entry("third_party_vpn_clients", &self.third_party_vpn_clients)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentProfilesCreateModel {
    pub fn builder() -> AgentProfilesCreateModelBuilder {
        <AgentProfilesCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AgentProfilesCreateModelBuilder {
    agent_ui: Patch<AgentUI>,
    authentication_override: Patch<AuthenticationOverride>,
    certificate: Patch<AgentProfileCertificate>,
    client_certificate: Patch<ClientCertificate>,
    custom_checks: Patch<CustomChecks>,
    folder: Patch<String>,
    gateways: Patch<Gateways>,
    gp_app_config: Patch<GPAppConfig>,
    hip_collection: Patch<HipCollection>,
    internal_host_detection: Patch<InternalHostDetection>,
    internal_host_detection_v6: Patch<InternalHostDetectionV6>,
    machine_account_exists_with_serialno: Patch<MachineAccountExistsWithSerialno>,
    name: Option<String>,
    os: Patch<Vec<AgentProfileOperatingSystem>>,
    save_user_credentials: Patch<SaveUserCredentials>,
    source_user: Patch<Vec<String>>,
    third_party_vpn_clients: Patch<Vec<ThirdPartyVpnClient>>,
    extensions: Extensions<JsonValue>,
}
impl AgentProfilesCreateModelBuilder {
    pub fn agent_ui(mut self, value: Patch<AgentUI>) -> Self {
        self.agent_ui = value;
        self
    }
    pub fn authentication_override(mut self, value: Patch<AuthenticationOverride>) -> Self {
        self.authentication_override = value;
        self
    }
    pub fn certificate(mut self, value: Patch<AgentProfileCertificate>) -> Self {
        self.certificate = value;
        self
    }
    pub fn client_certificate(mut self, value: Patch<ClientCertificate>) -> Self {
        self.client_certificate = value;
        self
    }
    pub fn custom_checks(mut self, value: Patch<CustomChecks>) -> Self {
        self.custom_checks = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn gateways(mut self, value: Patch<Gateways>) -> Self {
        self.gateways = value;
        self
    }
    pub fn gp_app_config(mut self, value: Patch<GPAppConfig>) -> Self {
        self.gp_app_config = value;
        self
    }
    pub fn hip_collection(mut self, value: Patch<HipCollection>) -> Self {
        self.hip_collection = value;
        self
    }
    pub fn internal_host_detection(mut self, value: Patch<InternalHostDetection>) -> Self {
        self.internal_host_detection = value;
        self
    }
    pub fn internal_host_detection_v6(mut self, value: Patch<InternalHostDetectionV6>) -> Self {
        self.internal_host_detection_v6 = value;
        self
    }
    pub fn machine_account_exists_with_serialno(
        mut self,
        value: Patch<MachineAccountExistsWithSerialno>,
    ) -> Self {
        self.machine_account_exists_with_serialno = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn os(mut self, value: Patch<Vec<AgentProfileOperatingSystem>>) -> Self {
        self.os = value;
        self
    }
    pub fn save_user_credentials(mut self, value: Patch<SaveUserCredentials>) -> Self {
        self.save_user_credentials = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn third_party_vpn_clients(mut self, value: Patch<Vec<ThirdPartyVpnClient>>) -> Self {
        self.third_party_vpn_clients = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentProfilesCreateModel> {
        Ok(AgentProfilesCreateModel {
            agent_ui: self.agent_ui,
            authentication_override: self.authentication_override,
            certificate: self.certificate,
            client_certificate: self.client_certificate,
            custom_checks: self.custom_checks,
            folder: self.folder,
            gateways: self.gateways,
            gp_app_config: self.gp_app_config,
            hip_collection: self.hip_collection,
            internal_host_detection: self.internal_host_detection,
            internal_host_detection_v6: self.internal_host_detection_v6,
            machine_account_exists_with_serialno: self.machine_account_exists_with_serialno,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            os: self.os,
            save_user_credentials: self.save_user_credentials,
            source_user: self.source_user,
            third_party_vpn_clients: self.third_party_vpn_clients,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AgentProfilesCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfilesCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentProfilesCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfilesCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.AgentProfilesResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentProfilesResponseModel {
    #[serde(rename = "agent_ui", default)]
    pub agent_ui: Patch<AgentUI>,
    #[serde(rename = "authentication_override", default)]
    pub authentication_override: Patch<AuthenticationOverride>,
    #[serde(rename = "certificate", default)]
    pub certificate: Patch<AgentProfileCertificate>,
    #[serde(rename = "client_certificate", default)]
    pub client_certificate: Patch<ClientCertificate>,
    #[serde(rename = "custom_checks", default)]
    pub custom_checks: Patch<CustomChecks>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "gateways", default)]
    pub gateways: Patch<Gateways>,
    #[serde(rename = "gp_app_config", default)]
    pub gp_app_config: Patch<GPAppConfig>,
    #[serde(rename = "hip_collection", default)]
    pub hip_collection: Patch<HipCollection>,
    #[serde(rename = "internal_host_detection", default)]
    pub internal_host_detection: Patch<InternalHostDetection>,
    #[serde(rename = "internal_host_detection_v6", default)]
    pub internal_host_detection_v6: Patch<InternalHostDetectionV6>,
    #[serde(rename = "machine_account_exists_with_serialno", default)]
    pub machine_account_exists_with_serialno: Patch<MachineAccountExistsWithSerialno>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "os", default)]
    pub os: Patch<Vec<AgentProfileOperatingSystem>>,
    #[serde(rename = "save_user_credentials", default)]
    pub save_user_credentials: Patch<SaveUserCredentials>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "third_party_vpn_clients", default)]
    pub third_party_vpn_clients: Patch<Vec<ThirdPartyVpnClient>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentProfilesResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "agent_ui",
            "authentication_override",
            "certificate",
            "client_certificate",
            "custom_checks",
            "folder",
            "gateways",
            "gp_app_config",
            "hip_collection",
            "internal_host_detection",
            "internal_host_detection_v6",
            "machine_account_exists_with_serialno",
            "name",
            "os",
            "save_user_credentials",
            "source_user",
            "third_party_vpn_clients",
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
        if !self.agent_ui.is_unset() {
            map.serialize_entry("agent_ui", &self.agent_ui)?;
        }
        if !self.authentication_override.is_unset() {
            map.serialize_entry("authentication_override", &self.authentication_override)?;
        }
        if !self.certificate.is_unset() {
            map.serialize_entry("certificate", &self.certificate)?;
        }
        if !self.client_certificate.is_unset() {
            map.serialize_entry("client_certificate", &self.client_certificate)?;
        }
        if !self.custom_checks.is_unset() {
            map.serialize_entry("custom_checks", &self.custom_checks)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.gateways.is_unset() {
            map.serialize_entry("gateways", &self.gateways)?;
        }
        if !self.gp_app_config.is_unset() {
            map.serialize_entry("gp_app_config", &self.gp_app_config)?;
        }
        if !self.hip_collection.is_unset() {
            map.serialize_entry("hip_collection", &self.hip_collection)?;
        }
        if !self.internal_host_detection.is_unset() {
            map.serialize_entry("internal_host_detection", &self.internal_host_detection)?;
        }
        if !self.internal_host_detection_v6.is_unset() {
            map.serialize_entry(
                "internal_host_detection_v6",
                &self.internal_host_detection_v6,
            )?;
        }
        if !self.machine_account_exists_with_serialno.is_unset() {
            map.serialize_entry(
                "machine_account_exists_with_serialno",
                &self.machine_account_exists_with_serialno,
            )?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.save_user_credentials.is_unset() {
            map.serialize_entry("save_user_credentials", &self.save_user_credentials)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
        }
        if !self.third_party_vpn_clients.is_unset() {
            map.serialize_entry("third_party_vpn_clients", &self.third_party_vpn_clients)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentProfilesResponseModel {
    pub fn builder() -> AgentProfilesResponseModelBuilder {
        <AgentProfilesResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AgentProfilesResponseModelBuilder {
    agent_ui: Patch<AgentUI>,
    authentication_override: Patch<AuthenticationOverride>,
    certificate: Patch<AgentProfileCertificate>,
    client_certificate: Patch<ClientCertificate>,
    custom_checks: Patch<CustomChecks>,
    folder: Patch<String>,
    gateways: Patch<Gateways>,
    gp_app_config: Patch<GPAppConfig>,
    hip_collection: Patch<HipCollection>,
    internal_host_detection: Patch<InternalHostDetection>,
    internal_host_detection_v6: Patch<InternalHostDetectionV6>,
    machine_account_exists_with_serialno: Patch<MachineAccountExistsWithSerialno>,
    name: Option<String>,
    os: Patch<Vec<AgentProfileOperatingSystem>>,
    save_user_credentials: Patch<SaveUserCredentials>,
    source_user: Patch<Vec<String>>,
    third_party_vpn_clients: Patch<Vec<ThirdPartyVpnClient>>,
    extensions: Extensions<JsonValue>,
}
impl AgentProfilesResponseModelBuilder {
    pub fn agent_ui(mut self, value: Patch<AgentUI>) -> Self {
        self.agent_ui = value;
        self
    }
    pub fn authentication_override(mut self, value: Patch<AuthenticationOverride>) -> Self {
        self.authentication_override = value;
        self
    }
    pub fn certificate(mut self, value: Patch<AgentProfileCertificate>) -> Self {
        self.certificate = value;
        self
    }
    pub fn client_certificate(mut self, value: Patch<ClientCertificate>) -> Self {
        self.client_certificate = value;
        self
    }
    pub fn custom_checks(mut self, value: Patch<CustomChecks>) -> Self {
        self.custom_checks = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn gateways(mut self, value: Patch<Gateways>) -> Self {
        self.gateways = value;
        self
    }
    pub fn gp_app_config(mut self, value: Patch<GPAppConfig>) -> Self {
        self.gp_app_config = value;
        self
    }
    pub fn hip_collection(mut self, value: Patch<HipCollection>) -> Self {
        self.hip_collection = value;
        self
    }
    pub fn internal_host_detection(mut self, value: Patch<InternalHostDetection>) -> Self {
        self.internal_host_detection = value;
        self
    }
    pub fn internal_host_detection_v6(mut self, value: Patch<InternalHostDetectionV6>) -> Self {
        self.internal_host_detection_v6 = value;
        self
    }
    pub fn machine_account_exists_with_serialno(
        mut self,
        value: Patch<MachineAccountExistsWithSerialno>,
    ) -> Self {
        self.machine_account_exists_with_serialno = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn os(mut self, value: Patch<Vec<AgentProfileOperatingSystem>>) -> Self {
        self.os = value;
        self
    }
    pub fn save_user_credentials(mut self, value: Patch<SaveUserCredentials>) -> Self {
        self.save_user_credentials = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn third_party_vpn_clients(mut self, value: Patch<Vec<ThirdPartyVpnClient>>) -> Self {
        self.third_party_vpn_clients = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentProfilesResponseModel> {
        Ok(AgentProfilesResponseModel {
            agent_ui: self.agent_ui,
            authentication_override: self.authentication_override,
            certificate: self.certificate,
            client_certificate: self.client_certificate,
            custom_checks: self.custom_checks,
            folder: self.folder,
            gateways: self.gateways,
            gp_app_config: self.gp_app_config,
            hip_collection: self.hip_collection,
            internal_host_detection: self.internal_host_detection,
            internal_host_detection_v6: self.internal_host_detection_v6,
            machine_account_exists_with_serialno: self.machine_account_exists_with_serialno,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            os: self.os,
            save_user_credentials: self.save_user_credentials,
            source_user: self.source_user,
            third_party_vpn_clients: self.third_party_vpn_clients,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AgentProfilesResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfilesResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentProfilesResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfilesResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.AgentProfilesUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentProfilesUpdateModel {
    #[serde(rename = "agent_ui", default)]
    pub agent_ui: Patch<AgentUI>,
    #[serde(rename = "authentication_override", default)]
    pub authentication_override: Patch<AuthenticationOverride>,
    #[serde(rename = "certificate", default)]
    pub certificate: Patch<AgentProfileCertificate>,
    #[serde(rename = "client_certificate", default)]
    pub client_certificate: Patch<ClientCertificate>,
    #[serde(rename = "custom_checks", default)]
    pub custom_checks: Patch<CustomChecks>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "gateways", default)]
    pub gateways: Patch<Gateways>,
    #[serde(rename = "gp_app_config", default)]
    pub gp_app_config: Patch<GPAppConfig>,
    #[serde(rename = "hip_collection", default)]
    pub hip_collection: Patch<HipCollection>,
    #[serde(rename = "internal_host_detection", default)]
    pub internal_host_detection: Patch<InternalHostDetection>,
    #[serde(rename = "internal_host_detection_v6", default)]
    pub internal_host_detection_v6: Patch<InternalHostDetectionV6>,
    #[serde(rename = "machine_account_exists_with_serialno", default)]
    pub machine_account_exists_with_serialno: Patch<MachineAccountExistsWithSerialno>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "os", default)]
    pub os: Patch<Vec<AgentProfileOperatingSystem>>,
    #[serde(rename = "save_user_credentials", default)]
    pub save_user_credentials: Patch<SaveUserCredentials>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "third_party_vpn_clients", default)]
    pub third_party_vpn_clients: Patch<Vec<ThirdPartyVpnClient>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentProfilesUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "agent_ui",
            "authentication_override",
            "certificate",
            "client_certificate",
            "custom_checks",
            "folder",
            "gateways",
            "gp_app_config",
            "hip_collection",
            "internal_host_detection",
            "internal_host_detection_v6",
            "machine_account_exists_with_serialno",
            "name",
            "os",
            "save_user_credentials",
            "source_user",
            "third_party_vpn_clients",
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
        if !self.agent_ui.is_unset() {
            map.serialize_entry("agent_ui", &self.agent_ui)?;
        }
        if !self.authentication_override.is_unset() {
            map.serialize_entry("authentication_override", &self.authentication_override)?;
        }
        if !self.certificate.is_unset() {
            map.serialize_entry("certificate", &self.certificate)?;
        }
        if !self.client_certificate.is_unset() {
            map.serialize_entry("client_certificate", &self.client_certificate)?;
        }
        if !self.custom_checks.is_unset() {
            map.serialize_entry("custom_checks", &self.custom_checks)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.gateways.is_unset() {
            map.serialize_entry("gateways", &self.gateways)?;
        }
        if !self.gp_app_config.is_unset() {
            map.serialize_entry("gp_app_config", &self.gp_app_config)?;
        }
        if !self.hip_collection.is_unset() {
            map.serialize_entry("hip_collection", &self.hip_collection)?;
        }
        if !self.internal_host_detection.is_unset() {
            map.serialize_entry("internal_host_detection", &self.internal_host_detection)?;
        }
        if !self.internal_host_detection_v6.is_unset() {
            map.serialize_entry(
                "internal_host_detection_v6",
                &self.internal_host_detection_v6,
            )?;
        }
        if !self.machine_account_exists_with_serialno.is_unset() {
            map.serialize_entry(
                "machine_account_exists_with_serialno",
                &self.machine_account_exists_with_serialno,
            )?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.save_user_credentials.is_unset() {
            map.serialize_entry("save_user_credentials", &self.save_user_credentials)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
        }
        if !self.third_party_vpn_clients.is_unset() {
            map.serialize_entry("third_party_vpn_clients", &self.third_party_vpn_clients)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentProfilesUpdateModel {
    pub fn builder() -> AgentProfilesUpdateModelBuilder {
        <AgentProfilesUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AgentProfilesUpdateModelBuilder {
    agent_ui: Patch<AgentUI>,
    authentication_override: Patch<AuthenticationOverride>,
    certificate: Patch<AgentProfileCertificate>,
    client_certificate: Patch<ClientCertificate>,
    custom_checks: Patch<CustomChecks>,
    folder: Patch<String>,
    gateways: Patch<Gateways>,
    gp_app_config: Patch<GPAppConfig>,
    hip_collection: Patch<HipCollection>,
    internal_host_detection: Patch<InternalHostDetection>,
    internal_host_detection_v6: Patch<InternalHostDetectionV6>,
    machine_account_exists_with_serialno: Patch<MachineAccountExistsWithSerialno>,
    name: Option<String>,
    os: Patch<Vec<AgentProfileOperatingSystem>>,
    save_user_credentials: Patch<SaveUserCredentials>,
    source_user: Patch<Vec<String>>,
    third_party_vpn_clients: Patch<Vec<ThirdPartyVpnClient>>,
    extensions: Extensions<JsonValue>,
}
impl AgentProfilesUpdateModelBuilder {
    pub fn agent_ui(mut self, value: Patch<AgentUI>) -> Self {
        self.agent_ui = value;
        self
    }
    pub fn authentication_override(mut self, value: Patch<AuthenticationOverride>) -> Self {
        self.authentication_override = value;
        self
    }
    pub fn certificate(mut self, value: Patch<AgentProfileCertificate>) -> Self {
        self.certificate = value;
        self
    }
    pub fn client_certificate(mut self, value: Patch<ClientCertificate>) -> Self {
        self.client_certificate = value;
        self
    }
    pub fn custom_checks(mut self, value: Patch<CustomChecks>) -> Self {
        self.custom_checks = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn gateways(mut self, value: Patch<Gateways>) -> Self {
        self.gateways = value;
        self
    }
    pub fn gp_app_config(mut self, value: Patch<GPAppConfig>) -> Self {
        self.gp_app_config = value;
        self
    }
    pub fn hip_collection(mut self, value: Patch<HipCollection>) -> Self {
        self.hip_collection = value;
        self
    }
    pub fn internal_host_detection(mut self, value: Patch<InternalHostDetection>) -> Self {
        self.internal_host_detection = value;
        self
    }
    pub fn internal_host_detection_v6(mut self, value: Patch<InternalHostDetectionV6>) -> Self {
        self.internal_host_detection_v6 = value;
        self
    }
    pub fn machine_account_exists_with_serialno(
        mut self,
        value: Patch<MachineAccountExistsWithSerialno>,
    ) -> Self {
        self.machine_account_exists_with_serialno = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn os(mut self, value: Patch<Vec<AgentProfileOperatingSystem>>) -> Self {
        self.os = value;
        self
    }
    pub fn save_user_credentials(mut self, value: Patch<SaveUserCredentials>) -> Self {
        self.save_user_credentials = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn third_party_vpn_clients(mut self, value: Patch<Vec<ThirdPartyVpnClient>>) -> Self {
        self.third_party_vpn_clients = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentProfilesUpdateModel> {
        Ok(AgentProfilesUpdateModel {
            agent_ui: self.agent_ui,
            authentication_override: self.authentication_override,
            certificate: self.certificate,
            client_certificate: self.client_certificate,
            custom_checks: self.custom_checks,
            folder: self.folder,
            gateways: self.gateways,
            gp_app_config: self.gp_app_config,
            hip_collection: self.hip_collection,
            internal_host_detection: self.internal_host_detection,
            internal_host_detection_v6: self.internal_host_detection_v6,
            machine_account_exists_with_serialno: self.machine_account_exists_with_serialno,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            os: self.os,
            save_user_credentials: self.save_user_credentials,
            source_user: self.source_user,
            third_party_vpn_clients: self.third_party_vpn_clients,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AgentProfilesUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfilesUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentProfilesUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentProfilesUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.AgentUI`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentUI {
    #[serde(rename = "agent_user_override_timeout", default)]
    pub agent_user_override_timeout: Patch<i64>,
    #[serde(rename = "max_agent_user_overrides", default)]
    pub max_agent_user_overrides: Patch<i64>,
    #[serde(rename = "passcode", default)]
    pub passcode: Patch<String>,
    #[serde(rename = "uninstall_password", default)]
    pub uninstall_password: Patch<String>,
    #[serde(rename = "welcome_page", default)]
    pub welcome_page: Patch<WelcomePage>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentUI {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "agent_user_override_timeout",
            "max_agent_user_overrides",
            "passcode",
            "uninstall_password",
            "welcome_page",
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
        if !self.agent_user_override_timeout.is_unset() {
            map.serialize_entry(
                "agent_user_override_timeout",
                &self.agent_user_override_timeout,
            )?;
        }
        if !self.max_agent_user_overrides.is_unset() {
            map.serialize_entry("max_agent_user_overrides", &self.max_agent_user_overrides)?;
        }
        if !self.passcode.is_unset() {
            map.serialize_entry("passcode", &self.passcode)?;
        }
        if !self.uninstall_password.is_unset() {
            map.serialize_entry("uninstall_password", &self.uninstall_password)?;
        }
        if !self.welcome_page.is_unset() {
            map.serialize_entry("welcome_page", &self.welcome_page)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentUI {
    pub fn builder() -> AgentUIBuilder {
        <AgentUIBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AgentUIBuilder {
    agent_user_override_timeout: Patch<i64>,
    max_agent_user_overrides: Patch<i64>,
    passcode: Patch<String>,
    uninstall_password: Patch<String>,
    welcome_page: Patch<WelcomePage>,
    extensions: Extensions<JsonValue>,
}
impl AgentUIBuilder {
    pub fn agent_user_override_timeout(mut self, value: Patch<i64>) -> Self {
        self.agent_user_override_timeout = value;
        self
    }
    pub fn max_agent_user_overrides(mut self, value: Patch<i64>) -> Self {
        self.max_agent_user_overrides = value;
        self
    }
    pub fn passcode(mut self, value: Patch<String>) -> Self {
        self.passcode = value;
        self
    }
    pub fn uninstall_password(mut self, value: Patch<String>) -> Self {
        self.uninstall_password = value;
        self
    }
    pub fn welcome_page(mut self, value: Patch<WelcomePage>) -> Self {
        self.welcome_page = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentUI> {
        Ok(AgentUI {
            agent_user_override_timeout: self.agent_user_override_timeout,
            max_agent_user_overrides: self.max_agent_user_overrides,
            passcode: self.passcode,
            uninstall_password: self.uninstall_password,
            welcome_page: self.welcome_page,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AgentUIBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentUIBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentUI {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentUI([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.AuthenticationOverride`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationOverride {
    #[serde(rename = "accept_cookie", default)]
    pub accept_cookie: Patch<AcceptCookie>,
    #[serde(rename = "cookie_encrypt_decrypt_cert", default)]
    pub cookie_encrypt_decrypt_cert: Patch<String>,
    #[serde(rename = "generate_cookie", default)]
    pub generate_cookie: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationOverride {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "accept_cookie",
            "cookie_encrypt_decrypt_cert",
            "generate_cookie",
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
        if !self.accept_cookie.is_unset() {
            map.serialize_entry("accept_cookie", &self.accept_cookie)?;
        }
        if !self.cookie_encrypt_decrypt_cert.is_unset() {
            map.serialize_entry(
                "cookie_encrypt_decrypt_cert",
                &self.cookie_encrypt_decrypt_cert,
            )?;
        }
        if !self.generate_cookie.is_unset() {
            map.serialize_entry("generate_cookie", &self.generate_cookie)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthenticationOverride {
    pub fn builder() -> AuthenticationOverrideBuilder {
        <AuthenticationOverrideBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationOverrideBuilder {
    accept_cookie: Patch<AcceptCookie>,
    cookie_encrypt_decrypt_cert: Patch<String>,
    generate_cookie: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationOverrideBuilder {
    pub fn accept_cookie(mut self, value: Patch<AcceptCookie>) -> Self {
        self.accept_cookie = value;
        self
    }
    pub fn cookie_encrypt_decrypt_cert(mut self, value: Patch<String>) -> Self {
        self.cookie_encrypt_decrypt_cert = value;
        self
    }
    pub fn generate_cookie(mut self, value: Patch<bool>) -> Self {
        self.generate_cookie = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthenticationOverride> {
        Ok(AuthenticationOverride {
            accept_cookie: self.accept_cookie,
            cookie_encrypt_decrypt_cert: self.cookie_encrypt_decrypt_cert,
            generate_cookie: self.generate_cookie,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationOverrideBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationOverrideBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationOverride {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationOverride([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.CertificateCriteria`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CertificateCriteria {
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CertificateCriteria {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["certificate_profile"];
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
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CertificateCriteria {
    pub fn builder() -> CertificateCriteriaBuilder {
        <CertificateCriteriaBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CertificateCriteriaBuilder {
    certificate_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CertificateCriteriaBuilder {
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CertificateCriteria> {
        Ok(CertificateCriteria {
            certificate_profile: self.certificate_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CertificateCriteriaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateCriteriaBuilder([REDACTED])")
    }
}
impl fmt::Debug for CertificateCriteria {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateCriteria([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.ClientCertificate`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ClientCertificate {
    #[serde(rename = "local", default)]
    pub local: Patch<String>,
    #[serde(rename = "scep", default)]
    pub scep: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ClientCertificate {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["local", "scep"];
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
        if !self.local.is_unset() {
            map.serialize_entry("local", &self.local)?;
        }
        if !self.scep.is_unset() {
            map.serialize_entry("scep", &self.scep)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ClientCertificate {
    pub fn builder() -> ClientCertificateBuilder {
        <ClientCertificateBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ClientCertificateBuilder {
    local: Patch<String>,
    scep: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ClientCertificateBuilder {
    pub fn local(mut self, value: Patch<String>) -> Self {
        self.local = value;
        self
    }
    pub fn scep(mut self, value: Patch<String>) -> Self {
        self.scep = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ClientCertificate> {
        Ok(ClientCertificate {
            local: self.local,
            scep: self.scep,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ClientCertificateBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClientCertificateBuilder([REDACTED])")
    }
}
impl fmt::Debug for ClientCertificate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClientCertificate([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.ConnectMethodAppConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ConnectMethodAppConfig {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "value", default)]
    pub value: Patch<Vec<ConnectMethodValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ConnectMethodAppConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "value"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ConnectMethodAppConfig {
    pub fn builder() -> ConnectMethodAppConfigBuilder {
        <ConnectMethodAppConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ConnectMethodAppConfigBuilder {
    name: Optional<String>,
    value: Patch<Vec<ConnectMethodValue>>,
    extensions: Extensions<JsonValue>,
}
impl ConnectMethodAppConfigBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn value(mut self, value: Patch<Vec<ConnectMethodValue>>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ConnectMethodAppConfig> {
        Ok(ConnectMethodAppConfig {
            name: self.name,
            value: self.value,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ConnectMethodAppConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectMethodAppConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for ConnectMethodAppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectMethodAppConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.CookieLifetime`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CookieLifetime {
    #[serde(rename = "lifetime_in_days", default)]
    pub lifetime_in_days: Patch<FiniteNumber>,
    #[serde(rename = "lifetime_in_hours", default)]
    pub lifetime_in_hours: Patch<FiniteNumber>,
    #[serde(rename = "lifetime_in_minutes", default)]
    pub lifetime_in_minutes: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CookieLifetime {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "lifetime_in_days",
            "lifetime_in_hours",
            "lifetime_in_minutes",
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
        if !self.lifetime_in_days.is_unset() {
            map.serialize_entry("lifetime_in_days", &self.lifetime_in_days)?;
        }
        if !self.lifetime_in_hours.is_unset() {
            map.serialize_entry("lifetime_in_hours", &self.lifetime_in_hours)?;
        }
        if !self.lifetime_in_minutes.is_unset() {
            map.serialize_entry("lifetime_in_minutes", &self.lifetime_in_minutes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CookieLifetime {
    pub fn builder() -> CookieLifetimeBuilder {
        <CookieLifetimeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CookieLifetimeBuilder {
    lifetime_in_days: Patch<FiniteNumber>,
    lifetime_in_hours: Patch<FiniteNumber>,
    lifetime_in_minutes: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CookieLifetimeBuilder {
    pub fn lifetime_in_days(mut self, value: Patch<FiniteNumber>) -> Self {
        self.lifetime_in_days = value;
        self
    }
    pub fn lifetime_in_hours(mut self, value: Patch<FiniteNumber>) -> Self {
        self.lifetime_in_hours = value;
        self
    }
    pub fn lifetime_in_minutes(mut self, value: Patch<FiniteNumber>) -> Self {
        self.lifetime_in_minutes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CookieLifetime> {
        Ok(CookieLifetime {
            lifetime_in_days: self.lifetime_in_days,
            lifetime_in_hours: self.lifetime_in_hours,
            lifetime_in_minutes: self.lifetime_in_minutes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CookieLifetimeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CookieLifetimeBuilder([REDACTED])")
    }
}
impl fmt::Debug for CookieLifetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CookieLifetime([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.CustomChecks`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomChecks {
    #[serde(rename = "criteria", default)]
    pub criteria: Patch<CustomChecksCriteria>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomChecks {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria"];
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
        if !self.criteria.is_unset() {
            map.serialize_entry("criteria", &self.criteria)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomChecks {
    pub fn builder() -> CustomChecksBuilder {
        <CustomChecksBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CustomChecksBuilder {
    criteria: Patch<CustomChecksCriteria>,
    extensions: Extensions<JsonValue>,
}
impl CustomChecksBuilder {
    pub fn criteria(mut self, value: Patch<CustomChecksCriteria>) -> Self {
        self.criteria = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomChecks> {
        Ok(CustomChecks {
            criteria: self.criteria,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CustomChecksBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomChecksBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomChecks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomChecks([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.CustomChecksCriteria`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomChecksCriteria {
    #[serde(rename = "plist", default)]
    pub plist: Patch<Vec<PlistEntry>>,
    #[serde(rename = "registry_key", default)]
    pub registry_key: Patch<Vec<RegistryKeyEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomChecksCriteria {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["plist", "registry_key"];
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
        if !self.plist.is_unset() {
            map.serialize_entry("plist", &self.plist)?;
        }
        if !self.registry_key.is_unset() {
            map.serialize_entry("registry_key", &self.registry_key)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomChecksCriteria {
    pub fn builder() -> CustomChecksCriteriaBuilder {
        <CustomChecksCriteriaBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CustomChecksCriteriaBuilder {
    plist: Patch<Vec<PlistEntry>>,
    registry_key: Patch<Vec<RegistryKeyEntry>>,
    extensions: Extensions<JsonValue>,
}
impl CustomChecksCriteriaBuilder {
    pub fn plist(mut self, value: Patch<Vec<PlistEntry>>) -> Self {
        self.plist = value;
        self
    }
    pub fn registry_key(mut self, value: Patch<Vec<RegistryKeyEntry>>) -> Self {
        self.registry_key = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomChecksCriteria> {
        Ok(CustomChecksCriteria {
            plist: self.plist,
            registry_key: self.registry_key,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CustomChecksCriteriaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomChecksCriteriaBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomChecksCriteria {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomChecksCriteria([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.ExternalGatewayEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExternalGatewayEntry {
    #[serde(rename = "choice", default)]
    pub choice: Patch<GatewayChoice>,
    #[serde(rename = "manual", default)]
    pub manual: Patch<bool>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "priority_rule", default)]
    pub priority_rule: Patch<Vec<GatewayPriorityRule>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExternalGatewayEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["choice", "manual", "name", "priority_rule"];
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
        if !self.choice.is_unset() {
            map.serialize_entry("choice", &self.choice)?;
        }
        if !self.manual.is_unset() {
            map.serialize_entry("manual", &self.manual)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.priority_rule.is_unset() {
            map.serialize_entry("priority_rule", &self.priority_rule)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ExternalGatewayEntry {
    pub fn builder() -> ExternalGatewayEntryBuilder {
        <ExternalGatewayEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ExternalGatewayEntryBuilder {
    choice: Patch<GatewayChoice>,
    manual: Patch<bool>,
    name: Patch<String>,
    priority_rule: Patch<Vec<GatewayPriorityRule>>,
    extensions: Extensions<JsonValue>,
}
impl ExternalGatewayEntryBuilder {
    pub fn choice(mut self, value: Patch<GatewayChoice>) -> Self {
        self.choice = value;
        self
    }
    pub fn manual(mut self, value: Patch<bool>) -> Self {
        self.manual = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn priority_rule(mut self, value: Patch<Vec<GatewayPriorityRule>>) -> Self {
        self.priority_rule = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ExternalGatewayEntry> {
        Ok(ExternalGatewayEntry {
            choice: self.choice,
            manual: self.manual,
            name: self.name,
            priority_rule: self.priority_rule,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ExternalGatewayEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalGatewayEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExternalGatewayEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalGatewayEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.ExternalGateways`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ExternalGateways {
    #[serde(rename = "list", default)]
    pub list: Patch<Vec<ExternalGatewayEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ExternalGateways {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["list"];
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
        if !self.list.is_unset() {
            map.serialize_entry("list", &self.list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ExternalGateways {
    pub fn builder() -> ExternalGatewaysBuilder {
        <ExternalGatewaysBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ExternalGatewaysBuilder {
    list: Patch<Vec<ExternalGatewayEntry>>,
    extensions: Extensions<JsonValue>,
}
impl ExternalGatewaysBuilder {
    pub fn list(mut self, value: Patch<Vec<ExternalGatewayEntry>>) -> Self {
        self.list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ExternalGateways> {
        Ok(ExternalGateways {
            list: self.list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ExternalGatewaysBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalGatewaysBuilder([REDACTED])")
    }
}
impl fmt::Debug for ExternalGateways {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ExternalGateways([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.GPAppConfig.configItem`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GPAppConfigConfigItem {
    ConnectMethodAppConfig(ConnectMethodAppConfig),
    TunnelMtuAppConfig(TunnelMtuAppConfig),
    Unknown(JsonValue),
}
impl fmt::Debug for GPAppConfigConfigItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GPAppConfigConfigItem([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.GPAppConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GPAppConfig {
    #[serde(rename = "config", default)]
    pub config: Patch<Vec<GPAppConfigConfigItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GPAppConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["config"];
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
        if !self.config.is_unset() {
            map.serialize_entry("config", &self.config)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GPAppConfig {
    pub fn builder() -> GPAppConfigBuilder {
        <GPAppConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GPAppConfigBuilder {
    config: Patch<Vec<GPAppConfigConfigItem>>,
    extensions: Extensions<JsonValue>,
}
impl GPAppConfigBuilder {
    pub fn config(mut self, value: Patch<Vec<GPAppConfigConfigItem>>) -> Self {
        self.config = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GPAppConfig> {
        Ok(GPAppConfig {
            config: self.config,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GPAppConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GPAppConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GPAppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GPAppConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.GatewayAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayAddress {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<String>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4", "ipv6"];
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
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayAddress {
    pub fn builder() -> GatewayAddressBuilder {
        <GatewayAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GatewayAddressBuilder {
    ipv4: Patch<String>,
    ipv6: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayAddressBuilder {
    pub fn ipv4(mut self, value: Patch<String>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<String>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayAddress> {
        Ok(GatewayAddress {
            ipv4: self.ipv4,
            ipv6: self.ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.GatewayChoice`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayChoice {
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<GatewayAddress>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayChoice {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["fqdn", "ip"];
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayChoice {
    pub fn builder() -> GatewayChoiceBuilder {
        <GatewayChoiceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GatewayChoiceBuilder {
    fqdn: Patch<String>,
    ip: Patch<GatewayAddress>,
    extensions: Extensions<JsonValue>,
}
impl GatewayChoiceBuilder {
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip(mut self, value: Patch<GatewayAddress>) -> Self {
        self.ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayChoice> {
        Ok(GatewayChoice {
            fqdn: self.fqdn,
            ip: self.ip,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayChoiceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayChoiceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayChoice([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.GatewayPriorityRule`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayPriorityRule {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "priority", default)]
    pub priority: Patch<GatewayPriority>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayPriorityRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "priority"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayPriorityRule {
    pub fn builder() -> GatewayPriorityRuleBuilder {
        <GatewayPriorityRuleBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GatewayPriorityRuleBuilder {
    name: Patch<String>,
    priority: Patch<GatewayPriority>,
    extensions: Extensions<JsonValue>,
}
impl GatewayPriorityRuleBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn priority(mut self, value: Patch<GatewayPriority>) -> Self {
        self.priority = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayPriorityRule> {
        Ok(GatewayPriorityRule {
            name: self.name,
            priority: self.priority,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayPriorityRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPriorityRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayPriorityRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayPriorityRule([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.Gateways`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Gateways {
    #[serde(rename = "external", default)]
    pub external: Patch<ExternalGateways>,
    #[serde(rename = "internal", default)]
    pub internal: Patch<InternalGateways>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Gateways {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["external", "internal"];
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
        if !self.external.is_unset() {
            map.serialize_entry("external", &self.external)?;
        }
        if !self.internal.is_unset() {
            map.serialize_entry("internal", &self.internal)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Gateways {
    pub fn builder() -> GatewaysBuilder {
        <GatewaysBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GatewaysBuilder {
    external: Patch<ExternalGateways>,
    internal: Patch<InternalGateways>,
    extensions: Extensions<JsonValue>,
}
impl GatewaysBuilder {
    pub fn external(mut self, value: Patch<ExternalGateways>) -> Self {
        self.external = value;
        self
    }
    pub fn internal(mut self, value: Patch<InternalGateways>) -> Self {
        self.internal = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Gateways> {
        Ok(Gateways {
            external: self.external,
            internal: self.internal,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewaysBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaysBuilder([REDACTED])")
    }
}
impl fmt::Debug for Gateways {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Gateways([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipCollection`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipCollection {
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(rename = "collect_hip_data", default)]
    pub collect_hip_data: Patch<bool>,
    #[serde(rename = "custom_checks", default)]
    pub custom_checks: Patch<HipCustomChecks>,
    #[serde(rename = "exclusion", default)]
    pub exclusion: Patch<HipExclusion>,
    #[serde(rename = "max_wait_time", default)]
    pub max_wait_time: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipCollection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "certificate_profile",
            "collect_hip_data",
            "custom_checks",
            "exclusion",
            "max_wait_time",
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
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        if !self.collect_hip_data.is_unset() {
            map.serialize_entry("collect_hip_data", &self.collect_hip_data)?;
        }
        if !self.custom_checks.is_unset() {
            map.serialize_entry("custom_checks", &self.custom_checks)?;
        }
        if !self.exclusion.is_unset() {
            map.serialize_entry("exclusion", &self.exclusion)?;
        }
        if !self.max_wait_time.is_unset() {
            map.serialize_entry("max_wait_time", &self.max_wait_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipCollection {
    pub fn builder() -> HipCollectionBuilder {
        <HipCollectionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipCollectionBuilder {
    certificate_profile: Patch<String>,
    collect_hip_data: Patch<bool>,
    custom_checks: Patch<HipCustomChecks>,
    exclusion: Patch<HipExclusion>,
    max_wait_time: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl HipCollectionBuilder {
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn collect_hip_data(mut self, value: Patch<bool>) -> Self {
        self.collect_hip_data = value;
        self
    }
    pub fn custom_checks(mut self, value: Patch<HipCustomChecks>) -> Self {
        self.custom_checks = value;
        self
    }
    pub fn exclusion(mut self, value: Patch<HipExclusion>) -> Self {
        self.exclusion = value;
        self
    }
    pub fn max_wait_time(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_wait_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HipCollection> {
        Ok(HipCollection {
            certificate_profile: self.certificate_profile,
            collect_hip_data: self.collect_hip_data,
            custom_checks: self.custom_checks,
            exclusion: self.exclusion,
            max_wait_time: self.max_wait_time,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipCollectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipCollectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipCollection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipCollection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipCustomChecks`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipCustomChecks {
    #[serde(rename = "linux", default)]
    pub linux: Patch<HipLinuxCustomChecks>,
    #[serde(rename = "mac_os", default)]
    pub mac_os: Patch<HipMacOsCustomChecks>,
    #[serde(rename = "windows", default)]
    pub windows: Patch<HipWindowsCustomChecks>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipCustomChecks {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["linux", "mac_os", "windows"];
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
        if !self.linux.is_unset() {
            map.serialize_entry("linux", &self.linux)?;
        }
        if !self.mac_os.is_unset() {
            map.serialize_entry("mac_os", &self.mac_os)?;
        }
        if !self.windows.is_unset() {
            map.serialize_entry("windows", &self.windows)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipCustomChecks {
    pub fn builder() -> HipCustomChecksBuilder {
        <HipCustomChecksBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipCustomChecksBuilder {
    linux: Patch<HipLinuxCustomChecks>,
    mac_os: Patch<HipMacOsCustomChecks>,
    windows: Patch<HipWindowsCustomChecks>,
    extensions: Extensions<JsonValue>,
}
impl HipCustomChecksBuilder {
    pub fn linux(mut self, value: Patch<HipLinuxCustomChecks>) -> Self {
        self.linux = value;
        self
    }
    pub fn mac_os(mut self, value: Patch<HipMacOsCustomChecks>) -> Self {
        self.mac_os = value;
        self
    }
    pub fn windows(mut self, value: Patch<HipWindowsCustomChecks>) -> Self {
        self.windows = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HipCustomChecks> {
        Ok(HipCustomChecks {
            linux: self.linux,
            mac_os: self.mac_os,
            windows: self.windows,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipCustomChecksBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipCustomChecksBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipCustomChecks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipCustomChecks([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipExclusion`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipExclusion {
    #[serde(rename = "category", default)]
    pub category: Patch<Vec<HipExclusionCategory>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipExclusion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["category"];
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
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipExclusion {
    pub fn builder() -> HipExclusionBuilder {
        <HipExclusionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipExclusionBuilder {
    category: Patch<Vec<HipExclusionCategory>>,
    extensions: Extensions<JsonValue>,
}
impl HipExclusionBuilder {
    pub fn category(mut self, value: Patch<Vec<HipExclusionCategory>>) -> Self {
        self.category = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HipExclusion> {
        Ok(HipExclusion {
            category: self.category,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipExclusionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipExclusionBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipExclusion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipExclusion([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipExclusionCategory`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipExclusionCategory {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "vendor", default)]
    pub vendor: Patch<Vec<HipExclusionVendor>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipExclusionCategory {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "vendor"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.vendor.is_unset() {
            map.serialize_entry("vendor", &self.vendor)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipExclusionCategory {
    pub fn builder() -> HipExclusionCategoryBuilder {
        <HipExclusionCategoryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipExclusionCategoryBuilder {
    name: Patch<String>,
    vendor: Patch<Vec<HipExclusionVendor>>,
    extensions: Extensions<JsonValue>,
}
impl HipExclusionCategoryBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn vendor(mut self, value: Patch<Vec<HipExclusionVendor>>) -> Self {
        self.vendor = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HipExclusionCategory> {
        Ok(HipExclusionCategory {
            name: self.name,
            vendor: self.vendor,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipExclusionCategoryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipExclusionCategoryBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipExclusionCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipExclusionCategory([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipExclusionVendor`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipExclusionVendor {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "product", default)]
    pub product: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipExclusionVendor {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "product"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.product.is_unset() {
            map.serialize_entry("product", &self.product)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipExclusionVendor {
    pub fn builder() -> HipExclusionVendorBuilder {
        <HipExclusionVendorBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipExclusionVendorBuilder {
    name: Patch<String>,
    product: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl HipExclusionVendorBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn product(mut self, value: Patch<Vec<String>>) -> Self {
        self.product = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HipExclusionVendor> {
        Ok(HipExclusionVendor {
            name: self.name,
            product: self.product,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipExclusionVendorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipExclusionVendorBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipExclusionVendor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipExclusionVendor([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipLinuxCustomChecks`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipLinuxCustomChecks {
    #[serde(rename = "process_list", default)]
    pub process_list: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipLinuxCustomChecks {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["process_list"];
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
        if !self.process_list.is_unset() {
            map.serialize_entry("process_list", &self.process_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipLinuxCustomChecks {
    pub fn builder() -> HipLinuxCustomChecksBuilder {
        <HipLinuxCustomChecksBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipLinuxCustomChecksBuilder {
    process_list: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl HipLinuxCustomChecksBuilder {
    pub fn process_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.process_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HipLinuxCustomChecks> {
        Ok(HipLinuxCustomChecks {
            process_list: self.process_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipLinuxCustomChecksBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipLinuxCustomChecksBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipLinuxCustomChecks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipLinuxCustomChecks([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipMacOsCustomChecks`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipMacOsCustomChecks {
    #[serde(rename = "plist", default)]
    pub plist: Patch<Vec<HipMacOsPlistEntry>>,
    #[serde(rename = "process_list", default)]
    pub process_list: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipMacOsCustomChecks {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["plist", "process_list"];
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
        if !self.plist.is_unset() {
            map.serialize_entry("plist", &self.plist)?;
        }
        if !self.process_list.is_unset() {
            map.serialize_entry("process_list", &self.process_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipMacOsCustomChecks {
    pub fn builder() -> HipMacOsCustomChecksBuilder {
        <HipMacOsCustomChecksBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipMacOsCustomChecksBuilder {
    plist: Patch<Vec<HipMacOsPlistEntry>>,
    process_list: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl HipMacOsCustomChecksBuilder {
    pub fn plist(mut self, value: Patch<Vec<HipMacOsPlistEntry>>) -> Self {
        self.plist = value;
        self
    }
    pub fn process_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.process_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HipMacOsCustomChecks> {
        Ok(HipMacOsCustomChecks {
            plist: self.plist,
            process_list: self.process_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipMacOsCustomChecksBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipMacOsCustomChecksBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipMacOsCustomChecks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipMacOsCustomChecks([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipMacOsPlistEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipMacOsPlistEntry {
    #[serde(rename = "key", default)]
    pub key: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipMacOsPlistEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "name"];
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
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipMacOsPlistEntry {
    pub fn builder() -> HipMacOsPlistEntryBuilder {
        <HipMacOsPlistEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipMacOsPlistEntryBuilder {
    key: Patch<Vec<String>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl HipMacOsPlistEntryBuilder {
    pub fn key(mut self, value: Patch<Vec<String>>) -> Self {
        self.key = value;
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
    pub fn build(self) -> crate::Result<HipMacOsPlistEntry> {
        Ok(HipMacOsPlistEntry {
            key: self.key,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipMacOsPlistEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipMacOsPlistEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipMacOsPlistEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipMacOsPlistEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipWindowsCustomChecks`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipWindowsCustomChecks {
    #[serde(rename = "process_list", default)]
    pub process_list: Patch<Vec<String>>,
    #[serde(rename = "registry_key", default)]
    pub registry_key: Patch<Vec<HipWindowsRegistryKey>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipWindowsCustomChecks {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["process_list", "registry_key"];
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
        if !self.process_list.is_unset() {
            map.serialize_entry("process_list", &self.process_list)?;
        }
        if !self.registry_key.is_unset() {
            map.serialize_entry("registry_key", &self.registry_key)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipWindowsCustomChecks {
    pub fn builder() -> HipWindowsCustomChecksBuilder {
        <HipWindowsCustomChecksBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipWindowsCustomChecksBuilder {
    process_list: Patch<Vec<String>>,
    registry_key: Patch<Vec<HipWindowsRegistryKey>>,
    extensions: Extensions<JsonValue>,
}
impl HipWindowsCustomChecksBuilder {
    pub fn process_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.process_list = value;
        self
    }
    pub fn registry_key(mut self, value: Patch<Vec<HipWindowsRegistryKey>>) -> Self {
        self.registry_key = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HipWindowsCustomChecks> {
        Ok(HipWindowsCustomChecks {
            process_list: self.process_list,
            registry_key: self.registry_key,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipWindowsCustomChecksBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipWindowsCustomChecksBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipWindowsCustomChecks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipWindowsCustomChecks([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.HipWindowsRegistryKey`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HipWindowsRegistryKey {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "registry_value", default)]
    pub registry_value: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HipWindowsRegistryKey {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "registry_value"];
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
        if !self.registry_value.is_unset() {
            map.serialize_entry("registry_value", &self.registry_value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HipWindowsRegistryKey {
    pub fn builder() -> HipWindowsRegistryKeyBuilder {
        <HipWindowsRegistryKeyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HipWindowsRegistryKeyBuilder {
    name: Option<String>,
    registry_value: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl HipWindowsRegistryKeyBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn registry_value(mut self, value: Patch<Vec<String>>) -> Self {
        self.registry_value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HipWindowsRegistryKey> {
        Ok(HipWindowsRegistryKey {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            registry_value: self.registry_value,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HipWindowsRegistryKeyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipWindowsRegistryKeyBuilder([REDACTED])")
    }
}
impl fmt::Debug for HipWindowsRegistryKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HipWindowsRegistryKey([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.InternalGatewayEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InternalGatewayEntry {
    #[serde(rename = "choice", default)]
    pub choice: Patch<GatewayChoice>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "source_ip", default)]
    pub source_ip: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InternalGatewayEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["choice", "name", "source_ip"];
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
        if !self.choice.is_unset() {
            map.serialize_entry("choice", &self.choice)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.source_ip.is_unset() {
            map.serialize_entry("source_ip", &self.source_ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InternalGatewayEntry {
    pub fn builder() -> InternalGatewayEntryBuilder {
        <InternalGatewayEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InternalGatewayEntryBuilder {
    choice: Patch<GatewayChoice>,
    name: Patch<String>,
    source_ip: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl InternalGatewayEntryBuilder {
    pub fn choice(mut self, value: Patch<GatewayChoice>) -> Self {
        self.choice = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn source_ip(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InternalGatewayEntry> {
        Ok(InternalGatewayEntry {
            choice: self.choice,
            name: self.name,
            source_ip: self.source_ip,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InternalGatewayEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalGatewayEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for InternalGatewayEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalGatewayEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.InternalGateways`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InternalGateways {
    #[serde(rename = "list", default)]
    pub list: Patch<Vec<InternalGatewayEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InternalGateways {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["list"];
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
        if !self.list.is_unset() {
            map.serialize_entry("list", &self.list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InternalGateways {
    pub fn builder() -> InternalGatewaysBuilder {
        <InternalGatewaysBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InternalGatewaysBuilder {
    list: Patch<Vec<InternalGatewayEntry>>,
    extensions: Extensions<JsonValue>,
}
impl InternalGatewaysBuilder {
    pub fn list(mut self, value: Patch<Vec<InternalGatewayEntry>>) -> Self {
        self.list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InternalGateways> {
        Ok(InternalGateways {
            list: self.list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InternalGatewaysBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalGatewaysBuilder([REDACTED])")
    }
}
impl fmt::Debug for InternalGateways {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalGateways([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.InternalHostDetection`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InternalHostDetection {
    #[serde(rename = "hostname", default)]
    pub hostname: Patch<String>,
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InternalHostDetection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hostname", "ip_address"];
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
        if !self.hostname.is_unset() {
            map.serialize_entry("hostname", &self.hostname)?;
        }
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InternalHostDetection {
    pub fn builder() -> InternalHostDetectionBuilder {
        <InternalHostDetectionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InternalHostDetectionBuilder {
    hostname: Patch<String>,
    ip_address: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl InternalHostDetectionBuilder {
    pub fn hostname(mut self, value: Patch<String>) -> Self {
        self.hostname = value;
        self
    }
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InternalHostDetection> {
        Ok(InternalHostDetection {
            hostname: self.hostname,
            ip_address: self.ip_address,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InternalHostDetectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalHostDetectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for InternalHostDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalHostDetection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.InternalHostDetectionV6`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InternalHostDetectionV6 {
    #[serde(rename = "hostname", default)]
    pub hostname: Patch<String>,
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InternalHostDetectionV6 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hostname", "ip_address"];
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
        if !self.hostname.is_unset() {
            map.serialize_entry("hostname", &self.hostname)?;
        }
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InternalHostDetectionV6 {
    pub fn builder() -> InternalHostDetectionV6Builder {
        <InternalHostDetectionV6Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct InternalHostDetectionV6Builder {
    hostname: Patch<String>,
    ip_address: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl InternalHostDetectionV6Builder {
    pub fn hostname(mut self, value: Patch<String>) -> Self {
        self.hostname = value;
        self
    }
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InternalHostDetectionV6> {
        Ok(InternalHostDetectionV6 {
            hostname: self.hostname,
            ip_address: self.ip_address,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InternalHostDetectionV6Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalHostDetectionV6Builder([REDACTED])")
    }
}
impl fmt::Debug for InternalHostDetectionV6 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalHostDetectionV6([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.MachineAccountExistsWithSerialno`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MachineAccountExistsWithSerialno {
    #[serde(rename = "no", default)]
    pub no: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "yes", default)]
    pub yes: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MachineAccountExistsWithSerialno {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["no", "yes"];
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
        if !self.no.is_unset() {
            map.serialize_entry("no", &self.no)?;
        }
        if !self.yes.is_unset() {
            map.serialize_entry("yes", &self.yes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MachineAccountExistsWithSerialno {
    pub fn builder() -> MachineAccountExistsWithSerialnoBuilder {
        <MachineAccountExistsWithSerialnoBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MachineAccountExistsWithSerialnoBuilder {
    no: Patch<TypedMap<JsonValue>>,
    yes: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl MachineAccountExistsWithSerialnoBuilder {
    pub fn no(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.no = value;
        self
    }
    pub fn yes(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.yes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MachineAccountExistsWithSerialno> {
        Ok(MachineAccountExistsWithSerialno {
            no: self.no,
            yes: self.yes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MachineAccountExistsWithSerialnoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MachineAccountExistsWithSerialnoBuilder([REDACTED])")
    }
}
impl fmt::Debug for MachineAccountExistsWithSerialno {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MachineAccountExistsWithSerialno([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.PlistEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PlistEntry {
    #[serde(rename = "key", default)]
    pub key: Patch<Vec<PlistKeyEntry>>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "negate", default)]
    pub negate: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PlistEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "name", "negate"];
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
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.negate.is_unset() {
            map.serialize_entry("negate", &self.negate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PlistEntry {
    pub fn builder() -> PlistEntryBuilder {
        <PlistEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PlistEntryBuilder {
    key: Patch<Vec<PlistKeyEntry>>,
    name: Patch<String>,
    negate: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl PlistEntryBuilder {
    pub fn key(mut self, value: Patch<Vec<PlistKeyEntry>>) -> Self {
        self.key = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn negate(mut self, value: Patch<bool>) -> Self {
        self.negate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PlistEntry> {
        Ok(PlistEntry {
            key: self.key,
            name: self.name,
            negate: self.negate,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PlistEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlistEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for PlistEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlistEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.PlistKeyEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PlistKeyEntry {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "negate", default)]
    pub negate: Patch<bool>,
    #[serde(rename = "value", default)]
    pub value: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PlistKeyEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "negate", "value"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.negate.is_unset() {
            map.serialize_entry("negate", &self.negate)?;
        }
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PlistKeyEntry {
    pub fn builder() -> PlistKeyEntryBuilder {
        <PlistKeyEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PlistKeyEntryBuilder {
    name: Patch<String>,
    negate: Patch<bool>,
    value: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PlistKeyEntryBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn negate(mut self, value: Patch<bool>) -> Self {
        self.negate = value;
        self
    }
    pub fn value(mut self, value: Patch<String>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PlistKeyEntry> {
        Ok(PlistKeyEntry {
            name: self.name,
            negate: self.negate,
            value: self.value,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PlistKeyEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlistKeyEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for PlistKeyEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlistKeyEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.RegistryKeyEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegistryKeyEntry {
    #[serde(rename = "default_value_data", default)]
    pub default_value_data: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "negate", default)]
    pub negate: Patch<bool>,
    #[serde(rename = "registry_value", default)]
    pub registry_value: Patch<Vec<RegistryValueEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegistryKeyEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["default_value_data", "name", "negate", "registry_value"];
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
        if !self.default_value_data.is_unset() {
            map.serialize_entry("default_value_data", &self.default_value_data)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.negate.is_unset() {
            map.serialize_entry("negate", &self.negate)?;
        }
        if !self.registry_value.is_unset() {
            map.serialize_entry("registry_value", &self.registry_value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegistryKeyEntry {
    pub fn builder() -> RegistryKeyEntryBuilder {
        <RegistryKeyEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegistryKeyEntryBuilder {
    default_value_data: Patch<String>,
    name: Patch<String>,
    negate: Patch<bool>,
    registry_value: Patch<Vec<RegistryValueEntry>>,
    extensions: Extensions<JsonValue>,
}
impl RegistryKeyEntryBuilder {
    pub fn default_value_data(mut self, value: Patch<String>) -> Self {
        self.default_value_data = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn negate(mut self, value: Patch<bool>) -> Self {
        self.negate = value;
        self
    }
    pub fn registry_value(mut self, value: Patch<Vec<RegistryValueEntry>>) -> Self {
        self.registry_value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegistryKeyEntry> {
        Ok(RegistryKeyEntry {
            default_value_data: self.default_value_data,
            name: self.name,
            negate: self.negate,
            registry_value: self.registry_value,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegistryKeyEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryKeyEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegistryKeyEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryKeyEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.RegistryValueEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegistryValueEntry {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "negate", default)]
    pub negate: Patch<bool>,
    #[serde(rename = "value_data", default)]
    pub value_data: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegistryValueEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "negate", "value_data"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.negate.is_unset() {
            map.serialize_entry("negate", &self.negate)?;
        }
        if !self.value_data.is_unset() {
            map.serialize_entry("value_data", &self.value_data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegistryValueEntry {
    pub fn builder() -> RegistryValueEntryBuilder {
        <RegistryValueEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegistryValueEntryBuilder {
    name: Patch<String>,
    negate: Patch<bool>,
    value_data: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RegistryValueEntryBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn negate(mut self, value: Patch<bool>) -> Self {
        self.negate = value;
        self
    }
    pub fn value_data(mut self, value: Patch<String>) -> Self {
        self.value_data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegistryValueEntry> {
        Ok(RegistryValueEntry {
            name: self.name,
            negate: self.negate,
            value_data: self.value_data,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegistryValueEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryValueEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegistryValueEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryValueEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.TunnelMtuAppConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelMtuAppConfig {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "value", default)]
    pub value: Patch<Vec<FiniteNumber>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelMtuAppConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "value"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelMtuAppConfig {
    pub fn builder() -> TunnelMtuAppConfigBuilder {
        <TunnelMtuAppConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelMtuAppConfigBuilder {
    name: Optional<String>,
    value: Patch<Vec<FiniteNumber>>,
    extensions: Extensions<JsonValue>,
}
impl TunnelMtuAppConfigBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn value(mut self, value: Patch<Vec<FiniteNumber>>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelMtuAppConfig> {
        Ok(TunnelMtuAppConfig {
            name: self.name,
            value: self.value,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelMtuAppConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelMtuAppConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelMtuAppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelMtuAppConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_profiles.WelcomePage`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WelcomePage {
    #[serde(rename = "page", default)]
    pub page: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WelcomePage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["page"];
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
        if !self.page.is_unset() {
            map.serialize_entry("page", &self.page)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WelcomePage {
    pub fn builder() -> WelcomePageBuilder {
        <WelcomePageBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WelcomePageBuilder {
    page: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl WelcomePageBuilder {
    pub fn page(mut self, value: Patch<String>) -> Self {
        self.page = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WelcomePage> {
        Ok(WelcomePage {
            page: self.page,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WelcomePageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WelcomePageBuilder([REDACTED])")
    }
}
impl fmt::Debug for WelcomePage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WelcomePage([REDACTED])")
    }
}
