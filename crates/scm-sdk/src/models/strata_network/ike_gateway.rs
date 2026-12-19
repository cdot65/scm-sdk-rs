//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.ike_gateway`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.LocalIdType`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LocalIdType {
    Ipaddr,
    Keyid,
    Fqdn,
    Ufqdn,
    Unknown(String),
}
impl LocalIdType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ipaddr => "ipaddr",
            Self::Keyid => "keyid",
            Self::Fqdn => "fqdn",
            Self::Ufqdn => "ufqdn",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for LocalIdType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for LocalIdType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "ipaddr" => Self::Ipaddr,
            "keyid" => Self::Keyid,
            "fqdn" => Self::Fqdn,
            "ufqdn" => Self::Ufqdn,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for LocalIdType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LocalIdType([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.PeerIdType`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PeerIdType {
    Ipaddr,
    Keyid,
    Fqdn,
    Ufqdn,
    Unknown(String),
}
impl PeerIdType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ipaddr => "ipaddr",
            Self::Keyid => "keyid",
            Self::Fqdn => "fqdn",
            Self::Ufqdn => "ufqdn",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for PeerIdType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for PeerIdType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "ipaddr" => Self::Ipaddr,
            "keyid" => Self::Keyid,
            "fqdn" => Self::Fqdn,
            "ufqdn" => Self::Ufqdn,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for PeerIdType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeerIdType([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.ProtocolVersion`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProtocolVersion {
    Ikev2Preferred,
    Ikev1,
    Ikev2,
    Unknown(String),
}
impl ProtocolVersion {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ikev2Preferred => "ikev2-preferred",
            Self::Ikev1 => "ikev1",
            Self::Ikev2 => "ikev2",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for ProtocolVersion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ProtocolVersion {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "ikev2-preferred" => Self::Ikev2Preferred,
            "ikev1" => Self::Ikev1,
            "ikev2" => Self::Ikev2,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ProtocolVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProtocolVersion([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.Authentication`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Authentication {
    #[serde(rename = "certificate", default)]
    pub certificate: Patch<CertificateAuth>,
    #[serde(rename = "pre_shared_key", default)]
    pub pre_shared_key: Patch<PreSharedKey>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Authentication {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["certificate", "pre_shared_key"];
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
        if !self.certificate.is_unset() {
            map.serialize_entry("certificate", &self.certificate)?;
        }
        if !self.pre_shared_key.is_unset() {
            map.serialize_entry("pre_shared_key", &self.pre_shared_key)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Authentication {
    pub fn builder() -> AuthenticationBuilder {
        <AuthenticationBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationBuilder {
    certificate: Patch<CertificateAuth>,
    pre_shared_key: Patch<PreSharedKey>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationBuilder {
    pub fn certificate(mut self, value: Patch<CertificateAuth>) -> Self {
        self.certificate = value;
        self
    }
    pub fn pre_shared_key(mut self, value: Patch<PreSharedKey>) -> Self {
        self.pre_shared_key = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Authentication> {
        Ok(Authentication {
            certificate: self.certificate,
            pre_shared_key: self.pre_shared_key,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationBuilder([REDACTED])")
    }
}
impl fmt::Debug for Authentication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Authentication([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.CertificateAuth`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CertificateAuth {
    #[serde(rename = "allow_id_payload_mismatch", default)]
    pub allow_id_payload_mismatch: Patch<bool>,
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(rename = "local_certificate", default)]
    pub local_certificate: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "strict_validation_revocation", default)]
    pub strict_validation_revocation: Patch<bool>,
    #[serde(rename = "use_management_as_source", default)]
    pub use_management_as_source: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CertificateAuth {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "allow_id_payload_mismatch",
            "certificate_profile",
            "local_certificate",
            "strict_validation_revocation",
            "use_management_as_source",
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
        if !self.allow_id_payload_mismatch.is_unset() {
            map.serialize_entry("allow_id_payload_mismatch", &self.allow_id_payload_mismatch)?;
        }
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        if !self.local_certificate.is_unset() {
            map.serialize_entry("local_certificate", &self.local_certificate)?;
        }
        if !self.strict_validation_revocation.is_unset() {
            map.serialize_entry(
                "strict_validation_revocation",
                &self.strict_validation_revocation,
            )?;
        }
        if !self.use_management_as_source.is_unset() {
            map.serialize_entry("use_management_as_source", &self.use_management_as_source)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CertificateAuth {
    pub fn builder() -> CertificateAuthBuilder {
        <CertificateAuthBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CertificateAuthBuilder {
    allow_id_payload_mismatch: Patch<bool>,
    certificate_profile: Patch<String>,
    local_certificate: Patch<TypedMap<JsonValue>>,
    strict_validation_revocation: Patch<bool>,
    use_management_as_source: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl CertificateAuthBuilder {
    pub fn allow_id_payload_mismatch(mut self, value: Patch<bool>) -> Self {
        self.allow_id_payload_mismatch = value;
        self
    }
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn local_certificate(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.local_certificate = value;
        self
    }
    pub fn strict_validation_revocation(mut self, value: Patch<bool>) -> Self {
        self.strict_validation_revocation = value;
        self
    }
    pub fn use_management_as_source(mut self, value: Patch<bool>) -> Self {
        self.use_management_as_source = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CertificateAuth> {
        Ok(CertificateAuth {
            allow_id_payload_mismatch: self.allow_id_payload_mismatch,
            certificate_profile: self.certificate_profile,
            local_certificate: self.local_certificate,
            strict_validation_revocation: self.strict_validation_revocation,
            use_management_as_source: self.use_management_as_source,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CertificateAuthBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateAuthBuilder([REDACTED])")
    }
}
impl fmt::Debug for CertificateAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateAuth([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.DeadPeerDetection`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeadPeerDetection {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeadPeerDetection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable"];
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
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeadPeerDetection {
    pub fn builder() -> DeadPeerDetectionBuilder {
        <DeadPeerDetectionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeadPeerDetectionBuilder {
    enable: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl DeadPeerDetectionBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeadPeerDetection> {
        Ok(DeadPeerDetection {
            enable: self.enable,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeadPeerDetectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeadPeerDetectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeadPeerDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeadPeerDetection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.DynamicAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DynamicAddress {
    #[serde(rename = "dynamic", default)]
    pub dynamic: Optional<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DynamicAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dynamic"];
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
        if !self.dynamic.is_unset() {
            map.serialize_entry("dynamic", &self.dynamic)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DynamicAddress {
    pub fn builder() -> DynamicAddressBuilder {
        <DynamicAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DynamicAddressBuilder {
    dynamic: Optional<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl DynamicAddressBuilder {
    pub fn dynamic(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.dynamic = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DynamicAddress> {
        Ok(DynamicAddress {
            dynamic: self.dynamic,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DynamicAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for DynamicAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.FqdnAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FqdnAddress {
    #[serde(rename = "fqdn")]
    pub fqdn: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FqdnAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["fqdn"];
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
        map.serialize_entry("fqdn", &self.fqdn)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FqdnAddress {
    pub fn builder() -> FqdnAddressBuilder {
        <FqdnAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FqdnAddressBuilder {
    fqdn: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl FqdnAddressBuilder {
    pub fn fqdn(mut self, value: String) -> Self {
        self.fqdn = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FqdnAddress> {
        Ok(FqdnAddress {
            fqdn: self
                .fqdn
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FqdnAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FqdnAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for FqdnAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FqdnAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.Fragmentation`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Fragmentation {
    #[serde(rename = "enable", default)]
    pub enable: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Fragmentation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable"];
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
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Fragmentation {
    pub fn builder() -> FragmentationBuilder {
        <FragmentationBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FragmentationBuilder {
    enable: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl FragmentationBuilder {
    pub fn enable(mut self, value: Optional<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Fragmentation> {
        Ok(Fragmentation {
            enable: self.enable,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FragmentationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FragmentationBuilder([REDACTED])")
    }
}
impl fmt::Debug for Fragmentation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Fragmentation([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.IKEGatewayBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKEGatewayBaseModel {
    #[serde(rename = "authentication")]
    pub authentication: Authentication,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "local_id", default)]
    pub local_id: Patch<LocalId>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "peer_address")]
    pub peer_address: PeerAddress,
    #[serde(rename = "peer_id", default)]
    pub peer_id: Patch<PeerId>,
    #[serde(rename = "protocol")]
    pub protocol: Protocol,
    #[serde(rename = "protocol_common", default)]
    pub protocol_common: Patch<ProtocolCommon>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKEGatewayBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication",
            "device",
            "folder",
            "local_id",
            "name",
            "peer_address",
            "peer_id",
            "protocol",
            "protocol_common",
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
        map.serialize_entry("authentication", &self.authentication)?;
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.local_id.is_unset() {
            map.serialize_entry("local_id", &self.local_id)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("peer_address", &self.peer_address)?;
        if !self.peer_id.is_unset() {
            map.serialize_entry("peer_id", &self.peer_id)?;
        }
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.protocol_common.is_unset() {
            map.serialize_entry("protocol_common", &self.protocol_common)?;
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
impl IKEGatewayBaseModel {
    pub fn builder() -> IKEGatewayBaseModelBuilder {
        <IKEGatewayBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKEGatewayBaseModelBuilder {
    authentication: Option<Authentication>,
    device: Patch<String>,
    folder: Patch<String>,
    local_id: Patch<LocalId>,
    name: Option<String>,
    peer_address: Option<PeerAddress>,
    peer_id: Patch<PeerId>,
    protocol: Option<Protocol>,
    protocol_common: Patch<ProtocolCommon>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKEGatewayBaseModelBuilder {
    pub fn authentication(mut self, value: Authentication) -> Self {
        self.authentication = Some(value);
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
    pub fn local_id(mut self, value: Patch<LocalId>) -> Self {
        self.local_id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn peer_address(mut self, value: PeerAddress) -> Self {
        self.peer_address = Some(value);
        self
    }
    pub fn peer_id(mut self, value: Patch<PeerId>) -> Self {
        self.peer_id = value;
        self
    }
    pub fn protocol(mut self, value: Protocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn protocol_common(mut self, value: Patch<ProtocolCommon>) -> Self {
        self.protocol_common = value;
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
    pub fn build(self) -> crate::Result<IKEGatewayBaseModel> {
        Ok(IKEGatewayBaseModel {
            authentication: self
                .authentication
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device: self.device,
            folder: self.folder,
            local_id: self.local_id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            peer_address: self
                .peer_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            peer_id: self.peer_id,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol_common: self.protocol_common,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKEGatewayBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEGatewayBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IKEGatewayBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEGatewayBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.IKEGatewayCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKEGatewayCreateModel {
    #[serde(rename = "authentication")]
    pub authentication: Authentication,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "local_id", default)]
    pub local_id: Patch<LocalId>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "peer_address")]
    pub peer_address: PeerAddress,
    #[serde(rename = "peer_id", default)]
    pub peer_id: Patch<PeerId>,
    #[serde(rename = "protocol")]
    pub protocol: Protocol,
    #[serde(rename = "protocol_common", default)]
    pub protocol_common: Patch<ProtocolCommon>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKEGatewayCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication",
            "device",
            "folder",
            "local_id",
            "name",
            "peer_address",
            "peer_id",
            "protocol",
            "protocol_common",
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
        map.serialize_entry("authentication", &self.authentication)?;
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.local_id.is_unset() {
            map.serialize_entry("local_id", &self.local_id)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("peer_address", &self.peer_address)?;
        if !self.peer_id.is_unset() {
            map.serialize_entry("peer_id", &self.peer_id)?;
        }
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.protocol_common.is_unset() {
            map.serialize_entry("protocol_common", &self.protocol_common)?;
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
impl IKEGatewayCreateModel {
    pub fn builder() -> IKEGatewayCreateModelBuilder {
        <IKEGatewayCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKEGatewayCreateModelBuilder {
    authentication: Option<Authentication>,
    device: Patch<String>,
    folder: Patch<String>,
    local_id: Patch<LocalId>,
    name: Option<String>,
    peer_address: Option<PeerAddress>,
    peer_id: Patch<PeerId>,
    protocol: Option<Protocol>,
    protocol_common: Patch<ProtocolCommon>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKEGatewayCreateModelBuilder {
    pub fn authentication(mut self, value: Authentication) -> Self {
        self.authentication = Some(value);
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
    pub fn local_id(mut self, value: Patch<LocalId>) -> Self {
        self.local_id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn peer_address(mut self, value: PeerAddress) -> Self {
        self.peer_address = Some(value);
        self
    }
    pub fn peer_id(mut self, value: Patch<PeerId>) -> Self {
        self.peer_id = value;
        self
    }
    pub fn protocol(mut self, value: Protocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn protocol_common(mut self, value: Patch<ProtocolCommon>) -> Self {
        self.protocol_common = value;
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
    pub fn build(self) -> crate::Result<IKEGatewayCreateModel> {
        Ok(IKEGatewayCreateModel {
            authentication: self
                .authentication
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device: self.device,
            folder: self.folder,
            local_id: self.local_id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            peer_address: self
                .peer_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            peer_id: self.peer_id,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol_common: self.protocol_common,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKEGatewayCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEGatewayCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IKEGatewayCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEGatewayCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.IKEGatewayResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKEGatewayResponseModel {
    #[serde(rename = "authentication")]
    pub authentication: Authentication,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "local_id", default)]
    pub local_id: Patch<LocalId>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "peer_address")]
    pub peer_address: PeerAddress,
    #[serde(rename = "peer_id", default)]
    pub peer_id: Patch<PeerId>,
    #[serde(rename = "protocol")]
    pub protocol: Protocol,
    #[serde(rename = "protocol_common", default)]
    pub protocol_common: Patch<ProtocolCommon>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKEGatewayResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication",
            "device",
            "folder",
            "id",
            "local_id",
            "name",
            "peer_address",
            "peer_id",
            "protocol",
            "protocol_common",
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
        map.serialize_entry("authentication", &self.authentication)?;
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.local_id.is_unset() {
            map.serialize_entry("local_id", &self.local_id)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("peer_address", &self.peer_address)?;
        if !self.peer_id.is_unset() {
            map.serialize_entry("peer_id", &self.peer_id)?;
        }
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.protocol_common.is_unset() {
            map.serialize_entry("protocol_common", &self.protocol_common)?;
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
impl IKEGatewayResponseModel {
    pub fn builder() -> IKEGatewayResponseModelBuilder {
        <IKEGatewayResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKEGatewayResponseModelBuilder {
    authentication: Option<Authentication>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    local_id: Patch<LocalId>,
    name: Option<String>,
    peer_address: Option<PeerAddress>,
    peer_id: Patch<PeerId>,
    protocol: Option<Protocol>,
    protocol_common: Patch<ProtocolCommon>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKEGatewayResponseModelBuilder {
    pub fn authentication(mut self, value: Authentication) -> Self {
        self.authentication = Some(value);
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
    pub fn local_id(mut self, value: Patch<LocalId>) -> Self {
        self.local_id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn peer_address(mut self, value: PeerAddress) -> Self {
        self.peer_address = Some(value);
        self
    }
    pub fn peer_id(mut self, value: Patch<PeerId>) -> Self {
        self.peer_id = value;
        self
    }
    pub fn protocol(mut self, value: Protocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn protocol_common(mut self, value: Patch<ProtocolCommon>) -> Self {
        self.protocol_common = value;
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
    pub fn build(self) -> crate::Result<IKEGatewayResponseModel> {
        Ok(IKEGatewayResponseModel {
            authentication: self
                .authentication
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            local_id: self.local_id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            peer_address: self
                .peer_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            peer_id: self.peer_id,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol_common: self.protocol_common,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKEGatewayResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEGatewayResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IKEGatewayResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEGatewayResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.IKEGatewayUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKEGatewayUpdateModel {
    #[serde(rename = "authentication")]
    pub authentication: Authentication,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "local_id", default)]
    pub local_id: Patch<LocalId>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "peer_address")]
    pub peer_address: PeerAddress,
    #[serde(rename = "peer_id", default)]
    pub peer_id: Patch<PeerId>,
    #[serde(rename = "protocol")]
    pub protocol: Protocol,
    #[serde(rename = "protocol_common", default)]
    pub protocol_common: Patch<ProtocolCommon>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKEGatewayUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication",
            "device",
            "folder",
            "id",
            "local_id",
            "name",
            "peer_address",
            "peer_id",
            "protocol",
            "protocol_common",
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
        map.serialize_entry("authentication", &self.authentication)?;
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.local_id.is_unset() {
            map.serialize_entry("local_id", &self.local_id)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("peer_address", &self.peer_address)?;
        if !self.peer_id.is_unset() {
            map.serialize_entry("peer_id", &self.peer_id)?;
        }
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.protocol_common.is_unset() {
            map.serialize_entry("protocol_common", &self.protocol_common)?;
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
impl IKEGatewayUpdateModel {
    pub fn builder() -> IKEGatewayUpdateModelBuilder {
        <IKEGatewayUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKEGatewayUpdateModelBuilder {
    authentication: Option<Authentication>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    local_id: Patch<LocalId>,
    name: Option<String>,
    peer_address: Option<PeerAddress>,
    peer_id: Patch<PeerId>,
    protocol: Option<Protocol>,
    protocol_common: Patch<ProtocolCommon>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKEGatewayUpdateModelBuilder {
    pub fn authentication(mut self, value: Authentication) -> Self {
        self.authentication = Some(value);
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
    pub fn local_id(mut self, value: Patch<LocalId>) -> Self {
        self.local_id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn peer_address(mut self, value: PeerAddress) -> Self {
        self.peer_address = Some(value);
        self
    }
    pub fn peer_id(mut self, value: Patch<PeerId>) -> Self {
        self.peer_id = value;
        self
    }
    pub fn protocol(mut self, value: Protocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn protocol_common(mut self, value: Patch<ProtocolCommon>) -> Self {
        self.protocol_common = value;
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
    pub fn build(self) -> crate::Result<IKEGatewayUpdateModel> {
        Ok(IKEGatewayUpdateModel {
            authentication: self
                .authentication
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            local_id: self.local_id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            peer_address: self
                .peer_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            peer_id: self.peer_id,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol_common: self.protocol_common,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKEGatewayUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEGatewayUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IKEGatewayUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEGatewayUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.IKEv1`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKEv1 {
    #[serde(rename = "dpd", default)]
    pub dpd: Patch<DeadPeerDetection>,
    #[serde(rename = "ike_crypto_profile", default)]
    pub ike_crypto_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKEv1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dpd", "ike_crypto_profile"];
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
        if !self.dpd.is_unset() {
            map.serialize_entry("dpd", &self.dpd)?;
        }
        if !self.ike_crypto_profile.is_unset() {
            map.serialize_entry("ike_crypto_profile", &self.ike_crypto_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IKEv1 {
    pub fn builder() -> IKEv1Builder {
        <IKEv1Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKEv1Builder {
    dpd: Patch<DeadPeerDetection>,
    ike_crypto_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKEv1Builder {
    pub fn dpd(mut self, value: Patch<DeadPeerDetection>) -> Self {
        self.dpd = value;
        self
    }
    pub fn ike_crypto_profile(mut self, value: Patch<String>) -> Self {
        self.ike_crypto_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IKEv1> {
        Ok(IKEv1 {
            dpd: self.dpd,
            ike_crypto_profile: self.ike_crypto_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKEv1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEv1Builder([REDACTED])")
    }
}
impl fmt::Debug for IKEv1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEv1([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.IKEv2`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKEv2 {
    #[serde(rename = "dpd", default)]
    pub dpd: Patch<DeadPeerDetection>,
    #[serde(rename = "ike_crypto_profile", default)]
    pub ike_crypto_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKEv2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dpd", "ike_crypto_profile"];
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
        if !self.dpd.is_unset() {
            map.serialize_entry("dpd", &self.dpd)?;
        }
        if !self.ike_crypto_profile.is_unset() {
            map.serialize_entry("ike_crypto_profile", &self.ike_crypto_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IKEv2 {
    pub fn builder() -> IKEv2Builder {
        <IKEv2Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKEv2Builder {
    dpd: Patch<DeadPeerDetection>,
    ike_crypto_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKEv2Builder {
    pub fn dpd(mut self, value: Patch<DeadPeerDetection>) -> Self {
        self.dpd = value;
        self
    }
    pub fn ike_crypto_profile(mut self, value: Patch<String>) -> Self {
        self.ike_crypto_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IKEv2> {
        Ok(IKEv2 {
            dpd: self.dpd,
            ike_crypto_profile: self.ike_crypto_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKEv2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEv2Builder([REDACTED])")
    }
}
impl fmt::Debug for IKEv2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKEv2([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.IpAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IpAddress {
    #[serde(rename = "ip")]
    pub ip: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IpAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ip"];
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
        map.serialize_entry("ip", &self.ip)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IpAddress {
    pub fn builder() -> IpAddressBuilder {
        <IpAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IpAddressBuilder {
    ip: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl IpAddressBuilder {
    pub fn ip(mut self, value: String) -> Self {
        self.ip = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IpAddress> {
        Ok(IpAddress {
            ip: self
                .ip
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IpAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IpAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for IpAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IpAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.LocalId`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LocalId {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: LocalIdType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LocalId {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type"];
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
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LocalId {
    pub fn builder() -> LocalIdBuilder {
        <LocalIdBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LocalIdBuilder {
    id: Option<String>,
    r#type: Option<LocalIdType>,
    extensions: Extensions<JsonValue>,
}
impl LocalIdBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: LocalIdType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LocalId> {
        Ok(LocalId {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LocalIdBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LocalIdBuilder([REDACTED])")
    }
}
impl fmt::Debug for LocalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LocalId([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.NatTraversal`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NatTraversal {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NatTraversal {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable"];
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
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NatTraversal {
    pub fn builder() -> NatTraversalBuilder {
        <NatTraversalBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NatTraversalBuilder {
    enable: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl NatTraversalBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NatTraversal> {
        Ok(NatTraversal {
            enable: self.enable,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NatTraversalBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatTraversalBuilder([REDACTED])")
    }
}
impl fmt::Debug for NatTraversal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatTraversal([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.PeerAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PeerAddress {
    #[serde(rename = "dynamic", default)]
    pub dynamic: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PeerAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dynamic", "fqdn", "ip"];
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
        if !self.dynamic.is_unset() {
            map.serialize_entry("dynamic", &self.dynamic)?;
        }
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
impl PeerAddress {
    pub fn builder() -> PeerAddressBuilder {
        <PeerAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PeerAddressBuilder {
    dynamic: Patch<TypedMap<JsonValue>>,
    fqdn: Patch<String>,
    ip: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PeerAddressBuilder {
    pub fn dynamic(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.dynamic = value;
        self
    }
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip(mut self, value: Patch<String>) -> Self {
        self.ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PeerAddress> {
        Ok(PeerAddress {
            dynamic: self.dynamic,
            fqdn: self.fqdn,
            ip: self.ip,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PeerAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeerAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for PeerAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeerAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.PeerId`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PeerId {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: PeerIdType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PeerId {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type"];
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
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PeerId {
    pub fn builder() -> PeerIdBuilder {
        <PeerIdBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PeerIdBuilder {
    id: Option<String>,
    r#type: Option<PeerIdType>,
    extensions: Extensions<JsonValue>,
}
impl PeerIdBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: PeerIdType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PeerId> {
        Ok(PeerId {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PeerIdBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeerIdBuilder([REDACTED])")
    }
}
impl fmt::Debug for PeerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeerId([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.PreSharedKey`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PreSharedKey {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PreSharedKey {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key"];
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
        map.serialize_entry("key", &self.key)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PreSharedKey {
    pub fn builder() -> PreSharedKeyBuilder {
        <PreSharedKeyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PreSharedKeyBuilder {
    key: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PreSharedKeyBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PreSharedKey> {
        Ok(PreSharedKey {
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PreSharedKeyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PreSharedKeyBuilder([REDACTED])")
    }
}
impl fmt::Debug for PreSharedKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PreSharedKey([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.Protocol`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Protocol {
    #[serde(rename = "ikev1", default)]
    pub ikev1: Patch<IKEv1>,
    #[serde(rename = "ikev2", default)]
    pub ikev2: Patch<IKEv2>,
    #[serde(rename = "version", default)]
    pub version: Patch<ProtocolVersion>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Protocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ikev1", "ikev2", "version"];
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
        if !self.ikev1.is_unset() {
            map.serialize_entry("ikev1", &self.ikev1)?;
        }
        if !self.ikev2.is_unset() {
            map.serialize_entry("ikev2", &self.ikev2)?;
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
impl Protocol {
    pub fn builder() -> ProtocolBuilder {
        <ProtocolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ProtocolBuilder {
    ikev1: Patch<IKEv1>,
    ikev2: Patch<IKEv2>,
    version: Patch<ProtocolVersion>,
    extensions: Extensions<JsonValue>,
}
impl ProtocolBuilder {
    pub fn ikev1(mut self, value: Patch<IKEv1>) -> Self {
        self.ikev1 = value;
        self
    }
    pub fn ikev2(mut self, value: Patch<IKEv2>) -> Self {
        self.ikev2 = value;
        self
    }
    pub fn version(mut self, value: Patch<ProtocolVersion>) -> Self {
        self.version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Protocol> {
        Ok(Protocol {
            ikev1: self.ikev1,
            ikev2: self.ikev2,
            version: self.version,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ProtocolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProtocolBuilder([REDACTED])")
    }
}
impl fmt::Debug for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Protocol([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_gateway.ProtocolCommon`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ProtocolCommon {
    #[serde(rename = "fragmentation", default)]
    pub fragmentation: Patch<Fragmentation>,
    #[serde(rename = "nat_traversal", default)]
    pub nat_traversal: Patch<NatTraversal>,
    #[serde(rename = "passive_mode", default)]
    pub passive_mode: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ProtocolCommon {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["fragmentation", "nat_traversal", "passive_mode"];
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
        if !self.fragmentation.is_unset() {
            map.serialize_entry("fragmentation", &self.fragmentation)?;
        }
        if !self.nat_traversal.is_unset() {
            map.serialize_entry("nat_traversal", &self.nat_traversal)?;
        }
        if !self.passive_mode.is_unset() {
            map.serialize_entry("passive_mode", &self.passive_mode)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ProtocolCommon {
    pub fn builder() -> ProtocolCommonBuilder {
        <ProtocolCommonBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ProtocolCommonBuilder {
    fragmentation: Patch<Fragmentation>,
    nat_traversal: Patch<NatTraversal>,
    passive_mode: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ProtocolCommonBuilder {
    pub fn fragmentation(mut self, value: Patch<Fragmentation>) -> Self {
        self.fragmentation = value;
        self
    }
    pub fn nat_traversal(mut self, value: Patch<NatTraversal>) -> Self {
        self.nat_traversal = value;
        self
    }
    pub fn passive_mode(mut self, value: Patch<bool>) -> Self {
        self.passive_mode = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ProtocolCommon> {
        Ok(ProtocolCommon {
            fragmentation: self.fragmentation,
            nat_traversal: self.nat_traversal,
            passive_mode: self.passive_mode,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ProtocolCommonBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProtocolCommonBuilder([REDACTED])")
    }
}
impl fmt::Debug for ProtocolCommon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProtocolCommon([REDACTED])")
    }
}
