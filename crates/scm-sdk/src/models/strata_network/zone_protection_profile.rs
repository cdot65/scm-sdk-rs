//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.zone_protection_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.FloodProtection`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FloodProtection {
    #[serde(rename = "icmp", default)]
    pub icmp: Patch<IcmpFlood>,
    #[serde(rename = "icmpv6", default)]
    pub icmpv6: Patch<Icmpv6Flood>,
    #[serde(rename = "other_ip", default)]
    pub other_ip: Patch<OtherIpFlood>,
    #[serde(rename = "sctp_init", default)]
    pub sctp_init: Patch<SctpInitFlood>,
    #[serde(rename = "tcp_syn", default)]
    pub tcp_syn: Patch<TcpSynFlood>,
    #[serde(rename = "udp", default)]
    pub udp: Patch<UdpFlood>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FloodProtection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["icmp", "icmpv6", "other_ip", "sctp_init", "tcp_syn", "udp"];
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
        if !self.icmp.is_unset() {
            map.serialize_entry("icmp", &self.icmp)?;
        }
        if !self.icmpv6.is_unset() {
            map.serialize_entry("icmpv6", &self.icmpv6)?;
        }
        if !self.other_ip.is_unset() {
            map.serialize_entry("other_ip", &self.other_ip)?;
        }
        if !self.sctp_init.is_unset() {
            map.serialize_entry("sctp_init", &self.sctp_init)?;
        }
        if !self.tcp_syn.is_unset() {
            map.serialize_entry("tcp_syn", &self.tcp_syn)?;
        }
        if !self.udp.is_unset() {
            map.serialize_entry("udp", &self.udp)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FloodProtection {
    pub fn builder() -> FloodProtectionBuilder {
        <FloodProtectionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FloodProtectionBuilder {
    icmp: Patch<IcmpFlood>,
    icmpv6: Patch<Icmpv6Flood>,
    other_ip: Patch<OtherIpFlood>,
    sctp_init: Patch<SctpInitFlood>,
    tcp_syn: Patch<TcpSynFlood>,
    udp: Patch<UdpFlood>,
    extensions: Extensions<JsonValue>,
}
impl FloodProtectionBuilder {
    pub fn icmp(mut self, value: Patch<IcmpFlood>) -> Self {
        self.icmp = value;
        self
    }
    pub fn icmpv6(mut self, value: Patch<Icmpv6Flood>) -> Self {
        self.icmpv6 = value;
        self
    }
    pub fn other_ip(mut self, value: Patch<OtherIpFlood>) -> Self {
        self.other_ip = value;
        self
    }
    pub fn sctp_init(mut self, value: Patch<SctpInitFlood>) -> Self {
        self.sctp_init = value;
        self
    }
    pub fn tcp_syn(mut self, value: Patch<TcpSynFlood>) -> Self {
        self.tcp_syn = value;
        self
    }
    pub fn udp(mut self, value: Patch<UdpFlood>) -> Self {
        self.udp = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FloodProtection> {
        Ok(FloodProtection {
            icmp: self.icmp,
            icmpv6: self.icmpv6,
            other_ip: self.other_ip,
            sctp_init: self.sctp_init,
            tcp_syn: self.tcp_syn,
            udp: self.udp,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FloodProtectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FloodProtectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for FloodProtection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FloodProtection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.FloodRed`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FloodRed {
    #[serde(rename = "activate_rate", default)]
    pub activate_rate: Patch<i64>,
    #[serde(rename = "alarm_rate", default)]
    pub alarm_rate: Patch<i64>,
    #[serde(rename = "maximal_rate", default)]
    pub maximal_rate: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FloodRed {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["activate_rate", "alarm_rate", "maximal_rate"];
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
        if !self.activate_rate.is_unset() {
            map.serialize_entry("activate_rate", &self.activate_rate)?;
        }
        if !self.alarm_rate.is_unset() {
            map.serialize_entry("alarm_rate", &self.alarm_rate)?;
        }
        if !self.maximal_rate.is_unset() {
            map.serialize_entry("maximal_rate", &self.maximal_rate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FloodRed {
    pub fn builder() -> FloodRedBuilder {
        <FloodRedBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FloodRedBuilder {
    activate_rate: Patch<i64>,
    alarm_rate: Patch<i64>,
    maximal_rate: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl FloodRedBuilder {
    pub fn activate_rate(mut self, value: Patch<i64>) -> Self {
        self.activate_rate = value;
        self
    }
    pub fn alarm_rate(mut self, value: Patch<i64>) -> Self {
        self.alarm_rate = value;
        self
    }
    pub fn maximal_rate(mut self, value: Patch<i64>) -> Self {
        self.maximal_rate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FloodRed> {
        Ok(FloodRed {
            activate_rate: self.activate_rate,
            alarm_rate: self.alarm_rate,
            maximal_rate: self.maximal_rate,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FloodRedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FloodRedBuilder([REDACTED])")
    }
}
impl fmt::Debug for FloodRed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FloodRed([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.FloodSynCookies`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FloodSynCookies {
    #[serde(rename = "activate_rate", default)]
    pub activate_rate: Patch<i64>,
    #[serde(rename = "alarm_rate", default)]
    pub alarm_rate: Patch<i64>,
    #[serde(rename = "maximal_rate", default)]
    pub maximal_rate: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FloodSynCookies {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["activate_rate", "alarm_rate", "maximal_rate"];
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
        if !self.activate_rate.is_unset() {
            map.serialize_entry("activate_rate", &self.activate_rate)?;
        }
        if !self.alarm_rate.is_unset() {
            map.serialize_entry("alarm_rate", &self.alarm_rate)?;
        }
        if !self.maximal_rate.is_unset() {
            map.serialize_entry("maximal_rate", &self.maximal_rate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FloodSynCookies {
    pub fn builder() -> FloodSynCookiesBuilder {
        <FloodSynCookiesBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FloodSynCookiesBuilder {
    activate_rate: Patch<i64>,
    alarm_rate: Patch<i64>,
    maximal_rate: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl FloodSynCookiesBuilder {
    pub fn activate_rate(mut self, value: Patch<i64>) -> Self {
        self.activate_rate = value;
        self
    }
    pub fn alarm_rate(mut self, value: Patch<i64>) -> Self {
        self.alarm_rate = value;
        self
    }
    pub fn maximal_rate(mut self, value: Patch<i64>) -> Self {
        self.maximal_rate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FloodSynCookies> {
        Ok(FloodSynCookies {
            activate_rate: self.activate_rate,
            alarm_rate: self.alarm_rate,
            maximal_rate: self.maximal_rate,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FloodSynCookiesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FloodSynCookiesBuilder([REDACTED])")
    }
}
impl fmt::Debug for FloodSynCookies {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FloodSynCookies([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.IcmpFlood`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IcmpFlood {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "red", default)]
    pub red: Patch<FloodRed>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IcmpFlood {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "red"];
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
        if !self.red.is_unset() {
            map.serialize_entry("red", &self.red)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IcmpFlood {
    pub fn builder() -> IcmpFloodBuilder {
        <IcmpFloodBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IcmpFloodBuilder {
    enable: Patch<bool>,
    red: Patch<FloodRed>,
    extensions: Extensions<JsonValue>,
}
impl IcmpFloodBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn red(mut self, value: Patch<FloodRed>) -> Self {
        self.red = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IcmpFlood> {
        Ok(IcmpFlood {
            enable: self.enable,
            red: self.red,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IcmpFloodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IcmpFloodBuilder([REDACTED])")
    }
}
impl fmt::Debug for IcmpFlood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IcmpFlood([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.Icmpv6Flood`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Icmpv6Flood {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "red", default)]
    pub red: Patch<FloodRed>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Icmpv6Flood {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "red"];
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
        if !self.red.is_unset() {
            map.serialize_entry("red", &self.red)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Icmpv6Flood {
    pub fn builder() -> Icmpv6FloodBuilder {
        <Icmpv6FloodBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Icmpv6FloodBuilder {
    enable: Patch<bool>,
    red: Patch<FloodRed>,
    extensions: Extensions<JsonValue>,
}
impl Icmpv6FloodBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn red(mut self, value: Patch<FloodRed>) -> Self {
        self.red = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Icmpv6Flood> {
        Ok(Icmpv6Flood {
            enable: self.enable,
            red: self.red,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Icmpv6FloodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Icmpv6FloodBuilder([REDACTED])")
    }
}
impl fmt::Debug for Icmpv6Flood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Icmpv6Flood([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.L2SecGroupTagProtection`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct L2SecGroupTagProtection {
    #[serde(rename = "tags", default)]
    pub tags: Patch<Vec<SgtEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for L2SecGroupTagProtection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["tags"];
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
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl L2SecGroupTagProtection {
    pub fn builder() -> L2SecGroupTagProtectionBuilder {
        <L2SecGroupTagProtectionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct L2SecGroupTagProtectionBuilder {
    tags: Patch<Vec<SgtEntry>>,
    extensions: Extensions<JsonValue>,
}
impl L2SecGroupTagProtectionBuilder {
    pub fn tags(mut self, value: Patch<Vec<SgtEntry>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<L2SecGroupTagProtection> {
        Ok(L2SecGroupTagProtection {
            tags: self.tags,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for L2SecGroupTagProtectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("L2SecGroupTagProtectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for L2SecGroupTagProtection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("L2SecGroupTagProtection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.NonIpProtocol`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NonIpProtocol {
    #[serde(rename = "list_type", default)]
    pub list_type: Patch<String>,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<Vec<NonIpProtocolEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NonIpProtocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["list_type", "protocol"];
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
        if !self.list_type.is_unset() {
            map.serialize_entry("list_type", &self.list_type)?;
        }
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NonIpProtocol {
    pub fn builder() -> NonIpProtocolBuilder {
        <NonIpProtocolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NonIpProtocolBuilder {
    list_type: Patch<String>,
    protocol: Patch<Vec<NonIpProtocolEntry>>,
    extensions: Extensions<JsonValue>,
}
impl NonIpProtocolBuilder {
    pub fn list_type(mut self, value: Patch<String>) -> Self {
        self.list_type = value;
        self
    }
    pub fn protocol(mut self, value: Patch<Vec<NonIpProtocolEntry>>) -> Self {
        self.protocol = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NonIpProtocol> {
        Ok(NonIpProtocol {
            list_type: self.list_type,
            protocol: self.protocol,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NonIpProtocolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NonIpProtocolBuilder([REDACTED])")
    }
}
impl fmt::Debug for NonIpProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NonIpProtocol([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.NonIpProtocolEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NonIpProtocolEntry {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "ether_type")]
    pub ether_type: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NonIpProtocolEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "ether_type", "name"];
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
        map.serialize_entry("ether_type", &self.ether_type)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NonIpProtocolEntry {
    pub fn builder() -> NonIpProtocolEntryBuilder {
        <NonIpProtocolEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NonIpProtocolEntryBuilder {
    enable: Patch<bool>,
    ether_type: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl NonIpProtocolEntryBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn ether_type(mut self, value: String) -> Self {
        self.ether_type = Some(value);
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
    pub fn build(self) -> crate::Result<NonIpProtocolEntry> {
        Ok(NonIpProtocolEntry {
            enable: self.enable,
            ether_type: self
                .ether_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NonIpProtocolEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NonIpProtocolEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for NonIpProtocolEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NonIpProtocolEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.OtherIpFlood`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OtherIpFlood {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "red", default)]
    pub red: Patch<FloodRed>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OtherIpFlood {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "red"];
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
        if !self.red.is_unset() {
            map.serialize_entry("red", &self.red)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OtherIpFlood {
    pub fn builder() -> OtherIpFloodBuilder {
        <OtherIpFloodBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OtherIpFloodBuilder {
    enable: Patch<bool>,
    red: Patch<FloodRed>,
    extensions: Extensions<JsonValue>,
}
impl OtherIpFloodBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn red(mut self, value: Patch<FloodRed>) -> Self {
        self.red = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OtherIpFlood> {
        Ok(OtherIpFlood {
            enable: self.enable,
            red: self.red,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OtherIpFloodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OtherIpFloodBuilder([REDACTED])")
    }
}
impl fmt::Debug for OtherIpFlood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OtherIpFlood([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.ScanAction`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanAction {
    #[serde(rename = "alert", default)]
    pub alert: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "allow", default)]
    pub allow: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "block", default)]
    pub block: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "block_ip", default)]
    pub block_ip: Patch<ScanActionBlockIp>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["alert", "allow", "block", "block_ip"];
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
        if !self.block_ip.is_unset() {
            map.serialize_entry("block_ip", &self.block_ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanAction {
    pub fn builder() -> ScanActionBuilder {
        <ScanActionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ScanActionBuilder {
    alert: Patch<TypedMap<JsonValue>>,
    allow: Patch<TypedMap<JsonValue>>,
    block: Patch<TypedMap<JsonValue>>,
    block_ip: Patch<ScanActionBlockIp>,
    extensions: Extensions<JsonValue>,
}
impl ScanActionBuilder {
    pub fn alert(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.alert = value;
        self
    }
    pub fn allow(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.allow = value;
        self
    }
    pub fn block(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.block = value;
        self
    }
    pub fn block_ip(mut self, value: Patch<ScanActionBlockIp>) -> Self {
        self.block_ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanAction> {
        Ok(ScanAction {
            alert: self.alert,
            allow: self.allow,
            block: self.block,
            block_ip: self.block_ip,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ScanActionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanActionBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanAction([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.ScanActionBlockIp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanActionBlockIp {
    #[serde(rename = "duration")]
    pub duration: i64,
    #[serde(rename = "track_by")]
    pub track_by: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanActionBlockIp {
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
impl ScanActionBlockIp {
    pub fn builder() -> ScanActionBlockIpBuilder {
        <ScanActionBlockIpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ScanActionBlockIpBuilder {
    duration: Option<i64>,
    track_by: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ScanActionBlockIpBuilder {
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
    pub fn build(self) -> crate::Result<ScanActionBlockIp> {
        Ok(ScanActionBlockIp {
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
impl fmt::Debug for ScanActionBlockIpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanActionBlockIpBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanActionBlockIp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanActionBlockIp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.ScanEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanEntry {
    #[serde(rename = "action", default)]
    pub action: Patch<ScanAction>,
    #[serde(rename = "interval", default)]
    pub interval: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "threshold", default)]
    pub threshold: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "interval", "name", "threshold"];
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
        if !self.interval.is_unset() {
            map.serialize_entry("interval", &self.interval)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.threshold.is_unset() {
            map.serialize_entry("threshold", &self.threshold)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanEntry {
    pub fn builder() -> ScanEntryBuilder {
        <ScanEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ScanEntryBuilder {
    action: Patch<ScanAction>,
    interval: Patch<i64>,
    name: Option<String>,
    threshold: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl ScanEntryBuilder {
    pub fn action(mut self, value: Patch<ScanAction>) -> Self {
        self.action = value;
        self
    }
    pub fn interval(mut self, value: Patch<i64>) -> Self {
        self.interval = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn threshold(mut self, value: Patch<i64>) -> Self {
        self.threshold = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanEntry> {
        Ok(ScanEntry {
            action: self.action,
            interval: self.interval,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            threshold: self.threshold,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ScanEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.ScanWhiteListEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanWhiteListEntry {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<String>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanWhiteListEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4", "ipv6", "name"];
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
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanWhiteListEntry {
    pub fn builder() -> ScanWhiteListEntryBuilder {
        <ScanWhiteListEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ScanWhiteListEntryBuilder {
    ipv4: Patch<String>,
    ipv6: Patch<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ScanWhiteListEntryBuilder {
    pub fn ipv4(mut self, value: Patch<String>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<String>) -> Self {
        self.ipv6 = value;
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
    pub fn build(self) -> crate::Result<ScanWhiteListEntry> {
        Ok(ScanWhiteListEntry {
            ipv4: self.ipv4,
            ipv6: self.ipv6,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ScanWhiteListEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanWhiteListEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanWhiteListEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanWhiteListEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.SctpInitFlood`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SctpInitFlood {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "red", default)]
    pub red: Patch<FloodRed>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SctpInitFlood {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "red"];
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
        if !self.red.is_unset() {
            map.serialize_entry("red", &self.red)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SctpInitFlood {
    pub fn builder() -> SctpInitFloodBuilder {
        <SctpInitFloodBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SctpInitFloodBuilder {
    enable: Patch<bool>,
    red: Patch<FloodRed>,
    extensions: Extensions<JsonValue>,
}
impl SctpInitFloodBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn red(mut self, value: Patch<FloodRed>) -> Self {
        self.red = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SctpInitFlood> {
        Ok(SctpInitFlood {
            enable: self.enable,
            red: self.red,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SctpInitFloodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SctpInitFloodBuilder([REDACTED])")
    }
}
impl fmt::Debug for SctpInitFlood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SctpInitFlood([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.SgtEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SgtEntry {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "tag")]
    pub tag: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SgtEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "name", "tag"];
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("tag", &self.tag)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SgtEntry {
    pub fn builder() -> SgtEntryBuilder {
        <SgtEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SgtEntryBuilder {
    enable: Patch<bool>,
    name: Option<String>,
    tag: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl SgtEntryBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn tag(mut self, value: String) -> Self {
        self.tag = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SgtEntry> {
        Ok(SgtEntry {
            enable: self.enable,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tag: self
                .tag
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SgtEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SgtEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for SgtEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SgtEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.TcpSynFlood`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TcpSynFlood {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "red", default)]
    pub red: Patch<FloodRed>,
    #[serde(rename = "syn_cookies", default)]
    pub syn_cookies: Patch<FloodSynCookies>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TcpSynFlood {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "red", "syn_cookies"];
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
        if !self.red.is_unset() {
            map.serialize_entry("red", &self.red)?;
        }
        if !self.syn_cookies.is_unset() {
            map.serialize_entry("syn_cookies", &self.syn_cookies)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TcpSynFlood {
    pub fn builder() -> TcpSynFloodBuilder {
        <TcpSynFloodBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TcpSynFloodBuilder {
    enable: Patch<bool>,
    red: Patch<FloodRed>,
    syn_cookies: Patch<FloodSynCookies>,
    extensions: Extensions<JsonValue>,
}
impl TcpSynFloodBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn red(mut self, value: Patch<FloodRed>) -> Self {
        self.red = value;
        self
    }
    pub fn syn_cookies(mut self, value: Patch<FloodSynCookies>) -> Self {
        self.syn_cookies = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TcpSynFlood> {
        Ok(TcpSynFlood {
            enable: self.enable,
            red: self.red,
            syn_cookies: self.syn_cookies,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TcpSynFloodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TcpSynFloodBuilder([REDACTED])")
    }
}
impl fmt::Debug for TcpSynFlood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TcpSynFlood([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.UdpFlood`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UdpFlood {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "red", default)]
    pub red: Patch<FloodRed>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UdpFlood {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "red"];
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
        if !self.red.is_unset() {
            map.serialize_entry("red", &self.red)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UdpFlood {
    pub fn builder() -> UdpFloodBuilder {
        <UdpFloodBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UdpFloodBuilder {
    enable: Patch<bool>,
    red: Patch<FloodRed>,
    extensions: Extensions<JsonValue>,
}
impl UdpFloodBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn red(mut self, value: Patch<FloodRed>) -> Self {
        self.red = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UdpFlood> {
        Ok(UdpFlood {
            enable: self.enable,
            red: self.red,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UdpFloodBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UdpFloodBuilder([REDACTED])")
    }
}
impl fmt::Debug for UdpFlood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UdpFlood([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.ZoneProtectionProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ZoneProtectionProfileBaseModel {
    #[serde(rename = "asymmetric_path", default)]
    pub asymmetric_path: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "discard_icmp_embedded_error", default)]
    pub discard_icmp_embedded_error: Patch<bool>,
    #[serde(rename = "flood", default)]
    pub flood: Patch<FloodProtection>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "fragmented_traffic_discard", default)]
    pub fragmented_traffic_discard: Patch<bool>,
    #[serde(rename = "icmp_frag_discard", default)]
    pub icmp_frag_discard: Patch<bool>,
    #[serde(rename = "icmp_large_packet_discard", default)]
    pub icmp_large_packet_discard: Patch<bool>,
    #[serde(rename = "icmp_ping_zero_id_discard", default)]
    pub icmp_ping_zero_id_discard: Patch<bool>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "l2_sec_group_tag_protection", default)]
    pub l2_sec_group_tag_protection: Patch<L2SecGroupTagProtection>,
    #[serde(rename = "loose_source_routing_discard", default)]
    pub loose_source_routing_discard: Patch<bool>,
    #[serde(rename = "malformed_option_discard", default)]
    pub malformed_option_discard: Patch<bool>,
    #[serde(rename = "mismatched_overlapping_tcp_segment_discard", default)]
    pub mismatched_overlapping_tcp_segment_discard: Patch<bool>,
    #[serde(rename = "mptcp_option_strip", default)]
    pub mptcp_option_strip: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "non_ip_protocol", default)]
    pub non_ip_protocol: Patch<NonIpProtocol>,
    #[serde(rename = "record_route_discard", default)]
    pub record_route_discard: Patch<bool>,
    #[serde(rename = "reject_non_syn_tcp", default)]
    pub reject_non_syn_tcp: Patch<String>,
    #[serde(rename = "scan", default)]
    pub scan: Patch<Vec<ScanEntry>>,
    #[serde(rename = "scan_white_list", default)]
    pub scan_white_list: Patch<Vec<ScanWhiteListEntry>>,
    #[serde(rename = "security_discard", default)]
    pub security_discard: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "spoofed_ip_discard", default)]
    pub spoofed_ip_discard: Patch<bool>,
    #[serde(rename = "stream_id_discard", default)]
    pub stream_id_discard: Patch<bool>,
    #[serde(rename = "strict_ip_check", default)]
    pub strict_ip_check: Patch<bool>,
    #[serde(rename = "strict_source_routing_discard", default)]
    pub strict_source_routing_discard: Patch<bool>,
    #[serde(rename = "suppress_icmp_needfrag", default)]
    pub suppress_icmp_needfrag: Patch<bool>,
    #[serde(rename = "suppress_icmp_timeexceeded", default)]
    pub suppress_icmp_timeexceeded: Patch<bool>,
    #[serde(rename = "tcp_fast_open_and_data_strip", default)]
    pub tcp_fast_open_and_data_strip: Patch<bool>,
    #[serde(rename = "tcp_handshake_discard", default)]
    pub tcp_handshake_discard: Patch<bool>,
    #[serde(rename = "tcp_syn_with_data_discard", default)]
    pub tcp_syn_with_data_discard: Patch<bool>,
    #[serde(rename = "tcp_synack_with_data_discard", default)]
    pub tcp_synack_with_data_discard: Patch<bool>,
    #[serde(rename = "tcp_timestamp_strip", default)]
    pub tcp_timestamp_strip: Patch<bool>,
    #[serde(rename = "timestamp_discard", default)]
    pub timestamp_discard: Patch<bool>,
    #[serde(rename = "unknown_option_discard", default)]
    pub unknown_option_discard: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ZoneProtectionProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "asymmetric_path",
            "description",
            "device",
            "discard_icmp_embedded_error",
            "flood",
            "folder",
            "fragmented_traffic_discard",
            "icmp_frag_discard",
            "icmp_large_packet_discard",
            "icmp_ping_zero_id_discard",
            "ipv6",
            "l2_sec_group_tag_protection",
            "loose_source_routing_discard",
            "malformed_option_discard",
            "mismatched_overlapping_tcp_segment_discard",
            "mptcp_option_strip",
            "name",
            "non_ip_protocol",
            "record_route_discard",
            "reject_non_syn_tcp",
            "scan",
            "scan_white_list",
            "security_discard",
            "snippet",
            "spoofed_ip_discard",
            "stream_id_discard",
            "strict_ip_check",
            "strict_source_routing_discard",
            "suppress_icmp_needfrag",
            "suppress_icmp_timeexceeded",
            "tcp_fast_open_and_data_strip",
            "tcp_handshake_discard",
            "tcp_syn_with_data_discard",
            "tcp_synack_with_data_discard",
            "tcp_timestamp_strip",
            "timestamp_discard",
            "unknown_option_discard",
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
        if !self.asymmetric_path.is_unset() {
            map.serialize_entry("asymmetric_path", &self.asymmetric_path)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.discard_icmp_embedded_error.is_unset() {
            map.serialize_entry(
                "discard_icmp_embedded_error",
                &self.discard_icmp_embedded_error,
            )?;
        }
        if !self.flood.is_unset() {
            map.serialize_entry("flood", &self.flood)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.fragmented_traffic_discard.is_unset() {
            map.serialize_entry(
                "fragmented_traffic_discard",
                &self.fragmented_traffic_discard,
            )?;
        }
        if !self.icmp_frag_discard.is_unset() {
            map.serialize_entry("icmp_frag_discard", &self.icmp_frag_discard)?;
        }
        if !self.icmp_large_packet_discard.is_unset() {
            map.serialize_entry("icmp_large_packet_discard", &self.icmp_large_packet_discard)?;
        }
        if !self.icmp_ping_zero_id_discard.is_unset() {
            map.serialize_entry("icmp_ping_zero_id_discard", &self.icmp_ping_zero_id_discard)?;
        }
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        if !self.l2_sec_group_tag_protection.is_unset() {
            map.serialize_entry(
                "l2_sec_group_tag_protection",
                &self.l2_sec_group_tag_protection,
            )?;
        }
        if !self.loose_source_routing_discard.is_unset() {
            map.serialize_entry(
                "loose_source_routing_discard",
                &self.loose_source_routing_discard,
            )?;
        }
        if !self.malformed_option_discard.is_unset() {
            map.serialize_entry("malformed_option_discard", &self.malformed_option_discard)?;
        }
        if !self.mismatched_overlapping_tcp_segment_discard.is_unset() {
            map.serialize_entry(
                "mismatched_overlapping_tcp_segment_discard",
                &self.mismatched_overlapping_tcp_segment_discard,
            )?;
        }
        if !self.mptcp_option_strip.is_unset() {
            map.serialize_entry("mptcp_option_strip", &self.mptcp_option_strip)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.non_ip_protocol.is_unset() {
            map.serialize_entry("non_ip_protocol", &self.non_ip_protocol)?;
        }
        if !self.record_route_discard.is_unset() {
            map.serialize_entry("record_route_discard", &self.record_route_discard)?;
        }
        if !self.reject_non_syn_tcp.is_unset() {
            map.serialize_entry("reject_non_syn_tcp", &self.reject_non_syn_tcp)?;
        }
        if !self.scan.is_unset() {
            map.serialize_entry("scan", &self.scan)?;
        }
        if !self.scan_white_list.is_unset() {
            map.serialize_entry("scan_white_list", &self.scan_white_list)?;
        }
        if !self.security_discard.is_unset() {
            map.serialize_entry("security_discard", &self.security_discard)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.spoofed_ip_discard.is_unset() {
            map.serialize_entry("spoofed_ip_discard", &self.spoofed_ip_discard)?;
        }
        if !self.stream_id_discard.is_unset() {
            map.serialize_entry("stream_id_discard", &self.stream_id_discard)?;
        }
        if !self.strict_ip_check.is_unset() {
            map.serialize_entry("strict_ip_check", &self.strict_ip_check)?;
        }
        if !self.strict_source_routing_discard.is_unset() {
            map.serialize_entry(
                "strict_source_routing_discard",
                &self.strict_source_routing_discard,
            )?;
        }
        if !self.suppress_icmp_needfrag.is_unset() {
            map.serialize_entry("suppress_icmp_needfrag", &self.suppress_icmp_needfrag)?;
        }
        if !self.suppress_icmp_timeexceeded.is_unset() {
            map.serialize_entry(
                "suppress_icmp_timeexceeded",
                &self.suppress_icmp_timeexceeded,
            )?;
        }
        if !self.tcp_fast_open_and_data_strip.is_unset() {
            map.serialize_entry(
                "tcp_fast_open_and_data_strip",
                &self.tcp_fast_open_and_data_strip,
            )?;
        }
        if !self.tcp_handshake_discard.is_unset() {
            map.serialize_entry("tcp_handshake_discard", &self.tcp_handshake_discard)?;
        }
        if !self.tcp_syn_with_data_discard.is_unset() {
            map.serialize_entry("tcp_syn_with_data_discard", &self.tcp_syn_with_data_discard)?;
        }
        if !self.tcp_synack_with_data_discard.is_unset() {
            map.serialize_entry(
                "tcp_synack_with_data_discard",
                &self.tcp_synack_with_data_discard,
            )?;
        }
        if !self.tcp_timestamp_strip.is_unset() {
            map.serialize_entry("tcp_timestamp_strip", &self.tcp_timestamp_strip)?;
        }
        if !self.timestamp_discard.is_unset() {
            map.serialize_entry("timestamp_discard", &self.timestamp_discard)?;
        }
        if !self.unknown_option_discard.is_unset() {
            map.serialize_entry("unknown_option_discard", &self.unknown_option_discard)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ZoneProtectionProfileBaseModel {
    pub fn builder() -> ZoneProtectionProfileBaseModelBuilder {
        <ZoneProtectionProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ZoneProtectionProfileBaseModelBuilder {
    asymmetric_path: Patch<String>,
    description: Patch<String>,
    device: Patch<String>,
    discard_icmp_embedded_error: Patch<bool>,
    flood: Patch<FloodProtection>,
    folder: Patch<String>,
    fragmented_traffic_discard: Patch<bool>,
    icmp_frag_discard: Patch<bool>,
    icmp_large_packet_discard: Patch<bool>,
    icmp_ping_zero_id_discard: Patch<bool>,
    ipv6: Patch<TypedMap<JsonValue>>,
    l2_sec_group_tag_protection: Patch<L2SecGroupTagProtection>,
    loose_source_routing_discard: Patch<bool>,
    malformed_option_discard: Patch<bool>,
    mismatched_overlapping_tcp_segment_discard: Patch<bool>,
    mptcp_option_strip: Patch<String>,
    name: Option<String>,
    non_ip_protocol: Patch<NonIpProtocol>,
    record_route_discard: Patch<bool>,
    reject_non_syn_tcp: Patch<String>,
    scan: Patch<Vec<ScanEntry>>,
    scan_white_list: Patch<Vec<ScanWhiteListEntry>>,
    security_discard: Patch<bool>,
    snippet: Patch<String>,
    spoofed_ip_discard: Patch<bool>,
    stream_id_discard: Patch<bool>,
    strict_ip_check: Patch<bool>,
    strict_source_routing_discard: Patch<bool>,
    suppress_icmp_needfrag: Patch<bool>,
    suppress_icmp_timeexceeded: Patch<bool>,
    tcp_fast_open_and_data_strip: Patch<bool>,
    tcp_handshake_discard: Patch<bool>,
    tcp_syn_with_data_discard: Patch<bool>,
    tcp_synack_with_data_discard: Patch<bool>,
    tcp_timestamp_strip: Patch<bool>,
    timestamp_discard: Patch<bool>,
    unknown_option_discard: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ZoneProtectionProfileBaseModelBuilder {
    pub fn asymmetric_path(mut self, value: Patch<String>) -> Self {
        self.asymmetric_path = value;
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
    pub fn discard_icmp_embedded_error(mut self, value: Patch<bool>) -> Self {
        self.discard_icmp_embedded_error = value;
        self
    }
    pub fn flood(mut self, value: Patch<FloodProtection>) -> Self {
        self.flood = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn fragmented_traffic_discard(mut self, value: Patch<bool>) -> Self {
        self.fragmented_traffic_discard = value;
        self
    }
    pub fn icmp_frag_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_frag_discard = value;
        self
    }
    pub fn icmp_large_packet_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_large_packet_discard = value;
        self
    }
    pub fn icmp_ping_zero_id_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_ping_zero_id_discard = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn l2_sec_group_tag_protection(mut self, value: Patch<L2SecGroupTagProtection>) -> Self {
        self.l2_sec_group_tag_protection = value;
        self
    }
    pub fn loose_source_routing_discard(mut self, value: Patch<bool>) -> Self {
        self.loose_source_routing_discard = value;
        self
    }
    pub fn malformed_option_discard(mut self, value: Patch<bool>) -> Self {
        self.malformed_option_discard = value;
        self
    }
    pub fn mismatched_overlapping_tcp_segment_discard(mut self, value: Patch<bool>) -> Self {
        self.mismatched_overlapping_tcp_segment_discard = value;
        self
    }
    pub fn mptcp_option_strip(mut self, value: Patch<String>) -> Self {
        self.mptcp_option_strip = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn non_ip_protocol(mut self, value: Patch<NonIpProtocol>) -> Self {
        self.non_ip_protocol = value;
        self
    }
    pub fn record_route_discard(mut self, value: Patch<bool>) -> Self {
        self.record_route_discard = value;
        self
    }
    pub fn reject_non_syn_tcp(mut self, value: Patch<String>) -> Self {
        self.reject_non_syn_tcp = value;
        self
    }
    pub fn scan(mut self, value: Patch<Vec<ScanEntry>>) -> Self {
        self.scan = value;
        self
    }
    pub fn scan_white_list(mut self, value: Patch<Vec<ScanWhiteListEntry>>) -> Self {
        self.scan_white_list = value;
        self
    }
    pub fn security_discard(mut self, value: Patch<bool>) -> Self {
        self.security_discard = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn spoofed_ip_discard(mut self, value: Patch<bool>) -> Self {
        self.spoofed_ip_discard = value;
        self
    }
    pub fn stream_id_discard(mut self, value: Patch<bool>) -> Self {
        self.stream_id_discard = value;
        self
    }
    pub fn strict_ip_check(mut self, value: Patch<bool>) -> Self {
        self.strict_ip_check = value;
        self
    }
    pub fn strict_source_routing_discard(mut self, value: Patch<bool>) -> Self {
        self.strict_source_routing_discard = value;
        self
    }
    pub fn suppress_icmp_needfrag(mut self, value: Patch<bool>) -> Self {
        self.suppress_icmp_needfrag = value;
        self
    }
    pub fn suppress_icmp_timeexceeded(mut self, value: Patch<bool>) -> Self {
        self.suppress_icmp_timeexceeded = value;
        self
    }
    pub fn tcp_fast_open_and_data_strip(mut self, value: Patch<bool>) -> Self {
        self.tcp_fast_open_and_data_strip = value;
        self
    }
    pub fn tcp_handshake_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_handshake_discard = value;
        self
    }
    pub fn tcp_syn_with_data_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_syn_with_data_discard = value;
        self
    }
    pub fn tcp_synack_with_data_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_synack_with_data_discard = value;
        self
    }
    pub fn tcp_timestamp_strip(mut self, value: Patch<bool>) -> Self {
        self.tcp_timestamp_strip = value;
        self
    }
    pub fn timestamp_discard(mut self, value: Patch<bool>) -> Self {
        self.timestamp_discard = value;
        self
    }
    pub fn unknown_option_discard(mut self, value: Patch<bool>) -> Self {
        self.unknown_option_discard = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ZoneProtectionProfileBaseModel> {
        Ok(ZoneProtectionProfileBaseModel {
            asymmetric_path: self.asymmetric_path,
            description: self.description,
            device: self.device,
            discard_icmp_embedded_error: self.discard_icmp_embedded_error,
            flood: self.flood,
            folder: self.folder,
            fragmented_traffic_discard: self.fragmented_traffic_discard,
            icmp_frag_discard: self.icmp_frag_discard,
            icmp_large_packet_discard: self.icmp_large_packet_discard,
            icmp_ping_zero_id_discard: self.icmp_ping_zero_id_discard,
            ipv6: self.ipv6,
            l2_sec_group_tag_protection: self.l2_sec_group_tag_protection,
            loose_source_routing_discard: self.loose_source_routing_discard,
            malformed_option_discard: self.malformed_option_discard,
            mismatched_overlapping_tcp_segment_discard: self
                .mismatched_overlapping_tcp_segment_discard,
            mptcp_option_strip: self.mptcp_option_strip,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            non_ip_protocol: self.non_ip_protocol,
            record_route_discard: self.record_route_discard,
            reject_non_syn_tcp: self.reject_non_syn_tcp,
            scan: self.scan,
            scan_white_list: self.scan_white_list,
            security_discard: self.security_discard,
            snippet: self.snippet,
            spoofed_ip_discard: self.spoofed_ip_discard,
            stream_id_discard: self.stream_id_discard,
            strict_ip_check: self.strict_ip_check,
            strict_source_routing_discard: self.strict_source_routing_discard,
            suppress_icmp_needfrag: self.suppress_icmp_needfrag,
            suppress_icmp_timeexceeded: self.suppress_icmp_timeexceeded,
            tcp_fast_open_and_data_strip: self.tcp_fast_open_and_data_strip,
            tcp_handshake_discard: self.tcp_handshake_discard,
            tcp_syn_with_data_discard: self.tcp_syn_with_data_discard,
            tcp_synack_with_data_discard: self.tcp_synack_with_data_discard,
            tcp_timestamp_strip: self.tcp_timestamp_strip,
            timestamp_discard: self.timestamp_discard,
            unknown_option_discard: self.unknown_option_discard,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ZoneProtectionProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZoneProtectionProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ZoneProtectionProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZoneProtectionProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.ZoneProtectionProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ZoneProtectionProfileCreateModel {
    #[serde(rename = "asymmetric_path", default)]
    pub asymmetric_path: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "discard_icmp_embedded_error", default)]
    pub discard_icmp_embedded_error: Patch<bool>,
    #[serde(rename = "flood", default)]
    pub flood: Patch<FloodProtection>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "fragmented_traffic_discard", default)]
    pub fragmented_traffic_discard: Patch<bool>,
    #[serde(rename = "icmp_frag_discard", default)]
    pub icmp_frag_discard: Patch<bool>,
    #[serde(rename = "icmp_large_packet_discard", default)]
    pub icmp_large_packet_discard: Patch<bool>,
    #[serde(rename = "icmp_ping_zero_id_discard", default)]
    pub icmp_ping_zero_id_discard: Patch<bool>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "l2_sec_group_tag_protection", default)]
    pub l2_sec_group_tag_protection: Patch<L2SecGroupTagProtection>,
    #[serde(rename = "loose_source_routing_discard", default)]
    pub loose_source_routing_discard: Patch<bool>,
    #[serde(rename = "malformed_option_discard", default)]
    pub malformed_option_discard: Patch<bool>,
    #[serde(rename = "mismatched_overlapping_tcp_segment_discard", default)]
    pub mismatched_overlapping_tcp_segment_discard: Patch<bool>,
    #[serde(rename = "mptcp_option_strip", default)]
    pub mptcp_option_strip: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "non_ip_protocol", default)]
    pub non_ip_protocol: Patch<NonIpProtocol>,
    #[serde(rename = "record_route_discard", default)]
    pub record_route_discard: Patch<bool>,
    #[serde(rename = "reject_non_syn_tcp", default)]
    pub reject_non_syn_tcp: Patch<String>,
    #[serde(rename = "scan", default)]
    pub scan: Patch<Vec<ScanEntry>>,
    #[serde(rename = "scan_white_list", default)]
    pub scan_white_list: Patch<Vec<ScanWhiteListEntry>>,
    #[serde(rename = "security_discard", default)]
    pub security_discard: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "spoofed_ip_discard", default)]
    pub spoofed_ip_discard: Patch<bool>,
    #[serde(rename = "stream_id_discard", default)]
    pub stream_id_discard: Patch<bool>,
    #[serde(rename = "strict_ip_check", default)]
    pub strict_ip_check: Patch<bool>,
    #[serde(rename = "strict_source_routing_discard", default)]
    pub strict_source_routing_discard: Patch<bool>,
    #[serde(rename = "suppress_icmp_needfrag", default)]
    pub suppress_icmp_needfrag: Patch<bool>,
    #[serde(rename = "suppress_icmp_timeexceeded", default)]
    pub suppress_icmp_timeexceeded: Patch<bool>,
    #[serde(rename = "tcp_fast_open_and_data_strip", default)]
    pub tcp_fast_open_and_data_strip: Patch<bool>,
    #[serde(rename = "tcp_handshake_discard", default)]
    pub tcp_handshake_discard: Patch<bool>,
    #[serde(rename = "tcp_syn_with_data_discard", default)]
    pub tcp_syn_with_data_discard: Patch<bool>,
    #[serde(rename = "tcp_synack_with_data_discard", default)]
    pub tcp_synack_with_data_discard: Patch<bool>,
    #[serde(rename = "tcp_timestamp_strip", default)]
    pub tcp_timestamp_strip: Patch<bool>,
    #[serde(rename = "timestamp_discard", default)]
    pub timestamp_discard: Patch<bool>,
    #[serde(rename = "unknown_option_discard", default)]
    pub unknown_option_discard: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ZoneProtectionProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "asymmetric_path",
            "description",
            "device",
            "discard_icmp_embedded_error",
            "flood",
            "folder",
            "fragmented_traffic_discard",
            "icmp_frag_discard",
            "icmp_large_packet_discard",
            "icmp_ping_zero_id_discard",
            "ipv6",
            "l2_sec_group_tag_protection",
            "loose_source_routing_discard",
            "malformed_option_discard",
            "mismatched_overlapping_tcp_segment_discard",
            "mptcp_option_strip",
            "name",
            "non_ip_protocol",
            "record_route_discard",
            "reject_non_syn_tcp",
            "scan",
            "scan_white_list",
            "security_discard",
            "snippet",
            "spoofed_ip_discard",
            "stream_id_discard",
            "strict_ip_check",
            "strict_source_routing_discard",
            "suppress_icmp_needfrag",
            "suppress_icmp_timeexceeded",
            "tcp_fast_open_and_data_strip",
            "tcp_handshake_discard",
            "tcp_syn_with_data_discard",
            "tcp_synack_with_data_discard",
            "tcp_timestamp_strip",
            "timestamp_discard",
            "unknown_option_discard",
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
        if !self.asymmetric_path.is_unset() {
            map.serialize_entry("asymmetric_path", &self.asymmetric_path)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.discard_icmp_embedded_error.is_unset() {
            map.serialize_entry(
                "discard_icmp_embedded_error",
                &self.discard_icmp_embedded_error,
            )?;
        }
        if !self.flood.is_unset() {
            map.serialize_entry("flood", &self.flood)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.fragmented_traffic_discard.is_unset() {
            map.serialize_entry(
                "fragmented_traffic_discard",
                &self.fragmented_traffic_discard,
            )?;
        }
        if !self.icmp_frag_discard.is_unset() {
            map.serialize_entry("icmp_frag_discard", &self.icmp_frag_discard)?;
        }
        if !self.icmp_large_packet_discard.is_unset() {
            map.serialize_entry("icmp_large_packet_discard", &self.icmp_large_packet_discard)?;
        }
        if !self.icmp_ping_zero_id_discard.is_unset() {
            map.serialize_entry("icmp_ping_zero_id_discard", &self.icmp_ping_zero_id_discard)?;
        }
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        if !self.l2_sec_group_tag_protection.is_unset() {
            map.serialize_entry(
                "l2_sec_group_tag_protection",
                &self.l2_sec_group_tag_protection,
            )?;
        }
        if !self.loose_source_routing_discard.is_unset() {
            map.serialize_entry(
                "loose_source_routing_discard",
                &self.loose_source_routing_discard,
            )?;
        }
        if !self.malformed_option_discard.is_unset() {
            map.serialize_entry("malformed_option_discard", &self.malformed_option_discard)?;
        }
        if !self.mismatched_overlapping_tcp_segment_discard.is_unset() {
            map.serialize_entry(
                "mismatched_overlapping_tcp_segment_discard",
                &self.mismatched_overlapping_tcp_segment_discard,
            )?;
        }
        if !self.mptcp_option_strip.is_unset() {
            map.serialize_entry("mptcp_option_strip", &self.mptcp_option_strip)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.non_ip_protocol.is_unset() {
            map.serialize_entry("non_ip_protocol", &self.non_ip_protocol)?;
        }
        if !self.record_route_discard.is_unset() {
            map.serialize_entry("record_route_discard", &self.record_route_discard)?;
        }
        if !self.reject_non_syn_tcp.is_unset() {
            map.serialize_entry("reject_non_syn_tcp", &self.reject_non_syn_tcp)?;
        }
        if !self.scan.is_unset() {
            map.serialize_entry("scan", &self.scan)?;
        }
        if !self.scan_white_list.is_unset() {
            map.serialize_entry("scan_white_list", &self.scan_white_list)?;
        }
        if !self.security_discard.is_unset() {
            map.serialize_entry("security_discard", &self.security_discard)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.spoofed_ip_discard.is_unset() {
            map.serialize_entry("spoofed_ip_discard", &self.spoofed_ip_discard)?;
        }
        if !self.stream_id_discard.is_unset() {
            map.serialize_entry("stream_id_discard", &self.stream_id_discard)?;
        }
        if !self.strict_ip_check.is_unset() {
            map.serialize_entry("strict_ip_check", &self.strict_ip_check)?;
        }
        if !self.strict_source_routing_discard.is_unset() {
            map.serialize_entry(
                "strict_source_routing_discard",
                &self.strict_source_routing_discard,
            )?;
        }
        if !self.suppress_icmp_needfrag.is_unset() {
            map.serialize_entry("suppress_icmp_needfrag", &self.suppress_icmp_needfrag)?;
        }
        if !self.suppress_icmp_timeexceeded.is_unset() {
            map.serialize_entry(
                "suppress_icmp_timeexceeded",
                &self.suppress_icmp_timeexceeded,
            )?;
        }
        if !self.tcp_fast_open_and_data_strip.is_unset() {
            map.serialize_entry(
                "tcp_fast_open_and_data_strip",
                &self.tcp_fast_open_and_data_strip,
            )?;
        }
        if !self.tcp_handshake_discard.is_unset() {
            map.serialize_entry("tcp_handshake_discard", &self.tcp_handshake_discard)?;
        }
        if !self.tcp_syn_with_data_discard.is_unset() {
            map.serialize_entry("tcp_syn_with_data_discard", &self.tcp_syn_with_data_discard)?;
        }
        if !self.tcp_synack_with_data_discard.is_unset() {
            map.serialize_entry(
                "tcp_synack_with_data_discard",
                &self.tcp_synack_with_data_discard,
            )?;
        }
        if !self.tcp_timestamp_strip.is_unset() {
            map.serialize_entry("tcp_timestamp_strip", &self.tcp_timestamp_strip)?;
        }
        if !self.timestamp_discard.is_unset() {
            map.serialize_entry("timestamp_discard", &self.timestamp_discard)?;
        }
        if !self.unknown_option_discard.is_unset() {
            map.serialize_entry("unknown_option_discard", &self.unknown_option_discard)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ZoneProtectionProfileCreateModel {
    pub fn builder() -> ZoneProtectionProfileCreateModelBuilder {
        <ZoneProtectionProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ZoneProtectionProfileCreateModelBuilder {
    asymmetric_path: Patch<String>,
    description: Patch<String>,
    device: Patch<String>,
    discard_icmp_embedded_error: Patch<bool>,
    flood: Patch<FloodProtection>,
    folder: Patch<String>,
    fragmented_traffic_discard: Patch<bool>,
    icmp_frag_discard: Patch<bool>,
    icmp_large_packet_discard: Patch<bool>,
    icmp_ping_zero_id_discard: Patch<bool>,
    ipv6: Patch<TypedMap<JsonValue>>,
    l2_sec_group_tag_protection: Patch<L2SecGroupTagProtection>,
    loose_source_routing_discard: Patch<bool>,
    malformed_option_discard: Patch<bool>,
    mismatched_overlapping_tcp_segment_discard: Patch<bool>,
    mptcp_option_strip: Patch<String>,
    name: Option<String>,
    non_ip_protocol: Patch<NonIpProtocol>,
    record_route_discard: Patch<bool>,
    reject_non_syn_tcp: Patch<String>,
    scan: Patch<Vec<ScanEntry>>,
    scan_white_list: Patch<Vec<ScanWhiteListEntry>>,
    security_discard: Patch<bool>,
    snippet: Patch<String>,
    spoofed_ip_discard: Patch<bool>,
    stream_id_discard: Patch<bool>,
    strict_ip_check: Patch<bool>,
    strict_source_routing_discard: Patch<bool>,
    suppress_icmp_needfrag: Patch<bool>,
    suppress_icmp_timeexceeded: Patch<bool>,
    tcp_fast_open_and_data_strip: Patch<bool>,
    tcp_handshake_discard: Patch<bool>,
    tcp_syn_with_data_discard: Patch<bool>,
    tcp_synack_with_data_discard: Patch<bool>,
    tcp_timestamp_strip: Patch<bool>,
    timestamp_discard: Patch<bool>,
    unknown_option_discard: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ZoneProtectionProfileCreateModelBuilder {
    pub fn asymmetric_path(mut self, value: Patch<String>) -> Self {
        self.asymmetric_path = value;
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
    pub fn discard_icmp_embedded_error(mut self, value: Patch<bool>) -> Self {
        self.discard_icmp_embedded_error = value;
        self
    }
    pub fn flood(mut self, value: Patch<FloodProtection>) -> Self {
        self.flood = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn fragmented_traffic_discard(mut self, value: Patch<bool>) -> Self {
        self.fragmented_traffic_discard = value;
        self
    }
    pub fn icmp_frag_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_frag_discard = value;
        self
    }
    pub fn icmp_large_packet_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_large_packet_discard = value;
        self
    }
    pub fn icmp_ping_zero_id_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_ping_zero_id_discard = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn l2_sec_group_tag_protection(mut self, value: Patch<L2SecGroupTagProtection>) -> Self {
        self.l2_sec_group_tag_protection = value;
        self
    }
    pub fn loose_source_routing_discard(mut self, value: Patch<bool>) -> Self {
        self.loose_source_routing_discard = value;
        self
    }
    pub fn malformed_option_discard(mut self, value: Patch<bool>) -> Self {
        self.malformed_option_discard = value;
        self
    }
    pub fn mismatched_overlapping_tcp_segment_discard(mut self, value: Patch<bool>) -> Self {
        self.mismatched_overlapping_tcp_segment_discard = value;
        self
    }
    pub fn mptcp_option_strip(mut self, value: Patch<String>) -> Self {
        self.mptcp_option_strip = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn non_ip_protocol(mut self, value: Patch<NonIpProtocol>) -> Self {
        self.non_ip_protocol = value;
        self
    }
    pub fn record_route_discard(mut self, value: Patch<bool>) -> Self {
        self.record_route_discard = value;
        self
    }
    pub fn reject_non_syn_tcp(mut self, value: Patch<String>) -> Self {
        self.reject_non_syn_tcp = value;
        self
    }
    pub fn scan(mut self, value: Patch<Vec<ScanEntry>>) -> Self {
        self.scan = value;
        self
    }
    pub fn scan_white_list(mut self, value: Patch<Vec<ScanWhiteListEntry>>) -> Self {
        self.scan_white_list = value;
        self
    }
    pub fn security_discard(mut self, value: Patch<bool>) -> Self {
        self.security_discard = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn spoofed_ip_discard(mut self, value: Patch<bool>) -> Self {
        self.spoofed_ip_discard = value;
        self
    }
    pub fn stream_id_discard(mut self, value: Patch<bool>) -> Self {
        self.stream_id_discard = value;
        self
    }
    pub fn strict_ip_check(mut self, value: Patch<bool>) -> Self {
        self.strict_ip_check = value;
        self
    }
    pub fn strict_source_routing_discard(mut self, value: Patch<bool>) -> Self {
        self.strict_source_routing_discard = value;
        self
    }
    pub fn suppress_icmp_needfrag(mut self, value: Patch<bool>) -> Self {
        self.suppress_icmp_needfrag = value;
        self
    }
    pub fn suppress_icmp_timeexceeded(mut self, value: Patch<bool>) -> Self {
        self.suppress_icmp_timeexceeded = value;
        self
    }
    pub fn tcp_fast_open_and_data_strip(mut self, value: Patch<bool>) -> Self {
        self.tcp_fast_open_and_data_strip = value;
        self
    }
    pub fn tcp_handshake_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_handshake_discard = value;
        self
    }
    pub fn tcp_syn_with_data_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_syn_with_data_discard = value;
        self
    }
    pub fn tcp_synack_with_data_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_synack_with_data_discard = value;
        self
    }
    pub fn tcp_timestamp_strip(mut self, value: Patch<bool>) -> Self {
        self.tcp_timestamp_strip = value;
        self
    }
    pub fn timestamp_discard(mut self, value: Patch<bool>) -> Self {
        self.timestamp_discard = value;
        self
    }
    pub fn unknown_option_discard(mut self, value: Patch<bool>) -> Self {
        self.unknown_option_discard = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ZoneProtectionProfileCreateModel> {
        Ok(ZoneProtectionProfileCreateModel {
            asymmetric_path: self.asymmetric_path,
            description: self.description,
            device: self.device,
            discard_icmp_embedded_error: self.discard_icmp_embedded_error,
            flood: self.flood,
            folder: self.folder,
            fragmented_traffic_discard: self.fragmented_traffic_discard,
            icmp_frag_discard: self.icmp_frag_discard,
            icmp_large_packet_discard: self.icmp_large_packet_discard,
            icmp_ping_zero_id_discard: self.icmp_ping_zero_id_discard,
            ipv6: self.ipv6,
            l2_sec_group_tag_protection: self.l2_sec_group_tag_protection,
            loose_source_routing_discard: self.loose_source_routing_discard,
            malformed_option_discard: self.malformed_option_discard,
            mismatched_overlapping_tcp_segment_discard: self
                .mismatched_overlapping_tcp_segment_discard,
            mptcp_option_strip: self.mptcp_option_strip,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            non_ip_protocol: self.non_ip_protocol,
            record_route_discard: self.record_route_discard,
            reject_non_syn_tcp: self.reject_non_syn_tcp,
            scan: self.scan,
            scan_white_list: self.scan_white_list,
            security_discard: self.security_discard,
            snippet: self.snippet,
            spoofed_ip_discard: self.spoofed_ip_discard,
            stream_id_discard: self.stream_id_discard,
            strict_ip_check: self.strict_ip_check,
            strict_source_routing_discard: self.strict_source_routing_discard,
            suppress_icmp_needfrag: self.suppress_icmp_needfrag,
            suppress_icmp_timeexceeded: self.suppress_icmp_timeexceeded,
            tcp_fast_open_and_data_strip: self.tcp_fast_open_and_data_strip,
            tcp_handshake_discard: self.tcp_handshake_discard,
            tcp_syn_with_data_discard: self.tcp_syn_with_data_discard,
            tcp_synack_with_data_discard: self.tcp_synack_with_data_discard,
            tcp_timestamp_strip: self.tcp_timestamp_strip,
            timestamp_discard: self.timestamp_discard,
            unknown_option_discard: self.unknown_option_discard,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ZoneProtectionProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZoneProtectionProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ZoneProtectionProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZoneProtectionProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.ZoneProtectionProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ZoneProtectionProfileResponseModel {
    #[serde(rename = "asymmetric_path", default)]
    pub asymmetric_path: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "discard_icmp_embedded_error", default)]
    pub discard_icmp_embedded_error: Patch<bool>,
    #[serde(rename = "flood", default)]
    pub flood: Patch<FloodProtection>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "fragmented_traffic_discard", default)]
    pub fragmented_traffic_discard: Patch<bool>,
    #[serde(rename = "icmp_frag_discard", default)]
    pub icmp_frag_discard: Patch<bool>,
    #[serde(rename = "icmp_large_packet_discard", default)]
    pub icmp_large_packet_discard: Patch<bool>,
    #[serde(rename = "icmp_ping_zero_id_discard", default)]
    pub icmp_ping_zero_id_discard: Patch<bool>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "l2_sec_group_tag_protection", default)]
    pub l2_sec_group_tag_protection: Patch<L2SecGroupTagProtection>,
    #[serde(rename = "loose_source_routing_discard", default)]
    pub loose_source_routing_discard: Patch<bool>,
    #[serde(rename = "malformed_option_discard", default)]
    pub malformed_option_discard: Patch<bool>,
    #[serde(rename = "mismatched_overlapping_tcp_segment_discard", default)]
    pub mismatched_overlapping_tcp_segment_discard: Patch<bool>,
    #[serde(rename = "mptcp_option_strip", default)]
    pub mptcp_option_strip: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "non_ip_protocol", default)]
    pub non_ip_protocol: Patch<NonIpProtocol>,
    #[serde(rename = "record_route_discard", default)]
    pub record_route_discard: Patch<bool>,
    #[serde(rename = "reject_non_syn_tcp", default)]
    pub reject_non_syn_tcp: Patch<String>,
    #[serde(rename = "scan", default)]
    pub scan: Patch<Vec<ScanEntry>>,
    #[serde(rename = "scan_white_list", default)]
    pub scan_white_list: Patch<Vec<ScanWhiteListEntry>>,
    #[serde(rename = "security_discard", default)]
    pub security_discard: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "spoofed_ip_discard", default)]
    pub spoofed_ip_discard: Patch<bool>,
    #[serde(rename = "stream_id_discard", default)]
    pub stream_id_discard: Patch<bool>,
    #[serde(rename = "strict_ip_check", default)]
    pub strict_ip_check: Patch<bool>,
    #[serde(rename = "strict_source_routing_discard", default)]
    pub strict_source_routing_discard: Patch<bool>,
    #[serde(rename = "suppress_icmp_needfrag", default)]
    pub suppress_icmp_needfrag: Patch<bool>,
    #[serde(rename = "suppress_icmp_timeexceeded", default)]
    pub suppress_icmp_timeexceeded: Patch<bool>,
    #[serde(rename = "tcp_fast_open_and_data_strip", default)]
    pub tcp_fast_open_and_data_strip: Patch<bool>,
    #[serde(rename = "tcp_handshake_discard", default)]
    pub tcp_handshake_discard: Patch<bool>,
    #[serde(rename = "tcp_syn_with_data_discard", default)]
    pub tcp_syn_with_data_discard: Patch<bool>,
    #[serde(rename = "tcp_synack_with_data_discard", default)]
    pub tcp_synack_with_data_discard: Patch<bool>,
    #[serde(rename = "tcp_timestamp_strip", default)]
    pub tcp_timestamp_strip: Patch<bool>,
    #[serde(rename = "timestamp_discard", default)]
    pub timestamp_discard: Patch<bool>,
    #[serde(rename = "unknown_option_discard", default)]
    pub unknown_option_discard: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ZoneProtectionProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "asymmetric_path",
            "description",
            "device",
            "discard_icmp_embedded_error",
            "flood",
            "folder",
            "fragmented_traffic_discard",
            "icmp_frag_discard",
            "icmp_large_packet_discard",
            "icmp_ping_zero_id_discard",
            "id",
            "ipv6",
            "l2_sec_group_tag_protection",
            "loose_source_routing_discard",
            "malformed_option_discard",
            "mismatched_overlapping_tcp_segment_discard",
            "mptcp_option_strip",
            "name",
            "non_ip_protocol",
            "record_route_discard",
            "reject_non_syn_tcp",
            "scan",
            "scan_white_list",
            "security_discard",
            "snippet",
            "spoofed_ip_discard",
            "stream_id_discard",
            "strict_ip_check",
            "strict_source_routing_discard",
            "suppress_icmp_needfrag",
            "suppress_icmp_timeexceeded",
            "tcp_fast_open_and_data_strip",
            "tcp_handshake_discard",
            "tcp_syn_with_data_discard",
            "tcp_synack_with_data_discard",
            "tcp_timestamp_strip",
            "timestamp_discard",
            "unknown_option_discard",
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
        if !self.asymmetric_path.is_unset() {
            map.serialize_entry("asymmetric_path", &self.asymmetric_path)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.discard_icmp_embedded_error.is_unset() {
            map.serialize_entry(
                "discard_icmp_embedded_error",
                &self.discard_icmp_embedded_error,
            )?;
        }
        if !self.flood.is_unset() {
            map.serialize_entry("flood", &self.flood)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.fragmented_traffic_discard.is_unset() {
            map.serialize_entry(
                "fragmented_traffic_discard",
                &self.fragmented_traffic_discard,
            )?;
        }
        if !self.icmp_frag_discard.is_unset() {
            map.serialize_entry("icmp_frag_discard", &self.icmp_frag_discard)?;
        }
        if !self.icmp_large_packet_discard.is_unset() {
            map.serialize_entry("icmp_large_packet_discard", &self.icmp_large_packet_discard)?;
        }
        if !self.icmp_ping_zero_id_discard.is_unset() {
            map.serialize_entry("icmp_ping_zero_id_discard", &self.icmp_ping_zero_id_discard)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        if !self.l2_sec_group_tag_protection.is_unset() {
            map.serialize_entry(
                "l2_sec_group_tag_protection",
                &self.l2_sec_group_tag_protection,
            )?;
        }
        if !self.loose_source_routing_discard.is_unset() {
            map.serialize_entry(
                "loose_source_routing_discard",
                &self.loose_source_routing_discard,
            )?;
        }
        if !self.malformed_option_discard.is_unset() {
            map.serialize_entry("malformed_option_discard", &self.malformed_option_discard)?;
        }
        if !self.mismatched_overlapping_tcp_segment_discard.is_unset() {
            map.serialize_entry(
                "mismatched_overlapping_tcp_segment_discard",
                &self.mismatched_overlapping_tcp_segment_discard,
            )?;
        }
        if !self.mptcp_option_strip.is_unset() {
            map.serialize_entry("mptcp_option_strip", &self.mptcp_option_strip)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.non_ip_protocol.is_unset() {
            map.serialize_entry("non_ip_protocol", &self.non_ip_protocol)?;
        }
        if !self.record_route_discard.is_unset() {
            map.serialize_entry("record_route_discard", &self.record_route_discard)?;
        }
        if !self.reject_non_syn_tcp.is_unset() {
            map.serialize_entry("reject_non_syn_tcp", &self.reject_non_syn_tcp)?;
        }
        if !self.scan.is_unset() {
            map.serialize_entry("scan", &self.scan)?;
        }
        if !self.scan_white_list.is_unset() {
            map.serialize_entry("scan_white_list", &self.scan_white_list)?;
        }
        if !self.security_discard.is_unset() {
            map.serialize_entry("security_discard", &self.security_discard)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.spoofed_ip_discard.is_unset() {
            map.serialize_entry("spoofed_ip_discard", &self.spoofed_ip_discard)?;
        }
        if !self.stream_id_discard.is_unset() {
            map.serialize_entry("stream_id_discard", &self.stream_id_discard)?;
        }
        if !self.strict_ip_check.is_unset() {
            map.serialize_entry("strict_ip_check", &self.strict_ip_check)?;
        }
        if !self.strict_source_routing_discard.is_unset() {
            map.serialize_entry(
                "strict_source_routing_discard",
                &self.strict_source_routing_discard,
            )?;
        }
        if !self.suppress_icmp_needfrag.is_unset() {
            map.serialize_entry("suppress_icmp_needfrag", &self.suppress_icmp_needfrag)?;
        }
        if !self.suppress_icmp_timeexceeded.is_unset() {
            map.serialize_entry(
                "suppress_icmp_timeexceeded",
                &self.suppress_icmp_timeexceeded,
            )?;
        }
        if !self.tcp_fast_open_and_data_strip.is_unset() {
            map.serialize_entry(
                "tcp_fast_open_and_data_strip",
                &self.tcp_fast_open_and_data_strip,
            )?;
        }
        if !self.tcp_handshake_discard.is_unset() {
            map.serialize_entry("tcp_handshake_discard", &self.tcp_handshake_discard)?;
        }
        if !self.tcp_syn_with_data_discard.is_unset() {
            map.serialize_entry("tcp_syn_with_data_discard", &self.tcp_syn_with_data_discard)?;
        }
        if !self.tcp_synack_with_data_discard.is_unset() {
            map.serialize_entry(
                "tcp_synack_with_data_discard",
                &self.tcp_synack_with_data_discard,
            )?;
        }
        if !self.tcp_timestamp_strip.is_unset() {
            map.serialize_entry("tcp_timestamp_strip", &self.tcp_timestamp_strip)?;
        }
        if !self.timestamp_discard.is_unset() {
            map.serialize_entry("timestamp_discard", &self.timestamp_discard)?;
        }
        if !self.unknown_option_discard.is_unset() {
            map.serialize_entry("unknown_option_discard", &self.unknown_option_discard)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ZoneProtectionProfileResponseModel {
    pub fn builder() -> ZoneProtectionProfileResponseModelBuilder {
        <ZoneProtectionProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ZoneProtectionProfileResponseModelBuilder {
    asymmetric_path: Patch<String>,
    description: Patch<String>,
    device: Patch<String>,
    discard_icmp_embedded_error: Patch<bool>,
    flood: Patch<FloodProtection>,
    folder: Patch<String>,
    fragmented_traffic_discard: Patch<bool>,
    icmp_frag_discard: Patch<bool>,
    icmp_large_packet_discard: Patch<bool>,
    icmp_ping_zero_id_discard: Patch<bool>,
    id: Option<String>,
    ipv6: Patch<TypedMap<JsonValue>>,
    l2_sec_group_tag_protection: Patch<L2SecGroupTagProtection>,
    loose_source_routing_discard: Patch<bool>,
    malformed_option_discard: Patch<bool>,
    mismatched_overlapping_tcp_segment_discard: Patch<bool>,
    mptcp_option_strip: Patch<String>,
    name: Option<String>,
    non_ip_protocol: Patch<NonIpProtocol>,
    record_route_discard: Patch<bool>,
    reject_non_syn_tcp: Patch<String>,
    scan: Patch<Vec<ScanEntry>>,
    scan_white_list: Patch<Vec<ScanWhiteListEntry>>,
    security_discard: Patch<bool>,
    snippet: Patch<String>,
    spoofed_ip_discard: Patch<bool>,
    stream_id_discard: Patch<bool>,
    strict_ip_check: Patch<bool>,
    strict_source_routing_discard: Patch<bool>,
    suppress_icmp_needfrag: Patch<bool>,
    suppress_icmp_timeexceeded: Patch<bool>,
    tcp_fast_open_and_data_strip: Patch<bool>,
    tcp_handshake_discard: Patch<bool>,
    tcp_syn_with_data_discard: Patch<bool>,
    tcp_synack_with_data_discard: Patch<bool>,
    tcp_timestamp_strip: Patch<bool>,
    timestamp_discard: Patch<bool>,
    unknown_option_discard: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ZoneProtectionProfileResponseModelBuilder {
    pub fn asymmetric_path(mut self, value: Patch<String>) -> Self {
        self.asymmetric_path = value;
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
    pub fn discard_icmp_embedded_error(mut self, value: Patch<bool>) -> Self {
        self.discard_icmp_embedded_error = value;
        self
    }
    pub fn flood(mut self, value: Patch<FloodProtection>) -> Self {
        self.flood = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn fragmented_traffic_discard(mut self, value: Patch<bool>) -> Self {
        self.fragmented_traffic_discard = value;
        self
    }
    pub fn icmp_frag_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_frag_discard = value;
        self
    }
    pub fn icmp_large_packet_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_large_packet_discard = value;
        self
    }
    pub fn icmp_ping_zero_id_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_ping_zero_id_discard = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn ipv6(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn l2_sec_group_tag_protection(mut self, value: Patch<L2SecGroupTagProtection>) -> Self {
        self.l2_sec_group_tag_protection = value;
        self
    }
    pub fn loose_source_routing_discard(mut self, value: Patch<bool>) -> Self {
        self.loose_source_routing_discard = value;
        self
    }
    pub fn malformed_option_discard(mut self, value: Patch<bool>) -> Self {
        self.malformed_option_discard = value;
        self
    }
    pub fn mismatched_overlapping_tcp_segment_discard(mut self, value: Patch<bool>) -> Self {
        self.mismatched_overlapping_tcp_segment_discard = value;
        self
    }
    pub fn mptcp_option_strip(mut self, value: Patch<String>) -> Self {
        self.mptcp_option_strip = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn non_ip_protocol(mut self, value: Patch<NonIpProtocol>) -> Self {
        self.non_ip_protocol = value;
        self
    }
    pub fn record_route_discard(mut self, value: Patch<bool>) -> Self {
        self.record_route_discard = value;
        self
    }
    pub fn reject_non_syn_tcp(mut self, value: Patch<String>) -> Self {
        self.reject_non_syn_tcp = value;
        self
    }
    pub fn scan(mut self, value: Patch<Vec<ScanEntry>>) -> Self {
        self.scan = value;
        self
    }
    pub fn scan_white_list(mut self, value: Patch<Vec<ScanWhiteListEntry>>) -> Self {
        self.scan_white_list = value;
        self
    }
    pub fn security_discard(mut self, value: Patch<bool>) -> Self {
        self.security_discard = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn spoofed_ip_discard(mut self, value: Patch<bool>) -> Self {
        self.spoofed_ip_discard = value;
        self
    }
    pub fn stream_id_discard(mut self, value: Patch<bool>) -> Self {
        self.stream_id_discard = value;
        self
    }
    pub fn strict_ip_check(mut self, value: Patch<bool>) -> Self {
        self.strict_ip_check = value;
        self
    }
    pub fn strict_source_routing_discard(mut self, value: Patch<bool>) -> Self {
        self.strict_source_routing_discard = value;
        self
    }
    pub fn suppress_icmp_needfrag(mut self, value: Patch<bool>) -> Self {
        self.suppress_icmp_needfrag = value;
        self
    }
    pub fn suppress_icmp_timeexceeded(mut self, value: Patch<bool>) -> Self {
        self.suppress_icmp_timeexceeded = value;
        self
    }
    pub fn tcp_fast_open_and_data_strip(mut self, value: Patch<bool>) -> Self {
        self.tcp_fast_open_and_data_strip = value;
        self
    }
    pub fn tcp_handshake_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_handshake_discard = value;
        self
    }
    pub fn tcp_syn_with_data_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_syn_with_data_discard = value;
        self
    }
    pub fn tcp_synack_with_data_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_synack_with_data_discard = value;
        self
    }
    pub fn tcp_timestamp_strip(mut self, value: Patch<bool>) -> Self {
        self.tcp_timestamp_strip = value;
        self
    }
    pub fn timestamp_discard(mut self, value: Patch<bool>) -> Self {
        self.timestamp_discard = value;
        self
    }
    pub fn unknown_option_discard(mut self, value: Patch<bool>) -> Self {
        self.unknown_option_discard = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ZoneProtectionProfileResponseModel> {
        Ok(ZoneProtectionProfileResponseModel {
            asymmetric_path: self.asymmetric_path,
            description: self.description,
            device: self.device,
            discard_icmp_embedded_error: self.discard_icmp_embedded_error,
            flood: self.flood,
            folder: self.folder,
            fragmented_traffic_discard: self.fragmented_traffic_discard,
            icmp_frag_discard: self.icmp_frag_discard,
            icmp_large_packet_discard: self.icmp_large_packet_discard,
            icmp_ping_zero_id_discard: self.icmp_ping_zero_id_discard,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv6: self.ipv6,
            l2_sec_group_tag_protection: self.l2_sec_group_tag_protection,
            loose_source_routing_discard: self.loose_source_routing_discard,
            malformed_option_discard: self.malformed_option_discard,
            mismatched_overlapping_tcp_segment_discard: self
                .mismatched_overlapping_tcp_segment_discard,
            mptcp_option_strip: self.mptcp_option_strip,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            non_ip_protocol: self.non_ip_protocol,
            record_route_discard: self.record_route_discard,
            reject_non_syn_tcp: self.reject_non_syn_tcp,
            scan: self.scan,
            scan_white_list: self.scan_white_list,
            security_discard: self.security_discard,
            snippet: self.snippet,
            spoofed_ip_discard: self.spoofed_ip_discard,
            stream_id_discard: self.stream_id_discard,
            strict_ip_check: self.strict_ip_check,
            strict_source_routing_discard: self.strict_source_routing_discard,
            suppress_icmp_needfrag: self.suppress_icmp_needfrag,
            suppress_icmp_timeexceeded: self.suppress_icmp_timeexceeded,
            tcp_fast_open_and_data_strip: self.tcp_fast_open_and_data_strip,
            tcp_handshake_discard: self.tcp_handshake_discard,
            tcp_syn_with_data_discard: self.tcp_syn_with_data_discard,
            tcp_synack_with_data_discard: self.tcp_synack_with_data_discard,
            tcp_timestamp_strip: self.tcp_timestamp_strip,
            timestamp_discard: self.timestamp_discard,
            unknown_option_discard: self.unknown_option_discard,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ZoneProtectionProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZoneProtectionProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ZoneProtectionProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZoneProtectionProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.zone_protection_profile.ZoneProtectionProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ZoneProtectionProfileUpdateModel {
    #[serde(rename = "asymmetric_path", default)]
    pub asymmetric_path: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "discard_icmp_embedded_error", default)]
    pub discard_icmp_embedded_error: Patch<bool>,
    #[serde(rename = "flood", default)]
    pub flood: Patch<FloodProtection>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "fragmented_traffic_discard", default)]
    pub fragmented_traffic_discard: Patch<bool>,
    #[serde(rename = "icmp_frag_discard", default)]
    pub icmp_frag_discard: Patch<bool>,
    #[serde(rename = "icmp_large_packet_discard", default)]
    pub icmp_large_packet_discard: Patch<bool>,
    #[serde(rename = "icmp_ping_zero_id_discard", default)]
    pub icmp_ping_zero_id_discard: Patch<bool>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "l2_sec_group_tag_protection", default)]
    pub l2_sec_group_tag_protection: Patch<L2SecGroupTagProtection>,
    #[serde(rename = "loose_source_routing_discard", default)]
    pub loose_source_routing_discard: Patch<bool>,
    #[serde(rename = "malformed_option_discard", default)]
    pub malformed_option_discard: Patch<bool>,
    #[serde(rename = "mismatched_overlapping_tcp_segment_discard", default)]
    pub mismatched_overlapping_tcp_segment_discard: Patch<bool>,
    #[serde(rename = "mptcp_option_strip", default)]
    pub mptcp_option_strip: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "non_ip_protocol", default)]
    pub non_ip_protocol: Patch<NonIpProtocol>,
    #[serde(rename = "record_route_discard", default)]
    pub record_route_discard: Patch<bool>,
    #[serde(rename = "reject_non_syn_tcp", default)]
    pub reject_non_syn_tcp: Patch<String>,
    #[serde(rename = "scan", default)]
    pub scan: Patch<Vec<ScanEntry>>,
    #[serde(rename = "scan_white_list", default)]
    pub scan_white_list: Patch<Vec<ScanWhiteListEntry>>,
    #[serde(rename = "security_discard", default)]
    pub security_discard: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "spoofed_ip_discard", default)]
    pub spoofed_ip_discard: Patch<bool>,
    #[serde(rename = "stream_id_discard", default)]
    pub stream_id_discard: Patch<bool>,
    #[serde(rename = "strict_ip_check", default)]
    pub strict_ip_check: Patch<bool>,
    #[serde(rename = "strict_source_routing_discard", default)]
    pub strict_source_routing_discard: Patch<bool>,
    #[serde(rename = "suppress_icmp_needfrag", default)]
    pub suppress_icmp_needfrag: Patch<bool>,
    #[serde(rename = "suppress_icmp_timeexceeded", default)]
    pub suppress_icmp_timeexceeded: Patch<bool>,
    #[serde(rename = "tcp_fast_open_and_data_strip", default)]
    pub tcp_fast_open_and_data_strip: Patch<bool>,
    #[serde(rename = "tcp_handshake_discard", default)]
    pub tcp_handshake_discard: Patch<bool>,
    #[serde(rename = "tcp_syn_with_data_discard", default)]
    pub tcp_syn_with_data_discard: Patch<bool>,
    #[serde(rename = "tcp_synack_with_data_discard", default)]
    pub tcp_synack_with_data_discard: Patch<bool>,
    #[serde(rename = "tcp_timestamp_strip", default)]
    pub tcp_timestamp_strip: Patch<bool>,
    #[serde(rename = "timestamp_discard", default)]
    pub timestamp_discard: Patch<bool>,
    #[serde(rename = "unknown_option_discard", default)]
    pub unknown_option_discard: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ZoneProtectionProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "asymmetric_path",
            "description",
            "device",
            "discard_icmp_embedded_error",
            "flood",
            "folder",
            "fragmented_traffic_discard",
            "icmp_frag_discard",
            "icmp_large_packet_discard",
            "icmp_ping_zero_id_discard",
            "id",
            "ipv6",
            "l2_sec_group_tag_protection",
            "loose_source_routing_discard",
            "malformed_option_discard",
            "mismatched_overlapping_tcp_segment_discard",
            "mptcp_option_strip",
            "name",
            "non_ip_protocol",
            "record_route_discard",
            "reject_non_syn_tcp",
            "scan",
            "scan_white_list",
            "security_discard",
            "snippet",
            "spoofed_ip_discard",
            "stream_id_discard",
            "strict_ip_check",
            "strict_source_routing_discard",
            "suppress_icmp_needfrag",
            "suppress_icmp_timeexceeded",
            "tcp_fast_open_and_data_strip",
            "tcp_handshake_discard",
            "tcp_syn_with_data_discard",
            "tcp_synack_with_data_discard",
            "tcp_timestamp_strip",
            "timestamp_discard",
            "unknown_option_discard",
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
        if !self.asymmetric_path.is_unset() {
            map.serialize_entry("asymmetric_path", &self.asymmetric_path)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.discard_icmp_embedded_error.is_unset() {
            map.serialize_entry(
                "discard_icmp_embedded_error",
                &self.discard_icmp_embedded_error,
            )?;
        }
        if !self.flood.is_unset() {
            map.serialize_entry("flood", &self.flood)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.fragmented_traffic_discard.is_unset() {
            map.serialize_entry(
                "fragmented_traffic_discard",
                &self.fragmented_traffic_discard,
            )?;
        }
        if !self.icmp_frag_discard.is_unset() {
            map.serialize_entry("icmp_frag_discard", &self.icmp_frag_discard)?;
        }
        if !self.icmp_large_packet_discard.is_unset() {
            map.serialize_entry("icmp_large_packet_discard", &self.icmp_large_packet_discard)?;
        }
        if !self.icmp_ping_zero_id_discard.is_unset() {
            map.serialize_entry("icmp_ping_zero_id_discard", &self.icmp_ping_zero_id_discard)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        if !self.l2_sec_group_tag_protection.is_unset() {
            map.serialize_entry(
                "l2_sec_group_tag_protection",
                &self.l2_sec_group_tag_protection,
            )?;
        }
        if !self.loose_source_routing_discard.is_unset() {
            map.serialize_entry(
                "loose_source_routing_discard",
                &self.loose_source_routing_discard,
            )?;
        }
        if !self.malformed_option_discard.is_unset() {
            map.serialize_entry("malformed_option_discard", &self.malformed_option_discard)?;
        }
        if !self.mismatched_overlapping_tcp_segment_discard.is_unset() {
            map.serialize_entry(
                "mismatched_overlapping_tcp_segment_discard",
                &self.mismatched_overlapping_tcp_segment_discard,
            )?;
        }
        if !self.mptcp_option_strip.is_unset() {
            map.serialize_entry("mptcp_option_strip", &self.mptcp_option_strip)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.non_ip_protocol.is_unset() {
            map.serialize_entry("non_ip_protocol", &self.non_ip_protocol)?;
        }
        if !self.record_route_discard.is_unset() {
            map.serialize_entry("record_route_discard", &self.record_route_discard)?;
        }
        if !self.reject_non_syn_tcp.is_unset() {
            map.serialize_entry("reject_non_syn_tcp", &self.reject_non_syn_tcp)?;
        }
        if !self.scan.is_unset() {
            map.serialize_entry("scan", &self.scan)?;
        }
        if !self.scan_white_list.is_unset() {
            map.serialize_entry("scan_white_list", &self.scan_white_list)?;
        }
        if !self.security_discard.is_unset() {
            map.serialize_entry("security_discard", &self.security_discard)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.spoofed_ip_discard.is_unset() {
            map.serialize_entry("spoofed_ip_discard", &self.spoofed_ip_discard)?;
        }
        if !self.stream_id_discard.is_unset() {
            map.serialize_entry("stream_id_discard", &self.stream_id_discard)?;
        }
        if !self.strict_ip_check.is_unset() {
            map.serialize_entry("strict_ip_check", &self.strict_ip_check)?;
        }
        if !self.strict_source_routing_discard.is_unset() {
            map.serialize_entry(
                "strict_source_routing_discard",
                &self.strict_source_routing_discard,
            )?;
        }
        if !self.suppress_icmp_needfrag.is_unset() {
            map.serialize_entry("suppress_icmp_needfrag", &self.suppress_icmp_needfrag)?;
        }
        if !self.suppress_icmp_timeexceeded.is_unset() {
            map.serialize_entry(
                "suppress_icmp_timeexceeded",
                &self.suppress_icmp_timeexceeded,
            )?;
        }
        if !self.tcp_fast_open_and_data_strip.is_unset() {
            map.serialize_entry(
                "tcp_fast_open_and_data_strip",
                &self.tcp_fast_open_and_data_strip,
            )?;
        }
        if !self.tcp_handshake_discard.is_unset() {
            map.serialize_entry("tcp_handshake_discard", &self.tcp_handshake_discard)?;
        }
        if !self.tcp_syn_with_data_discard.is_unset() {
            map.serialize_entry("tcp_syn_with_data_discard", &self.tcp_syn_with_data_discard)?;
        }
        if !self.tcp_synack_with_data_discard.is_unset() {
            map.serialize_entry(
                "tcp_synack_with_data_discard",
                &self.tcp_synack_with_data_discard,
            )?;
        }
        if !self.tcp_timestamp_strip.is_unset() {
            map.serialize_entry("tcp_timestamp_strip", &self.tcp_timestamp_strip)?;
        }
        if !self.timestamp_discard.is_unset() {
            map.serialize_entry("timestamp_discard", &self.timestamp_discard)?;
        }
        if !self.unknown_option_discard.is_unset() {
            map.serialize_entry("unknown_option_discard", &self.unknown_option_discard)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ZoneProtectionProfileUpdateModel {
    pub fn builder() -> ZoneProtectionProfileUpdateModelBuilder {
        <ZoneProtectionProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ZoneProtectionProfileUpdateModelBuilder {
    asymmetric_path: Patch<String>,
    description: Patch<String>,
    device: Patch<String>,
    discard_icmp_embedded_error: Patch<bool>,
    flood: Patch<FloodProtection>,
    folder: Patch<String>,
    fragmented_traffic_discard: Patch<bool>,
    icmp_frag_discard: Patch<bool>,
    icmp_large_packet_discard: Patch<bool>,
    icmp_ping_zero_id_discard: Patch<bool>,
    id: Option<String>,
    ipv6: Patch<TypedMap<JsonValue>>,
    l2_sec_group_tag_protection: Patch<L2SecGroupTagProtection>,
    loose_source_routing_discard: Patch<bool>,
    malformed_option_discard: Patch<bool>,
    mismatched_overlapping_tcp_segment_discard: Patch<bool>,
    mptcp_option_strip: Patch<String>,
    name: Option<String>,
    non_ip_protocol: Patch<NonIpProtocol>,
    record_route_discard: Patch<bool>,
    reject_non_syn_tcp: Patch<String>,
    scan: Patch<Vec<ScanEntry>>,
    scan_white_list: Patch<Vec<ScanWhiteListEntry>>,
    security_discard: Patch<bool>,
    snippet: Patch<String>,
    spoofed_ip_discard: Patch<bool>,
    stream_id_discard: Patch<bool>,
    strict_ip_check: Patch<bool>,
    strict_source_routing_discard: Patch<bool>,
    suppress_icmp_needfrag: Patch<bool>,
    suppress_icmp_timeexceeded: Patch<bool>,
    tcp_fast_open_and_data_strip: Patch<bool>,
    tcp_handshake_discard: Patch<bool>,
    tcp_syn_with_data_discard: Patch<bool>,
    tcp_synack_with_data_discard: Patch<bool>,
    tcp_timestamp_strip: Patch<bool>,
    timestamp_discard: Patch<bool>,
    unknown_option_discard: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ZoneProtectionProfileUpdateModelBuilder {
    pub fn asymmetric_path(mut self, value: Patch<String>) -> Self {
        self.asymmetric_path = value;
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
    pub fn discard_icmp_embedded_error(mut self, value: Patch<bool>) -> Self {
        self.discard_icmp_embedded_error = value;
        self
    }
    pub fn flood(mut self, value: Patch<FloodProtection>) -> Self {
        self.flood = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn fragmented_traffic_discard(mut self, value: Patch<bool>) -> Self {
        self.fragmented_traffic_discard = value;
        self
    }
    pub fn icmp_frag_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_frag_discard = value;
        self
    }
    pub fn icmp_large_packet_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_large_packet_discard = value;
        self
    }
    pub fn icmp_ping_zero_id_discard(mut self, value: Patch<bool>) -> Self {
        self.icmp_ping_zero_id_discard = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn ipv6(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn l2_sec_group_tag_protection(mut self, value: Patch<L2SecGroupTagProtection>) -> Self {
        self.l2_sec_group_tag_protection = value;
        self
    }
    pub fn loose_source_routing_discard(mut self, value: Patch<bool>) -> Self {
        self.loose_source_routing_discard = value;
        self
    }
    pub fn malformed_option_discard(mut self, value: Patch<bool>) -> Self {
        self.malformed_option_discard = value;
        self
    }
    pub fn mismatched_overlapping_tcp_segment_discard(mut self, value: Patch<bool>) -> Self {
        self.mismatched_overlapping_tcp_segment_discard = value;
        self
    }
    pub fn mptcp_option_strip(mut self, value: Patch<String>) -> Self {
        self.mptcp_option_strip = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn non_ip_protocol(mut self, value: Patch<NonIpProtocol>) -> Self {
        self.non_ip_protocol = value;
        self
    }
    pub fn record_route_discard(mut self, value: Patch<bool>) -> Self {
        self.record_route_discard = value;
        self
    }
    pub fn reject_non_syn_tcp(mut self, value: Patch<String>) -> Self {
        self.reject_non_syn_tcp = value;
        self
    }
    pub fn scan(mut self, value: Patch<Vec<ScanEntry>>) -> Self {
        self.scan = value;
        self
    }
    pub fn scan_white_list(mut self, value: Patch<Vec<ScanWhiteListEntry>>) -> Self {
        self.scan_white_list = value;
        self
    }
    pub fn security_discard(mut self, value: Patch<bool>) -> Self {
        self.security_discard = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn spoofed_ip_discard(mut self, value: Patch<bool>) -> Self {
        self.spoofed_ip_discard = value;
        self
    }
    pub fn stream_id_discard(mut self, value: Patch<bool>) -> Self {
        self.stream_id_discard = value;
        self
    }
    pub fn strict_ip_check(mut self, value: Patch<bool>) -> Self {
        self.strict_ip_check = value;
        self
    }
    pub fn strict_source_routing_discard(mut self, value: Patch<bool>) -> Self {
        self.strict_source_routing_discard = value;
        self
    }
    pub fn suppress_icmp_needfrag(mut self, value: Patch<bool>) -> Self {
        self.suppress_icmp_needfrag = value;
        self
    }
    pub fn suppress_icmp_timeexceeded(mut self, value: Patch<bool>) -> Self {
        self.suppress_icmp_timeexceeded = value;
        self
    }
    pub fn tcp_fast_open_and_data_strip(mut self, value: Patch<bool>) -> Self {
        self.tcp_fast_open_and_data_strip = value;
        self
    }
    pub fn tcp_handshake_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_handshake_discard = value;
        self
    }
    pub fn tcp_syn_with_data_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_syn_with_data_discard = value;
        self
    }
    pub fn tcp_synack_with_data_discard(mut self, value: Patch<bool>) -> Self {
        self.tcp_synack_with_data_discard = value;
        self
    }
    pub fn tcp_timestamp_strip(mut self, value: Patch<bool>) -> Self {
        self.tcp_timestamp_strip = value;
        self
    }
    pub fn timestamp_discard(mut self, value: Patch<bool>) -> Self {
        self.timestamp_discard = value;
        self
    }
    pub fn unknown_option_discard(mut self, value: Patch<bool>) -> Self {
        self.unknown_option_discard = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ZoneProtectionProfileUpdateModel> {
        Ok(ZoneProtectionProfileUpdateModel {
            asymmetric_path: self.asymmetric_path,
            description: self.description,
            device: self.device,
            discard_icmp_embedded_error: self.discard_icmp_embedded_error,
            flood: self.flood,
            folder: self.folder,
            fragmented_traffic_discard: self.fragmented_traffic_discard,
            icmp_frag_discard: self.icmp_frag_discard,
            icmp_large_packet_discard: self.icmp_large_packet_discard,
            icmp_ping_zero_id_discard: self.icmp_ping_zero_id_discard,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv6: self.ipv6,
            l2_sec_group_tag_protection: self.l2_sec_group_tag_protection,
            loose_source_routing_discard: self.loose_source_routing_discard,
            malformed_option_discard: self.malformed_option_discard,
            mismatched_overlapping_tcp_segment_discard: self
                .mismatched_overlapping_tcp_segment_discard,
            mptcp_option_strip: self.mptcp_option_strip,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            non_ip_protocol: self.non_ip_protocol,
            record_route_discard: self.record_route_discard,
            reject_non_syn_tcp: self.reject_non_syn_tcp,
            scan: self.scan,
            scan_white_list: self.scan_white_list,
            security_discard: self.security_discard,
            snippet: self.snippet,
            spoofed_ip_discard: self.spoofed_ip_discard,
            stream_id_discard: self.stream_id_discard,
            strict_ip_check: self.strict_ip_check,
            strict_source_routing_discard: self.strict_source_routing_discard,
            suppress_icmp_needfrag: self.suppress_icmp_needfrag,
            suppress_icmp_timeexceeded: self.suppress_icmp_timeexceeded,
            tcp_fast_open_and_data_strip: self.tcp_fast_open_and_data_strip,
            tcp_handshake_discard: self.tcp_handshake_discard,
            tcp_syn_with_data_discard: self.tcp_syn_with_data_discard,
            tcp_synack_with_data_discard: self.tcp_synack_with_data_discard,
            tcp_timestamp_strip: self.tcp_timestamp_strip,
            timestamp_discard: self.timestamp_discard,
            unknown_option_discard: self.unknown_option_discard,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ZoneProtectionProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZoneProtectionProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ZoneProtectionProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZoneProtectionProfileUpdateModel([REDACTED])")
    }
}
