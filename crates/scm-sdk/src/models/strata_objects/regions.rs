//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.regions`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.regions.GeoLocation`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GeoLocation {
    #[serde(rename = "latitude")]
    pub latitude: FiniteNumber,
    #[serde(rename = "longitude")]
    pub longitude: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GeoLocation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["latitude", "longitude"];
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
        map.serialize_entry("latitude", &self.latitude)?;
        map.serialize_entry("longitude", &self.longitude)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GeoLocation {
    pub fn builder() -> GeoLocationBuilder {
        <GeoLocationBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GeoLocationBuilder {
    latitude: Option<FiniteNumber>,
    longitude: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GeoLocationBuilder {
    pub fn latitude(mut self, value: FiniteNumber) -> Self {
        self.latitude = Some(value);
        self
    }
    pub fn longitude(mut self, value: FiniteNumber) -> Self {
        self.longitude = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GeoLocation> {
        Ok(GeoLocation {
            latitude: self
                .latitude
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            longitude: self
                .longitude
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GeoLocationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GeoLocationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GeoLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GeoLocation([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.regions.RegionBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegionBaseModel {
    #[serde(rename = "address", default)]
    pub address: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "geo_location", default)]
    pub geo_location: Patch<GeoLocation>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegionBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "address",
            "description",
            "device",
            "folder",
            "geo_location",
            "name",
            "snippet",
            "tag",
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
        if !self.address.is_unset() {
            map.serialize_entry("address", &self.address)?;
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
        if !self.geo_location.is_unset() {
            map.serialize_entry("geo_location", &self.geo_location)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegionBaseModel {
    pub fn builder() -> RegionBaseModelBuilder {
        <RegionBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegionBaseModelBuilder {
    address: Patch<Vec<String>>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    geo_location: Patch<GeoLocation>,
    name: Option<String>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl RegionBaseModelBuilder {
    pub fn address(mut self, value: Patch<Vec<String>>) -> Self {
        self.address = value;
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
    pub fn geo_location(mut self, value: Patch<GeoLocation>) -> Self {
        self.geo_location = value;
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
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegionBaseModel> {
        Ok(RegionBaseModel {
            address: self.address,
            description: self.description,
            device: self.device,
            folder: self.folder,
            geo_location: self.geo_location,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegionBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegionBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.regions.RegionCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegionCreateModel {
    #[serde(rename = "address", default)]
    pub address: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "geo_location", default)]
    pub geo_location: Patch<GeoLocation>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegionCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "address",
            "description",
            "device",
            "folder",
            "geo_location",
            "name",
            "snippet",
            "tag",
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
        if !self.address.is_unset() {
            map.serialize_entry("address", &self.address)?;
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
        if !self.geo_location.is_unset() {
            map.serialize_entry("geo_location", &self.geo_location)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegionCreateModel {
    pub fn builder() -> RegionCreateModelBuilder {
        <RegionCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegionCreateModelBuilder {
    address: Patch<Vec<String>>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    geo_location: Patch<GeoLocation>,
    name: Option<String>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl RegionCreateModelBuilder {
    pub fn address(mut self, value: Patch<Vec<String>>) -> Self {
        self.address = value;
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
    pub fn geo_location(mut self, value: Patch<GeoLocation>) -> Self {
        self.geo_location = value;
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
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegionCreateModel> {
        Ok(RegionCreateModel {
            address: self.address,
            description: self.description,
            device: self.device,
            folder: self.folder,
            geo_location: self.geo_location,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegionCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegionCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.regions.RegionResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegionResponseModel {
    #[serde(rename = "address", default)]
    pub address: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "geo_location", default)]
    pub geo_location: Patch<GeoLocation>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegionResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "address",
            "description",
            "device",
            "folder",
            "geo_location",
            "id",
            "name",
            "snippet",
            "tag",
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
        if !self.address.is_unset() {
            map.serialize_entry("address", &self.address)?;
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
        if !self.geo_location.is_unset() {
            map.serialize_entry("geo_location", &self.geo_location)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegionResponseModel {
    pub fn builder() -> RegionResponseModelBuilder {
        <RegionResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegionResponseModelBuilder {
    address: Patch<Vec<String>>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    geo_location: Patch<GeoLocation>,
    id: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl RegionResponseModelBuilder {
    pub fn address(mut self, value: Patch<Vec<String>>) -> Self {
        self.address = value;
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
    pub fn geo_location(mut self, value: Patch<GeoLocation>) -> Self {
        self.geo_location = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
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
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegionResponseModel> {
        Ok(RegionResponseModel {
            address: self.address,
            description: self.description,
            device: self.device,
            folder: self.folder,
            geo_location: self.geo_location,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegionResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegionResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.regions.RegionUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegionUpdateModel {
    #[serde(rename = "address", default)]
    pub address: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "geo_location", default)]
    pub geo_location: Patch<GeoLocation>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegionUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "address",
            "description",
            "device",
            "folder",
            "geo_location",
            "id",
            "name",
            "snippet",
            "tag",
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
        if !self.address.is_unset() {
            map.serialize_entry("address", &self.address)?;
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
        if !self.geo_location.is_unset() {
            map.serialize_entry("geo_location", &self.geo_location)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegionUpdateModel {
    pub fn builder() -> RegionUpdateModelBuilder {
        <RegionUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegionUpdateModelBuilder {
    address: Patch<Vec<String>>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    geo_location: Patch<GeoLocation>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl RegionUpdateModelBuilder {
    pub fn address(mut self, value: Patch<Vec<String>>) -> Self {
        self.address = value;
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
    pub fn geo_location(mut self, value: Patch<GeoLocation>) -> Self {
        self.geo_location = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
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
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegionUpdateModel> {
        Ok(RegionUpdateModel {
            address: self.address,
            description: self.description,
            device: self.device,
            folder: self.folder,
            geo_location: self.geo_location,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegionUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegionUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionUpdateModel([REDACTED])")
    }
}
