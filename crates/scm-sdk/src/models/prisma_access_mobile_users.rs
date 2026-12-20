//! Native typed contracts for Prisma Access Mobile Users locations
//! (`/sse/config/v1/mobile-agent/locations`) and GlobalProtect enablement
//! (`/sse/config/v1/mobile-agent/enable`), derived from pinned `pan.dev` OpenAPI
//! `mobile-agent.yaml`.

use super::support::Extensions;
use crate::data::{JsonValue, Optional};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;

/// Typed models for `/sse/config/v1/mobile-agent/locations`.
pub mod mobile_users_locations {
    use super::*;

    /// Single region entry inside [`MobileUsersLocationsModel`].
    #[derive(Clone, PartialEq, Deserialize)]
    #[non_exhaustive]
    pub struct MobileUsersLocationRegion {
        /// Region name (for example `"us-east"`).
        #[serde(rename = "name", default)]
        pub name: Optional<String>,
        /// Selected Prisma Access location identifiers within this region.
        #[serde(rename = "locations", default)]
        pub locations: Optional<Vec<String>>,
        /// Unknown wire fields preserved losslessly.
        #[serde(flatten)]
        pub extensions: Extensions<JsonValue>,
    }

    impl Serialize for MobileUsersLocationRegion {
        fn serialize<S: serde::Serializer>(
            &self,
            serializer: S,
        ) -> std::result::Result<S::Ok, S::Error> {
            const KNOWN: &[&str] = &["name", "locations"];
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
            if !self.locations.is_unset() {
                map.serialize_entry("locations", &self.locations)?;
            }
            for (key, value) in self.extensions.iter() {
                map.serialize_entry(key, value)?;
            }
            map.end()
        }
    }

    impl MobileUsersLocationRegion {
        /// Start building a [`MobileUsersLocationRegion`].
        pub fn builder() -> MobileUsersLocationRegionBuilder {
            <MobileUsersLocationRegionBuilder as Default>::default()
        }
    }

    /// Builder for [`MobileUsersLocationRegion`].
    #[derive(Default)]
    pub struct MobileUsersLocationRegionBuilder {
        name: Optional<String>,
        locations: Optional<Vec<String>>,
        extensions: Extensions<JsonValue>,
    }

    impl MobileUsersLocationRegionBuilder {
        pub fn name(mut self, value: Optional<String>) -> Self {
            self.name = value;
            self
        }

        pub fn locations(mut self, value: Optional<Vec<String>>) -> Self {
            self.locations = value;
            self
        }

        pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
            self.extensions.insert(key.into(), value);
            self
        }

        pub fn build(self) -> crate::Result<MobileUsersLocationRegion> {
            Ok(MobileUsersLocationRegion {
                name: self.name,
                locations: self.locations,
                extensions: self.extensions,
            })
        }
    }

    impl fmt::Debug for MobileUsersLocationRegionBuilder {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("MobileUsersLocationRegionBuilder([REDACTED])")
        }
    }

    impl fmt::Debug for MobileUsersLocationRegion {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("MobileUsersLocationRegion([REDACTED])")
        }
    }

    /// Request and response payload for GlobalProtect Mobile Users locations
    /// (`GET` / `PUT /sse/config/v1/mobile-agent/locations`).
    #[derive(Clone, PartialEq, Deserialize)]
    #[non_exhaustive]
    pub struct MobileUsersLocationsModel {
        /// Regions and their selected Prisma Access locations.
        #[serde(rename = "region", default)]
        pub region: Optional<Vec<MobileUsersLocationRegion>>,
        /// Unknown wire fields preserved losslessly.
        #[serde(flatten)]
        pub extensions: Extensions<JsonValue>,
    }

    impl Serialize for MobileUsersLocationsModel {
        fn serialize<S: serde::Serializer>(
            &self,
            serializer: S,
        ) -> std::result::Result<S::Ok, S::Error> {
            const KNOWN: &[&str] = &["region"];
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
            if !self.region.is_unset() {
                map.serialize_entry("region", &self.region)?;
            }
            for (key, value) in self.extensions.iter() {
                map.serialize_entry(key, value)?;
            }
            map.end()
        }
    }

    impl MobileUsersLocationsModel {
        /// Start building a [`MobileUsersLocationsModel`].
        pub fn builder() -> MobileUsersLocationsModelBuilder {
            <MobileUsersLocationsModelBuilder as Default>::default()
        }
    }

    /// Builder for [`MobileUsersLocationsModel`].
    #[derive(Default)]
    pub struct MobileUsersLocationsModelBuilder {
        region: Optional<Vec<MobileUsersLocationRegion>>,
        extensions: Extensions<JsonValue>,
    }

    impl MobileUsersLocationsModelBuilder {
        pub fn region(mut self, value: Optional<Vec<MobileUsersLocationRegion>>) -> Self {
            self.region = value;
            self
        }

        pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
            self.extensions.insert(key.into(), value);
            self
        }

        pub fn build(self) -> crate::Result<MobileUsersLocationsModel> {
            Ok(MobileUsersLocationsModel {
                region: self.region,
                extensions: self.extensions,
            })
        }
    }

    impl fmt::Debug for MobileUsersLocationsModelBuilder {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("MobileUsersLocationsModelBuilder([REDACTED])")
        }
    }

    impl fmt::Debug for MobileUsersLocationsModel {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("MobileUsersLocationsModel([REDACTED])")
        }
    }
}

/// Typed models for `/sse/config/v1/mobile-agent/enable`.
pub mod mobile_users_enable {
    use super::*;

    /// GlobalProtect Mobile Users enablement status
    /// (`GET` / `POST /sse/config/v1/mobile-agent/enable`).
    #[derive(Clone, PartialEq, Deserialize)]
    #[non_exhaustive]
    pub struct MobileUsersEnableStatus {
        /// Whether GlobalProtect Mobile Users has been enabled on the tenant.
        #[serde(rename = "enabled")]
        pub enabled: bool,
        /// Unknown wire fields preserved losslessly.
        #[serde(flatten)]
        pub extensions: Extensions<JsonValue>,
    }

    impl Serialize for MobileUsersEnableStatus {
        fn serialize<S: serde::Serializer>(
            &self,
            serializer: S,
        ) -> std::result::Result<S::Ok, S::Error> {
            const KNOWN: &[&str] = &["enabled"];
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
            map.serialize_entry("enabled", &self.enabled)?;
            for (key, value) in self.extensions.iter() {
                map.serialize_entry(key, value)?;
            }
            map.end()
        }
    }

    impl MobileUsersEnableStatus {
        /// Start building a [`MobileUsersEnableStatus`].
        pub fn builder() -> MobileUsersEnableStatusBuilder {
            <MobileUsersEnableStatusBuilder as Default>::default()
        }
    }

    /// Builder for [`MobileUsersEnableStatus`].
    #[derive(Default)]
    pub struct MobileUsersEnableStatusBuilder {
        enabled: Option<bool>,
        extensions: Extensions<JsonValue>,
    }

    impl MobileUsersEnableStatusBuilder {
        pub fn enabled(mut self, value: bool) -> Self {
            self.enabled = Some(value);
            self
        }

        pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
            self.extensions.insert(key.into(), value);
            self
        }

        pub fn build(self) -> crate::Result<MobileUsersEnableStatus> {
            Ok(MobileUsersEnableStatus {
                enabled: self
                    .enabled
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            })
        }
    }

    impl fmt::Debug for MobileUsersEnableStatusBuilder {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("MobileUsersEnableStatusBuilder([REDACTED])")
        }
    }

    impl fmt::Debug for MobileUsersEnableStatus {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("MobileUsersEnableStatus([REDACTED])")
        }
    }
}
