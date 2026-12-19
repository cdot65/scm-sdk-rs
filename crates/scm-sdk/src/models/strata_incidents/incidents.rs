//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.incidents.incidents`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.AlertModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AlertModel {
    #[serde(rename = "alert_id")]
    pub alert_id: String,
    #[serde(rename = "code", default)]
    pub code: Patch<String>,
    #[serde(rename = "ctx_only_alert", default)]
    pub ctx_only_alert: Patch<bool>,
    #[serde(rename = "domain", default)]
    pub domain: Patch<String>,
    #[serde(rename = "inc_prop", default)]
    pub inc_prop: Patch<i64>,
    #[serde(rename = "processed_alert_id", default)]
    pub processed_alert_id: Patch<String>,
    #[serde(rename = "release_state", default)]
    pub release_state: Patch<String>,
    #[serde(rename = "resource_keys", default)]
    pub resource_keys: Patch<String>,
    #[serde(rename = "severity", default)]
    pub severity: Patch<String>,
    #[serde(rename = "state", default)]
    pub state: Patch<String>,
    #[serde(rename = "title", default)]
    pub title: Patch<String>,
    #[serde(rename = "updated_time", default)]
    pub updated_time: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AlertModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "alert_id",
            "code",
            "ctx_only_alert",
            "domain",
            "inc_prop",
            "processed_alert_id",
            "release_state",
            "resource_keys",
            "severity",
            "state",
            "title",
            "updated_time",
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
        map.serialize_entry("alert_id", &self.alert_id)?;
        if !self.code.is_unset() {
            map.serialize_entry("code", &self.code)?;
        }
        if !self.ctx_only_alert.is_unset() {
            map.serialize_entry("ctx_only_alert", &self.ctx_only_alert)?;
        }
        if !self.domain.is_unset() {
            map.serialize_entry("domain", &self.domain)?;
        }
        if !self.inc_prop.is_unset() {
            map.serialize_entry("inc_prop", &self.inc_prop)?;
        }
        if !self.processed_alert_id.is_unset() {
            map.serialize_entry("processed_alert_id", &self.processed_alert_id)?;
        }
        if !self.release_state.is_unset() {
            map.serialize_entry("release_state", &self.release_state)?;
        }
        if !self.resource_keys.is_unset() {
            map.serialize_entry("resource_keys", &self.resource_keys)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.state.is_unset() {
            map.serialize_entry("state", &self.state)?;
        }
        if !self.title.is_unset() {
            map.serialize_entry("title", &self.title)?;
        }
        if !self.updated_time.is_unset() {
            map.serialize_entry("updated_time", &self.updated_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AlertModel {
    pub fn builder() -> AlertModelBuilder {
        <AlertModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AlertModelBuilder {
    alert_id: Option<String>,
    code: Patch<String>,
    ctx_only_alert: Patch<bool>,
    domain: Patch<String>,
    inc_prop: Patch<i64>,
    processed_alert_id: Patch<String>,
    release_state: Patch<String>,
    resource_keys: Patch<String>,
    severity: Patch<String>,
    state: Patch<String>,
    title: Patch<String>,
    updated_time: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl AlertModelBuilder {
    pub fn alert_id(mut self, value: String) -> Self {
        self.alert_id = Some(value);
        self
    }
    pub fn code(mut self, value: Patch<String>) -> Self {
        self.code = value;
        self
    }
    pub fn ctx_only_alert(mut self, value: Patch<bool>) -> Self {
        self.ctx_only_alert = value;
        self
    }
    pub fn domain(mut self, value: Patch<String>) -> Self {
        self.domain = value;
        self
    }
    pub fn inc_prop(mut self, value: Patch<i64>) -> Self {
        self.inc_prop = value;
        self
    }
    pub fn processed_alert_id(mut self, value: Patch<String>) -> Self {
        self.processed_alert_id = value;
        self
    }
    pub fn release_state(mut self, value: Patch<String>) -> Self {
        self.release_state = value;
        self
    }
    pub fn resource_keys(mut self, value: Patch<String>) -> Self {
        self.resource_keys = value;
        self
    }
    pub fn severity(mut self, value: Patch<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn state(mut self, value: Patch<String>) -> Self {
        self.state = value;
        self
    }
    pub fn title(mut self, value: Patch<String>) -> Self {
        self.title = value;
        self
    }
    pub fn updated_time(mut self, value: Patch<i64>) -> Self {
        self.updated_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AlertModel> {
        Ok(AlertModel {
            alert_id: self
                .alert_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            code: self.code,
            ctx_only_alert: self.ctx_only_alert,
            domain: self.domain,
            inc_prop: self.inc_prop,
            processed_alert_id: self.processed_alert_id,
            release_state: self.release_state,
            resource_keys: self.resource_keys,
            severity: self.severity,
            state: self.state,
            title: self.title,
            updated_time: self.updated_time,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AlertModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AlertModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AlertModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.FilterObjectModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FilterObjectModel {
    #[serde(rename = "rules", default)]
    pub rules: Optional<Vec<FilterRuleModel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FilterObjectModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rules"];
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
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FilterObjectModel {
    pub fn builder() -> FilterObjectModelBuilder {
        <FilterObjectModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FilterObjectModelBuilder {
    rules: Optional<Vec<FilterRuleModel>>,
    extensions: Extensions<JsonValue>,
}
impl FilterObjectModelBuilder {
    pub fn rules(mut self, value: Optional<Vec<FilterRuleModel>>) -> Self {
        self.rules = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FilterObjectModel> {
        Ok(FilterObjectModel {
            rules: self.rules,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FilterObjectModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FilterObjectModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FilterObjectModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FilterObjectModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.FilterRuleModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FilterRuleModel {
    #[serde(rename = "operator")]
    pub operator: String,
    #[serde(rename = "property")]
    pub property: String,
    #[serde(rename = "values")]
    pub values: Vec<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FilterRuleModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["operator", "property", "values"];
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
        map.serialize_entry("operator", &self.operator)?;
        map.serialize_entry("property", &self.property)?;
        map.serialize_entry("values", &self.values)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FilterRuleModel {
    pub fn builder() -> FilterRuleModelBuilder {
        <FilterRuleModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FilterRuleModelBuilder {
    operator: Option<String>,
    property: Option<String>,
    values: Option<Vec<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl FilterRuleModelBuilder {
    pub fn operator(mut self, value: String) -> Self {
        self.operator = Some(value);
        self
    }
    pub fn property(mut self, value: String) -> Self {
        self.property = Some(value);
        self
    }
    pub fn values(mut self, value: Vec<JsonValue>) -> Self {
        self.values = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FilterRuleModel> {
        Ok(FilterRuleModel {
            operator: self
                .operator
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            property: self
                .property
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            values: self
                .values
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FilterRuleModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FilterRuleModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FilterRuleModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FilterRuleModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.ImpactedObjectsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ImpactedObjectsModel {
    #[serde(rename = "agent_ids", default)]
    pub agent_ids: Patch<Vec<String>>,
    #[serde(rename = "aggr_locations", default)]
    pub aggr_locations: Patch<Vec<String>>,
    #[serde(rename = "app_names", default)]
    pub app_names: Patch<Vec<String>>,
    #[serde(rename = "asn_org_names", default)]
    pub asn_org_names: Patch<Vec<String>>,
    #[serde(rename = "auth_server_profiles", default)]
    pub auth_server_profiles: Patch<Vec<String>>,
    #[serde(rename = "auth_servers", default)]
    pub auth_servers: Patch<Vec<String>>,
    #[serde(rename = "bgp_peer_names", default)]
    pub bgp_peer_names: Patch<Vec<String>>,
    #[serde(rename = "certificate_names", default)]
    pub certificate_names: Patch<Vec<String>>,
    #[serde(rename = "cluster_names", default)]
    pub cluster_names: Patch<Vec<String>>,
    #[serde(rename = "cves", default)]
    pub cves: Patch<Vec<String>>,
    #[serde(rename = "device_ids", default)]
    pub device_ids: Patch<Vec<String>>,
    #[serde(rename = "directory_ids", default)]
    pub directory_ids: Patch<Vec<String>>,
    #[serde(rename = "dns_servers", default)]
    pub dns_servers: Patch<Vec<String>>,
    #[serde(rename = "gp_versions", default)]
    pub gp_versions: Patch<Vec<String>>,
    #[serde(rename = "gre_tunnel_names", default)]
    pub gre_tunnel_names: Patch<Vec<String>>,
    #[serde(rename = "host_names", default)]
    pub host_names: Patch<Vec<String>>,
    #[serde(rename = "ike_gateway_names", default)]
    pub ike_gateway_names: Patch<Vec<String>>,
    #[serde(rename = "interfaces", default)]
    pub interfaces: Patch<Vec<String>>,
    #[serde(rename = "licenses", default)]
    pub licenses: Patch<Vec<String>>,
    #[serde(rename = "link_names", default)]
    pub link_names: Patch<Vec<String>>,
    #[serde(rename = "locations", default)]
    pub locations: Patch<Vec<String>>,
    #[serde(rename = "log_receivers", default)]
    pub log_receivers: Patch<Vec<String>>,
    #[serde(rename = "nat_policies", default)]
    pub nat_policies: Patch<Vec<String>>,
    #[serde(rename = "packages", default)]
    pub packages: Patch<Vec<String>>,
    #[serde(rename = "roles", default)]
    pub roles: Patch<Vec<String>>,
    #[serde(rename = "security_checks", default)]
    pub security_checks: Patch<Vec<String>>,
    #[serde(rename = "security_objects", default)]
    pub security_objects: Patch<Vec<String>>,
    #[serde(rename = "security_types", default)]
    pub security_types: Patch<Vec<String>>,
    #[serde(rename = "sha256s", default)]
    pub sha256s: Patch<Vec<String>>,
    #[serde(rename = "site_names", default)]
    pub site_names: Patch<Vec<String>>,
    #[serde(rename = "slots", default)]
    pub slots: Patch<Vec<String>>,
    #[serde(rename = "spn_names", default)]
    pub spn_names: Patch<Vec<String>>,
    #[serde(rename = "theaters", default)]
    pub theaters: Patch<Vec<String>>,
    #[serde(rename = "tunnel_names", default)]
    pub tunnel_names: Patch<Vec<String>>,
    #[serde(rename = "user_locations", default)]
    pub user_locations: Patch<Vec<String>>,
    #[serde(rename = "zones", default)]
    pub zones: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ImpactedObjectsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "agent_ids",
            "aggr_locations",
            "app_names",
            "asn_org_names",
            "auth_server_profiles",
            "auth_servers",
            "bgp_peer_names",
            "certificate_names",
            "cluster_names",
            "cves",
            "device_ids",
            "directory_ids",
            "dns_servers",
            "gp_versions",
            "gre_tunnel_names",
            "host_names",
            "ike_gateway_names",
            "interfaces",
            "licenses",
            "link_names",
            "locations",
            "log_receivers",
            "nat_policies",
            "packages",
            "roles",
            "security_checks",
            "security_objects",
            "security_types",
            "sha256s",
            "site_names",
            "slots",
            "spn_names",
            "theaters",
            "tunnel_names",
            "user_locations",
            "zones",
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
        if !self.agent_ids.is_unset() {
            map.serialize_entry("agent_ids", &self.agent_ids)?;
        }
        if !self.aggr_locations.is_unset() {
            map.serialize_entry("aggr_locations", &self.aggr_locations)?;
        }
        if !self.app_names.is_unset() {
            map.serialize_entry("app_names", &self.app_names)?;
        }
        if !self.asn_org_names.is_unset() {
            map.serialize_entry("asn_org_names", &self.asn_org_names)?;
        }
        if !self.auth_server_profiles.is_unset() {
            map.serialize_entry("auth_server_profiles", &self.auth_server_profiles)?;
        }
        if !self.auth_servers.is_unset() {
            map.serialize_entry("auth_servers", &self.auth_servers)?;
        }
        if !self.bgp_peer_names.is_unset() {
            map.serialize_entry("bgp_peer_names", &self.bgp_peer_names)?;
        }
        if !self.certificate_names.is_unset() {
            map.serialize_entry("certificate_names", &self.certificate_names)?;
        }
        if !self.cluster_names.is_unset() {
            map.serialize_entry("cluster_names", &self.cluster_names)?;
        }
        if !self.cves.is_unset() {
            map.serialize_entry("cves", &self.cves)?;
        }
        if !self.device_ids.is_unset() {
            map.serialize_entry("device_ids", &self.device_ids)?;
        }
        if !self.directory_ids.is_unset() {
            map.serialize_entry("directory_ids", &self.directory_ids)?;
        }
        if !self.dns_servers.is_unset() {
            map.serialize_entry("dns_servers", &self.dns_servers)?;
        }
        if !self.gp_versions.is_unset() {
            map.serialize_entry("gp_versions", &self.gp_versions)?;
        }
        if !self.gre_tunnel_names.is_unset() {
            map.serialize_entry("gre_tunnel_names", &self.gre_tunnel_names)?;
        }
        if !self.host_names.is_unset() {
            map.serialize_entry("host_names", &self.host_names)?;
        }
        if !self.ike_gateway_names.is_unset() {
            map.serialize_entry("ike_gateway_names", &self.ike_gateway_names)?;
        }
        if !self.interfaces.is_unset() {
            map.serialize_entry("interfaces", &self.interfaces)?;
        }
        if !self.licenses.is_unset() {
            map.serialize_entry("licenses", &self.licenses)?;
        }
        if !self.link_names.is_unset() {
            map.serialize_entry("link_names", &self.link_names)?;
        }
        if !self.locations.is_unset() {
            map.serialize_entry("locations", &self.locations)?;
        }
        if !self.log_receivers.is_unset() {
            map.serialize_entry("log_receivers", &self.log_receivers)?;
        }
        if !self.nat_policies.is_unset() {
            map.serialize_entry("nat_policies", &self.nat_policies)?;
        }
        if !self.packages.is_unset() {
            map.serialize_entry("packages", &self.packages)?;
        }
        if !self.roles.is_unset() {
            map.serialize_entry("roles", &self.roles)?;
        }
        if !self.security_checks.is_unset() {
            map.serialize_entry("security_checks", &self.security_checks)?;
        }
        if !self.security_objects.is_unset() {
            map.serialize_entry("security_objects", &self.security_objects)?;
        }
        if !self.security_types.is_unset() {
            map.serialize_entry("security_types", &self.security_types)?;
        }
        if !self.sha256s.is_unset() {
            map.serialize_entry("sha256s", &self.sha256s)?;
        }
        if !self.site_names.is_unset() {
            map.serialize_entry("site_names", &self.site_names)?;
        }
        if !self.slots.is_unset() {
            map.serialize_entry("slots", &self.slots)?;
        }
        if !self.spn_names.is_unset() {
            map.serialize_entry("spn_names", &self.spn_names)?;
        }
        if !self.theaters.is_unset() {
            map.serialize_entry("theaters", &self.theaters)?;
        }
        if !self.tunnel_names.is_unset() {
            map.serialize_entry("tunnel_names", &self.tunnel_names)?;
        }
        if !self.user_locations.is_unset() {
            map.serialize_entry("user_locations", &self.user_locations)?;
        }
        if !self.zones.is_unset() {
            map.serialize_entry("zones", &self.zones)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ImpactedObjectsModel {
    pub fn builder() -> ImpactedObjectsModelBuilder {
        <ImpactedObjectsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ImpactedObjectsModelBuilder {
    agent_ids: Patch<Vec<String>>,
    aggr_locations: Patch<Vec<String>>,
    app_names: Patch<Vec<String>>,
    asn_org_names: Patch<Vec<String>>,
    auth_server_profiles: Patch<Vec<String>>,
    auth_servers: Patch<Vec<String>>,
    bgp_peer_names: Patch<Vec<String>>,
    certificate_names: Patch<Vec<String>>,
    cluster_names: Patch<Vec<String>>,
    cves: Patch<Vec<String>>,
    device_ids: Patch<Vec<String>>,
    directory_ids: Patch<Vec<String>>,
    dns_servers: Patch<Vec<String>>,
    gp_versions: Patch<Vec<String>>,
    gre_tunnel_names: Patch<Vec<String>>,
    host_names: Patch<Vec<String>>,
    ike_gateway_names: Patch<Vec<String>>,
    interfaces: Patch<Vec<String>>,
    licenses: Patch<Vec<String>>,
    link_names: Patch<Vec<String>>,
    locations: Patch<Vec<String>>,
    log_receivers: Patch<Vec<String>>,
    nat_policies: Patch<Vec<String>>,
    packages: Patch<Vec<String>>,
    roles: Patch<Vec<String>>,
    security_checks: Patch<Vec<String>>,
    security_objects: Patch<Vec<String>>,
    security_types: Patch<Vec<String>>,
    sha256s: Patch<Vec<String>>,
    site_names: Patch<Vec<String>>,
    slots: Patch<Vec<String>>,
    spn_names: Patch<Vec<String>>,
    theaters: Patch<Vec<String>>,
    tunnel_names: Patch<Vec<String>>,
    user_locations: Patch<Vec<String>>,
    zones: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ImpactedObjectsModelBuilder {
    pub fn agent_ids(mut self, value: Patch<Vec<String>>) -> Self {
        self.agent_ids = value;
        self
    }
    pub fn aggr_locations(mut self, value: Patch<Vec<String>>) -> Self {
        self.aggr_locations = value;
        self
    }
    pub fn app_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.app_names = value;
        self
    }
    pub fn asn_org_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.asn_org_names = value;
        self
    }
    pub fn auth_server_profiles(mut self, value: Patch<Vec<String>>) -> Self {
        self.auth_server_profiles = value;
        self
    }
    pub fn auth_servers(mut self, value: Patch<Vec<String>>) -> Self {
        self.auth_servers = value;
        self
    }
    pub fn bgp_peer_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.bgp_peer_names = value;
        self
    }
    pub fn certificate_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.certificate_names = value;
        self
    }
    pub fn cluster_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.cluster_names = value;
        self
    }
    pub fn cves(mut self, value: Patch<Vec<String>>) -> Self {
        self.cves = value;
        self
    }
    pub fn device_ids(mut self, value: Patch<Vec<String>>) -> Self {
        self.device_ids = value;
        self
    }
    pub fn directory_ids(mut self, value: Patch<Vec<String>>) -> Self {
        self.directory_ids = value;
        self
    }
    pub fn dns_servers(mut self, value: Patch<Vec<String>>) -> Self {
        self.dns_servers = value;
        self
    }
    pub fn gp_versions(mut self, value: Patch<Vec<String>>) -> Self {
        self.gp_versions = value;
        self
    }
    pub fn gre_tunnel_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.gre_tunnel_names = value;
        self
    }
    pub fn host_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.host_names = value;
        self
    }
    pub fn ike_gateway_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.ike_gateway_names = value;
        self
    }
    pub fn interfaces(mut self, value: Patch<Vec<String>>) -> Self {
        self.interfaces = value;
        self
    }
    pub fn licenses(mut self, value: Patch<Vec<String>>) -> Self {
        self.licenses = value;
        self
    }
    pub fn link_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.link_names = value;
        self
    }
    pub fn locations(mut self, value: Patch<Vec<String>>) -> Self {
        self.locations = value;
        self
    }
    pub fn log_receivers(mut self, value: Patch<Vec<String>>) -> Self {
        self.log_receivers = value;
        self
    }
    pub fn nat_policies(mut self, value: Patch<Vec<String>>) -> Self {
        self.nat_policies = value;
        self
    }
    pub fn packages(mut self, value: Patch<Vec<String>>) -> Self {
        self.packages = value;
        self
    }
    pub fn roles(mut self, value: Patch<Vec<String>>) -> Self {
        self.roles = value;
        self
    }
    pub fn security_checks(mut self, value: Patch<Vec<String>>) -> Self {
        self.security_checks = value;
        self
    }
    pub fn security_objects(mut self, value: Patch<Vec<String>>) -> Self {
        self.security_objects = value;
        self
    }
    pub fn security_types(mut self, value: Patch<Vec<String>>) -> Self {
        self.security_types = value;
        self
    }
    pub fn sha256s(mut self, value: Patch<Vec<String>>) -> Self {
        self.sha256s = value;
        self
    }
    pub fn site_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.site_names = value;
        self
    }
    pub fn slots(mut self, value: Patch<Vec<String>>) -> Self {
        self.slots = value;
        self
    }
    pub fn spn_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.spn_names = value;
        self
    }
    pub fn theaters(mut self, value: Patch<Vec<String>>) -> Self {
        self.theaters = value;
        self
    }
    pub fn tunnel_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.tunnel_names = value;
        self
    }
    pub fn user_locations(mut self, value: Patch<Vec<String>>) -> Self {
        self.user_locations = value;
        self
    }
    pub fn zones(mut self, value: Patch<Vec<String>>) -> Self {
        self.zones = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ImpactedObjectsModel> {
        Ok(ImpactedObjectsModel {
            agent_ids: self.agent_ids,
            aggr_locations: self.aggr_locations,
            app_names: self.app_names,
            asn_org_names: self.asn_org_names,
            auth_server_profiles: self.auth_server_profiles,
            auth_servers: self.auth_servers,
            bgp_peer_names: self.bgp_peer_names,
            certificate_names: self.certificate_names,
            cluster_names: self.cluster_names,
            cves: self.cves,
            device_ids: self.device_ids,
            directory_ids: self.directory_ids,
            dns_servers: self.dns_servers,
            gp_versions: self.gp_versions,
            gre_tunnel_names: self.gre_tunnel_names,
            host_names: self.host_names,
            ike_gateway_names: self.ike_gateway_names,
            interfaces: self.interfaces,
            licenses: self.licenses,
            link_names: self.link_names,
            locations: self.locations,
            log_receivers: self.log_receivers,
            nat_policies: self.nat_policies,
            packages: self.packages,
            roles: self.roles,
            security_checks: self.security_checks,
            security_objects: self.security_objects,
            security_types: self.security_types,
            sha256s: self.sha256s,
            site_names: self.site_names,
            slots: self.slots,
            spn_names: self.spn_names,
            theaters: self.theaters,
            tunnel_names: self.tunnel_names,
            user_locations: self.user_locations,
            zones: self.zones,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ImpactedObjectsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImpactedObjectsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ImpactedObjectsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ImpactedObjectsModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.IncidentDetailModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentDetailModel {
    #[serde(rename = "acknowledged", default)]
    pub acknowledged: Patch<bool>,
    #[serde(rename = "acknowledged_by", default)]
    pub acknowledged_by: Patch<String>,
    #[serde(rename = "alerts", default)]
    pub alerts: Patch<Vec<AlertModel>>,
    #[serde(rename = "category", default)]
    pub category: Patch<String>,
    #[serde(rename = "cleared_time", default)]
    pub cleared_time: Patch<i64>,
    #[serde(rename = "code", default)]
    pub code: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "description_locale_key", default)]
    pub description_locale_key: Patch<String>,
    #[serde(rename = "designation", default)]
    pub designation: Patch<String>,
    #[serde(rename = "detail", default)]
    pub detail: Patch<String>,
    #[serde(rename = "incident_code", default)]
    pub incident_code: Patch<String>,
    #[serde(rename = "incident_id")]
    pub incident_id: String,
    #[serde(rename = "incident_settings_id", default)]
    pub incident_settings_id: Patch<String>,
    #[serde(rename = "incident_type", default)]
    pub incident_type: Patch<String>,
    #[serde(rename = "primary_impacted_objects", default)]
    pub primary_impacted_objects: Patch<ImpactedObjectsModel>,
    #[serde(rename = "priority", default)]
    pub priority: Patch<String>,
    #[serde(rename = "priority_id", default)]
    pub priority_id: Patch<i64>,
    #[serde(rename = "product")]
    pub product: String,
    #[serde(rename = "raised_time", default)]
    pub raised_time: Patch<i64>,
    #[serde(rename = "related_impacted_objects", default)]
    pub related_impacted_objects: Patch<ImpactedObjectsModel>,
    #[serde(rename = "release_state", default)]
    pub release_state: Patch<String>,
    #[serde(rename = "remediations", default)]
    pub remediations: Patch<String>,
    #[serde(rename = "resource_context", default)]
    pub resource_context: Patch<String>,
    #[serde(rename = "resource_keys", default)]
    pub resource_keys: Patch<String>,
    #[serde(rename = "severity")]
    pub severity: String,
    #[serde(rename = "severity_id", default)]
    pub severity_id: Patch<i64>,
    #[serde(rename = "snow_assignee", default)]
    pub snow_assignee: Patch<String>,
    #[serde(rename = "snow_priority", default)]
    pub snow_priority: Patch<String>,
    #[serde(rename = "snow_status", default)]
    pub snow_status: Patch<String>,
    #[serde(rename = "snow_ticket_id", default)]
    pub snow_ticket_id: Patch<String>,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "sub_category", default)]
    pub sub_category: Patch<String>,
    #[serde(rename = "title")]
    pub title: String,
    #[serde(rename = "updated_time", default)]
    pub updated_time: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentDetailModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "acknowledged",
            "acknowledged_by",
            "alerts",
            "category",
            "cleared_time",
            "code",
            "description",
            "description_locale_key",
            "designation",
            "detail",
            "incident_code",
            "incident_id",
            "incident_settings_id",
            "incident_type",
            "primary_impacted_objects",
            "priority",
            "priority_id",
            "product",
            "raised_time",
            "related_impacted_objects",
            "release_state",
            "remediations",
            "resource_context",
            "resource_keys",
            "severity",
            "severity_id",
            "snow_assignee",
            "snow_priority",
            "snow_status",
            "snow_ticket_id",
            "status",
            "sub_category",
            "title",
            "updated_time",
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
        if !self.acknowledged.is_unset() {
            map.serialize_entry("acknowledged", &self.acknowledged)?;
        }
        if !self.acknowledged_by.is_unset() {
            map.serialize_entry("acknowledged_by", &self.acknowledged_by)?;
        }
        if !self.alerts.is_unset() {
            map.serialize_entry("alerts", &self.alerts)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.cleared_time.is_unset() {
            map.serialize_entry("cleared_time", &self.cleared_time)?;
        }
        if !self.code.is_unset() {
            map.serialize_entry("code", &self.code)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.description_locale_key.is_unset() {
            map.serialize_entry("description_locale_key", &self.description_locale_key)?;
        }
        if !self.designation.is_unset() {
            map.serialize_entry("designation", &self.designation)?;
        }
        if !self.detail.is_unset() {
            map.serialize_entry("detail", &self.detail)?;
        }
        if !self.incident_code.is_unset() {
            map.serialize_entry("incident_code", &self.incident_code)?;
        }
        map.serialize_entry("incident_id", &self.incident_id)?;
        if !self.incident_settings_id.is_unset() {
            map.serialize_entry("incident_settings_id", &self.incident_settings_id)?;
        }
        if !self.incident_type.is_unset() {
            map.serialize_entry("incident_type", &self.incident_type)?;
        }
        if !self.primary_impacted_objects.is_unset() {
            map.serialize_entry("primary_impacted_objects", &self.primary_impacted_objects)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        if !self.priority_id.is_unset() {
            map.serialize_entry("priority_id", &self.priority_id)?;
        }
        map.serialize_entry("product", &self.product)?;
        if !self.raised_time.is_unset() {
            map.serialize_entry("raised_time", &self.raised_time)?;
        }
        if !self.related_impacted_objects.is_unset() {
            map.serialize_entry("related_impacted_objects", &self.related_impacted_objects)?;
        }
        if !self.release_state.is_unset() {
            map.serialize_entry("release_state", &self.release_state)?;
        }
        if !self.remediations.is_unset() {
            map.serialize_entry("remediations", &self.remediations)?;
        }
        if !self.resource_context.is_unset() {
            map.serialize_entry("resource_context", &self.resource_context)?;
        }
        if !self.resource_keys.is_unset() {
            map.serialize_entry("resource_keys", &self.resource_keys)?;
        }
        map.serialize_entry("severity", &self.severity)?;
        if !self.severity_id.is_unset() {
            map.serialize_entry("severity_id", &self.severity_id)?;
        }
        if !self.snow_assignee.is_unset() {
            map.serialize_entry("snow_assignee", &self.snow_assignee)?;
        }
        if !self.snow_priority.is_unset() {
            map.serialize_entry("snow_priority", &self.snow_priority)?;
        }
        if !self.snow_status.is_unset() {
            map.serialize_entry("snow_status", &self.snow_status)?;
        }
        if !self.snow_ticket_id.is_unset() {
            map.serialize_entry("snow_ticket_id", &self.snow_ticket_id)?;
        }
        map.serialize_entry("status", &self.status)?;
        if !self.sub_category.is_unset() {
            map.serialize_entry("sub_category", &self.sub_category)?;
        }
        map.serialize_entry("title", &self.title)?;
        if !self.updated_time.is_unset() {
            map.serialize_entry("updated_time", &self.updated_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentDetailModel {
    pub fn builder() -> IncidentDetailModelBuilder {
        <IncidentDetailModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IncidentDetailModelBuilder {
    acknowledged: Patch<bool>,
    acknowledged_by: Patch<String>,
    alerts: Patch<Vec<AlertModel>>,
    category: Patch<String>,
    cleared_time: Patch<i64>,
    code: Patch<String>,
    description: Patch<String>,
    description_locale_key: Patch<String>,
    designation: Patch<String>,
    detail: Patch<String>,
    incident_code: Patch<String>,
    incident_id: Option<String>,
    incident_settings_id: Patch<String>,
    incident_type: Patch<String>,
    primary_impacted_objects: Patch<ImpactedObjectsModel>,
    priority: Patch<String>,
    priority_id: Patch<i64>,
    product: Option<String>,
    raised_time: Patch<i64>,
    related_impacted_objects: Patch<ImpactedObjectsModel>,
    release_state: Patch<String>,
    remediations: Patch<String>,
    resource_context: Patch<String>,
    resource_keys: Patch<String>,
    severity: Option<String>,
    severity_id: Patch<i64>,
    snow_assignee: Patch<String>,
    snow_priority: Patch<String>,
    snow_status: Patch<String>,
    snow_ticket_id: Patch<String>,
    status: Option<String>,
    sub_category: Patch<String>,
    title: Option<String>,
    updated_time: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl IncidentDetailModelBuilder {
    pub fn acknowledged(mut self, value: Patch<bool>) -> Self {
        self.acknowledged = value;
        self
    }
    pub fn acknowledged_by(mut self, value: Patch<String>) -> Self {
        self.acknowledged_by = value;
        self
    }
    pub fn alerts(mut self, value: Patch<Vec<AlertModel>>) -> Self {
        self.alerts = value;
        self
    }
    pub fn category(mut self, value: Patch<String>) -> Self {
        self.category = value;
        self
    }
    pub fn cleared_time(mut self, value: Patch<i64>) -> Self {
        self.cleared_time = value;
        self
    }
    pub fn code(mut self, value: Patch<String>) -> Self {
        self.code = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn description_locale_key(mut self, value: Patch<String>) -> Self {
        self.description_locale_key = value;
        self
    }
    pub fn designation(mut self, value: Patch<String>) -> Self {
        self.designation = value;
        self
    }
    pub fn detail(mut self, value: Patch<String>) -> Self {
        self.detail = value;
        self
    }
    pub fn incident_code(mut self, value: Patch<String>) -> Self {
        self.incident_code = value;
        self
    }
    pub fn incident_id(mut self, value: String) -> Self {
        self.incident_id = Some(value);
        self
    }
    pub fn incident_settings_id(mut self, value: Patch<String>) -> Self {
        self.incident_settings_id = value;
        self
    }
    pub fn incident_type(mut self, value: Patch<String>) -> Self {
        self.incident_type = value;
        self
    }
    pub fn primary_impacted_objects(mut self, value: Patch<ImpactedObjectsModel>) -> Self {
        self.primary_impacted_objects = value;
        self
    }
    pub fn priority(mut self, value: Patch<String>) -> Self {
        self.priority = value;
        self
    }
    pub fn priority_id(mut self, value: Patch<i64>) -> Self {
        self.priority_id = value;
        self
    }
    pub fn product(mut self, value: String) -> Self {
        self.product = Some(value);
        self
    }
    pub fn raised_time(mut self, value: Patch<i64>) -> Self {
        self.raised_time = value;
        self
    }
    pub fn related_impacted_objects(mut self, value: Patch<ImpactedObjectsModel>) -> Self {
        self.related_impacted_objects = value;
        self
    }
    pub fn release_state(mut self, value: Patch<String>) -> Self {
        self.release_state = value;
        self
    }
    pub fn remediations(mut self, value: Patch<String>) -> Self {
        self.remediations = value;
        self
    }
    pub fn resource_context(mut self, value: Patch<String>) -> Self {
        self.resource_context = value;
        self
    }
    pub fn resource_keys(mut self, value: Patch<String>) -> Self {
        self.resource_keys = value;
        self
    }
    pub fn severity(mut self, value: String) -> Self {
        self.severity = Some(value);
        self
    }
    pub fn severity_id(mut self, value: Patch<i64>) -> Self {
        self.severity_id = value;
        self
    }
    pub fn snow_assignee(mut self, value: Patch<String>) -> Self {
        self.snow_assignee = value;
        self
    }
    pub fn snow_priority(mut self, value: Patch<String>) -> Self {
        self.snow_priority = value;
        self
    }
    pub fn snow_status(mut self, value: Patch<String>) -> Self {
        self.snow_status = value;
        self
    }
    pub fn snow_ticket_id(mut self, value: Patch<String>) -> Self {
        self.snow_ticket_id = value;
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn sub_category(mut self, value: Patch<String>) -> Self {
        self.sub_category = value;
        self
    }
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }
    pub fn updated_time(mut self, value: Patch<i64>) -> Self {
        self.updated_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentDetailModel> {
        Ok(IncidentDetailModel {
            acknowledged: self.acknowledged,
            acknowledged_by: self.acknowledged_by,
            alerts: self.alerts,
            category: self.category,
            cleared_time: self.cleared_time,
            code: self.code,
            description: self.description,
            description_locale_key: self.description_locale_key,
            designation: self.designation,
            detail: self.detail,
            incident_code: self.incident_code,
            incident_id: self
                .incident_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            incident_settings_id: self.incident_settings_id,
            incident_type: self.incident_type,
            primary_impacted_objects: self.primary_impacted_objects,
            priority: self.priority,
            priority_id: self.priority_id,
            product: self
                .product
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            raised_time: self.raised_time,
            related_impacted_objects: self.related_impacted_objects,
            release_state: self.release_state,
            remediations: self.remediations,
            resource_context: self.resource_context,
            resource_keys: self.resource_keys,
            severity: self
                .severity
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            severity_id: self.severity_id,
            snow_assignee: self.snow_assignee,
            snow_priority: self.snow_priority,
            snow_status: self.snow_status,
            snow_ticket_id: self.snow_ticket_id,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sub_category: self.sub_category,
            title: self
                .title
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_time: self.updated_time,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IncidentDetailModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDetailModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentDetailModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDetailModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.IncidentModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentModel {
    #[serde(rename = "acknowledged", default)]
    pub acknowledged: Patch<bool>,
    #[serde(rename = "acknowledged_by", default)]
    pub acknowledged_by: Patch<String>,
    #[serde(rename = "category", default)]
    pub category: Patch<String>,
    #[serde(rename = "cleared_time", default)]
    pub cleared_time: Patch<i64>,
    #[serde(rename = "code", default)]
    pub code: Patch<String>,
    #[serde(rename = "designation", default)]
    pub designation: Patch<String>,
    #[serde(rename = "incident_id")]
    pub incident_id: String,
    #[serde(rename = "incident_type", default)]
    pub incident_type: Patch<String>,
    #[serde(rename = "primary_impacted_objects", default)]
    pub primary_impacted_objects: Patch<ImpactedObjectsModel>,
    #[serde(rename = "priority", default)]
    pub priority: Patch<String>,
    #[serde(rename = "priority_id", default)]
    pub priority_id: Patch<i64>,
    #[serde(rename = "product")]
    pub product: String,
    #[serde(rename = "raised_time", default)]
    pub raised_time: Patch<i64>,
    #[serde(rename = "related_impacted_objects", default)]
    pub related_impacted_objects: Patch<ImpactedObjectsModel>,
    #[serde(rename = "release_state", default)]
    pub release_state: Patch<String>,
    #[serde(rename = "severity")]
    pub severity: String,
    #[serde(rename = "severity_id", default)]
    pub severity_id: Patch<i64>,
    #[serde(rename = "snow_assignee", default)]
    pub snow_assignee: Patch<String>,
    #[serde(rename = "snow_priority", default)]
    pub snow_priority: Patch<String>,
    #[serde(rename = "snow_status", default)]
    pub snow_status: Patch<String>,
    #[serde(rename = "snow_ticket_id", default)]
    pub snow_ticket_id: Patch<String>,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "sub_category", default)]
    pub sub_category: Patch<String>,
    #[serde(rename = "title")]
    pub title: String,
    #[serde(rename = "updated_time", default)]
    pub updated_time: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "acknowledged",
            "acknowledged_by",
            "category",
            "cleared_time",
            "code",
            "designation",
            "incident_id",
            "incident_type",
            "primary_impacted_objects",
            "priority",
            "priority_id",
            "product",
            "raised_time",
            "related_impacted_objects",
            "release_state",
            "severity",
            "severity_id",
            "snow_assignee",
            "snow_priority",
            "snow_status",
            "snow_ticket_id",
            "status",
            "sub_category",
            "title",
            "updated_time",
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
        if !self.acknowledged.is_unset() {
            map.serialize_entry("acknowledged", &self.acknowledged)?;
        }
        if !self.acknowledged_by.is_unset() {
            map.serialize_entry("acknowledged_by", &self.acknowledged_by)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.cleared_time.is_unset() {
            map.serialize_entry("cleared_time", &self.cleared_time)?;
        }
        if !self.code.is_unset() {
            map.serialize_entry("code", &self.code)?;
        }
        if !self.designation.is_unset() {
            map.serialize_entry("designation", &self.designation)?;
        }
        map.serialize_entry("incident_id", &self.incident_id)?;
        if !self.incident_type.is_unset() {
            map.serialize_entry("incident_type", &self.incident_type)?;
        }
        if !self.primary_impacted_objects.is_unset() {
            map.serialize_entry("primary_impacted_objects", &self.primary_impacted_objects)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        if !self.priority_id.is_unset() {
            map.serialize_entry("priority_id", &self.priority_id)?;
        }
        map.serialize_entry("product", &self.product)?;
        if !self.raised_time.is_unset() {
            map.serialize_entry("raised_time", &self.raised_time)?;
        }
        if !self.related_impacted_objects.is_unset() {
            map.serialize_entry("related_impacted_objects", &self.related_impacted_objects)?;
        }
        if !self.release_state.is_unset() {
            map.serialize_entry("release_state", &self.release_state)?;
        }
        map.serialize_entry("severity", &self.severity)?;
        if !self.severity_id.is_unset() {
            map.serialize_entry("severity_id", &self.severity_id)?;
        }
        if !self.snow_assignee.is_unset() {
            map.serialize_entry("snow_assignee", &self.snow_assignee)?;
        }
        if !self.snow_priority.is_unset() {
            map.serialize_entry("snow_priority", &self.snow_priority)?;
        }
        if !self.snow_status.is_unset() {
            map.serialize_entry("snow_status", &self.snow_status)?;
        }
        if !self.snow_ticket_id.is_unset() {
            map.serialize_entry("snow_ticket_id", &self.snow_ticket_id)?;
        }
        map.serialize_entry("status", &self.status)?;
        if !self.sub_category.is_unset() {
            map.serialize_entry("sub_category", &self.sub_category)?;
        }
        map.serialize_entry("title", &self.title)?;
        if !self.updated_time.is_unset() {
            map.serialize_entry("updated_time", &self.updated_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentModel {
    pub fn builder() -> IncidentModelBuilder {
        <IncidentModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IncidentModelBuilder {
    acknowledged: Patch<bool>,
    acknowledged_by: Patch<String>,
    category: Patch<String>,
    cleared_time: Patch<i64>,
    code: Patch<String>,
    designation: Patch<String>,
    incident_id: Option<String>,
    incident_type: Patch<String>,
    primary_impacted_objects: Patch<ImpactedObjectsModel>,
    priority: Patch<String>,
    priority_id: Patch<i64>,
    product: Option<String>,
    raised_time: Patch<i64>,
    related_impacted_objects: Patch<ImpactedObjectsModel>,
    release_state: Patch<String>,
    severity: Option<String>,
    severity_id: Patch<i64>,
    snow_assignee: Patch<String>,
    snow_priority: Patch<String>,
    snow_status: Patch<String>,
    snow_ticket_id: Patch<String>,
    status: Option<String>,
    sub_category: Patch<String>,
    title: Option<String>,
    updated_time: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl IncidentModelBuilder {
    pub fn acknowledged(mut self, value: Patch<bool>) -> Self {
        self.acknowledged = value;
        self
    }
    pub fn acknowledged_by(mut self, value: Patch<String>) -> Self {
        self.acknowledged_by = value;
        self
    }
    pub fn category(mut self, value: Patch<String>) -> Self {
        self.category = value;
        self
    }
    pub fn cleared_time(mut self, value: Patch<i64>) -> Self {
        self.cleared_time = value;
        self
    }
    pub fn code(mut self, value: Patch<String>) -> Self {
        self.code = value;
        self
    }
    pub fn designation(mut self, value: Patch<String>) -> Self {
        self.designation = value;
        self
    }
    pub fn incident_id(mut self, value: String) -> Self {
        self.incident_id = Some(value);
        self
    }
    pub fn incident_type(mut self, value: Patch<String>) -> Self {
        self.incident_type = value;
        self
    }
    pub fn primary_impacted_objects(mut self, value: Patch<ImpactedObjectsModel>) -> Self {
        self.primary_impacted_objects = value;
        self
    }
    pub fn priority(mut self, value: Patch<String>) -> Self {
        self.priority = value;
        self
    }
    pub fn priority_id(mut self, value: Patch<i64>) -> Self {
        self.priority_id = value;
        self
    }
    pub fn product(mut self, value: String) -> Self {
        self.product = Some(value);
        self
    }
    pub fn raised_time(mut self, value: Patch<i64>) -> Self {
        self.raised_time = value;
        self
    }
    pub fn related_impacted_objects(mut self, value: Patch<ImpactedObjectsModel>) -> Self {
        self.related_impacted_objects = value;
        self
    }
    pub fn release_state(mut self, value: Patch<String>) -> Self {
        self.release_state = value;
        self
    }
    pub fn severity(mut self, value: String) -> Self {
        self.severity = Some(value);
        self
    }
    pub fn severity_id(mut self, value: Patch<i64>) -> Self {
        self.severity_id = value;
        self
    }
    pub fn snow_assignee(mut self, value: Patch<String>) -> Self {
        self.snow_assignee = value;
        self
    }
    pub fn snow_priority(mut self, value: Patch<String>) -> Self {
        self.snow_priority = value;
        self
    }
    pub fn snow_status(mut self, value: Patch<String>) -> Self {
        self.snow_status = value;
        self
    }
    pub fn snow_ticket_id(mut self, value: Patch<String>) -> Self {
        self.snow_ticket_id = value;
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn sub_category(mut self, value: Patch<String>) -> Self {
        self.sub_category = value;
        self
    }
    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }
    pub fn updated_time(mut self, value: Patch<i64>) -> Self {
        self.updated_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentModel> {
        Ok(IncidentModel {
            acknowledged: self.acknowledged,
            acknowledged_by: self.acknowledged_by,
            category: self.category,
            cleared_time: self.cleared_time,
            code: self.code,
            designation: self.designation,
            incident_id: self
                .incident_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            incident_type: self.incident_type,
            primary_impacted_objects: self.primary_impacted_objects,
            priority: self.priority,
            priority_id: self.priority_id,
            product: self
                .product
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            raised_time: self.raised_time,
            related_impacted_objects: self.related_impacted_objects,
            release_state: self.release_state,
            severity: self
                .severity
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            severity_id: self.severity_id,
            snow_assignee: self.snow_assignee,
            snow_priority: self.snow_priority,
            snow_status: self.snow_status,
            snow_ticket_id: self.snow_ticket_id,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sub_category: self.sub_category,
            title: self
                .title
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_time: self.updated_time,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IncidentModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.IncidentSearchRequestModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentSearchRequestModel {
    #[serde(rename = "filter", default)]
    pub filter: Patch<FilterObjectModel>,
    #[serde(rename = "pagination", default)]
    pub pagination: Patch<PaginationModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentSearchRequestModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["filter", "pagination"];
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
        if !self.filter.is_unset() {
            map.serialize_entry("filter", &self.filter)?;
        }
        if !self.pagination.is_unset() {
            map.serialize_entry("pagination", &self.pagination)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentSearchRequestModel {
    pub fn builder() -> IncidentSearchRequestModelBuilder {
        <IncidentSearchRequestModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IncidentSearchRequestModelBuilder {
    filter: Patch<FilterObjectModel>,
    pagination: Patch<PaginationModel>,
    extensions: Extensions<JsonValue>,
}
impl IncidentSearchRequestModelBuilder {
    pub fn filter(mut self, value: Patch<FilterObjectModel>) -> Self {
        self.filter = value;
        self
    }
    pub fn pagination(mut self, value: Patch<PaginationModel>) -> Self {
        self.pagination = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentSearchRequestModel> {
        Ok(IncidentSearchRequestModel {
            filter: self.filter,
            pagination: self.pagination,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IncidentSearchRequestModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentSearchRequestModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentSearchRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentSearchRequestModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.IncidentSearchResponseHeaderModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentSearchResponseHeaderModel {
    #[serde(rename = "cache_operation", default)]
    pub cache_operation: Patch<String>,
    #[serde(rename = "createdAt", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "dataCount", default)]
    pub data_count: Patch<i64>,
    #[serde(rename = "fieldList", default)]
    pub field_list: Patch<Vec<TypedMap<JsonValue>>>,
    #[serde(rename = "isResourceDataOverridden", default)]
    pub is_resource_data_overridden: Patch<bool>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "pagination", default)]
    pub pagination: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "queryInput", default)]
    pub query_input: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "requestId", default)]
    pub request_id: Patch<String>,
    #[serde(rename = "status", default)]
    pub status: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentSearchResponseHeaderModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cache_operation",
            "createdAt",
            "dataCount",
            "fieldList",
            "isResourceDataOverridden",
            "name",
            "pagination",
            "queryInput",
            "requestId",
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
        if !self.cache_operation.is_unset() {
            map.serialize_entry("cache_operation", &self.cache_operation)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("createdAt", &self.created_at)?;
        }
        if !self.data_count.is_unset() {
            map.serialize_entry("dataCount", &self.data_count)?;
        }
        if !self.field_list.is_unset() {
            map.serialize_entry("fieldList", &self.field_list)?;
        }
        if !self.is_resource_data_overridden.is_unset() {
            map.serialize_entry(
                "isResourceDataOverridden",
                &self.is_resource_data_overridden,
            )?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.pagination.is_unset() {
            map.serialize_entry("pagination", &self.pagination)?;
        }
        if !self.query_input.is_unset() {
            map.serialize_entry("queryInput", &self.query_input)?;
        }
        if !self.request_id.is_unset() {
            map.serialize_entry("requestId", &self.request_id)?;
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
impl IncidentSearchResponseHeaderModel {
    pub fn builder() -> IncidentSearchResponseHeaderModelBuilder {
        <IncidentSearchResponseHeaderModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IncidentSearchResponseHeaderModelBuilder {
    cache_operation: Patch<String>,
    created_at: Patch<String>,
    data_count: Patch<i64>,
    field_list: Patch<Vec<TypedMap<JsonValue>>>,
    is_resource_data_overridden: Patch<bool>,
    name: Patch<String>,
    pagination: Patch<TypedMap<JsonValue>>,
    query_input: Patch<TypedMap<JsonValue>>,
    request_id: Patch<String>,
    status: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl IncidentSearchResponseHeaderModelBuilder {
    pub fn cache_operation(mut self, value: Patch<String>) -> Self {
        self.cache_operation = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn data_count(mut self, value: Patch<i64>) -> Self {
        self.data_count = value;
        self
    }
    pub fn field_list(mut self, value: Patch<Vec<TypedMap<JsonValue>>>) -> Self {
        self.field_list = value;
        self
    }
    pub fn is_resource_data_overridden(mut self, value: Patch<bool>) -> Self {
        self.is_resource_data_overridden = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn pagination(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.pagination = value;
        self
    }
    pub fn query_input(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.query_input = value;
        self
    }
    pub fn request_id(mut self, value: Patch<String>) -> Self {
        self.request_id = value;
        self
    }
    pub fn status(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentSearchResponseHeaderModel> {
        Ok(IncidentSearchResponseHeaderModel {
            cache_operation: self.cache_operation,
            created_at: self.created_at,
            data_count: self.data_count,
            field_list: self.field_list,
            is_resource_data_overridden: self.is_resource_data_overridden,
            name: self.name,
            pagination: self.pagination,
            query_input: self.query_input,
            request_id: self.request_id,
            status: self.status,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IncidentSearchResponseHeaderModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentSearchResponseHeaderModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentSearchResponseHeaderModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentSearchResponseHeaderModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.IncidentSearchResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentSearchResponseModel {
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<IncidentModel>>,
    #[serde(rename = "header")]
    pub header: IncidentSearchResponseHeaderModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentSearchResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "header"];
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
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        map.serialize_entry("header", &self.header)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentSearchResponseModel {
    pub fn builder() -> IncidentSearchResponseModelBuilder {
        <IncidentSearchResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IncidentSearchResponseModelBuilder {
    data: Optional<Vec<IncidentModel>>,
    header: Option<IncidentSearchResponseHeaderModel>,
    extensions: Extensions<JsonValue>,
}
impl IncidentSearchResponseModelBuilder {
    pub fn data(mut self, value: Optional<Vec<IncidentModel>>) -> Self {
        self.data = value;
        self
    }
    pub fn header(mut self, value: IncidentSearchResponseHeaderModel) -> Self {
        self.header = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentSearchResponseModel> {
        Ok(IncidentSearchResponseModel {
            data: self.data,
            header: self
                .header
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IncidentSearchResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentSearchResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentSearchResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentSearchResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.incidents.incidents.PaginationModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PaginationModel {
    #[serde(rename = "order_by", default)]
    pub order_by: Patch<Vec<TypedMap<String>>>,
    #[serde(rename = "page_number", default)]
    pub page_number: Optional<i64>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PaginationModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["order_by", "page_number", "page_size"];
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
        if !self.order_by.is_unset() {
            map.serialize_entry("order_by", &self.order_by)?;
        }
        if !self.page_number.is_unset() {
            map.serialize_entry("page_number", &self.page_number)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PaginationModel {
    pub fn builder() -> PaginationModelBuilder {
        <PaginationModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PaginationModelBuilder {
    order_by: Patch<Vec<TypedMap<String>>>,
    page_number: Optional<i64>,
    page_size: Optional<i64>,
    extensions: Extensions<JsonValue>,
}
impl PaginationModelBuilder {
    pub fn order_by(mut self, value: Patch<Vec<TypedMap<String>>>) -> Self {
        self.order_by = value;
        self
    }
    pub fn page_number(mut self, value: Optional<i64>) -> Self {
        self.page_number = value;
        self
    }
    pub fn page_size(mut self, value: Optional<i64>) -> Self {
        self.page_size = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PaginationModel> {
        Ok(PaginationModel {
            order_by: self.order_by,
            page_number: self.page_number,
            page_size: self.page_size,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PaginationModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PaginationModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PaginationModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PaginationModel([REDACTED])")
    }
}
