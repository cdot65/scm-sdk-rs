//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.deployment.bandwidth_allocations`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bandwidth_allocations.BandwidthAllocationBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BandwidthAllocationBaseModel {
    #[serde(rename = "allocated_bandwidth")]
    pub allocated_bandwidth: FiniteNumber,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "qos", default)]
    pub qos: Patch<QosModel>,
    #[serde(rename = "spn_name_list", default)]
    pub spn_name_list: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BandwidthAllocationBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allocated_bandwidth", "name", "qos", "spn_name_list"];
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
        map.serialize_entry("allocated_bandwidth", &self.allocated_bandwidth)?;
        map.serialize_entry("name", &self.name)?;
        if !self.qos.is_unset() {
            map.serialize_entry("qos", &self.qos)?;
        }
        if !self.spn_name_list.is_unset() {
            map.serialize_entry("spn_name_list", &self.spn_name_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BandwidthAllocationBaseModel {
    pub fn builder() -> BandwidthAllocationBaseModelBuilder {
        <BandwidthAllocationBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BandwidthAllocationBaseModelBuilder {
    allocated_bandwidth: Option<FiniteNumber>,
    name: Option<String>,
    qos: Patch<QosModel>,
    spn_name_list: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl BandwidthAllocationBaseModelBuilder {
    pub fn allocated_bandwidth(mut self, value: FiniteNumber) -> Self {
        self.allocated_bandwidth = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn qos(mut self, value: Patch<QosModel>) -> Self {
        self.qos = value;
        self
    }
    pub fn spn_name_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.spn_name_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BandwidthAllocationBaseModel> {
        Ok(BandwidthAllocationBaseModel {
            allocated_bandwidth: self
                .allocated_bandwidth
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            qos: self.qos,
            spn_name_list: self.spn_name_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BandwidthAllocationBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BandwidthAllocationBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bandwidth_allocations.BandwidthAllocationCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BandwidthAllocationCreateModel {
    #[serde(rename = "allocated_bandwidth")]
    pub allocated_bandwidth: FiniteNumber,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "qos", default)]
    pub qos: Patch<QosModel>,
    #[serde(rename = "spn_name_list", default)]
    pub spn_name_list: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BandwidthAllocationCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allocated_bandwidth", "name", "qos", "spn_name_list"];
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
        map.serialize_entry("allocated_bandwidth", &self.allocated_bandwidth)?;
        map.serialize_entry("name", &self.name)?;
        if !self.qos.is_unset() {
            map.serialize_entry("qos", &self.qos)?;
        }
        if !self.spn_name_list.is_unset() {
            map.serialize_entry("spn_name_list", &self.spn_name_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BandwidthAllocationCreateModel {
    pub fn builder() -> BandwidthAllocationCreateModelBuilder {
        <BandwidthAllocationCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BandwidthAllocationCreateModelBuilder {
    allocated_bandwidth: Option<FiniteNumber>,
    name: Option<String>,
    qos: Patch<QosModel>,
    spn_name_list: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl BandwidthAllocationCreateModelBuilder {
    pub fn allocated_bandwidth(mut self, value: FiniteNumber) -> Self {
        self.allocated_bandwidth = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn qos(mut self, value: Patch<QosModel>) -> Self {
        self.qos = value;
        self
    }
    pub fn spn_name_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.spn_name_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BandwidthAllocationCreateModel> {
        Ok(BandwidthAllocationCreateModel {
            allocated_bandwidth: self
                .allocated_bandwidth
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            qos: self.qos,
            spn_name_list: self.spn_name_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BandwidthAllocationCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BandwidthAllocationCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bandwidth_allocations.BandwidthAllocationListResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BandwidthAllocationListResponseModel {
    #[serde(rename = "data")]
    pub data: Vec<BandwidthAllocationResponseModel>,
    #[serde(rename = "limit", default)]
    pub limit: Optional<i64>,
    #[serde(rename = "offset", default)]
    pub offset: Optional<i64>,
    #[serde(rename = "total")]
    pub total: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BandwidthAllocationListResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "limit", "offset", "total"];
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
        map.serialize_entry("data", &self.data)?;
        if !self.limit.is_unset() {
            map.serialize_entry("limit", &self.limit)?;
        }
        if !self.offset.is_unset() {
            map.serialize_entry("offset", &self.offset)?;
        }
        map.serialize_entry("total", &self.total)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BandwidthAllocationListResponseModel {
    pub fn builder() -> BandwidthAllocationListResponseModelBuilder {
        <BandwidthAllocationListResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BandwidthAllocationListResponseModelBuilder {
    data: Option<Vec<BandwidthAllocationResponseModel>>,
    limit: Optional<i64>,
    offset: Optional<i64>,
    total: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl BandwidthAllocationListResponseModelBuilder {
    pub fn data(mut self, value: Vec<BandwidthAllocationResponseModel>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn limit(mut self, value: Optional<i64>) -> Self {
        self.limit = value;
        self
    }
    pub fn offset(mut self, value: Optional<i64>) -> Self {
        self.offset = value;
        self
    }
    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BandwidthAllocationListResponseModel> {
        Ok(BandwidthAllocationListResponseModel {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            limit: self.limit,
            offset: self.offset,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BandwidthAllocationListResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationListResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BandwidthAllocationListResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationListResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bandwidth_allocations.BandwidthAllocationResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BandwidthAllocationResponseModel {
    #[serde(rename = "allocated_bandwidth")]
    pub allocated_bandwidth: FiniteNumber,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "qos", default)]
    pub qos: Patch<QosModel>,
    #[serde(rename = "spn_name_list", default)]
    pub spn_name_list: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BandwidthAllocationResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allocated_bandwidth", "name", "qos", "spn_name_list"];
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
        map.serialize_entry("allocated_bandwidth", &self.allocated_bandwidth)?;
        map.serialize_entry("name", &self.name)?;
        if !self.qos.is_unset() {
            map.serialize_entry("qos", &self.qos)?;
        }
        if !self.spn_name_list.is_unset() {
            map.serialize_entry("spn_name_list", &self.spn_name_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BandwidthAllocationResponseModel {
    pub fn builder() -> BandwidthAllocationResponseModelBuilder {
        <BandwidthAllocationResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BandwidthAllocationResponseModelBuilder {
    allocated_bandwidth: Option<FiniteNumber>,
    name: Option<String>,
    qos: Patch<QosModel>,
    spn_name_list: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl BandwidthAllocationResponseModelBuilder {
    pub fn allocated_bandwidth(mut self, value: FiniteNumber) -> Self {
        self.allocated_bandwidth = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn qos(mut self, value: Patch<QosModel>) -> Self {
        self.qos = value;
        self
    }
    pub fn spn_name_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.spn_name_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BandwidthAllocationResponseModel> {
        Ok(BandwidthAllocationResponseModel {
            allocated_bandwidth: self
                .allocated_bandwidth
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            qos: self.qos,
            spn_name_list: self.spn_name_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BandwidthAllocationResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BandwidthAllocationResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bandwidth_allocations.BandwidthAllocationUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BandwidthAllocationUpdateModel {
    #[serde(rename = "allocated_bandwidth")]
    pub allocated_bandwidth: FiniteNumber,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "qos", default)]
    pub qos: Patch<QosModel>,
    #[serde(rename = "spn_name_list", default)]
    pub spn_name_list: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BandwidthAllocationUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allocated_bandwidth", "name", "qos", "spn_name_list"];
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
        map.serialize_entry("allocated_bandwidth", &self.allocated_bandwidth)?;
        map.serialize_entry("name", &self.name)?;
        if !self.qos.is_unset() {
            map.serialize_entry("qos", &self.qos)?;
        }
        if !self.spn_name_list.is_unset() {
            map.serialize_entry("spn_name_list", &self.spn_name_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BandwidthAllocationUpdateModel {
    pub fn builder() -> BandwidthAllocationUpdateModelBuilder {
        <BandwidthAllocationUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BandwidthAllocationUpdateModelBuilder {
    allocated_bandwidth: Option<FiniteNumber>,
    name: Option<String>,
    qos: Patch<QosModel>,
    spn_name_list: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl BandwidthAllocationUpdateModelBuilder {
    pub fn allocated_bandwidth(mut self, value: FiniteNumber) -> Self {
        self.allocated_bandwidth = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn qos(mut self, value: Patch<QosModel>) -> Self {
        self.qos = value;
        self
    }
    pub fn spn_name_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.spn_name_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BandwidthAllocationUpdateModel> {
        Ok(BandwidthAllocationUpdateModel {
            allocated_bandwidth: self
                .allocated_bandwidth
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            qos: self.qos,
            spn_name_list: self.spn_name_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BandwidthAllocationUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BandwidthAllocationUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BandwidthAllocationUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.bandwidth_allocations.QosModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosModel {
    #[serde(rename = "customized", default)]
    pub customized: Patch<bool>,
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "guaranteed_ratio", default)]
    pub guaranteed_ratio: Patch<FiniteNumber>,
    #[serde(rename = "profile", default)]
    pub profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["customized", "enabled", "guaranteed_ratio", "profile"];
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
        if !self.customized.is_unset() {
            map.serialize_entry("customized", &self.customized)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.guaranteed_ratio.is_unset() {
            map.serialize_entry("guaranteed_ratio", &self.guaranteed_ratio)?;
        }
        if !self.profile.is_unset() {
            map.serialize_entry("profile", &self.profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosModel {
    pub fn builder() -> QosModelBuilder {
        <QosModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosModelBuilder {
    customized: Patch<bool>,
    enabled: Patch<bool>,
    guaranteed_ratio: Patch<FiniteNumber>,
    profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosModelBuilder {
    pub fn customized(mut self, value: Patch<bool>) -> Self {
        self.customized = value;
        self
    }
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn guaranteed_ratio(mut self, value: Patch<FiniteNumber>) -> Self {
        self.guaranteed_ratio = value;
        self
    }
    pub fn profile(mut self, value: Patch<String>) -> Self {
        self.profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QosModel> {
        Ok(QosModel {
            customized: self.customized,
            enabled: self.enabled,
            guaranteed_ratio: self.guaranteed_ratio,
            profile: self.profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosModel([REDACTED])")
    }
}
