//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.deployment.network_locations`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.network_locations.NetworkLocationModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NetworkLocationModel {
    #[serde(rename = "aggregate_region", default)]
    pub aggregate_region: Patch<String>,
    #[serde(rename = "continent", default)]
    pub continent: Patch<String>,
    #[serde(rename = "display")]
    pub display: String,
    #[serde(rename = "latitude", default)]
    pub latitude: Patch<FiniteNumber>,
    #[serde(rename = "longitude", default)]
    pub longitude: Patch<FiniteNumber>,
    #[serde(rename = "region", default)]
    pub region: Patch<String>,
    #[serde(rename = "value")]
    pub value: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NetworkLocationModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aggregate_region",
            "continent",
            "display",
            "latitude",
            "longitude",
            "region",
            "value",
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
        if !self.aggregate_region.is_unset() {
            map.serialize_entry("aggregate_region", &self.aggregate_region)?;
        }
        if !self.continent.is_unset() {
            map.serialize_entry("continent", &self.continent)?;
        }
        map.serialize_entry("display", &self.display)?;
        if !self.latitude.is_unset() {
            map.serialize_entry("latitude", &self.latitude)?;
        }
        if !self.longitude.is_unset() {
            map.serialize_entry("longitude", &self.longitude)?;
        }
        if !self.region.is_unset() {
            map.serialize_entry("region", &self.region)?;
        }
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NetworkLocationModel {
    pub fn builder() -> NetworkLocationModelBuilder {
        <NetworkLocationModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NetworkLocationModelBuilder {
    aggregate_region: Patch<String>,
    continent: Patch<String>,
    display: Option<String>,
    latitude: Patch<FiniteNumber>,
    longitude: Patch<FiniteNumber>,
    region: Patch<String>,
    value: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl NetworkLocationModelBuilder {
    pub fn aggregate_region(mut self, value: Patch<String>) -> Self {
        self.aggregate_region = value;
        self
    }
    pub fn continent(mut self, value: Patch<String>) -> Self {
        self.continent = value;
        self
    }
    pub fn display(mut self, value: String) -> Self {
        self.display = Some(value);
        self
    }
    pub fn latitude(mut self, value: Patch<FiniteNumber>) -> Self {
        self.latitude = value;
        self
    }
    pub fn longitude(mut self, value: Patch<FiniteNumber>) -> Self {
        self.longitude = value;
        self
    }
    pub fn region(mut self, value: Patch<String>) -> Self {
        self.region = value;
        self
    }
    pub fn value(mut self, value: String) -> Self {
        self.value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NetworkLocationModel> {
        Ok(NetworkLocationModel {
            aggregate_region: self.aggregate_region,
            continent: self.continent,
            display: self
                .display
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            latitude: self.latitude,
            longitude: self.longitude,
            region: self.region,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NetworkLocationModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkLocationModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NetworkLocationModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkLocationModel([REDACTED])")
    }
}
