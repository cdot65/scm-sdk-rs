//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.deployment.bgp_routing`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bgp_routing.BackboneRoutingEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BackboneRoutingEnum {
    NoAsymmetricRouting,
    AsymmetricRoutingOnly,
    AsymmetricRoutingWithLoadShare,
    Unknown(String),
}
impl BackboneRoutingEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::NoAsymmetricRouting => "no-asymmetric-routing",
            Self::AsymmetricRoutingOnly => "asymmetric-routing-only",
            Self::AsymmetricRoutingWithLoadShare => "asymmetric-routing-with-load-share",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for BackboneRoutingEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for BackboneRoutingEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "no-asymmetric-routing" => Self::NoAsymmetricRouting,
            "asymmetric-routing-only" => Self::AsymmetricRoutingOnly,
            "asymmetric-routing-with-load-share" => Self::AsymmetricRoutingWithLoadShare,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for BackboneRoutingEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BackboneRoutingEnum([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bgp_routing.BGPRoutingBaseModel.routing_preference`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum BGPRoutingBaseModelRoutingPreference {
    DefaultRoutingModel(DefaultRoutingModel),
    HotPotatoRoutingModel(HotPotatoRoutingModel),
    Unknown(JsonValue),
}
impl fmt::Debug for BGPRoutingBaseModelRoutingPreference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BGPRoutingBaseModelRoutingPreference([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bgp_routing.BGPRoutingBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BGPRoutingBaseModel {
    #[serde(rename = "accept_route_over_SC", default)]
    pub accept_route_over_sc: Patch<bool>,
    #[serde(rename = "add_host_route_to_ike_peer", default)]
    pub add_host_route_to_ike_peer: Patch<bool>,
    #[serde(rename = "backbone_routing", default)]
    pub backbone_routing: Patch<BackboneRoutingEnum>,
    #[serde(rename = "outbound_routes_for_services", default)]
    pub outbound_routes_for_services: Patch<Vec<String>>,
    #[serde(rename = "routing_preference", default)]
    pub routing_preference: Patch<BGPRoutingBaseModelRoutingPreference>,
    #[serde(rename = "withdraw_static_route", default)]
    pub withdraw_static_route: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BGPRoutingBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "accept_route_over_SC",
            "add_host_route_to_ike_peer",
            "backbone_routing",
            "outbound_routes_for_services",
            "routing_preference",
            "withdraw_static_route",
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
        if !self.accept_route_over_sc.is_unset() {
            map.serialize_entry("accept_route_over_SC", &self.accept_route_over_sc)?;
        }
        if !self.add_host_route_to_ike_peer.is_unset() {
            map.serialize_entry(
                "add_host_route_to_ike_peer",
                &self.add_host_route_to_ike_peer,
            )?;
        }
        if !self.backbone_routing.is_unset() {
            map.serialize_entry("backbone_routing", &self.backbone_routing)?;
        }
        if !self.outbound_routes_for_services.is_unset() {
            map.serialize_entry(
                "outbound_routes_for_services",
                &self.outbound_routes_for_services,
            )?;
        }
        if !self.routing_preference.is_unset() {
            map.serialize_entry("routing_preference", &self.routing_preference)?;
        }
        if !self.withdraw_static_route.is_unset() {
            map.serialize_entry("withdraw_static_route", &self.withdraw_static_route)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BGPRoutingBaseModel {
    pub fn builder() -> BGPRoutingBaseModelBuilder {
        <BGPRoutingBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BGPRoutingBaseModelBuilder {
    accept_route_over_sc: Patch<bool>,
    add_host_route_to_ike_peer: Patch<bool>,
    backbone_routing: Patch<BackboneRoutingEnum>,
    outbound_routes_for_services: Patch<Vec<String>>,
    routing_preference: Patch<BGPRoutingBaseModelRoutingPreference>,
    withdraw_static_route: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BGPRoutingBaseModelBuilder {
    pub fn accept_route_over_sc(mut self, value: Patch<bool>) -> Self {
        self.accept_route_over_sc = value;
        self
    }
    pub fn add_host_route_to_ike_peer(mut self, value: Patch<bool>) -> Self {
        self.add_host_route_to_ike_peer = value;
        self
    }
    pub fn backbone_routing(mut self, value: Patch<BackboneRoutingEnum>) -> Self {
        self.backbone_routing = value;
        self
    }
    pub fn outbound_routes_for_services(mut self, value: Patch<Vec<String>>) -> Self {
        self.outbound_routes_for_services = value;
        self
    }
    pub fn routing_preference(
        mut self,
        value: Patch<BGPRoutingBaseModelRoutingPreference>,
    ) -> Self {
        self.routing_preference = value;
        self
    }
    pub fn withdraw_static_route(mut self, value: Patch<bool>) -> Self {
        self.withdraw_static_route = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BGPRoutingBaseModel> {
        Ok(BGPRoutingBaseModel {
            accept_route_over_sc: self.accept_route_over_sc,
            add_host_route_to_ike_peer: self.add_host_route_to_ike_peer,
            backbone_routing: self.backbone_routing,
            outbound_routes_for_services: self.outbound_routes_for_services,
            routing_preference: self.routing_preference,
            withdraw_static_route: self.withdraw_static_route,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BGPRoutingBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BGPRoutingBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BGPRoutingBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BGPRoutingBaseModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bgp_routing.BGPRoutingResponseModel.routing_preference`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum BGPRoutingResponseModelRoutingPreference {
    DefaultRoutingModel(DefaultRoutingModel),
    HotPotatoRoutingModel(HotPotatoRoutingModel),
    Unknown(JsonValue),
}
impl fmt::Debug for BGPRoutingResponseModelRoutingPreference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BGPRoutingResponseModelRoutingPreference([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bgp_routing.BGPRoutingResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BGPRoutingResponseModel {
    #[serde(rename = "accept_route_over_SC", default)]
    pub accept_route_over_sc: Patch<bool>,
    #[serde(rename = "add_host_route_to_ike_peer", default)]
    pub add_host_route_to_ike_peer: Patch<bool>,
    #[serde(rename = "backbone_routing", default)]
    pub backbone_routing: Patch<BackboneRoutingEnum>,
    #[serde(rename = "outbound_routes_for_services", default)]
    pub outbound_routes_for_services: Optional<Vec<String>>,
    #[serde(rename = "routing_preference", default)]
    pub routing_preference: Patch<BGPRoutingResponseModelRoutingPreference>,
    #[serde(rename = "withdraw_static_route", default)]
    pub withdraw_static_route: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BGPRoutingResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "accept_route_over_SC",
            "add_host_route_to_ike_peer",
            "backbone_routing",
            "outbound_routes_for_services",
            "routing_preference",
            "withdraw_static_route",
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
        if !self.accept_route_over_sc.is_unset() {
            map.serialize_entry("accept_route_over_SC", &self.accept_route_over_sc)?;
        }
        if !self.add_host_route_to_ike_peer.is_unset() {
            map.serialize_entry(
                "add_host_route_to_ike_peer",
                &self.add_host_route_to_ike_peer,
            )?;
        }
        if !self.backbone_routing.is_unset() {
            map.serialize_entry("backbone_routing", &self.backbone_routing)?;
        }
        if !self.outbound_routes_for_services.is_unset() {
            map.serialize_entry(
                "outbound_routes_for_services",
                &self.outbound_routes_for_services,
            )?;
        }
        if !self.routing_preference.is_unset() {
            map.serialize_entry("routing_preference", &self.routing_preference)?;
        }
        if !self.withdraw_static_route.is_unset() {
            map.serialize_entry("withdraw_static_route", &self.withdraw_static_route)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BGPRoutingResponseModel {
    pub fn builder() -> BGPRoutingResponseModelBuilder {
        <BGPRoutingResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BGPRoutingResponseModelBuilder {
    accept_route_over_sc: Patch<bool>,
    add_host_route_to_ike_peer: Patch<bool>,
    backbone_routing: Patch<BackboneRoutingEnum>,
    outbound_routes_for_services: Optional<Vec<String>>,
    routing_preference: Patch<BGPRoutingResponseModelRoutingPreference>,
    withdraw_static_route: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BGPRoutingResponseModelBuilder {
    pub fn accept_route_over_sc(mut self, value: Patch<bool>) -> Self {
        self.accept_route_over_sc = value;
        self
    }
    pub fn add_host_route_to_ike_peer(mut self, value: Patch<bool>) -> Self {
        self.add_host_route_to_ike_peer = value;
        self
    }
    pub fn backbone_routing(mut self, value: Patch<BackboneRoutingEnum>) -> Self {
        self.backbone_routing = value;
        self
    }
    pub fn outbound_routes_for_services(mut self, value: Optional<Vec<String>>) -> Self {
        self.outbound_routes_for_services = value;
        self
    }
    pub fn routing_preference(
        mut self,
        value: Patch<BGPRoutingResponseModelRoutingPreference>,
    ) -> Self {
        self.routing_preference = value;
        self
    }
    pub fn withdraw_static_route(mut self, value: Patch<bool>) -> Self {
        self.withdraw_static_route = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BGPRoutingResponseModel> {
        Ok(BGPRoutingResponseModel {
            accept_route_over_sc: self.accept_route_over_sc,
            add_host_route_to_ike_peer: self.add_host_route_to_ike_peer,
            backbone_routing: self.backbone_routing,
            outbound_routes_for_services: self.outbound_routes_for_services,
            routing_preference: self.routing_preference,
            withdraw_static_route: self.withdraw_static_route,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BGPRoutingResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BGPRoutingResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BGPRoutingResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BGPRoutingResponseModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bgp_routing.BGPRoutingUpdateModel.routing_preference`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum BGPRoutingUpdateModelRoutingPreference {
    DefaultRoutingModel(DefaultRoutingModel),
    HotPotatoRoutingModel(HotPotatoRoutingModel),
    Unknown(JsonValue),
}
impl fmt::Debug for BGPRoutingUpdateModelRoutingPreference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BGPRoutingUpdateModelRoutingPreference([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bgp_routing.BGPRoutingUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BGPRoutingUpdateModel {
    #[serde(rename = "accept_route_over_SC", default)]
    pub accept_route_over_sc: Patch<bool>,
    #[serde(rename = "add_host_route_to_ike_peer", default)]
    pub add_host_route_to_ike_peer: Patch<bool>,
    #[serde(rename = "backbone_routing", default)]
    pub backbone_routing: Patch<BackboneRoutingEnum>,
    #[serde(rename = "outbound_routes_for_services", default)]
    pub outbound_routes_for_services: Patch<Vec<String>>,
    #[serde(rename = "routing_preference", default)]
    pub routing_preference: Patch<BGPRoutingUpdateModelRoutingPreference>,
    #[serde(rename = "withdraw_static_route", default)]
    pub withdraw_static_route: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BGPRoutingUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "accept_route_over_SC",
            "add_host_route_to_ike_peer",
            "backbone_routing",
            "outbound_routes_for_services",
            "routing_preference",
            "withdraw_static_route",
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
        if !self.accept_route_over_sc.is_unset() {
            map.serialize_entry("accept_route_over_SC", &self.accept_route_over_sc)?;
        }
        if !self.add_host_route_to_ike_peer.is_unset() {
            map.serialize_entry(
                "add_host_route_to_ike_peer",
                &self.add_host_route_to_ike_peer,
            )?;
        }
        if !self.backbone_routing.is_unset() {
            map.serialize_entry("backbone_routing", &self.backbone_routing)?;
        }
        if !self.outbound_routes_for_services.is_unset() {
            map.serialize_entry(
                "outbound_routes_for_services",
                &self.outbound_routes_for_services,
            )?;
        }
        if !self.routing_preference.is_unset() {
            map.serialize_entry("routing_preference", &self.routing_preference)?;
        }
        if !self.withdraw_static_route.is_unset() {
            map.serialize_entry("withdraw_static_route", &self.withdraw_static_route)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BGPRoutingUpdateModel {
    pub fn builder() -> BGPRoutingUpdateModelBuilder {
        <BGPRoutingUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BGPRoutingUpdateModelBuilder {
    accept_route_over_sc: Patch<bool>,
    add_host_route_to_ike_peer: Patch<bool>,
    backbone_routing: Patch<BackboneRoutingEnum>,
    outbound_routes_for_services: Patch<Vec<String>>,
    routing_preference: Patch<BGPRoutingUpdateModelRoutingPreference>,
    withdraw_static_route: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BGPRoutingUpdateModelBuilder {
    pub fn accept_route_over_sc(mut self, value: Patch<bool>) -> Self {
        self.accept_route_over_sc = value;
        self
    }
    pub fn add_host_route_to_ike_peer(mut self, value: Patch<bool>) -> Self {
        self.add_host_route_to_ike_peer = value;
        self
    }
    pub fn backbone_routing(mut self, value: Patch<BackboneRoutingEnum>) -> Self {
        self.backbone_routing = value;
        self
    }
    pub fn outbound_routes_for_services(mut self, value: Patch<Vec<String>>) -> Self {
        self.outbound_routes_for_services = value;
        self
    }
    pub fn routing_preference(
        mut self,
        value: Patch<BGPRoutingUpdateModelRoutingPreference>,
    ) -> Self {
        self.routing_preference = value;
        self
    }
    pub fn withdraw_static_route(mut self, value: Patch<bool>) -> Self {
        self.withdraw_static_route = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BGPRoutingUpdateModel> {
        Ok(BGPRoutingUpdateModel {
            accept_route_over_sc: self.accept_route_over_sc,
            add_host_route_to_ike_peer: self.add_host_route_to_ike_peer,
            backbone_routing: self.backbone_routing,
            outbound_routes_for_services: self.outbound_routes_for_services,
            routing_preference: self.routing_preference,
            withdraw_static_route: self.withdraw_static_route,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BGPRoutingUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BGPRoutingUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BGPRoutingUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BGPRoutingUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bgp_routing.DefaultRoutingModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DefaultRoutingModel {
    #[serde(rename = "default", default)]
    pub default: Optional<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DefaultRoutingModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["default"];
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
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DefaultRoutingModel {
    pub fn builder() -> DefaultRoutingModelBuilder {
        <DefaultRoutingModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DefaultRoutingModelBuilder {
    default: Optional<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl DefaultRoutingModelBuilder {
    pub fn default(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.default = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DefaultRoutingModel> {
        Ok(DefaultRoutingModel {
            default: self.default,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DefaultRoutingModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DefaultRoutingModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DefaultRoutingModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DefaultRoutingModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bgp_routing.HotPotatoRoutingModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HotPotatoRoutingModel {
    #[serde(rename = "hot_potato_routing", default)]
    pub hot_potato_routing: Optional<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HotPotatoRoutingModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hot_potato_routing"];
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
        if !self.hot_potato_routing.is_unset() {
            map.serialize_entry("hot_potato_routing", &self.hot_potato_routing)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HotPotatoRoutingModel {
    pub fn builder() -> HotPotatoRoutingModelBuilder {
        <HotPotatoRoutingModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HotPotatoRoutingModelBuilder {
    hot_potato_routing: Optional<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl HotPotatoRoutingModelBuilder {
    pub fn hot_potato_routing(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.hot_potato_routing = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HotPotatoRoutingModel> {
        Ok(HotPotatoRoutingModel {
            hot_potato_routing: self.hot_potato_routing,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HotPotatoRoutingModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HotPotatoRoutingModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HotPotatoRoutingModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HotPotatoRoutingModel([REDACTED])")
    }
}
