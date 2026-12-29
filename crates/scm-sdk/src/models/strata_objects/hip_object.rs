//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.hip_object`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HasMalwareModel {
    #[serde(rename = "no", default)]
    pub no: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "yes", default)]
    pub yes: Patch<HasMalwareYesModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HasMalwareModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["no", "yes"];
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
        if !self.no.is_unset() {
            map.serialize_entry("no", &self.no)?;
        }
        if !self.yes.is_unset() {
            map.serialize_entry("yes", &self.yes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HasMalwareModel {
    pub fn builder() -> HasMalwareModelBuilder {
        <HasMalwareModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HasMalwareModelBuilder {
    no: Patch<TypedMap<JsonValue>>,
    yes: Patch<HasMalwareYesModel>,
    extensions: Extensions<JsonValue>,
}
impl HasMalwareModelBuilder {
    pub fn no(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.no = value;
        self
    }
    pub fn yes(mut self, value: Patch<HasMalwareYesModel>) -> Self {
        self.yes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HasMalwareModel> {
        Ok(HasMalwareModel {
            no: self.no,
            yes: self.yes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HasMalwareModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HasMalwareModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HasMalwareModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HasMalwareModel([REDACTED])")
    }
}

/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HasMalwareYesModel {
    #[serde(rename = "excludes", default)]
    pub excludes: Patch<Vec<MobileApplicationModel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HasMalwareYesModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["excludes"];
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
        if !self.excludes.is_unset() {
            map.serialize_entry("excludes", &self.excludes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HasMalwareYesModel {
    pub fn builder() -> HasMalwareYesModelBuilder {
        <HasMalwareYesModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HasMalwareYesModelBuilder {
    excludes: Patch<Vec<MobileApplicationModel>>,
    extensions: Extensions<JsonValue>,
}
impl HasMalwareYesModelBuilder {
    pub fn excludes(mut self, value: Patch<Vec<MobileApplicationModel>>) -> Self {
        self.excludes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HasMalwareYesModel> {
        Ok(HasMalwareYesModel {
            excludes: self.excludes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HasMalwareYesModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HasMalwareYesModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HasMalwareYesModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HasMalwareYesModel([REDACTED])")
    }
}

/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MissingPatchesSeverityModel {
    #[serde(rename = "greater_equal", default)]
    pub greater_equal: Patch<i64>,
    #[serde(rename = "greater_than", default)]
    pub greater_than: Patch<i64>,
    #[serde(rename = "is", default)]
    pub is: Patch<i64>,
    #[serde(rename = "is_not", default)]
    pub is_not: Patch<i64>,
    #[serde(rename = "less_equal", default)]
    pub less_equal: Patch<i64>,
    #[serde(rename = "less_than", default)]
    pub less_than: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MissingPatchesSeverityModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "greater_equal",
            "greater_than",
            "is",
            "is_not",
            "less_equal",
            "less_than",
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
        if !self.greater_equal.is_unset() {
            map.serialize_entry("greater_equal", &self.greater_equal)?;
        }
        if !self.greater_than.is_unset() {
            map.serialize_entry("greater_than", &self.greater_than)?;
        }
        if !self.is.is_unset() {
            map.serialize_entry("is", &self.is)?;
        }
        if !self.is_not.is_unset() {
            map.serialize_entry("is_not", &self.is_not)?;
        }
        if !self.less_equal.is_unset() {
            map.serialize_entry("less_equal", &self.less_equal)?;
        }
        if !self.less_than.is_unset() {
            map.serialize_entry("less_than", &self.less_than)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MissingPatchesSeverityModel {
    pub fn builder() -> MissingPatchesSeverityModelBuilder {
        <MissingPatchesSeverityModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MissingPatchesSeverityModelBuilder {
    greater_equal: Patch<i64>,
    greater_than: Patch<i64>,
    is: Patch<i64>,
    is_not: Patch<i64>,
    less_equal: Patch<i64>,
    less_than: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl MissingPatchesSeverityModelBuilder {
    pub fn greater_equal(mut self, value: Patch<i64>) -> Self {
        self.greater_equal = value;
        self
    }
    pub fn greater_than(mut self, value: Patch<i64>) -> Self {
        self.greater_than = value;
        self
    }
    pub fn is(mut self, value: Patch<i64>) -> Self {
        self.is = value;
        self
    }
    pub fn is_not(mut self, value: Patch<i64>) -> Self {
        self.is_not = value;
        self
    }
    pub fn less_equal(mut self, value: Patch<i64>) -> Self {
        self.less_equal = value;
        self
    }
    pub fn less_than(mut self, value: Patch<i64>) -> Self {
        self.less_than = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MissingPatchesSeverityModel> {
        Ok(MissingPatchesSeverityModel {
            greater_equal: self.greater_equal,
            greater_than: self.greater_than,
            is: self.is,
            is_not: self.is_not,
            less_equal: self.less_equal,
            less_than: self.less_than,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MissingPatchesSeverityModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MissingPatchesSeverityModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MissingPatchesSeverityModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MissingPatchesSeverityModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.AppleOSModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AppleOSModel {
    #[serde(rename = "Apple", default)]
    pub apple: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AppleOSModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["Apple"];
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
        if !self.apple.is_unset() {
            map.serialize_entry("Apple", &self.apple)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AppleOSModel {
    pub fn builder() -> AppleOSModelBuilder {
        <AppleOSModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AppleOSModelBuilder {
    apple: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AppleOSModelBuilder {
    pub fn apple(mut self, value: Optional<String>) -> Self {
        self.apple = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AppleOSModel> {
        Ok(AppleOSModel {
            apple: self.apple,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AppleOSModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppleOSModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AppleOSModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppleOSModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.BaseHIPModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BaseHIPModel {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BaseHIPModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BaseHIPModel {
    pub fn builder() -> BaseHIPModelBuilder {
        <BaseHIPModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BaseHIPModelBuilder {
    extensions: Extensions<JsonValue>,
}
impl BaseHIPModelBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BaseHIPModel> {
        Ok(BaseHIPModel {
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BaseHIPModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BaseHIPModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BaseHIPModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BaseHIPModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.CertificateAttributeModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CertificateAttributeModel {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "value")]
    pub value: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CertificateAttributeModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "value"];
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CertificateAttributeModel {
    pub fn builder() -> CertificateAttributeModelBuilder {
        <CertificateAttributeModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CertificateAttributeModelBuilder {
    name: Option<String>,
    value: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CertificateAttributeModelBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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
    pub fn build(self) -> crate::Result<CertificateAttributeModel> {
        Ok(CertificateAttributeModel {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CertificateAttributeModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateAttributeModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for CertificateAttributeModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateAttributeModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.CertificateCriteriaModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CertificateCriteriaModel {
    #[serde(rename = "certificate_attributes", default)]
    pub certificate_attributes: Patch<Vec<CertificateAttributeModel>>,
    #[serde(rename = "certificate_profile", default)]
    pub certificate_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CertificateCriteriaModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["certificate_attributes", "certificate_profile"];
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
        if !self.certificate_attributes.is_unset() {
            map.serialize_entry("certificate_attributes", &self.certificate_attributes)?;
        }
        if !self.certificate_profile.is_unset() {
            map.serialize_entry("certificate_profile", &self.certificate_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CertificateCriteriaModel {
    pub fn builder() -> CertificateCriteriaModelBuilder {
        <CertificateCriteriaModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CertificateCriteriaModelBuilder {
    certificate_attributes: Patch<Vec<CertificateAttributeModel>>,
    certificate_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CertificateCriteriaModelBuilder {
    pub fn certificate_attributes(mut self, value: Patch<Vec<CertificateAttributeModel>>) -> Self {
        self.certificate_attributes = value;
        self
    }
    pub fn certificate_profile(mut self, value: Patch<String>) -> Self {
        self.certificate_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CertificateCriteriaModel> {
        Ok(CertificateCriteriaModel {
            certificate_attributes: self.certificate_attributes,
            certificate_profile: self.certificate_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CertificateCriteriaModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateCriteriaModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for CertificateCriteriaModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateCriteriaModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.CertificateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CertificateModel {
    #[serde(rename = "criteria")]
    pub criteria: CertificateCriteriaModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CertificateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria"];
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
        map.serialize_entry("criteria", &self.criteria)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CertificateModel {
    pub fn builder() -> CertificateModelBuilder {
        <CertificateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CertificateModelBuilder {
    criteria: Option<CertificateCriteriaModel>,
    extensions: Extensions<JsonValue>,
}
impl CertificateModelBuilder {
    pub fn criteria(mut self, value: CertificateCriteriaModel) -> Self {
        self.criteria = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CertificateModel> {
        Ok(CertificateModel {
            criteria: self
                .criteria
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CertificateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for CertificateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CertificateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.CustomChecksCriteriaModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomChecksCriteriaModel {
    #[serde(rename = "plist", default)]
    pub plist: Patch<Vec<PlistModel>>,
    #[serde(rename = "process_list", default)]
    pub process_list: Patch<Vec<ProcessListItemModel>>,
    #[serde(rename = "registry_key", default)]
    pub registry_key: Patch<Vec<RegistryKeyModel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomChecksCriteriaModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["plist", "process_list", "registry_key"];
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
        if !self.plist.is_unset() {
            map.serialize_entry("plist", &self.plist)?;
        }
        if !self.process_list.is_unset() {
            map.serialize_entry("process_list", &self.process_list)?;
        }
        if !self.registry_key.is_unset() {
            map.serialize_entry("registry_key", &self.registry_key)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomChecksCriteriaModel {
    pub fn builder() -> CustomChecksCriteriaModelBuilder {
        <CustomChecksCriteriaModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CustomChecksCriteriaModelBuilder {
    plist: Patch<Vec<PlistModel>>,
    process_list: Patch<Vec<ProcessListItemModel>>,
    registry_key: Patch<Vec<RegistryKeyModel>>,
    extensions: Extensions<JsonValue>,
}
impl CustomChecksCriteriaModelBuilder {
    pub fn plist(mut self, value: Patch<Vec<PlistModel>>) -> Self {
        self.plist = value;
        self
    }
    pub fn process_list(mut self, value: Patch<Vec<ProcessListItemModel>>) -> Self {
        self.process_list = value;
        self
    }
    pub fn registry_key(mut self, value: Patch<Vec<RegistryKeyModel>>) -> Self {
        self.registry_key = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomChecksCriteriaModel> {
        Ok(CustomChecksCriteriaModel {
            plist: self.plist,
            process_list: self.process_list,
            registry_key: self.registry_key,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CustomChecksCriteriaModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomChecksCriteriaModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomChecksCriteriaModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomChecksCriteriaModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.CustomChecksModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomChecksModel {
    #[serde(rename = "criteria")]
    pub criteria: CustomChecksCriteriaModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomChecksModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria"];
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
        map.serialize_entry("criteria", &self.criteria)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomChecksModel {
    pub fn builder() -> CustomChecksModelBuilder {
        <CustomChecksModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CustomChecksModelBuilder {
    criteria: Option<CustomChecksCriteriaModel>,
    extensions: Extensions<JsonValue>,
}
impl CustomChecksModelBuilder {
    pub fn criteria(mut self, value: CustomChecksCriteriaModel) -> Self {
        self.criteria = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomChecksModel> {
        Ok(CustomChecksModel {
            criteria: self
                .criteria
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CustomChecksModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomChecksModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomChecksModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomChecksModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.DaysModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DaysModel {
    #[serde(rename = "days")]
    pub days: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DaysModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["days"];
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
        map.serialize_entry("days", &self.days)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DaysModel {
    pub fn builder() -> DaysModelBuilder {
        <DaysModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DaysModelBuilder {
    days: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl DaysModelBuilder {
    pub fn days(mut self, value: i64) -> Self {
        self.days = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DaysModel> {
        Ok(DaysModel {
            days: self
                .days
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DaysModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DaysModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DaysModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DaysModel([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.DiskEncryptionCriteriaModel.is_enabled`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiskEncryptionCriteriaModelIsEnabled {
    No,
    Yes,
    NotAvailable,
    Unknown(String),
}
impl DiskEncryptionCriteriaModelIsEnabled {
    pub fn as_str(&self) -> &str {
        match self {
            Self::No => "no",
            Self::Yes => "yes",
            Self::NotAvailable => "not-available",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for DiskEncryptionCriteriaModelIsEnabled {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DiskEncryptionCriteriaModelIsEnabled {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "no" => Self::No,
            "yes" => Self::Yes,
            "not-available" => Self::NotAvailable,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DiskEncryptionCriteriaModelIsEnabled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DiskEncryptionCriteriaModelIsEnabled([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.DiskEncryptionCriteriaModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DiskEncryptionCriteriaModel {
    #[serde(rename = "encrypted_locations", default)]
    pub encrypted_locations: Patch<Vec<EncryptionLocationModel>>,
    #[serde(rename = "is_enabled", default)]
    pub is_enabled: Patch<DiskEncryptionCriteriaModelIsEnabled>,
    #[serde(rename = "is_installed", default)]
    pub is_installed: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DiskEncryptionCriteriaModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["encrypted_locations", "is_enabled", "is_installed"];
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
        if !self.encrypted_locations.is_unset() {
            map.serialize_entry("encrypted_locations", &self.encrypted_locations)?;
        }
        if !self.is_enabled.is_unset() {
            map.serialize_entry("is_enabled", &self.is_enabled)?;
        }
        if !self.is_installed.is_unset() {
            map.serialize_entry("is_installed", &self.is_installed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DiskEncryptionCriteriaModel {
    pub fn builder() -> DiskEncryptionCriteriaModelBuilder {
        <DiskEncryptionCriteriaModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DiskEncryptionCriteriaModelBuilder {
    encrypted_locations: Patch<Vec<EncryptionLocationModel>>,
    is_enabled: Patch<DiskEncryptionCriteriaModelIsEnabled>,
    is_installed: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl DiskEncryptionCriteriaModelBuilder {
    pub fn encrypted_locations(mut self, value: Patch<Vec<EncryptionLocationModel>>) -> Self {
        self.encrypted_locations = value;
        self
    }
    pub fn is_enabled(mut self, value: Patch<DiskEncryptionCriteriaModelIsEnabled>) -> Self {
        self.is_enabled = value;
        self
    }
    pub fn is_installed(mut self, value: Patch<bool>) -> Self {
        self.is_installed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DiskEncryptionCriteriaModel> {
        Ok(DiskEncryptionCriteriaModel {
            encrypted_locations: self.encrypted_locations,
            is_enabled: self.is_enabled,
            is_installed: self.is_installed,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DiskEncryptionCriteriaModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DiskEncryptionCriteriaModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DiskEncryptionCriteriaModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DiskEncryptionCriteriaModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.DiskEncryptionModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DiskEncryptionModel {
    #[serde(rename = "criteria")]
    pub criteria: DiskEncryptionCriteriaModel,
    #[serde(rename = "exclude_vendor", default)]
    pub exclude_vendor: Patch<bool>,
    #[serde(rename = "vendor", default)]
    pub vendor: Patch<Vec<SecurityVendorModel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DiskEncryptionModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria", "exclude_vendor", "vendor"];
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
        map.serialize_entry("criteria", &self.criteria)?;
        if !self.exclude_vendor.is_unset() {
            map.serialize_entry("exclude_vendor", &self.exclude_vendor)?;
        }
        if !self.vendor.is_unset() {
            map.serialize_entry("vendor", &self.vendor)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DiskEncryptionModel {
    pub fn builder() -> DiskEncryptionModelBuilder {
        <DiskEncryptionModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DiskEncryptionModelBuilder {
    criteria: Option<DiskEncryptionCriteriaModel>,
    exclude_vendor: Patch<bool>,
    vendor: Patch<Vec<SecurityVendorModel>>,
    extensions: Extensions<JsonValue>,
}
impl DiskEncryptionModelBuilder {
    pub fn criteria(mut self, value: DiskEncryptionCriteriaModel) -> Self {
        self.criteria = Some(value);
        self
    }
    pub fn exclude_vendor(mut self, value: Patch<bool>) -> Self {
        self.exclude_vendor = value;
        self
    }
    pub fn vendor(mut self, value: Patch<Vec<SecurityVendorModel>>) -> Self {
        self.vendor = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DiskEncryptionModel> {
        Ok(DiskEncryptionModel {
            criteria: self
                .criteria
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            exclude_vendor: self.exclude_vendor,
            vendor: self.vendor,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DiskEncryptionModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DiskEncryptionModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DiskEncryptionModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DiskEncryptionModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.EncryptionLocationModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EncryptionLocationModel {
    #[serde(rename = "encryption_state", default)]
    pub encryption_state: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EncryptionLocationModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["encryption_state", "name"];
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
        if !self.encryption_state.is_unset() {
            map.serialize_entry("encryption_state", &self.encryption_state)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EncryptionLocationModel {
    pub fn builder() -> EncryptionLocationModelBuilder {
        <EncryptionLocationModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EncryptionLocationModelBuilder {
    encryption_state: Patch<TypedMap<JsonValue>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl EncryptionLocationModelBuilder {
    pub fn encryption_state(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.encryption_state = value;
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
    pub fn build(self) -> crate::Result<EncryptionLocationModel> {
        Ok(EncryptionLocationModel {
            encryption_state: self.encryption_state,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EncryptionLocationModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionLocationModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for EncryptionLocationModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionLocationModel([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.EncryptionStateIs.is`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EncryptionStateIsIs {
    Encrypted,
    Unencrypted,
    Partial,
    UnknownValue,
    Unknown(String),
}
impl EncryptionStateIsIs {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Encrypted => "encrypted",
            Self::Unencrypted => "unencrypted",
            Self::Partial => "partial",
            Self::UnknownValue => "unknown",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for EncryptionStateIsIs {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EncryptionStateIsIs {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "encrypted" => Self::Encrypted,
            "unencrypted" => Self::Unencrypted,
            "partial" => Self::Partial,
            "unknown" => Self::UnknownValue,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EncryptionStateIsIs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionStateIsIs([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.EncryptionStateIs`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EncryptionStateIs {
    #[serde(rename = "is")]
    pub is: EncryptionStateIsIs,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EncryptionStateIs {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["is"];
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
        map.serialize_entry("is", &self.is)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EncryptionStateIs {
    pub fn builder() -> EncryptionStateIsBuilder {
        <EncryptionStateIsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EncryptionStateIsBuilder {
    is: Option<EncryptionStateIsIs>,
    extensions: Extensions<JsonValue>,
}
impl EncryptionStateIsBuilder {
    pub fn is(mut self, value: EncryptionStateIsIs) -> Self {
        self.is = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EncryptionStateIs> {
        Ok(EncryptionStateIs {
            is: self
                .is
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EncryptionStateIsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionStateIsBuilder([REDACTED])")
    }
}
impl fmt::Debug for EncryptionStateIs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionStateIs([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.EncryptionStateIsNot.is_not`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EncryptionStateIsNotIsNot {
    Encrypted,
    Unencrypted,
    Partial,
    UnknownValue,
    Unknown(String),
}
impl EncryptionStateIsNotIsNot {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Encrypted => "encrypted",
            Self::Unencrypted => "unencrypted",
            Self::Partial => "partial",
            Self::UnknownValue => "unknown",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for EncryptionStateIsNotIsNot {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EncryptionStateIsNotIsNot {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "encrypted" => Self::Encrypted,
            "unencrypted" => Self::Unencrypted,
            "partial" => Self::Partial,
            "unknown" => Self::UnknownValue,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EncryptionStateIsNotIsNot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionStateIsNotIsNot([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.EncryptionStateIsNot`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EncryptionStateIsNot {
    #[serde(rename = "is_not")]
    pub is_not: EncryptionStateIsNotIsNot,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EncryptionStateIsNot {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["is_not"];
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
        map.serialize_entry("is_not", &self.is_not)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EncryptionStateIsNot {
    pub fn builder() -> EncryptionStateIsNotBuilder {
        <EncryptionStateIsNotBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EncryptionStateIsNotBuilder {
    is_not: Option<EncryptionStateIsNotIsNot>,
    extensions: Extensions<JsonValue>,
}
impl EncryptionStateIsNotBuilder {
    pub fn is_not(mut self, value: EncryptionStateIsNotIsNot) -> Self {
        self.is_not = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EncryptionStateIsNot> {
        Ok(EncryptionStateIsNot {
            is_not: self
                .is_not
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EncryptionStateIsNotBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionStateIsNotBuilder([REDACTED])")
    }
}
impl fmt::Debug for EncryptionStateIsNot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionStateIsNot([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.EthernetModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EthernetModel {
    #[serde(rename = "ethernet", default)]
    pub ethernet: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EthernetModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ethernet"];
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
        if !self.ethernet.is_unset() {
            map.serialize_entry("ethernet", &self.ethernet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EthernetModel {
    pub fn builder() -> EthernetModelBuilder {
        <EthernetModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EthernetModelBuilder {
    ethernet: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl EthernetModelBuilder {
    pub fn ethernet(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ethernet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EthernetModel> {
        Ok(EthernetModel {
            ethernet: self.ethernet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EthernetModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for EthernetModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.GoogleOSModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GoogleOSModel {
    #[serde(rename = "Google", default)]
    pub google: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GoogleOSModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["Google"];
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
        if !self.google.is_unset() {
            map.serialize_entry("Google", &self.google)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GoogleOSModel {
    pub fn builder() -> GoogleOSModelBuilder {
        <GoogleOSModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GoogleOSModelBuilder {
    google: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GoogleOSModelBuilder {
    pub fn google(mut self, value: Optional<String>) -> Self {
        self.google = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GoogleOSModel> {
        Ok(GoogleOSModel {
            google: self.google,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GoogleOSModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoogleOSModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for GoogleOSModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoogleOSModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HIPObjectBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HIPObjectBaseModel {
    #[serde(rename = "certificate", default)]
    pub certificate: Patch<CertificateModel>,
    #[serde(rename = "custom_checks", default)]
    pub custom_checks: Patch<CustomChecksModel>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disk_encryption", default)]
    pub disk_encryption: Patch<DiskEncryptionModel>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "host_info", default)]
    pub host_info: Patch<HostInfoModel>,
    #[serde(rename = "mobile_device", default)]
    pub mobile_device: Patch<MobileDeviceModel>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "network_info", default)]
    pub network_info: Patch<NetworkInfoModel>,
    #[serde(rename = "patch_management", default)]
    pub patch_management: Patch<PatchManagementModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HIPObjectBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "certificate",
            "custom_checks",
            "description",
            "device",
            "disk_encryption",
            "folder",
            "host_info",
            "mobile_device",
            "name",
            "network_info",
            "patch_management",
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
        if !self.certificate.is_unset() {
            map.serialize_entry("certificate", &self.certificate)?;
        }
        if !self.custom_checks.is_unset() {
            map.serialize_entry("custom_checks", &self.custom_checks)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disk_encryption.is_unset() {
            map.serialize_entry("disk_encryption", &self.disk_encryption)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.host_info.is_unset() {
            map.serialize_entry("host_info", &self.host_info)?;
        }
        if !self.mobile_device.is_unset() {
            map.serialize_entry("mobile_device", &self.mobile_device)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.network_info.is_unset() {
            map.serialize_entry("network_info", &self.network_info)?;
        }
        if !self.patch_management.is_unset() {
            map.serialize_entry("patch_management", &self.patch_management)?;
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
impl HIPObjectBaseModel {
    pub fn builder() -> HIPObjectBaseModelBuilder {
        <HIPObjectBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HIPObjectBaseModelBuilder {
    certificate: Patch<CertificateModel>,
    custom_checks: Patch<CustomChecksModel>,
    description: Patch<String>,
    device: Patch<String>,
    disk_encryption: Patch<DiskEncryptionModel>,
    folder: Patch<String>,
    host_info: Patch<HostInfoModel>,
    mobile_device: Patch<MobileDeviceModel>,
    name: Option<String>,
    network_info: Patch<NetworkInfoModel>,
    patch_management: Patch<PatchManagementModel>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl HIPObjectBaseModelBuilder {
    pub fn certificate(mut self, value: Patch<CertificateModel>) -> Self {
        self.certificate = value;
        self
    }
    pub fn custom_checks(mut self, value: Patch<CustomChecksModel>) -> Self {
        self.custom_checks = value;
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
    pub fn disk_encryption(mut self, value: Patch<DiskEncryptionModel>) -> Self {
        self.disk_encryption = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn host_info(mut self, value: Patch<HostInfoModel>) -> Self {
        self.host_info = value;
        self
    }
    pub fn mobile_device(mut self, value: Patch<MobileDeviceModel>) -> Self {
        self.mobile_device = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn network_info(mut self, value: Patch<NetworkInfoModel>) -> Self {
        self.network_info = value;
        self
    }
    pub fn patch_management(mut self, value: Patch<PatchManagementModel>) -> Self {
        self.patch_management = value;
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
    pub fn build(self) -> crate::Result<HIPObjectBaseModel> {
        Ok(HIPObjectBaseModel {
            certificate: self.certificate,
            custom_checks: self.custom_checks,
            description: self.description,
            device: self.device,
            disk_encryption: self.disk_encryption,
            folder: self.folder,
            host_info: self.host_info,
            mobile_device: self.mobile_device,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network_info: self.network_info,
            patch_management: self.patch_management,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HIPObjectBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPObjectBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HIPObjectBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPObjectBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HIPObjectCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HIPObjectCreateModel {
    #[serde(rename = "certificate", default)]
    pub certificate: Patch<CertificateModel>,
    #[serde(rename = "custom_checks", default)]
    pub custom_checks: Patch<CustomChecksModel>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disk_encryption", default)]
    pub disk_encryption: Patch<DiskEncryptionModel>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "host_info", default)]
    pub host_info: Patch<HostInfoModel>,
    #[serde(rename = "mobile_device", default)]
    pub mobile_device: Patch<MobileDeviceModel>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "network_info", default)]
    pub network_info: Patch<NetworkInfoModel>,
    #[serde(rename = "patch_management", default)]
    pub patch_management: Patch<PatchManagementModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HIPObjectCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "certificate",
            "custom_checks",
            "description",
            "device",
            "disk_encryption",
            "folder",
            "host_info",
            "mobile_device",
            "name",
            "network_info",
            "patch_management",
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
        if !self.certificate.is_unset() {
            map.serialize_entry("certificate", &self.certificate)?;
        }
        if !self.custom_checks.is_unset() {
            map.serialize_entry("custom_checks", &self.custom_checks)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disk_encryption.is_unset() {
            map.serialize_entry("disk_encryption", &self.disk_encryption)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.host_info.is_unset() {
            map.serialize_entry("host_info", &self.host_info)?;
        }
        if !self.mobile_device.is_unset() {
            map.serialize_entry("mobile_device", &self.mobile_device)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.network_info.is_unset() {
            map.serialize_entry("network_info", &self.network_info)?;
        }
        if !self.patch_management.is_unset() {
            map.serialize_entry("patch_management", &self.patch_management)?;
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
impl HIPObjectCreateModel {
    pub fn builder() -> HIPObjectCreateModelBuilder {
        <HIPObjectCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HIPObjectCreateModelBuilder {
    certificate: Patch<CertificateModel>,
    custom_checks: Patch<CustomChecksModel>,
    description: Patch<String>,
    device: Patch<String>,
    disk_encryption: Patch<DiskEncryptionModel>,
    folder: Patch<String>,
    host_info: Patch<HostInfoModel>,
    mobile_device: Patch<MobileDeviceModel>,
    name: Option<String>,
    network_info: Patch<NetworkInfoModel>,
    patch_management: Patch<PatchManagementModel>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl HIPObjectCreateModelBuilder {
    pub fn certificate(mut self, value: Patch<CertificateModel>) -> Self {
        self.certificate = value;
        self
    }
    pub fn custom_checks(mut self, value: Patch<CustomChecksModel>) -> Self {
        self.custom_checks = value;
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
    pub fn disk_encryption(mut self, value: Patch<DiskEncryptionModel>) -> Self {
        self.disk_encryption = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn host_info(mut self, value: Patch<HostInfoModel>) -> Self {
        self.host_info = value;
        self
    }
    pub fn mobile_device(mut self, value: Patch<MobileDeviceModel>) -> Self {
        self.mobile_device = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn network_info(mut self, value: Patch<NetworkInfoModel>) -> Self {
        self.network_info = value;
        self
    }
    pub fn patch_management(mut self, value: Patch<PatchManagementModel>) -> Self {
        self.patch_management = value;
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
    pub fn build(self) -> crate::Result<HIPObjectCreateModel> {
        Ok(HIPObjectCreateModel {
            certificate: self.certificate,
            custom_checks: self.custom_checks,
            description: self.description,
            device: self.device,
            disk_encryption: self.disk_encryption,
            folder: self.folder,
            host_info: self.host_info,
            mobile_device: self.mobile_device,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network_info: self.network_info,
            patch_management: self.patch_management,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HIPObjectCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPObjectCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HIPObjectCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPObjectCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HIPObjectResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HIPObjectResponseModel {
    #[serde(rename = "certificate", default)]
    pub certificate: Patch<CertificateModel>,
    #[serde(rename = "custom_checks", default)]
    pub custom_checks: Patch<CustomChecksModel>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disk_encryption", default)]
    pub disk_encryption: Patch<DiskEncryptionModel>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "host_info", default)]
    pub host_info: Patch<HostInfoModel>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "mobile_device", default)]
    pub mobile_device: Patch<MobileDeviceModel>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "network_info", default)]
    pub network_info: Patch<NetworkInfoModel>,
    #[serde(rename = "patch_management", default)]
    pub patch_management: Patch<PatchManagementModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HIPObjectResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "certificate",
            "custom_checks",
            "description",
            "device",
            "disk_encryption",
            "folder",
            "host_info",
            "id",
            "mobile_device",
            "name",
            "network_info",
            "patch_management",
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
        if !self.certificate.is_unset() {
            map.serialize_entry("certificate", &self.certificate)?;
        }
        if !self.custom_checks.is_unset() {
            map.serialize_entry("custom_checks", &self.custom_checks)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disk_encryption.is_unset() {
            map.serialize_entry("disk_encryption", &self.disk_encryption)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.host_info.is_unset() {
            map.serialize_entry("host_info", &self.host_info)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.mobile_device.is_unset() {
            map.serialize_entry("mobile_device", &self.mobile_device)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.network_info.is_unset() {
            map.serialize_entry("network_info", &self.network_info)?;
        }
        if !self.patch_management.is_unset() {
            map.serialize_entry("patch_management", &self.patch_management)?;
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
impl HIPObjectResponseModel {
    pub fn builder() -> HIPObjectResponseModelBuilder {
        <HIPObjectResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HIPObjectResponseModelBuilder {
    certificate: Patch<CertificateModel>,
    custom_checks: Patch<CustomChecksModel>,
    description: Patch<String>,
    device: Patch<String>,
    disk_encryption: Patch<DiskEncryptionModel>,
    folder: Patch<String>,
    host_info: Patch<HostInfoModel>,
    id: Option<String>,
    mobile_device: Patch<MobileDeviceModel>,
    name: Option<String>,
    network_info: Patch<NetworkInfoModel>,
    patch_management: Patch<PatchManagementModel>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl HIPObjectResponseModelBuilder {
    pub fn certificate(mut self, value: Patch<CertificateModel>) -> Self {
        self.certificate = value;
        self
    }
    pub fn custom_checks(mut self, value: Patch<CustomChecksModel>) -> Self {
        self.custom_checks = value;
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
    pub fn disk_encryption(mut self, value: Patch<DiskEncryptionModel>) -> Self {
        self.disk_encryption = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn host_info(mut self, value: Patch<HostInfoModel>) -> Self {
        self.host_info = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn mobile_device(mut self, value: Patch<MobileDeviceModel>) -> Self {
        self.mobile_device = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn network_info(mut self, value: Patch<NetworkInfoModel>) -> Self {
        self.network_info = value;
        self
    }
    pub fn patch_management(mut self, value: Patch<PatchManagementModel>) -> Self {
        self.patch_management = value;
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
    pub fn build(self) -> crate::Result<HIPObjectResponseModel> {
        Ok(HIPObjectResponseModel {
            certificate: self.certificate,
            custom_checks: self.custom_checks,
            description: self.description,
            device: self.device,
            disk_encryption: self.disk_encryption,
            folder: self.folder,
            host_info: self.host_info,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            mobile_device: self.mobile_device,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network_info: self.network_info,
            patch_management: self.patch_management,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HIPObjectResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPObjectResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HIPObjectResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPObjectResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HIPObjectUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HIPObjectUpdateModel {
    #[serde(rename = "certificate", default)]
    pub certificate: Patch<CertificateModel>,
    #[serde(rename = "custom_checks", default)]
    pub custom_checks: Patch<CustomChecksModel>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disk_encryption", default)]
    pub disk_encryption: Patch<DiskEncryptionModel>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "host_info", default)]
    pub host_info: Patch<HostInfoModel>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "mobile_device", default)]
    pub mobile_device: Patch<MobileDeviceModel>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "network_info", default)]
    pub network_info: Patch<NetworkInfoModel>,
    #[serde(rename = "patch_management", default)]
    pub patch_management: Patch<PatchManagementModel>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HIPObjectUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "certificate",
            "custom_checks",
            "description",
            "device",
            "disk_encryption",
            "folder",
            "host_info",
            "id",
            "mobile_device",
            "name",
            "network_info",
            "patch_management",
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
        if !self.certificate.is_unset() {
            map.serialize_entry("certificate", &self.certificate)?;
        }
        if !self.custom_checks.is_unset() {
            map.serialize_entry("custom_checks", &self.custom_checks)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disk_encryption.is_unset() {
            map.serialize_entry("disk_encryption", &self.disk_encryption)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.host_info.is_unset() {
            map.serialize_entry("host_info", &self.host_info)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.mobile_device.is_unset() {
            map.serialize_entry("mobile_device", &self.mobile_device)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.network_info.is_unset() {
            map.serialize_entry("network_info", &self.network_info)?;
        }
        if !self.patch_management.is_unset() {
            map.serialize_entry("patch_management", &self.patch_management)?;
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
impl HIPObjectUpdateModel {
    pub fn builder() -> HIPObjectUpdateModelBuilder {
        <HIPObjectUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HIPObjectUpdateModelBuilder {
    certificate: Patch<CertificateModel>,
    custom_checks: Patch<CustomChecksModel>,
    description: Patch<String>,
    device: Patch<String>,
    disk_encryption: Patch<DiskEncryptionModel>,
    folder: Patch<String>,
    host_info: Patch<HostInfoModel>,
    id: Patch<String>,
    mobile_device: Patch<MobileDeviceModel>,
    name: Option<String>,
    network_info: Patch<NetworkInfoModel>,
    patch_management: Patch<PatchManagementModel>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl HIPObjectUpdateModelBuilder {
    pub fn certificate(mut self, value: Patch<CertificateModel>) -> Self {
        self.certificate = value;
        self
    }
    pub fn custom_checks(mut self, value: Patch<CustomChecksModel>) -> Self {
        self.custom_checks = value;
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
    pub fn disk_encryption(mut self, value: Patch<DiskEncryptionModel>) -> Self {
        self.disk_encryption = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn host_info(mut self, value: Patch<HostInfoModel>) -> Self {
        self.host_info = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn mobile_device(mut self, value: Patch<MobileDeviceModel>) -> Self {
        self.mobile_device = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn network_info(mut self, value: Patch<NetworkInfoModel>) -> Self {
        self.network_info = value;
        self
    }
    pub fn patch_management(mut self, value: Patch<PatchManagementModel>) -> Self {
        self.patch_management = value;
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
    pub fn build(self) -> crate::Result<HIPObjectUpdateModel> {
        Ok(HIPObjectUpdateModel {
            certificate: self.certificate,
            custom_checks: self.custom_checks,
            description: self.description,
            device: self.device,
            disk_encryption: self.disk_encryption,
            folder: self.folder,
            host_info: self.host_info,
            id: self.id,
            mobile_device: self.mobile_device,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network_info: self.network_info,
            patch_management: self.patch_management,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HIPObjectUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPObjectUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HIPObjectUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPObjectUpdateModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HostInfoCriteriaModel.client_version`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum HostInfoCriteriaModelClientVersion {
    StrContainsModel(StrContainsModel),
    StrIsModel(StrIsModel),
    StrIsNotModel(StrIsNotModel),
    Unknown(JsonValue),
}
impl fmt::Debug for HostInfoCriteriaModelClientVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostInfoCriteriaModelClientVersion([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HostInfoCriteriaModel.domain`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum HostInfoCriteriaModelDomain {
    StrContainsModel(StrContainsModel),
    StrIsModel(StrIsModel),
    StrIsNotModel(StrIsNotModel),
    Unknown(JsonValue),
}
impl fmt::Debug for HostInfoCriteriaModelDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostInfoCriteriaModelDomain([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HostInfoCriteriaModel.host_id`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum HostInfoCriteriaModelHostId {
    StrContainsModel(StrContainsModel),
    StrIsModel(StrIsModel),
    StrIsNotModel(StrIsNotModel),
    Unknown(JsonValue),
}
impl fmt::Debug for HostInfoCriteriaModelHostId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostInfoCriteriaModelHostId([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HostInfoCriteriaModel.host_name`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum HostInfoCriteriaModelHostName {
    StrContainsModel(StrContainsModel),
    StrIsModel(StrIsModel),
    StrIsNotModel(StrIsNotModel),
    Unknown(JsonValue),
}
impl fmt::Debug for HostInfoCriteriaModelHostName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostInfoCriteriaModelHostName([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HostInfoCriteriaModel.serial_number`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum HostInfoCriteriaModelSerialNumber {
    StrContainsModel(StrContainsModel),
    StrIsModel(StrIsModel),
    StrIsNotModel(StrIsNotModel),
    Unknown(JsonValue),
}
impl fmt::Debug for HostInfoCriteriaModelSerialNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostInfoCriteriaModelSerialNumber([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HostInfoCriteriaModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HostInfoCriteriaModel {
    #[serde(rename = "client_version", default)]
    pub client_version: Patch<HostInfoCriteriaModelClientVersion>,
    #[serde(rename = "domain", default)]
    pub domain: Patch<HostInfoCriteriaModelDomain>,
    #[serde(rename = "host_id", default)]
    pub host_id: Patch<HostInfoCriteriaModelHostId>,
    #[serde(rename = "host_name", default)]
    pub host_name: Patch<HostInfoCriteriaModelHostName>,
    #[serde(rename = "managed", default)]
    pub managed: Patch<bool>,
    #[serde(rename = "os", default)]
    pub os: Patch<OSContainsModel>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<HostInfoCriteriaModelSerialNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HostInfoCriteriaModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "client_version",
            "domain",
            "host_id",
            "host_name",
            "managed",
            "os",
            "serial_number",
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
        if !self.client_version.is_unset() {
            map.serialize_entry("client_version", &self.client_version)?;
        }
        if !self.domain.is_unset() {
            map.serialize_entry("domain", &self.domain)?;
        }
        if !self.host_id.is_unset() {
            map.serialize_entry("host_id", &self.host_id)?;
        }
        if !self.host_name.is_unset() {
            map.serialize_entry("host_name", &self.host_name)?;
        }
        if !self.managed.is_unset() {
            map.serialize_entry("managed", &self.managed)?;
        }
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HostInfoCriteriaModel {
    pub fn builder() -> HostInfoCriteriaModelBuilder {
        <HostInfoCriteriaModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HostInfoCriteriaModelBuilder {
    client_version: Patch<HostInfoCriteriaModelClientVersion>,
    domain: Patch<HostInfoCriteriaModelDomain>,
    host_id: Patch<HostInfoCriteriaModelHostId>,
    host_name: Patch<HostInfoCriteriaModelHostName>,
    managed: Patch<bool>,
    os: Patch<OSContainsModel>,
    serial_number: Patch<HostInfoCriteriaModelSerialNumber>,
    extensions: Extensions<JsonValue>,
}
impl HostInfoCriteriaModelBuilder {
    pub fn client_version(mut self, value: Patch<HostInfoCriteriaModelClientVersion>) -> Self {
        self.client_version = value;
        self
    }
    pub fn domain(mut self, value: Patch<HostInfoCriteriaModelDomain>) -> Self {
        self.domain = value;
        self
    }
    pub fn host_id(mut self, value: Patch<HostInfoCriteriaModelHostId>) -> Self {
        self.host_id = value;
        self
    }
    pub fn host_name(mut self, value: Patch<HostInfoCriteriaModelHostName>) -> Self {
        self.host_name = value;
        self
    }
    pub fn managed(mut self, value: Patch<bool>) -> Self {
        self.managed = value;
        self
    }
    pub fn os(mut self, value: Patch<OSContainsModel>) -> Self {
        self.os = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<HostInfoCriteriaModelSerialNumber>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HostInfoCriteriaModel> {
        Ok(HostInfoCriteriaModel {
            client_version: self.client_version,
            domain: self.domain,
            host_id: self.host_id,
            host_name: self.host_name,
            managed: self.managed,
            os: self.os,
            serial_number: self.serial_number,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HostInfoCriteriaModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostInfoCriteriaModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HostInfoCriteriaModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostInfoCriteriaModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HostInfoModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HostInfoModel {
    #[serde(rename = "criteria")]
    pub criteria: HostInfoCriteriaModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HostInfoModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria"];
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
        map.serialize_entry("criteria", &self.criteria)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HostInfoModel {
    pub fn builder() -> HostInfoModelBuilder {
        <HostInfoModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HostInfoModelBuilder {
    criteria: Option<HostInfoCriteriaModel>,
    extensions: Extensions<JsonValue>,
}
impl HostInfoModelBuilder {
    pub fn criteria(mut self, value: HostInfoCriteriaModel) -> Self {
        self.criteria = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HostInfoModel> {
        Ok(HostInfoModel {
            criteria: self
                .criteria
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HostInfoModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostInfoModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HostInfoModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HostInfoModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.HoursModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HoursModel {
    #[serde(rename = "hours")]
    pub hours: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HoursModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hours"];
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
        map.serialize_entry("hours", &self.hours)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HoursModel {
    pub fn builder() -> HoursModelBuilder {
        <HoursModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HoursModelBuilder {
    hours: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl HoursModelBuilder {
    pub fn hours(mut self, value: i64) -> Self {
        self.hours = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HoursModel> {
        Ok(HoursModel {
            hours: self
                .hours
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HoursModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HoursModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HoursModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HoursModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.LinuxOSModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LinuxOSModel {
    #[serde(rename = "Linux", default)]
    pub linux: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LinuxOSModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["Linux"];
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
        if !self.linux.is_unset() {
            map.serialize_entry("Linux", &self.linux)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LinuxOSModel {
    pub fn builder() -> LinuxOSModelBuilder {
        <LinuxOSModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LinuxOSModelBuilder {
    linux: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl LinuxOSModelBuilder {
    pub fn linux(mut self, value: Optional<String>) -> Self {
        self.linux = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LinuxOSModel> {
        Ok(LinuxOSModel {
            linux: self.linux,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LinuxOSModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LinuxOSModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LinuxOSModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LinuxOSModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.MicrosoftOSModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MicrosoftOSModel {
    #[serde(rename = "Microsoft", default)]
    pub microsoft: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MicrosoftOSModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["Microsoft"];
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
        if !self.microsoft.is_unset() {
            map.serialize_entry("Microsoft", &self.microsoft)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MicrosoftOSModel {
    pub fn builder() -> MicrosoftOSModelBuilder {
        <MicrosoftOSModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MicrosoftOSModelBuilder {
    microsoft: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl MicrosoftOSModelBuilder {
    pub fn microsoft(mut self, value: Optional<String>) -> Self {
        self.microsoft = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MicrosoftOSModel> {
        Ok(MicrosoftOSModel {
            microsoft: self.microsoft,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MicrosoftOSModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MicrosoftOSModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MicrosoftOSModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MicrosoftOSModel([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.MissingPatchesModel.check`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MissingPatchesModelCheck {
    HasAny,
    HasNone,
    HasAll,
    Unknown(String),
}
impl MissingPatchesModelCheck {
    pub fn as_str(&self) -> &str {
        match self {
            Self::HasAny => "has-any",
            Self::HasNone => "has-none",
            Self::HasAll => "has-all",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for MissingPatchesModelCheck {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for MissingPatchesModelCheck {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "has-any" => Self::HasAny,
            "has-none" => Self::HasNone,
            "has-all" => Self::HasAll,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for MissingPatchesModelCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MissingPatchesModelCheck([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.MissingPatchesModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MissingPatchesModel {
    #[serde(rename = "check", default)]
    pub check: Optional<MissingPatchesModelCheck>,
    #[serde(rename = "patches", default)]
    pub patches: Patch<Vec<String>>,
    #[serde(rename = "severity", default)]
    pub severity: Patch<MissingPatchesSeverityModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MissingPatchesModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["check", "patches", "severity"];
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
        if !self.check.is_unset() {
            map.serialize_entry("check", &self.check)?;
        }
        if !self.patches.is_unset() {
            map.serialize_entry("patches", &self.patches)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MissingPatchesModel {
    pub fn builder() -> MissingPatchesModelBuilder {
        <MissingPatchesModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MissingPatchesModelBuilder {
    check: Optional<MissingPatchesModelCheck>,
    patches: Patch<Vec<String>>,
    severity: Patch<MissingPatchesSeverityModel>,
    extensions: Extensions<JsonValue>,
}
impl MissingPatchesModelBuilder {
    pub fn check(mut self, value: Optional<MissingPatchesModelCheck>) -> Self {
        self.check = value;
        self
    }
    pub fn patches(mut self, value: Patch<Vec<String>>) -> Self {
        self.patches = value;
        self
    }
    pub fn severity(mut self, value: Patch<MissingPatchesSeverityModel>) -> Self {
        self.severity = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MissingPatchesModel> {
        Ok(MissingPatchesModel {
            check: self.check,
            patches: self.patches,
            severity: self.severity,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MissingPatchesModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MissingPatchesModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MissingPatchesModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MissingPatchesModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.MobileApplicationModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MobileApplicationModel {
    #[serde(rename = "hash", default)]
    pub hash: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "package", default)]
    pub package: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MobileApplicationModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hash", "name", "package"];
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
        if !self.hash.is_unset() {
            map.serialize_entry("hash", &self.hash)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.package.is_unset() {
            map.serialize_entry("package", &self.package)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MobileApplicationModel {
    pub fn builder() -> MobileApplicationModelBuilder {
        <MobileApplicationModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MobileApplicationModelBuilder {
    hash: Patch<String>,
    name: Option<String>,
    package: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl MobileApplicationModelBuilder {
    pub fn hash(mut self, value: Patch<String>) -> Self {
        self.hash = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn package(mut self, value: Patch<String>) -> Self {
        self.package = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MobileApplicationModel> {
        Ok(MobileApplicationModel {
            hash: self.hash,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            package: self.package,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MobileApplicationModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileApplicationModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MobileApplicationModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileApplicationModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.MobileApplicationsModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MobileApplicationsModel {
    #[serde(rename = "has_malware", default)]
    pub has_malware: Patch<HasMalwareModel>,
    #[serde(rename = "has_unmanaged_app", default)]
    pub has_unmanaged_app: Patch<bool>,
    #[serde(rename = "includes", default)]
    pub includes: Patch<Vec<MobileApplicationModel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MobileApplicationsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["has_malware", "has_unmanaged_app", "includes"];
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
        if !self.has_malware.is_unset() {
            map.serialize_entry("has_malware", &self.has_malware)?;
        }
        if !self.has_unmanaged_app.is_unset() {
            map.serialize_entry("has_unmanaged_app", &self.has_unmanaged_app)?;
        }
        if !self.includes.is_unset() {
            map.serialize_entry("includes", &self.includes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MobileApplicationsModel {
    pub fn builder() -> MobileApplicationsModelBuilder {
        <MobileApplicationsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MobileApplicationsModelBuilder {
    has_malware: Patch<HasMalwareModel>,
    has_unmanaged_app: Patch<bool>,
    includes: Patch<Vec<MobileApplicationModel>>,
    extensions: Extensions<JsonValue>,
}
impl MobileApplicationsModelBuilder {
    pub fn has_malware(mut self, value: Patch<HasMalwareModel>) -> Self {
        self.has_malware = value;
        self
    }
    pub fn has_unmanaged_app(mut self, value: Patch<bool>) -> Self {
        self.has_unmanaged_app = value;
        self
    }
    pub fn includes(mut self, value: Patch<Vec<MobileApplicationModel>>) -> Self {
        self.includes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MobileApplicationsModel> {
        Ok(MobileApplicationsModel {
            has_malware: self.has_malware,
            has_unmanaged_app: self.has_unmanaged_app,
            includes: self.includes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MobileApplicationsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileApplicationsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MobileApplicationsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileApplicationsModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.MobileDeviceCriteriaModel.last_checkin_time`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum MobileDeviceCriteriaModelLastCheckinTime {
    DaysModel(DaysModel),
    HoursModel(HoursModel),
    Unknown(JsonValue),
}
impl fmt::Debug for MobileDeviceCriteriaModelLastCheckinTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileDeviceCriteriaModelLastCheckinTime([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.MobileDeviceCriteriaModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MobileDeviceCriteriaModel {
    #[serde(rename = "applications", default)]
    pub applications: Patch<MobileApplicationsModel>,
    #[serde(rename = "disk_encrypted", default)]
    pub disk_encrypted: Patch<bool>,
    #[serde(rename = "jailbroken", default)]
    pub jailbroken: Patch<bool>,
    #[serde(rename = "last_checkin_time", default)]
    pub last_checkin_time: Patch<MobileDeviceCriteriaModelLastCheckinTime>,
    #[serde(rename = "passcode_set", default)]
    pub passcode_set: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MobileDeviceCriteriaModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "applications",
            "disk_encrypted",
            "jailbroken",
            "last_checkin_time",
            "passcode_set",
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
        if !self.applications.is_unset() {
            map.serialize_entry("applications", &self.applications)?;
        }
        if !self.disk_encrypted.is_unset() {
            map.serialize_entry("disk_encrypted", &self.disk_encrypted)?;
        }
        if !self.jailbroken.is_unset() {
            map.serialize_entry("jailbroken", &self.jailbroken)?;
        }
        if !self.last_checkin_time.is_unset() {
            map.serialize_entry("last_checkin_time", &self.last_checkin_time)?;
        }
        if !self.passcode_set.is_unset() {
            map.serialize_entry("passcode_set", &self.passcode_set)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MobileDeviceCriteriaModel {
    pub fn builder() -> MobileDeviceCriteriaModelBuilder {
        <MobileDeviceCriteriaModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MobileDeviceCriteriaModelBuilder {
    applications: Patch<MobileApplicationsModel>,
    disk_encrypted: Patch<bool>,
    jailbroken: Patch<bool>,
    last_checkin_time: Patch<MobileDeviceCriteriaModelLastCheckinTime>,
    passcode_set: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl MobileDeviceCriteriaModelBuilder {
    pub fn applications(mut self, value: Patch<MobileApplicationsModel>) -> Self {
        self.applications = value;
        self
    }
    pub fn disk_encrypted(mut self, value: Patch<bool>) -> Self {
        self.disk_encrypted = value;
        self
    }
    pub fn jailbroken(mut self, value: Patch<bool>) -> Self {
        self.jailbroken = value;
        self
    }
    pub fn last_checkin_time(
        mut self,
        value: Patch<MobileDeviceCriteriaModelLastCheckinTime>,
    ) -> Self {
        self.last_checkin_time = value;
        self
    }
    pub fn passcode_set(mut self, value: Patch<bool>) -> Self {
        self.passcode_set = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MobileDeviceCriteriaModel> {
        Ok(MobileDeviceCriteriaModel {
            applications: self.applications,
            disk_encrypted: self.disk_encrypted,
            jailbroken: self.jailbroken,
            last_checkin_time: self.last_checkin_time,
            passcode_set: self.passcode_set,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MobileDeviceCriteriaModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileDeviceCriteriaModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MobileDeviceCriteriaModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileDeviceCriteriaModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.MobileDeviceModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MobileDeviceModel {
    #[serde(rename = "criteria")]
    pub criteria: MobileDeviceCriteriaModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MobileDeviceModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria"];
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
        map.serialize_entry("criteria", &self.criteria)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MobileDeviceModel {
    pub fn builder() -> MobileDeviceModelBuilder {
        <MobileDeviceModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MobileDeviceModelBuilder {
    criteria: Option<MobileDeviceCriteriaModel>,
    extensions: Extensions<JsonValue>,
}
impl MobileDeviceModelBuilder {
    pub fn criteria(mut self, value: MobileDeviceCriteriaModel) -> Self {
        self.criteria = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MobileDeviceModel> {
        Ok(MobileDeviceModel {
            criteria: self
                .criteria
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MobileDeviceModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileDeviceModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MobileDeviceModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileDeviceModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.MobileModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MobileModel {
    #[serde(rename = "mobile", default)]
    pub mobile: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MobileModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["mobile"];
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
        if !self.mobile.is_unset() {
            map.serialize_entry("mobile", &self.mobile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MobileModel {
    pub fn builder() -> MobileModelBuilder {
        <MobileModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MobileModelBuilder {
    mobile: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl MobileModelBuilder {
    pub fn mobile(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.mobile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MobileModel> {
        Ok(MobileModel {
            mobile: self.mobile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MobileModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for MobileModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MobileModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.NameProductModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NameProductModel {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "product", default)]
    pub product: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NameProductModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "product"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.product.is_unset() {
            map.serialize_entry("product", &self.product)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NameProductModel {
    pub fn builder() -> NameProductModelBuilder {
        <NameProductModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NameProductModelBuilder {
    name: Option<String>,
    product: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl NameProductModelBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn product(mut self, value: Patch<Vec<String>>) -> Self {
        self.product = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NameProductModel> {
        Ok(NameProductModel {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            product: self.product,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NameProductModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NameProductModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NameProductModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NameProductModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.NetworkCriteriaModel.network`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum NetworkCriteriaModelNetwork {
    NetworkIsModel(NetworkIsModel),
    NetworkIsNotModel(NetworkIsNotModel),
    Unknown(JsonValue),
}
impl fmt::Debug for NetworkCriteriaModelNetwork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkCriteriaModelNetwork([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.NetworkCriteriaModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NetworkCriteriaModel {
    #[serde(rename = "network", default)]
    pub network: Patch<NetworkCriteriaModelNetwork>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NetworkCriteriaModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["network"];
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
        if !self.network.is_unset() {
            map.serialize_entry("network", &self.network)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NetworkCriteriaModel {
    pub fn builder() -> NetworkCriteriaModelBuilder {
        <NetworkCriteriaModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NetworkCriteriaModelBuilder {
    network: Patch<NetworkCriteriaModelNetwork>,
    extensions: Extensions<JsonValue>,
}
impl NetworkCriteriaModelBuilder {
    pub fn network(mut self, value: Patch<NetworkCriteriaModelNetwork>) -> Self {
        self.network = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NetworkCriteriaModel> {
        Ok(NetworkCriteriaModel {
            network: self.network,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NetworkCriteriaModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkCriteriaModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NetworkCriteriaModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkCriteriaModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.NetworkInfoModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NetworkInfoModel {
    #[serde(rename = "criteria")]
    pub criteria: NetworkCriteriaModel,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NetworkInfoModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria"];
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
        map.serialize_entry("criteria", &self.criteria)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NetworkInfoModel {
    pub fn builder() -> NetworkInfoModelBuilder {
        <NetworkInfoModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NetworkInfoModelBuilder {
    criteria: Option<NetworkCriteriaModel>,
    extensions: Extensions<JsonValue>,
}
impl NetworkInfoModelBuilder {
    pub fn criteria(mut self, value: NetworkCriteriaModel) -> Self {
        self.criteria = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NetworkInfoModel> {
        Ok(NetworkInfoModel {
            criteria: self
                .criteria
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NetworkInfoModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkInfoModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NetworkInfoModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkInfoModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.NetworkIsModel.is`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum NetworkIsModelIs {
    WifiModel(WifiModel),
    MobileModel(MobileModel),
    UnknownModel(UnknownModel),
    Unknown(JsonValue),
}
impl fmt::Debug for NetworkIsModelIs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkIsModelIs([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.NetworkIsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NetworkIsModel {
    #[serde(rename = "is")]
    pub is: NetworkIsModelIs,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NetworkIsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["is"];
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
        map.serialize_entry("is", &self.is)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NetworkIsModel {
    pub fn builder() -> NetworkIsModelBuilder {
        <NetworkIsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NetworkIsModelBuilder {
    is: Option<NetworkIsModelIs>,
    extensions: Extensions<JsonValue>,
}
impl NetworkIsModelBuilder {
    pub fn is(mut self, value: NetworkIsModelIs) -> Self {
        self.is = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NetworkIsModel> {
        Ok(NetworkIsModel {
            is: self
                .is
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NetworkIsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkIsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NetworkIsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkIsModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.NetworkIsNotModel.is_not`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum NetworkIsNotModelIsNot {
    WifiModel(WifiModel),
    MobileModel(MobileModel),
    EthernetModel(EthernetModel),
    UnknownModel(UnknownModel),
    Unknown(JsonValue),
}
impl fmt::Debug for NetworkIsNotModelIsNot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkIsNotModelIsNot([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.NetworkIsNotModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NetworkIsNotModel {
    #[serde(rename = "is_not")]
    pub is_not: NetworkIsNotModelIsNot,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NetworkIsNotModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["is_not"];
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
        map.serialize_entry("is_not", &self.is_not)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NetworkIsNotModel {
    pub fn builder() -> NetworkIsNotModelBuilder {
        <NetworkIsNotModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NetworkIsNotModelBuilder {
    is_not: Option<NetworkIsNotModelIsNot>,
    extensions: Extensions<JsonValue>,
}
impl NetworkIsNotModelBuilder {
    pub fn is_not(mut self, value: NetworkIsNotModelIsNot) -> Self {
        self.is_not = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NetworkIsNotModel> {
        Ok(NetworkIsNotModel {
            is_not: self
                .is_not
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NetworkIsNotModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkIsNotModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NetworkIsNotModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkIsNotModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.NetworkTypeModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NetworkTypeModel {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NetworkTypeModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NetworkTypeModel {
    pub fn builder() -> NetworkTypeModelBuilder {
        <NetworkTypeModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NetworkTypeModelBuilder {
    extensions: Extensions<JsonValue>,
}
impl NetworkTypeModelBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NetworkTypeModel> {
        Ok(NetworkTypeModel {
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NetworkTypeModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkTypeModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NetworkTypeModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkTypeModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.OSContainsModel.contains`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum OSContainsModelContains {
    MicrosoftOSModel(MicrosoftOSModel),
    AppleOSModel(AppleOSModel),
    GoogleOSModel(GoogleOSModel),
    LinuxOSModel(LinuxOSModel),
    OtherOSModel(OtherOSModel),
    Unknown(JsonValue),
}
impl fmt::Debug for OSContainsModelContains {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OSContainsModelContains([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.OSContainsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OSContainsModel {
    #[serde(rename = "contains")]
    pub contains: OSContainsModelContains,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OSContainsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["contains"];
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
        map.serialize_entry("contains", &self.contains)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OSContainsModel {
    pub fn builder() -> OSContainsModelBuilder {
        <OSContainsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OSContainsModelBuilder {
    contains: Option<OSContainsModelContains>,
    extensions: Extensions<JsonValue>,
}
impl OSContainsModelBuilder {
    pub fn contains(mut self, value: OSContainsModelContains) -> Self {
        self.contains = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OSContainsModel> {
        Ok(OSContainsModel {
            contains: self
                .contains
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OSContainsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OSContainsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for OSContainsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OSContainsModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.OtherOSModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OtherOSModel {
    #[serde(rename = "Other")]
    pub other: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OtherOSModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["Other"];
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
        map.serialize_entry("Other", &self.other)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OtherOSModel {
    pub fn builder() -> OtherOSModelBuilder {
        <OtherOSModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OtherOSModelBuilder {
    other: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl OtherOSModelBuilder {
    pub fn other(mut self, value: String) -> Self {
        self.other = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OtherOSModel> {
        Ok(OtherOSModel {
            other: self
                .other
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OtherOSModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OtherOSModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for OtherOSModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OtherOSModel([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.PatchManagementCriteriaModel.is_enabled`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PatchManagementCriteriaModelIsEnabled {
    No,
    Yes,
    NotAvailable,
    Unknown(String),
}
impl PatchManagementCriteriaModelIsEnabled {
    pub fn as_str(&self) -> &str {
        match self {
            Self::No => "no",
            Self::Yes => "yes",
            Self::NotAvailable => "not-available",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for PatchManagementCriteriaModelIsEnabled {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for PatchManagementCriteriaModelIsEnabled {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "no" => Self::No,
            "yes" => Self::Yes,
            "not-available" => Self::NotAvailable,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for PatchManagementCriteriaModelIsEnabled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PatchManagementCriteriaModelIsEnabled([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.PatchManagementCriteriaModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PatchManagementCriteriaModel {
    #[serde(rename = "is_enabled", default)]
    pub is_enabled: Patch<PatchManagementCriteriaModelIsEnabled>,
    #[serde(rename = "is_installed", default)]
    pub is_installed: Patch<bool>,
    #[serde(rename = "missing_patches", default)]
    pub missing_patches: Patch<MissingPatchesModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PatchManagementCriteriaModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["is_enabled", "is_installed", "missing_patches"];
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
        if !self.is_enabled.is_unset() {
            map.serialize_entry("is_enabled", &self.is_enabled)?;
        }
        if !self.is_installed.is_unset() {
            map.serialize_entry("is_installed", &self.is_installed)?;
        }
        if !self.missing_patches.is_unset() {
            map.serialize_entry("missing_patches", &self.missing_patches)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PatchManagementCriteriaModel {
    pub fn builder() -> PatchManagementCriteriaModelBuilder {
        <PatchManagementCriteriaModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PatchManagementCriteriaModelBuilder {
    is_enabled: Patch<PatchManagementCriteriaModelIsEnabled>,
    is_installed: Patch<bool>,
    missing_patches: Patch<MissingPatchesModel>,
    extensions: Extensions<JsonValue>,
}
impl PatchManagementCriteriaModelBuilder {
    pub fn is_enabled(mut self, value: Patch<PatchManagementCriteriaModelIsEnabled>) -> Self {
        self.is_enabled = value;
        self
    }
    pub fn is_installed(mut self, value: Patch<bool>) -> Self {
        self.is_installed = value;
        self
    }
    pub fn missing_patches(mut self, value: Patch<MissingPatchesModel>) -> Self {
        self.missing_patches = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PatchManagementCriteriaModel> {
        Ok(PatchManagementCriteriaModel {
            is_enabled: self.is_enabled,
            is_installed: self.is_installed,
            missing_patches: self.missing_patches,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PatchManagementCriteriaModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PatchManagementCriteriaModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PatchManagementCriteriaModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PatchManagementCriteriaModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.PatchManagementModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PatchManagementModel {
    #[serde(rename = "criteria")]
    pub criteria: PatchManagementCriteriaModel,
    #[serde(rename = "exclude_vendor", default)]
    pub exclude_vendor: Patch<bool>,
    #[serde(rename = "vendor", default)]
    pub vendor: Patch<Vec<SecurityVendorModel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PatchManagementModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria", "exclude_vendor", "vendor"];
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
        map.serialize_entry("criteria", &self.criteria)?;
        if !self.exclude_vendor.is_unset() {
            map.serialize_entry("exclude_vendor", &self.exclude_vendor)?;
        }
        if !self.vendor.is_unset() {
            map.serialize_entry("vendor", &self.vendor)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PatchManagementModel {
    pub fn builder() -> PatchManagementModelBuilder {
        <PatchManagementModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PatchManagementModelBuilder {
    criteria: Option<PatchManagementCriteriaModel>,
    exclude_vendor: Patch<bool>,
    vendor: Patch<Vec<SecurityVendorModel>>,
    extensions: Extensions<JsonValue>,
}
impl PatchManagementModelBuilder {
    pub fn criteria(mut self, value: PatchManagementCriteriaModel) -> Self {
        self.criteria = Some(value);
        self
    }
    pub fn exclude_vendor(mut self, value: Patch<bool>) -> Self {
        self.exclude_vendor = value;
        self
    }
    pub fn vendor(mut self, value: Patch<Vec<SecurityVendorModel>>) -> Self {
        self.vendor = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PatchManagementModel> {
        Ok(PatchManagementModel {
            criteria: self
                .criteria
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            exclude_vendor: self.exclude_vendor,
            vendor: self.vendor,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PatchManagementModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PatchManagementModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PatchManagementModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PatchManagementModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.PlistKeyModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PlistKeyModel {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate", default)]
    pub negate: Patch<bool>,
    #[serde(rename = "value", default)]
    pub value: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PlistKeyModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "negate", "value"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.negate.is_unset() {
            map.serialize_entry("negate", &self.negate)?;
        }
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PlistKeyModel {
    pub fn builder() -> PlistKeyModelBuilder {
        <PlistKeyModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PlistKeyModelBuilder {
    name: Option<String>,
    negate: Patch<bool>,
    value: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PlistKeyModelBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate(mut self, value: Patch<bool>) -> Self {
        self.negate = value;
        self
    }
    pub fn value(mut self, value: Patch<String>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PlistKeyModel> {
        Ok(PlistKeyModel {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate: self.negate,
            value: self.value,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PlistKeyModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlistKeyModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PlistKeyModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlistKeyModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.PlistModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PlistModel {
    #[serde(rename = "key", default)]
    pub key: Patch<Vec<PlistKeyModel>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate", default)]
    pub negate: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PlistModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "name", "negate"];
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
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate.is_unset() {
            map.serialize_entry("negate", &self.negate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PlistModel {
    pub fn builder() -> PlistModelBuilder {
        <PlistModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PlistModelBuilder {
    key: Patch<Vec<PlistKeyModel>>,
    name: Option<String>,
    negate: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl PlistModelBuilder {
    pub fn key(mut self, value: Patch<Vec<PlistKeyModel>>) -> Self {
        self.key = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate(mut self, value: Patch<bool>) -> Self {
        self.negate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PlistModel> {
        Ok(PlistModel {
            key: self.key,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate: self.negate,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PlistModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlistModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PlistModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PlistModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.ProcessListItemModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ProcessListItemModel {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "running", default)]
    pub running: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ProcessListItemModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "running"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.running.is_unset() {
            map.serialize_entry("running", &self.running)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ProcessListItemModel {
    pub fn builder() -> ProcessListItemModelBuilder {
        <ProcessListItemModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ProcessListItemModelBuilder {
    name: Option<String>,
    running: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ProcessListItemModelBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn running(mut self, value: Patch<bool>) -> Self {
        self.running = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ProcessListItemModel> {
        Ok(ProcessListItemModel {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            running: self.running,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ProcessListItemModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProcessListItemModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ProcessListItemModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProcessListItemModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.RegistryKeyModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegistryKeyModel {
    #[serde(rename = "default_value_data", default)]
    pub default_value_data: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate", default)]
    pub negate: Patch<bool>,
    #[serde(rename = "registry_value", default)]
    pub registry_value: Patch<Vec<RegistryValueModel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegistryKeyModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["default_value_data", "name", "negate", "registry_value"];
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
        if !self.default_value_data.is_unset() {
            map.serialize_entry("default_value_data", &self.default_value_data)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.negate.is_unset() {
            map.serialize_entry("negate", &self.negate)?;
        }
        if !self.registry_value.is_unset() {
            map.serialize_entry("registry_value", &self.registry_value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegistryKeyModel {
    pub fn builder() -> RegistryKeyModelBuilder {
        <RegistryKeyModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegistryKeyModelBuilder {
    default_value_data: Patch<String>,
    name: Option<String>,
    negate: Patch<bool>,
    registry_value: Patch<Vec<RegistryValueModel>>,
    extensions: Extensions<JsonValue>,
}
impl RegistryKeyModelBuilder {
    pub fn default_value_data(mut self, value: Patch<String>) -> Self {
        self.default_value_data = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate(mut self, value: Patch<bool>) -> Self {
        self.negate = value;
        self
    }
    pub fn registry_value(mut self, value: Patch<Vec<RegistryValueModel>>) -> Self {
        self.registry_value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegistryKeyModel> {
        Ok(RegistryKeyModel {
            default_value_data: self.default_value_data,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate: self.negate,
            registry_value: self.registry_value,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegistryKeyModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryKeyModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegistryKeyModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryKeyModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.RegistryValueModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegistryValueModel {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "negate", default)]
    pub negate: Patch<bool>,
    #[serde(rename = "value_data", default)]
    pub value_data: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegistryValueModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "negate", "value_data"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.negate.is_unset() {
            map.serialize_entry("negate", &self.negate)?;
        }
        if !self.value_data.is_unset() {
            map.serialize_entry("value_data", &self.value_data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegistryValueModel {
    pub fn builder() -> RegistryValueModelBuilder {
        <RegistryValueModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegistryValueModelBuilder {
    name: Option<String>,
    negate: Patch<bool>,
    value_data: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RegistryValueModelBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn negate(mut self, value: Patch<bool>) -> Self {
        self.negate = value;
        self
    }
    pub fn value_data(mut self, value: Patch<String>) -> Self {
        self.value_data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegistryValueModel> {
        Ok(RegistryValueModel {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            negate: self.negate,
            value_data: self.value_data,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegistryValueModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryValueModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegistryValueModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistryValueModel([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.SecurityProductCriteriaModel.is_enabled`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SecurityProductCriteriaModelIsEnabled {
    No,
    Yes,
    NotAvailable,
    Unknown(String),
}
impl SecurityProductCriteriaModelIsEnabled {
    pub fn as_str(&self) -> &str {
        match self {
            Self::No => "no",
            Self::Yes => "yes",
            Self::NotAvailable => "not-available",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SecurityProductCriteriaModelIsEnabled {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SecurityProductCriteriaModelIsEnabled {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "no" => Self::No,
            "yes" => Self::Yes,
            "not-available" => Self::NotAvailable,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SecurityProductCriteriaModelIsEnabled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityProductCriteriaModelIsEnabled([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.SecurityProductCriteriaModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityProductCriteriaModel {
    #[serde(rename = "is_enabled", default)]
    pub is_enabled: Patch<SecurityProductCriteriaModelIsEnabled>,
    #[serde(rename = "is_installed", default)]
    pub is_installed: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityProductCriteriaModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["is_enabled", "is_installed"];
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
        if !self.is_enabled.is_unset() {
            map.serialize_entry("is_enabled", &self.is_enabled)?;
        }
        if !self.is_installed.is_unset() {
            map.serialize_entry("is_installed", &self.is_installed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityProductCriteriaModel {
    pub fn builder() -> SecurityProductCriteriaModelBuilder {
        <SecurityProductCriteriaModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityProductCriteriaModelBuilder {
    is_enabled: Patch<SecurityProductCriteriaModelIsEnabled>,
    is_installed: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl SecurityProductCriteriaModelBuilder {
    pub fn is_enabled(mut self, value: Patch<SecurityProductCriteriaModelIsEnabled>) -> Self {
        self.is_enabled = value;
        self
    }
    pub fn is_installed(mut self, value: Patch<bool>) -> Self {
        self.is_installed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityProductCriteriaModel> {
        Ok(SecurityProductCriteriaModel {
            is_enabled: self.is_enabled,
            is_installed: self.is_installed,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityProductCriteriaModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityProductCriteriaModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityProductCriteriaModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityProductCriteriaModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.SecurityProductModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityProductModel {
    #[serde(rename = "criteria")]
    pub criteria: SecurityProductCriteriaModel,
    #[serde(rename = "exclude_vendor", default)]
    pub exclude_vendor: Patch<bool>,
    #[serde(rename = "vendor", default)]
    pub vendor: Patch<Vec<SecurityVendorModel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityProductModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["criteria", "exclude_vendor", "vendor"];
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
        map.serialize_entry("criteria", &self.criteria)?;
        if !self.exclude_vendor.is_unset() {
            map.serialize_entry("exclude_vendor", &self.exclude_vendor)?;
        }
        if !self.vendor.is_unset() {
            map.serialize_entry("vendor", &self.vendor)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityProductModel {
    pub fn builder() -> SecurityProductModelBuilder {
        <SecurityProductModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityProductModelBuilder {
    criteria: Option<SecurityProductCriteriaModel>,
    exclude_vendor: Patch<bool>,
    vendor: Patch<Vec<SecurityVendorModel>>,
    extensions: Extensions<JsonValue>,
}
impl SecurityProductModelBuilder {
    pub fn criteria(mut self, value: SecurityProductCriteriaModel) -> Self {
        self.criteria = Some(value);
        self
    }
    pub fn exclude_vendor(mut self, value: Patch<bool>) -> Self {
        self.exclude_vendor = value;
        self
    }
    pub fn vendor(mut self, value: Patch<Vec<SecurityVendorModel>>) -> Self {
        self.vendor = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityProductModel> {
        Ok(SecurityProductModel {
            criteria: self
                .criteria
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            exclude_vendor: self.exclude_vendor,
            vendor: self.vendor,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityProductModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityProductModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityProductModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityProductModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.SecurityVendorModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityVendorModel {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "product", default)]
    pub product: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityVendorModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "product"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.product.is_unset() {
            map.serialize_entry("product", &self.product)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityVendorModel {
    pub fn builder() -> SecurityVendorModelBuilder {
        <SecurityVendorModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityVendorModelBuilder {
    name: Option<String>,
    product: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl SecurityVendorModelBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn product(mut self, value: Patch<Vec<String>>) -> Self {
        self.product = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityVendorModel> {
        Ok(SecurityVendorModel {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            product: self.product,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityVendorModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityVendorModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityVendorModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityVendorModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.StrContainsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StrContainsModel {
    #[serde(rename = "contains")]
    pub contains: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StrContainsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["contains"];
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
        map.serialize_entry("contains", &self.contains)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StrContainsModel {
    pub fn builder() -> StrContainsModelBuilder {
        <StrContainsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct StrContainsModelBuilder {
    contains: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StrContainsModelBuilder {
    pub fn contains(mut self, value: String) -> Self {
        self.contains = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StrContainsModel> {
        Ok(StrContainsModel {
            contains: self
                .contains
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for StrContainsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StrContainsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for StrContainsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StrContainsModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.StrIsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StrIsModel {
    #[serde(rename = "is")]
    pub is: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StrIsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["is"];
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
        map.serialize_entry("is", &self.is)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StrIsModel {
    pub fn builder() -> StrIsModelBuilder {
        <StrIsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct StrIsModelBuilder {
    is: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StrIsModelBuilder {
    pub fn is(mut self, value: String) -> Self {
        self.is = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StrIsModel> {
        Ok(StrIsModel {
            is: self
                .is
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for StrIsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StrIsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for StrIsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StrIsModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.StrIsNotModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StrIsNotModel {
    #[serde(rename = "is_not")]
    pub is_not: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StrIsNotModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["is_not"];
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
        map.serialize_entry("is_not", &self.is_not)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StrIsNotModel {
    pub fn builder() -> StrIsNotModelBuilder {
        <StrIsNotModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct StrIsNotModelBuilder {
    is_not: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StrIsNotModelBuilder {
    pub fn is_not(mut self, value: String) -> Self {
        self.is_not = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StrIsNotModel> {
        Ok(StrIsNotModel {
            is_not: self
                .is_not
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for StrIsNotModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StrIsNotModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for StrIsNotModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StrIsNotModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.UnknownModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UnknownModel {
    #[serde(rename = "unknown", default)]
    pub unknown: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UnknownModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["unknown"];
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
        if !self.unknown.is_unset() {
            map.serialize_entry("unknown", &self.unknown)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UnknownModel {
    pub fn builder() -> UnknownModelBuilder {
        <UnknownModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UnknownModelBuilder {
    unknown: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl UnknownModelBuilder {
    pub fn unknown(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.unknown = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UnknownModel> {
        Ok(UnknownModel {
            unknown: self.unknown,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UnknownModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UnknownModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for UnknownModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UnknownModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.VersionsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct VersionsModel {
    #[serde(rename = "versions")]
    pub versions: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for VersionsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["versions"];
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
        map.serialize_entry("versions", &self.versions)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl VersionsModel {
    pub fn builder() -> VersionsModelBuilder {
        <VersionsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct VersionsModelBuilder {
    versions: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl VersionsModelBuilder {
    pub fn versions(mut self, value: i64) -> Self {
        self.versions = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<VersionsModel> {
        Ok(VersionsModel {
            versions: self
                .versions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for VersionsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VersionsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for VersionsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VersionsModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_object.WifiModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WifiModel {
    #[serde(rename = "wifi", default)]
    pub wifi: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WifiModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["wifi"];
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
        if !self.wifi.is_unset() {
            map.serialize_entry("wifi", &self.wifi)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WifiModel {
    pub fn builder() -> WifiModelBuilder {
        <WifiModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WifiModelBuilder {
    wifi: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl WifiModelBuilder {
    pub fn wifi(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.wifi = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WifiModel> {
        Ok(WifiModel {
            wifi: self.wifi,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WifiModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WifiModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for WifiModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WifiModel([REDACTED])")
    }
}
