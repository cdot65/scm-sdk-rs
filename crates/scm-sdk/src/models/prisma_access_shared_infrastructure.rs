//! Native typed contracts for Prisma Access Shared Infrastructure Settings
//! (`/config/deployment/v1/shared-infrastructure-settings`), derived from pinned
//! `pan.dev` OpenAPI `deployment-services.yaml`.

use super::support::Extensions;
use crate::data::{JsonValue, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;

/// Response model for Prisma Access Shared Infrastructure Settings
/// (`GET` / `PUT /config/deployment/v1/shared-infrastructure-settings`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SharedInfrastructureSettingsResponseModel {
    /// Read-only folder containing the shared infrastructure settings (typically `"Shared"`).
    #[serde(rename = "folder", default)]
    pub folder: Optional<String>,
    /// Infrastructure BGP autonomous system number.
    #[serde(rename = "infra_bgp_as", default)]
    pub infra_bgp_as: Optional<String>,
    /// IPv4 infrastructure subnet CIDR.
    #[serde(rename = "infrastructure_subnet", default)]
    pub infrastructure_subnet: Optional<String>,
    /// Whether IPv6 is enabled for shared infrastructure.
    #[serde(rename = "ipv6", default)]
    pub ipv6: Optional<bool>,
    /// IPv6 infrastructure subnet CIDR.
    #[serde(rename = "infrastructure_subnet_ipv6", default)]
    pub infrastructure_subnet_ipv6: Optional<String>,
    /// Tunnel monitor IP address.
    #[serde(rename = "tunnel_monitor_ip_address", default)]
    pub tunnel_monitor_ip_address: Optional<String>,
    /// Captive portal redirect IP address.
    #[serde(rename = "captive_portal_redirect_ip_address", default)]
    pub captive_portal_redirect_ip_address: Optional<String>,
    /// Loopback IP addresses allocated to shared infrastructure.
    #[serde(rename = "loopback_ips", default)]
    pub loopback_ips: Optional<Vec<String>>,
    /// Egress IP notification webhook URL.
    #[serde(rename = "egress_ip_notification_url", default)]
    pub egress_ip_notification_url: Optional<String>,
    /// Egress IP notification API key (redacted in `Debug` output).
    #[serde(rename = "api_key", default)]
    pub api_key: Optional<String>,
    /// CIDR blocks for connector-to-connector communication (up to 100 entries).
    #[serde(rename = "connector-connector-blocks", default)]
    pub connector_connector_blocks: Optional<Vec<String>>,
    /// CIDR blocks for connector-to-application communication (up to 100 entries).
    #[serde(rename = "connector-application-blocks", default)]
    pub connector_application_blocks: Optional<Vec<String>>,
    /// Unknown wire fields preserved losslessly.
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}

impl Serialize for SharedInfrastructureSettingsResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "folder",
            "infra_bgp_as",
            "infrastructure_subnet",
            "ipv6",
            "infrastructure_subnet_ipv6",
            "tunnel_monitor_ip_address",
            "captive_portal_redirect_ip_address",
            "loopback_ips",
            "egress_ip_notification_url",
            "api_key",
            "connector-connector-blocks",
            "connector-application-blocks",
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
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.infra_bgp_as.is_unset() {
            map.serialize_entry("infra_bgp_as", &self.infra_bgp_as)?;
        }
        if !self.infrastructure_subnet.is_unset() {
            map.serialize_entry("infrastructure_subnet", &self.infrastructure_subnet)?;
        }
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        if !self.infrastructure_subnet_ipv6.is_unset() {
            map.serialize_entry(
                "infrastructure_subnet_ipv6",
                &self.infrastructure_subnet_ipv6,
            )?;
        }
        if !self.tunnel_monitor_ip_address.is_unset() {
            map.serialize_entry("tunnel_monitor_ip_address", &self.tunnel_monitor_ip_address)?;
        }
        if !self.captive_portal_redirect_ip_address.is_unset() {
            map.serialize_entry(
                "captive_portal_redirect_ip_address",
                &self.captive_portal_redirect_ip_address,
            )?;
        }
        if !self.loopback_ips.is_unset() {
            map.serialize_entry("loopback_ips", &self.loopback_ips)?;
        }
        if !self.egress_ip_notification_url.is_unset() {
            map.serialize_entry(
                "egress_ip_notification_url",
                &self.egress_ip_notification_url,
            )?;
        }
        if !self.api_key.is_unset() {
            map.serialize_entry("api_key", &self.api_key)?;
        }
        if !self.connector_connector_blocks.is_unset() {
            map.serialize_entry(
                "connector-connector-blocks",
                &self.connector_connector_blocks,
            )?;
        }
        if !self.connector_application_blocks.is_unset() {
            map.serialize_entry(
                "connector-application-blocks",
                &self.connector_application_blocks,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

impl SharedInfrastructureSettingsResponseModel {
    /// Start building a [`SharedInfrastructureSettingsResponseModel`].
    pub fn builder() -> SharedInfrastructureSettingsResponseModelBuilder {
        <SharedInfrastructureSettingsResponseModelBuilder as Default>::default()
    }
}

/// Builder for [`SharedInfrastructureSettingsResponseModel`].
#[derive(Default)]
pub struct SharedInfrastructureSettingsResponseModelBuilder {
    folder: Optional<String>,
    infra_bgp_as: Optional<String>,
    infrastructure_subnet: Optional<String>,
    ipv6: Optional<bool>,
    infrastructure_subnet_ipv6: Optional<String>,
    tunnel_monitor_ip_address: Optional<String>,
    captive_portal_redirect_ip_address: Optional<String>,
    loopback_ips: Optional<Vec<String>>,
    egress_ip_notification_url: Optional<String>,
    api_key: Optional<String>,
    connector_connector_blocks: Optional<Vec<String>>,
    connector_application_blocks: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}

impl SharedInfrastructureSettingsResponseModelBuilder {
    pub fn folder(mut self, value: Optional<String>) -> Self {
        self.folder = value;
        self
    }

    pub fn infra_bgp_as(mut self, value: Optional<String>) -> Self {
        self.infra_bgp_as = value;
        self
    }

    pub fn infrastructure_subnet(mut self, value: Optional<String>) -> Self {
        self.infrastructure_subnet = value;
        self
    }

    pub fn ipv6(mut self, value: Optional<bool>) -> Self {
        self.ipv6 = value;
        self
    }

    pub fn infrastructure_subnet_ipv6(mut self, value: Optional<String>) -> Self {
        self.infrastructure_subnet_ipv6 = value;
        self
    }

    pub fn tunnel_monitor_ip_address(mut self, value: Optional<String>) -> Self {
        self.tunnel_monitor_ip_address = value;
        self
    }

    pub fn captive_portal_redirect_ip_address(mut self, value: Optional<String>) -> Self {
        self.captive_portal_redirect_ip_address = value;
        self
    }

    pub fn loopback_ips(mut self, value: Optional<Vec<String>>) -> Self {
        self.loopback_ips = value;
        self
    }

    pub fn egress_ip_notification_url(mut self, value: Optional<String>) -> Self {
        self.egress_ip_notification_url = value;
        self
    }

    pub fn api_key(mut self, value: Optional<String>) -> Self {
        self.api_key = value;
        self
    }

    pub fn connector_connector_blocks(mut self, value: Optional<Vec<String>>) -> Self {
        self.connector_connector_blocks = value;
        self
    }

    pub fn connector_application_blocks(mut self, value: Optional<Vec<String>>) -> Self {
        self.connector_application_blocks = value;
        self
    }

    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    pub fn build(self) -> crate::Result<SharedInfrastructureSettingsResponseModel> {
        Ok(SharedInfrastructureSettingsResponseModel {
            folder: self.folder,
            infra_bgp_as: self.infra_bgp_as,
            infrastructure_subnet: self.infrastructure_subnet,
            ipv6: self.ipv6,
            infrastructure_subnet_ipv6: self.infrastructure_subnet_ipv6,
            tunnel_monitor_ip_address: self.tunnel_monitor_ip_address,
            captive_portal_redirect_ip_address: self.captive_portal_redirect_ip_address,
            loopback_ips: self.loopback_ips,
            egress_ip_notification_url: self.egress_ip_notification_url,
            api_key: self.api_key,
            connector_connector_blocks: self.connector_connector_blocks,
            connector_application_blocks: self.connector_application_blocks,
            extensions: self.extensions,
        })
    }
}

impl fmt::Debug for SharedInfrastructureSettingsResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SharedInfrastructureSettingsResponseModelBuilder([REDACTED])")
    }
}

impl fmt::Debug for SharedInfrastructureSettingsResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SharedInfrastructureSettingsResponseModel([REDACTED])")
    }
}

/// Update payload for Prisma Access Shared Infrastructure Settings
/// (`PUT /config/deployment/v1/shared-infrastructure-settings`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SharedInfrastructureSettingsUpdateModel {
    /// IPv4 infrastructure subnet CIDR.
    #[serde(rename = "infrastructure_subnet", default)]
    pub infrastructure_subnet: Patch<String>,
    /// IPv6 infrastructure subnet CIDR.
    #[serde(rename = "infrastructure_subnet_ipv6", default)]
    pub infrastructure_subnet_ipv6: Patch<String>,
    /// Infrastructure BGP autonomous system number.
    #[serde(rename = "infra_bgp_as", default)]
    pub infra_bgp_as: Patch<String>,
    /// Egress IP notification webhook URL.
    #[serde(rename = "egress_ip_notification_url", default)]
    pub egress_ip_notification_url: Patch<String>,
    /// CIDR blocks for connector-to-connector communication (up to 100 entries).
    #[serde(rename = "connector-connector-blocks", default)]
    pub connector_connector_blocks: Patch<Vec<String>>,
    /// CIDR blocks for connector-to-application communication (up to 100 entries).
    #[serde(rename = "connector-application-blocks", default)]
    pub connector_application_blocks: Patch<Vec<String>>,
    /// Additional forward-compatible wire fields.
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}

impl Serialize for SharedInfrastructureSettingsUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "infrastructure_subnet",
            "infrastructure_subnet_ipv6",
            "infra_bgp_as",
            "egress_ip_notification_url",
            "connector-connector-blocks",
            "connector-application-blocks",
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
        if !self.infrastructure_subnet.is_unset() {
            map.serialize_entry("infrastructure_subnet", &self.infrastructure_subnet)?;
        }
        if !self.infrastructure_subnet_ipv6.is_unset() {
            map.serialize_entry(
                "infrastructure_subnet_ipv6",
                &self.infrastructure_subnet_ipv6,
            )?;
        }
        if !self.infra_bgp_as.is_unset() {
            map.serialize_entry("infra_bgp_as", &self.infra_bgp_as)?;
        }
        if !self.egress_ip_notification_url.is_unset() {
            map.serialize_entry(
                "egress_ip_notification_url",
                &self.egress_ip_notification_url,
            )?;
        }
        if !self.connector_connector_blocks.is_unset() {
            map.serialize_entry(
                "connector-connector-blocks",
                &self.connector_connector_blocks,
            )?;
        }
        if !self.connector_application_blocks.is_unset() {
            map.serialize_entry(
                "connector-application-blocks",
                &self.connector_application_blocks,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

impl SharedInfrastructureSettingsUpdateModel {
    /// Start building a [`SharedInfrastructureSettingsUpdateModel`].
    pub fn builder() -> SharedInfrastructureSettingsUpdateModelBuilder {
        <SharedInfrastructureSettingsUpdateModelBuilder as Default>::default()
    }
}

/// Builder for [`SharedInfrastructureSettingsUpdateModel`].
#[derive(Default)]
pub struct SharedInfrastructureSettingsUpdateModelBuilder {
    infrastructure_subnet: Patch<String>,
    infrastructure_subnet_ipv6: Patch<String>,
    infra_bgp_as: Patch<String>,
    egress_ip_notification_url: Patch<String>,
    connector_connector_blocks: Patch<Vec<String>>,
    connector_application_blocks: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}

impl SharedInfrastructureSettingsUpdateModelBuilder {
    pub fn infrastructure_subnet(mut self, value: Patch<String>) -> Self {
        self.infrastructure_subnet = value;
        self
    }

    pub fn infrastructure_subnet_ipv6(mut self, value: Patch<String>) -> Self {
        self.infrastructure_subnet_ipv6 = value;
        self
    }

    pub fn infra_bgp_as(mut self, value: Patch<String>) -> Self {
        self.infra_bgp_as = value;
        self
    }

    pub fn egress_ip_notification_url(mut self, value: Patch<String>) -> Self {
        self.egress_ip_notification_url = value;
        self
    }

    pub fn connector_connector_blocks(mut self, value: Patch<Vec<String>>) -> Self {
        self.connector_connector_blocks = value;
        self
    }

    pub fn connector_application_blocks(mut self, value: Patch<Vec<String>>) -> Self {
        self.connector_application_blocks = value;
        self
    }

    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }

    pub fn build(self) -> crate::Result<SharedInfrastructureSettingsUpdateModel> {
        Ok(SharedInfrastructureSettingsUpdateModel {
            infrastructure_subnet: self.infrastructure_subnet,
            infrastructure_subnet_ipv6: self.infrastructure_subnet_ipv6,
            infra_bgp_as: self.infra_bgp_as,
            egress_ip_notification_url: self.egress_ip_notification_url,
            connector_connector_blocks: self.connector_connector_blocks,
            connector_application_blocks: self.connector_application_blocks,
            extensions: self.extensions,
        })
    }
}

impl fmt::Debug for SharedInfrastructureSettingsUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SharedInfrastructureSettingsUpdateModelBuilder([REDACTED])")
    }
}

impl fmt::Debug for SharedInfrastructureSettingsUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SharedInfrastructureSettingsUpdateModel([REDACTED])")
    }
}
