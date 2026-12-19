//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.bgp_address_family_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamily`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamily {
    #[serde(rename = "add_path", default)]
    pub add_path: Patch<BgpAddressFamilyAddPath>,
    #[serde(rename = "allowas_in", default)]
    pub allowas_in: Patch<BgpAddressFamilyAllowasIn>,
    #[serde(rename = "as_override", default)]
    pub as_override: Patch<bool>,
    #[serde(rename = "default_originate", default)]
    pub default_originate: Patch<bool>,
    #[serde(rename = "default_originate_map", default)]
    pub default_originate_map: Patch<String>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "maximum_prefix", default)]
    pub maximum_prefix: Patch<BgpAddressFamilyMaximumPrefix>,
    #[serde(rename = "next_hop", default)]
    pub next_hop: Patch<BgpAddressFamilyNextHop>,
    #[serde(rename = "orf", default)]
    pub orf: Patch<BgpAddressFamilyOrf>,
    #[serde(rename = "remove_private_AS", default)]
    pub remove_private_as: Patch<BgpAddressFamilyRemovePrivateAS>,
    #[serde(rename = "route_reflector_client", default)]
    pub route_reflector_client: Patch<bool>,
    #[serde(rename = "send_community", default)]
    pub send_community: Patch<BgpAddressFamilySendCommunity>,
    #[serde(rename = "soft_reconfig_with_stored_info", default)]
    pub soft_reconfig_with_stored_info: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamily {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "add_path",
            "allowas_in",
            "as_override",
            "default_originate",
            "default_originate_map",
            "enable",
            "maximum_prefix",
            "next_hop",
            "orf",
            "remove_private_AS",
            "route_reflector_client",
            "send_community",
            "soft_reconfig_with_stored_info",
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
        if !self.add_path.is_unset() {
            map.serialize_entry("add_path", &self.add_path)?;
        }
        if !self.allowas_in.is_unset() {
            map.serialize_entry("allowas_in", &self.allowas_in)?;
        }
        if !self.as_override.is_unset() {
            map.serialize_entry("as_override", &self.as_override)?;
        }
        if !self.default_originate.is_unset() {
            map.serialize_entry("default_originate", &self.default_originate)?;
        }
        if !self.default_originate_map.is_unset() {
            map.serialize_entry("default_originate_map", &self.default_originate_map)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.maximum_prefix.is_unset() {
            map.serialize_entry("maximum_prefix", &self.maximum_prefix)?;
        }
        if !self.next_hop.is_unset() {
            map.serialize_entry("next_hop", &self.next_hop)?;
        }
        if !self.orf.is_unset() {
            map.serialize_entry("orf", &self.orf)?;
        }
        if !self.remove_private_as.is_unset() {
            map.serialize_entry("remove_private_AS", &self.remove_private_as)?;
        }
        if !self.route_reflector_client.is_unset() {
            map.serialize_entry("route_reflector_client", &self.route_reflector_client)?;
        }
        if !self.send_community.is_unset() {
            map.serialize_entry("send_community", &self.send_community)?;
        }
        if !self.soft_reconfig_with_stored_info.is_unset() {
            map.serialize_entry(
                "soft_reconfig_with_stored_info",
                &self.soft_reconfig_with_stored_info,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamily {
    pub fn builder() -> BgpAddressFamilyBuilder {
        <BgpAddressFamilyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyBuilder {
    add_path: Patch<BgpAddressFamilyAddPath>,
    allowas_in: Patch<BgpAddressFamilyAllowasIn>,
    as_override: Patch<bool>,
    default_originate: Patch<bool>,
    default_originate_map: Patch<String>,
    enable: Patch<bool>,
    maximum_prefix: Patch<BgpAddressFamilyMaximumPrefix>,
    next_hop: Patch<BgpAddressFamilyNextHop>,
    orf: Patch<BgpAddressFamilyOrf>,
    remove_private_as: Patch<BgpAddressFamilyRemovePrivateAS>,
    route_reflector_client: Patch<bool>,
    send_community: Patch<BgpAddressFamilySendCommunity>,
    soft_reconfig_with_stored_info: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyBuilder {
    pub fn add_path(mut self, value: Patch<BgpAddressFamilyAddPath>) -> Self {
        self.add_path = value;
        self
    }
    pub fn allowas_in(mut self, value: Patch<BgpAddressFamilyAllowasIn>) -> Self {
        self.allowas_in = value;
        self
    }
    pub fn as_override(mut self, value: Patch<bool>) -> Self {
        self.as_override = value;
        self
    }
    pub fn default_originate(mut self, value: Patch<bool>) -> Self {
        self.default_originate = value;
        self
    }
    pub fn default_originate_map(mut self, value: Patch<String>) -> Self {
        self.default_originate_map = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn maximum_prefix(mut self, value: Patch<BgpAddressFamilyMaximumPrefix>) -> Self {
        self.maximum_prefix = value;
        self
    }
    pub fn next_hop(mut self, value: Patch<BgpAddressFamilyNextHop>) -> Self {
        self.next_hop = value;
        self
    }
    pub fn orf(mut self, value: Patch<BgpAddressFamilyOrf>) -> Self {
        self.orf = value;
        self
    }
    pub fn remove_private_as(mut self, value: Patch<BgpAddressFamilyRemovePrivateAS>) -> Self {
        self.remove_private_as = value;
        self
    }
    pub fn route_reflector_client(mut self, value: Patch<bool>) -> Self {
        self.route_reflector_client = value;
        self
    }
    pub fn send_community(mut self, value: Patch<BgpAddressFamilySendCommunity>) -> Self {
        self.send_community = value;
        self
    }
    pub fn soft_reconfig_with_stored_info(mut self, value: Patch<bool>) -> Self {
        self.soft_reconfig_with_stored_info = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamily> {
        Ok(BgpAddressFamily {
            add_path: self.add_path,
            allowas_in: self.allowas_in,
            as_override: self.as_override,
            default_originate: self.default_originate,
            default_originate_map: self.default_originate_map,
            enable: self.enable,
            maximum_prefix: self.maximum_prefix,
            next_hop: self.next_hop,
            orf: self.orf,
            remove_private_as: self.remove_private_as,
            route_reflector_client: self.route_reflector_client,
            send_community: self.send_community,
            soft_reconfig_with_stored_info: self.soft_reconfig_with_stored_info,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamily([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyAddPath`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyAddPath {
    #[serde(rename = "tx_all_paths", default)]
    pub tx_all_paths: Patch<bool>,
    #[serde(rename = "tx_bestpath_per_AS", default)]
    pub tx_bestpath_per_as: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyAddPath {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["tx_all_paths", "tx_bestpath_per_AS"];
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
        if !self.tx_all_paths.is_unset() {
            map.serialize_entry("tx_all_paths", &self.tx_all_paths)?;
        }
        if !self.tx_bestpath_per_as.is_unset() {
            map.serialize_entry("tx_bestpath_per_AS", &self.tx_bestpath_per_as)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyAddPath {
    pub fn builder() -> BgpAddressFamilyAddPathBuilder {
        <BgpAddressFamilyAddPathBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyAddPathBuilder {
    tx_all_paths: Patch<bool>,
    tx_bestpath_per_as: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyAddPathBuilder {
    pub fn tx_all_paths(mut self, value: Patch<bool>) -> Self {
        self.tx_all_paths = value;
        self
    }
    pub fn tx_bestpath_per_as(mut self, value: Patch<bool>) -> Self {
        self.tx_bestpath_per_as = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamilyAddPath> {
        Ok(BgpAddressFamilyAddPath {
            tx_all_paths: self.tx_all_paths,
            tx_bestpath_per_as: self.tx_bestpath_per_as,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyAddPathBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyAddPathBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyAddPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyAddPath([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyAllowasIn`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyAllowasIn {
    #[serde(rename = "occurrence", default)]
    pub occurrence: Patch<i64>,
    #[serde(rename = "origin", default)]
    pub origin: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyAllowasIn {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["occurrence", "origin"];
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
        if !self.occurrence.is_unset() {
            map.serialize_entry("occurrence", &self.occurrence)?;
        }
        if !self.origin.is_unset() {
            map.serialize_entry("origin", &self.origin)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyAllowasIn {
    pub fn builder() -> BgpAddressFamilyAllowasInBuilder {
        <BgpAddressFamilyAllowasInBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyAllowasInBuilder {
    occurrence: Patch<i64>,
    origin: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyAllowasInBuilder {
    pub fn occurrence(mut self, value: Patch<i64>) -> Self {
        self.occurrence = value;
        self
    }
    pub fn origin(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.origin = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamilyAllowasIn> {
        Ok(BgpAddressFamilyAllowasIn {
            occurrence: self.occurrence,
            origin: self.origin,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyAllowasInBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyAllowasInBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyAllowasIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyAllowasIn([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyMaximumPrefix`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyMaximumPrefix {
    #[serde(rename = "action", default)]
    pub action: Patch<BgpAddressFamilyMaximumPrefixAction>,
    #[serde(rename = "num_prefixes", default)]
    pub num_prefixes: Patch<i64>,
    #[serde(rename = "threshold", default)]
    pub threshold: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyMaximumPrefix {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "num_prefixes", "threshold"];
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
        if !self.num_prefixes.is_unset() {
            map.serialize_entry("num_prefixes", &self.num_prefixes)?;
        }
        if !self.threshold.is_unset() {
            map.serialize_entry("threshold", &self.threshold)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyMaximumPrefix {
    pub fn builder() -> BgpAddressFamilyMaximumPrefixBuilder {
        <BgpAddressFamilyMaximumPrefixBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyMaximumPrefixBuilder {
    action: Patch<BgpAddressFamilyMaximumPrefixAction>,
    num_prefixes: Patch<i64>,
    threshold: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyMaximumPrefixBuilder {
    pub fn action(mut self, value: Patch<BgpAddressFamilyMaximumPrefixAction>) -> Self {
        self.action = value;
        self
    }
    pub fn num_prefixes(mut self, value: Patch<i64>) -> Self {
        self.num_prefixes = value;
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
    pub fn build(self) -> crate::Result<BgpAddressFamilyMaximumPrefix> {
        Ok(BgpAddressFamilyMaximumPrefix {
            action: self.action,
            num_prefixes: self.num_prefixes,
            threshold: self.threshold,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyMaximumPrefixBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyMaximumPrefixBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyMaximumPrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyMaximumPrefix([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyMaximumPrefixAction`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyMaximumPrefixAction {
    #[serde(rename = "restart", default)]
    pub restart: Patch<BgpAddressFamilyMaximumPrefixRestart>,
    #[serde(rename = "warning_only", default)]
    pub warning_only: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyMaximumPrefixAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["restart", "warning_only"];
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
        if !self.restart.is_unset() {
            map.serialize_entry("restart", &self.restart)?;
        }
        if !self.warning_only.is_unset() {
            map.serialize_entry("warning_only", &self.warning_only)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyMaximumPrefixAction {
    pub fn builder() -> BgpAddressFamilyMaximumPrefixActionBuilder {
        <BgpAddressFamilyMaximumPrefixActionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyMaximumPrefixActionBuilder {
    restart: Patch<BgpAddressFamilyMaximumPrefixRestart>,
    warning_only: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyMaximumPrefixActionBuilder {
    pub fn restart(mut self, value: Patch<BgpAddressFamilyMaximumPrefixRestart>) -> Self {
        self.restart = value;
        self
    }
    pub fn warning_only(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.warning_only = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamilyMaximumPrefixAction> {
        Ok(BgpAddressFamilyMaximumPrefixAction {
            restart: self.restart,
            warning_only: self.warning_only,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyMaximumPrefixActionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyMaximumPrefixActionBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyMaximumPrefixAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyMaximumPrefixAction([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyMaximumPrefixRestart`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyMaximumPrefixRestart {
    #[serde(rename = "interval", default)]
    pub interval: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyMaximumPrefixRestart {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["interval"];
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
        if !self.interval.is_unset() {
            map.serialize_entry("interval", &self.interval)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyMaximumPrefixRestart {
    pub fn builder() -> BgpAddressFamilyMaximumPrefixRestartBuilder {
        <BgpAddressFamilyMaximumPrefixRestartBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyMaximumPrefixRestartBuilder {
    interval: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyMaximumPrefixRestartBuilder {
    pub fn interval(mut self, value: Patch<i64>) -> Self {
        self.interval = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamilyMaximumPrefixRestart> {
        Ok(BgpAddressFamilyMaximumPrefixRestart {
            interval: self.interval,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyMaximumPrefixRestartBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyMaximumPrefixRestartBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyMaximumPrefixRestart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyMaximumPrefixRestart([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyNextHop`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyNextHop {
    #[serde(rename = "self", default)]
    pub self_: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "self_force", default)]
    pub self_force: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyNextHop {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["self", "self_force"];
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
        if !self.self_.is_unset() {
            map.serialize_entry("self", &self.self_)?;
        }
        if !self.self_force.is_unset() {
            map.serialize_entry("self_force", &self.self_force)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyNextHop {
    pub fn builder() -> BgpAddressFamilyNextHopBuilder {
        <BgpAddressFamilyNextHopBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyNextHopBuilder {
    self_: Patch<TypedMap<JsonValue>>,
    self_force: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyNextHopBuilder {
    pub fn self_(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.self_ = value;
        self
    }
    pub fn self_force(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.self_force = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamilyNextHop> {
        Ok(BgpAddressFamilyNextHop {
            self_: self.self_,
            self_force: self.self_force,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyNextHopBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyNextHopBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyNextHop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyNextHop([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyOrf`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyOrf {
    #[serde(rename = "orf_prefix_list", default)]
    pub orf_prefix_list: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyOrf {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["orf_prefix_list"];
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
        if !self.orf_prefix_list.is_unset() {
            map.serialize_entry("orf_prefix_list", &self.orf_prefix_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyOrf {
    pub fn builder() -> BgpAddressFamilyOrfBuilder {
        <BgpAddressFamilyOrfBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyOrfBuilder {
    orf_prefix_list: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyOrfBuilder {
    pub fn orf_prefix_list(mut self, value: Patch<String>) -> Self {
        self.orf_prefix_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamilyOrf> {
        Ok(BgpAddressFamilyOrf {
            orf_prefix_list: self.orf_prefix_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyOrfBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyOrfBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyOrf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyOrf([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyProfileBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "ipv4", "name", "snippet"];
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
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyProfileBaseModel {
    pub fn builder() -> BgpAddressFamilyProfileBaseModelBuilder {
        <BgpAddressFamilyProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyProfileBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    ipv4: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyProfileBaseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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
    pub fn build(self) -> crate::Result<BgpAddressFamilyProfileBaseModel> {
        Ok(BgpAddressFamilyProfileBaseModel {
            device: self.device,
            folder: self.folder,
            ipv4: self.ipv4,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyProfileCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "ipv4", "name", "snippet"];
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
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyProfileCreateModel {
    pub fn builder() -> BgpAddressFamilyProfileCreateModelBuilder {
        <BgpAddressFamilyProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyProfileCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    ipv4: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyProfileCreateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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
    pub fn build(self) -> crate::Result<BgpAddressFamilyProfileCreateModel> {
        Ok(BgpAddressFamilyProfileCreateModel {
            device: self.device,
            folder: self.folder,
            ipv4: self.ipv4,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyProfileIpv4UnicastMulticast`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyProfileIpv4UnicastMulticast {
    #[serde(rename = "multicast", default)]
    pub multicast: Patch<BgpAddressFamily>,
    #[serde(rename = "unicast", default)]
    pub unicast: Patch<BgpAddressFamily>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyProfileIpv4UnicastMulticast {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["multicast", "unicast"];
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
        if !self.multicast.is_unset() {
            map.serialize_entry("multicast", &self.multicast)?;
        }
        if !self.unicast.is_unset() {
            map.serialize_entry("unicast", &self.unicast)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyProfileIpv4UnicastMulticast {
    pub fn builder() -> BgpAddressFamilyProfileIpv4UnicastMulticastBuilder {
        <BgpAddressFamilyProfileIpv4UnicastMulticastBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyProfileIpv4UnicastMulticastBuilder {
    multicast: Patch<BgpAddressFamily>,
    unicast: Patch<BgpAddressFamily>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyProfileIpv4UnicastMulticastBuilder {
    pub fn multicast(mut self, value: Patch<BgpAddressFamily>) -> Self {
        self.multicast = value;
        self
    }
    pub fn unicast(mut self, value: Patch<BgpAddressFamily>) -> Self {
        self.unicast = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamilyProfileIpv4UnicastMulticast> {
        Ok(BgpAddressFamilyProfileIpv4UnicastMulticast {
            multicast: self.multicast,
            unicast: self.unicast,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyProfileIpv4UnicastMulticastBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileIpv4UnicastMulticastBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyProfileIpv4UnicastMulticast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileIpv4UnicastMulticast([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyProfileResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "id", "ipv4", "name", "snippet"];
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
        map.serialize_entry("id", &self.id)?;
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyProfileResponseModel {
    pub fn builder() -> BgpAddressFamilyProfileResponseModelBuilder {
        <BgpAddressFamilyProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyProfileResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    ipv4: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyProfileResponseModelBuilder {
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
    pub fn ipv4(mut self, value: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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
    pub fn build(self) -> crate::Result<BgpAddressFamilyProfileResponseModel> {
        Ok(BgpAddressFamilyProfileResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv4: self.ipv4,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyProfileUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "id", "ipv4", "name", "snippet"];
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
        map.serialize_entry("id", &self.id)?;
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyProfileUpdateModel {
    pub fn builder() -> BgpAddressFamilyProfileUpdateModelBuilder {
        <BgpAddressFamilyProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyProfileUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    ipv4: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyProfileUpdateModelBuilder {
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
    pub fn ipv4(mut self, value: Patch<BgpAddressFamilyProfileIpv4UnicastMulticast>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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
    pub fn build(self) -> crate::Result<BgpAddressFamilyProfileUpdateModel> {
        Ok(BgpAddressFamilyProfileUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv4: self.ipv4,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilyRemovePrivateAS`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilyRemovePrivateAS {
    #[serde(rename = "all", default)]
    pub all: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "replace_AS", default)]
    pub replace_as: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilyRemovePrivateAS {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["all", "replace_AS"];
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
        if !self.all.is_unset() {
            map.serialize_entry("all", &self.all)?;
        }
        if !self.replace_as.is_unset() {
            map.serialize_entry("replace_AS", &self.replace_as)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilyRemovePrivateAS {
    pub fn builder() -> BgpAddressFamilyRemovePrivateASBuilder {
        <BgpAddressFamilyRemovePrivateASBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilyRemovePrivateASBuilder {
    all: Patch<TypedMap<JsonValue>>,
    replace_as: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilyRemovePrivateASBuilder {
    pub fn all(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.all = value;
        self
    }
    pub fn replace_as(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.replace_as = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamilyRemovePrivateAS> {
        Ok(BgpAddressFamilyRemovePrivateAS {
            all: self.all,
            replace_as: self.replace_as,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilyRemovePrivateASBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyRemovePrivateASBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilyRemovePrivateAS {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilyRemovePrivateAS([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_address_family_profile.BgpAddressFamilySendCommunity`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAddressFamilySendCommunity {
    #[serde(rename = "all", default)]
    pub all: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "both", default)]
    pub both: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "extended", default)]
    pub extended: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "large", default)]
    pub large: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "standard", default)]
    pub standard: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAddressFamilySendCommunity {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["all", "both", "extended", "large", "standard"];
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
        if !self.all.is_unset() {
            map.serialize_entry("all", &self.all)?;
        }
        if !self.both.is_unset() {
            map.serialize_entry("both", &self.both)?;
        }
        if !self.extended.is_unset() {
            map.serialize_entry("extended", &self.extended)?;
        }
        if !self.large.is_unset() {
            map.serialize_entry("large", &self.large)?;
        }
        if !self.standard.is_unset() {
            map.serialize_entry("standard", &self.standard)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAddressFamilySendCommunity {
    pub fn builder() -> BgpAddressFamilySendCommunityBuilder {
        <BgpAddressFamilySendCommunityBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAddressFamilySendCommunityBuilder {
    all: Patch<TypedMap<JsonValue>>,
    both: Patch<TypedMap<JsonValue>>,
    extended: Patch<TypedMap<JsonValue>>,
    large: Patch<TypedMap<JsonValue>>,
    standard: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpAddressFamilySendCommunityBuilder {
    pub fn all(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.all = value;
        self
    }
    pub fn both(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.both = value;
        self
    }
    pub fn extended(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extended = value;
        self
    }
    pub fn large(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.large = value;
        self
    }
    pub fn standard(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.standard = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAddressFamilySendCommunity> {
        Ok(BgpAddressFamilySendCommunity {
            all: self.all,
            both: self.both,
            extended: self.extended,
            large: self.large,
            standard: self.standard,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAddressFamilySendCommunityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilySendCommunityBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAddressFamilySendCommunity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAddressFamilySendCommunity([REDACTED])")
    }
}
