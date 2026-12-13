//! Generated from the pinned Enterprise DLP API v2 specification (pan.dev 5c22b41).
//! Regenerate with tools/generate_models.py; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::support::*;
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for vendor schema `s_pan5c22_dl2_7e582e185bb7680f4c173120`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuditResponse {
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "updated_at", default)]
    pub updated_at: Patch<String>,
    #[serde(rename = "created_by", default)]
    pub created_by: Patch<String>,
    #[serde(rename = "updated_by", default)]
    pub updated_by: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuditResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["created_at", "updated_at", "created_by", "updated_by"];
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
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.updated_by.is_unset() {
            map.serialize_entry("updated_by", &self.updated_by)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuditResponse {
    pub fn builder() -> AuditResponseBuilder {
        AuditResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_7e582e185bb7680f4c173120";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AuditResponseBuilder {
    created_at: Patch<String>,
    updated_at: Patch<String>,
    created_by: Patch<String>,
    updated_by: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuditResponseBuilder {
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn created_by(mut self, value: Patch<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn updated_by(mut self, value: Patch<String>) -> Self {
        self.updated_by = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuditResponse> {
        Ok(AuditResponse {
            created_at: self.created_at,
            updated_at: self.updated_at,
            created_by: self.created_by,
            updated_by: self.updated_by,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AuditResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AuditResponse::parse(value, mode)
    }
}
impl fmt::Debug for AuditResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuditResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuditResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuditResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_50b5740962cde62705b3097f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ClassifiersDTO {
    #[serde(rename = "data_profile_id", default)]
    pub data_profile_id: Patch<FiniteNumber>,
    #[serde(rename = "file_types", default)]
    pub file_types: Patch<FileTypesDTO>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ClassifiersDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data_profile_id", "file_types"];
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
        if !self.data_profile_id.is_unset() {
            map.serialize_entry("data_profile_id", &self.data_profile_id)?;
        }
        if !self.file_types.is_unset() {
            map.serialize_entry("file_types", &self.file_types)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ClassifiersDTO {
    pub fn builder() -> ClassifiersDTOBuilder {
        ClassifiersDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_50b5740962cde62705b3097f";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ClassifiersDTOBuilder {
    data_profile_id: Patch<FiniteNumber>,
    file_types: Patch<FileTypesDTO>,
    extensions: Extensions<JsonValue>,
}
impl ClassifiersDTOBuilder {
    pub fn data_profile_id(mut self, value: Patch<FiniteNumber>) -> Self {
        self.data_profile_id = value;
        self
    }
    pub fn file_types(mut self, value: Patch<FileTypesDTO>) -> Self {
        self.file_types = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ClassifiersDTO> {
        Ok(ClassifiersDTO {
            data_profile_id: self.data_profile_id,
            file_types: self.file_types,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ClassifiersDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ClassifiersDTO::parse(value, mode)
    }
}
impl fmt::Debug for ClassifiersDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClassifiersDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for ClassifiersDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClassifiersDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_bac8a25afd1b1f733026acd9`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DocMetadataDTO(TypedMap<JsonValue>);
impl DocMetadataDTO {
    pub fn new(value: TypedMap<JsonValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &TypedMap<JsonValue> {
        &self.0
    }
    pub fn into_inner(self) -> TypedMap<JsonValue> {
        self.0
    }
}
impl fmt::Debug for DocMetadataDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocMetadataDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_5697ef381183a8f4903c5c4b`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DocumentTypePatchRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "category")]
    pub category: DocumentTypePatchRequestCategory,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "original_file_name")]
    pub original_file_name: String,
    #[serde(rename = "l1_category_id", default)]
    pub l1_category_id: Patch<FiniteNumber>,
    #[serde(rename = "l2_category_id", default)]
    pub l2_category_id: Patch<FiniteNumber>,
    #[serde(rename = "detection_technique")]
    pub detection_technique: DocumentTypePatchRequestDetectionTechnique,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DocumentTypePatchRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "category",
            "description",
            "original_file_name",
            "l1_category_id",
            "l2_category_id",
            "detection_technique",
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("category", &self.category)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("original_file_name", &self.original_file_name)?;
        if !self.l1_category_id.is_unset() {
            map.serialize_entry("l1_category_id", &self.l1_category_id)?;
        }
        if !self.l2_category_id.is_unset() {
            map.serialize_entry("l2_category_id", &self.l2_category_id)?;
        }
        map.serialize_entry("detection_technique", &self.detection_technique)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DocumentTypePatchRequest {
    pub fn builder() -> DocumentTypePatchRequestBuilder {
        DocumentTypePatchRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_5697ef381183a8f4903c5c4b";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DocumentTypePatchRequestBuilder {
    name: Option<String>,
    category: Option<DocumentTypePatchRequestCategory>,
    description: Patch<String>,
    original_file_name: Option<String>,
    l1_category_id: Patch<FiniteNumber>,
    l2_category_id: Patch<FiniteNumber>,
    detection_technique: Option<DocumentTypePatchRequestDetectionTechnique>,
    extensions: Extensions<JsonValue>,
}
impl DocumentTypePatchRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn category(mut self, value: DocumentTypePatchRequestCategory) -> Self {
        self.category = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn original_file_name(mut self, value: String) -> Self {
        self.original_file_name = Some(value);
        self
    }
    pub fn l1_category_id(mut self, value: Patch<FiniteNumber>) -> Self {
        self.l1_category_id = value;
        self
    }
    pub fn l2_category_id(mut self, value: Patch<FiniteNumber>) -> Self {
        self.l2_category_id = value;
        self
    }
    pub fn detection_technique(
        mut self,
        value: DocumentTypePatchRequestDetectionTechnique,
    ) -> Self {
        self.detection_technique = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DocumentTypePatchRequest> {
        Ok(DocumentTypePatchRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            original_file_name: self
                .original_file_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            l1_category_id: self.l1_category_id,
            l2_category_id: self.l2_category_id,
            detection_technique: self
                .detection_technique
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DocumentTypePatchRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DocumentTypePatchRequest::parse(value, mode)
    }
}
impl fmt::Debug for DocumentTypePatchRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypePatchRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DocumentTypePatchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypePatchRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_c3c536636885ae94bae4123a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypePatchRequestCategory {
    Academic,
    Confidential,
    Employment,
    Financial,
    Government,
    Healthcare,
    Legal,
    Marketing,
    SourceCode,
    Unknown(String),
}
impl DocumentTypePatchRequestCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Academic => "Academic",
            Self::Confidential => "Confidential",
            Self::Employment => "Employment",
            Self::Financial => "Financial",
            Self::Government => "Government",
            Self::Healthcare => "Healthcare",
            Self::Legal => "Legal",
            Self::Marketing => "Marketing",
            Self::SourceCode => "Source Code",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypePatchRequestCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypePatchRequestCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "Academic" => Self::Academic,
            "Confidential" => Self::Confidential,
            "Employment" => Self::Employment,
            "Financial" => Self::Financial,
            "Government" => Self::Government,
            "Healthcare" => Self::Healthcare,
            "Legal" => Self::Legal,
            "Marketing" => Self::Marketing,
            "Source Code" => Self::SourceCode,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypePatchRequestCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypePatchRequestCategory([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_55ea7798d4c83b87d50c5fda`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypePatchRequestDetectionTechnique {
    Edm,
    DocumentFingerprint,
    TrainableClassifier,
    MlDocument,
    Regex,
    WeightedRegex,
    Ml,
    TitusTag,
    Wildfire,
    FileProperty,
    Dictionary,
    Pab,
    DocumentClassifier,
    Unknown(String),
}
impl DocumentTypePatchRequestDetectionTechnique {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Edm => "edm",
            Self::DocumentFingerprint => "document_fingerprint",
            Self::TrainableClassifier => "trainable_classifier",
            Self::MlDocument => "ml_document",
            Self::Regex => "regex",
            Self::WeightedRegex => "weighted_regex",
            Self::Ml => "ml",
            Self::TitusTag => "titus_tag",
            Self::Wildfire => "wildfire",
            Self::FileProperty => "file_property",
            Self::Dictionary => "dictionary",
            Self::Pab => "pab",
            Self::DocumentClassifier => "document_classifier",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypePatchRequestDetectionTechnique {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypePatchRequestDetectionTechnique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "edm" => Self::Edm,
            "document_fingerprint" => Self::DocumentFingerprint,
            "trainable_classifier" => Self::TrainableClassifier,
            "ml_document" => Self::MlDocument,
            "regex" => Self::Regex,
            "weighted_regex" => Self::WeightedRegex,
            "ml" => Self::Ml,
            "titus_tag" => Self::TitusTag,
            "wildfire" => Self::Wildfire,
            "file_property" => Self::FileProperty,
            "dictionary" => Self::Dictionary,
            "pab" => Self::Pab,
            "document_classifier" => Self::DocumentClassifier,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypePatchRequestDetectionTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypePatchRequestDetectionTechnique([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_b2d013f47d148f10e113aab5`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DocumentTypeRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "category")]
    pub category: DocumentTypeRequestCategory,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "original_file_name")]
    pub original_file_name: String,
    #[serde(rename = "l1_category_id", default)]
    pub l1_category_id: Patch<FiniteNumber>,
    #[serde(rename = "l2_category_id", default)]
    pub l2_category_id: Patch<FiniteNumber>,
    #[serde(rename = "detection_technique")]
    pub detection_technique: DocumentTypeRequestDetectionTechnique,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DocumentTypeRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "category",
            "description",
            "original_file_name",
            "l1_category_id",
            "l2_category_id",
            "detection_technique",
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("category", &self.category)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("original_file_name", &self.original_file_name)?;
        if !self.l1_category_id.is_unset() {
            map.serialize_entry("l1_category_id", &self.l1_category_id)?;
        }
        if !self.l2_category_id.is_unset() {
            map.serialize_entry("l2_category_id", &self.l2_category_id)?;
        }
        map.serialize_entry("detection_technique", &self.detection_technique)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DocumentTypeRequest {
    pub fn builder() -> DocumentTypeRequestBuilder {
        DocumentTypeRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_b2d013f47d148f10e113aab5";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DocumentTypeRequestBuilder {
    name: Option<String>,
    category: Option<DocumentTypeRequestCategory>,
    description: Patch<String>,
    original_file_name: Option<String>,
    l1_category_id: Patch<FiniteNumber>,
    l2_category_id: Patch<FiniteNumber>,
    detection_technique: Option<DocumentTypeRequestDetectionTechnique>,
    extensions: Extensions<JsonValue>,
}
impl DocumentTypeRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn category(mut self, value: DocumentTypeRequestCategory) -> Self {
        self.category = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn original_file_name(mut self, value: String) -> Self {
        self.original_file_name = Some(value);
        self
    }
    pub fn l1_category_id(mut self, value: Patch<FiniteNumber>) -> Self {
        self.l1_category_id = value;
        self
    }
    pub fn l2_category_id(mut self, value: Patch<FiniteNumber>) -> Self {
        self.l2_category_id = value;
        self
    }
    pub fn detection_technique(mut self, value: DocumentTypeRequestDetectionTechnique) -> Self {
        self.detection_technique = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DocumentTypeRequest> {
        Ok(DocumentTypeRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            original_file_name: self
                .original_file_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            l1_category_id: self.l1_category_id,
            l2_category_id: self.l2_category_id,
            detection_technique: self
                .detection_technique
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DocumentTypeRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DocumentTypeRequest::parse(value, mode)
    }
}
impl fmt::Debug for DocumentTypeRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DocumentTypeRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_14a40889ffd438e01bd29d1a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypeRequestCategory {
    Academic,
    Confidential,
    Employment,
    Financial,
    Government,
    Healthcare,
    Legal,
    Marketing,
    SourceCode,
    Unknown(String),
}
impl DocumentTypeRequestCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Academic => "Academic",
            Self::Confidential => "Confidential",
            Self::Employment => "Employment",
            Self::Financial => "Financial",
            Self::Government => "Government",
            Self::Healthcare => "Healthcare",
            Self::Legal => "Legal",
            Self::Marketing => "Marketing",
            Self::SourceCode => "Source Code",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypeRequestCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypeRequestCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "Academic" => Self::Academic,
            "Confidential" => Self::Confidential,
            "Employment" => Self::Employment,
            "Financial" => Self::Financial,
            "Government" => Self::Government,
            "Healthcare" => Self::Healthcare,
            "Legal" => Self::Legal,
            "Marketing" => Self::Marketing,
            "Source Code" => Self::SourceCode,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypeRequestCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeRequestCategory([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_f6dfd2e58acf56e98669db4e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypeRequestDetectionTechnique {
    Edm,
    DocumentFingerprint,
    TrainableClassifier,
    MlDocument,
    Regex,
    WeightedRegex,
    Ml,
    TitusTag,
    Wildfire,
    FileProperty,
    Dictionary,
    Pab,
    DocumentClassifier,
    Unknown(String),
}
impl DocumentTypeRequestDetectionTechnique {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Edm => "edm",
            Self::DocumentFingerprint => "document_fingerprint",
            Self::TrainableClassifier => "trainable_classifier",
            Self::MlDocument => "ml_document",
            Self::Regex => "regex",
            Self::WeightedRegex => "weighted_regex",
            Self::Ml => "ml",
            Self::TitusTag => "titus_tag",
            Self::Wildfire => "wildfire",
            Self::FileProperty => "file_property",
            Self::Dictionary => "dictionary",
            Self::Pab => "pab",
            Self::DocumentClassifier => "document_classifier",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypeRequestDetectionTechnique {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypeRequestDetectionTechnique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "edm" => Self::Edm,
            "document_fingerprint" => Self::DocumentFingerprint,
            "trainable_classifier" => Self::TrainableClassifier,
            "ml_document" => Self::MlDocument,
            "regex" => Self::Regex,
            "weighted_regex" => Self::WeightedRegex,
            "ml" => Self::Ml,
            "titus_tag" => Self::TitusTag,
            "wildfire" => Self::Wildfire,
            "file_property" => Self::FileProperty,
            "dictionary" => Self::Dictionary,
            "pab" => Self::Pab,
            "document_classifier" => Self::DocumentClassifier,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypeRequestDetectionTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeRequestDetectionTechnique([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_d7db52746548b1370c99e0d5`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DocumentTypeResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "category", default)]
    pub category: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<DocumentTypeResponseType>,
    #[serde(rename = "detection_technique", default)]
    pub detection_technique: Patch<DocumentTypeResponseDetectionTechnique>,
    #[serde(rename = "detection_sub_technique", default)]
    pub detection_sub_technique: Patch<DocumentTypeResponseDetectionSubTechnique>,
    #[serde(rename = "status", default)]
    pub status: Patch<DocumentTypeResponseStatus>,
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<DocMetadataDTO>,
    #[serde(rename = "license_type", default)]
    pub license_type: Patch<DocumentTypeResponseLicenseType>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "supported_confidence_levels", default)]
    pub supported_confidence_levels: Patch<Vec<DocumentTypeResponseSupportedConfidenceLevelsItem>>,
    #[serde(rename = "audit_metadata", default)]
    pub audit_metadata: Patch<AuditResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DocumentTypeResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "category",
            "type",
            "detection_technique",
            "detection_sub_technique",
            "status",
            "metadata",
            "license_type",
            "version",
            "supported_confidence_levels",
            "audit_metadata",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.detection_technique.is_unset() {
            map.serialize_entry("detection_technique", &self.detection_technique)?;
        }
        if !self.detection_sub_technique.is_unset() {
            map.serialize_entry("detection_sub_technique", &self.detection_sub_technique)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.license_type.is_unset() {
            map.serialize_entry("license_type", &self.license_type)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.supported_confidence_levels.is_unset() {
            map.serialize_entry(
                "supported_confidence_levels",
                &self.supported_confidence_levels,
            )?;
        }
        if !self.audit_metadata.is_unset() {
            map.serialize_entry("audit_metadata", &self.audit_metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DocumentTypeResponse {
    pub fn builder() -> DocumentTypeResponseBuilder {
        DocumentTypeResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_d7db52746548b1370c99e0d5";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DocumentTypeResponseBuilder {
    id: Patch<String>,
    name: Patch<String>,
    description: Patch<String>,
    category: Patch<String>,
    r#type: Patch<DocumentTypeResponseType>,
    detection_technique: Patch<DocumentTypeResponseDetectionTechnique>,
    detection_sub_technique: Patch<DocumentTypeResponseDetectionSubTechnique>,
    status: Patch<DocumentTypeResponseStatus>,
    metadata: Patch<DocMetadataDTO>,
    license_type: Patch<DocumentTypeResponseLicenseType>,
    version: Patch<FiniteNumber>,
    supported_confidence_levels: Patch<Vec<DocumentTypeResponseSupportedConfidenceLevelsItem>>,
    audit_metadata: Patch<AuditResponse>,
    extensions: Extensions<JsonValue>,
}
impl DocumentTypeResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn category(mut self, value: Patch<String>) -> Self {
        self.category = value;
        self
    }
    pub fn r#type(mut self, value: Patch<DocumentTypeResponseType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn detection_technique(
        mut self,
        value: Patch<DocumentTypeResponseDetectionTechnique>,
    ) -> Self {
        self.detection_technique = value;
        self
    }
    pub fn detection_sub_technique(
        mut self,
        value: Patch<DocumentTypeResponseDetectionSubTechnique>,
    ) -> Self {
        self.detection_sub_technique = value;
        self
    }
    pub fn status(mut self, value: Patch<DocumentTypeResponseStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn metadata(mut self, value: Patch<DocMetadataDTO>) -> Self {
        self.metadata = value;
        self
    }
    pub fn license_type(mut self, value: Patch<DocumentTypeResponseLicenseType>) -> Self {
        self.license_type = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn supported_confidence_levels(
        mut self,
        value: Patch<Vec<DocumentTypeResponseSupportedConfidenceLevelsItem>>,
    ) -> Self {
        self.supported_confidence_levels = value;
        self
    }
    pub fn audit_metadata(mut self, value: Patch<AuditResponse>) -> Self {
        self.audit_metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DocumentTypeResponse> {
        Ok(DocumentTypeResponse {
            id: self.id,
            name: self.name,
            description: self.description,
            category: self.category,
            r#type: self.r#type,
            detection_technique: self.detection_technique,
            detection_sub_technique: self.detection_sub_technique,
            status: self.status,
            metadata: self.metadata,
            license_type: self.license_type,
            version: self.version,
            supported_confidence_levels: self.supported_confidence_levels,
            audit_metadata: self.audit_metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DocumentTypeResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DocumentTypeResponse::parse(value, mode)
    }
}
impl fmt::Debug for DocumentTypeResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DocumentTypeResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_c30bd0ff7157a06bf1b9132a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypeResponseDetectionSubTechnique {
    Dnn,
    Gamma,
    MlGateway,
    Encoding,
    PasswordProtected,
    Encryption,
    Compression,
    Threshold,
    Unknown(String),
}
impl DocumentTypeResponseDetectionSubTechnique {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Dnn => "dnn",
            Self::Gamma => "gamma",
            Self::MlGateway => "ml_gateway",
            Self::Encoding => "encoding",
            Self::PasswordProtected => "password_protected",
            Self::Encryption => "encryption",
            Self::Compression => "compression",
            Self::Threshold => "threshold",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypeResponseDetectionSubTechnique {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypeResponseDetectionSubTechnique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "dnn" => Self::Dnn,
            "gamma" => Self::Gamma,
            "ml_gateway" => Self::MlGateway,
            "encoding" => Self::Encoding,
            "password_protected" => Self::PasswordProtected,
            "encryption" => Self::Encryption,
            "compression" => Self::Compression,
            "threshold" => Self::Threshold,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypeResponseDetectionSubTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeResponseDetectionSubTechnique([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_7382e13c9e59d80cddc62e31`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypeResponseDetectionTechnique {
    Edm,
    DocumentFingerprint,
    TrainableClassifier,
    MlDocument,
    Regex,
    WeightedRegex,
    Ml,
    TitusTag,
    Wildfire,
    FileProperty,
    Dictionary,
    Pab,
    DocumentClassifier,
    Unknown(String),
}
impl DocumentTypeResponseDetectionTechnique {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Edm => "edm",
            Self::DocumentFingerprint => "document_fingerprint",
            Self::TrainableClassifier => "trainable_classifier",
            Self::MlDocument => "ml_document",
            Self::Regex => "regex",
            Self::WeightedRegex => "weighted_regex",
            Self::Ml => "ml",
            Self::TitusTag => "titus_tag",
            Self::Wildfire => "wildfire",
            Self::FileProperty => "file_property",
            Self::Dictionary => "dictionary",
            Self::Pab => "pab",
            Self::DocumentClassifier => "document_classifier",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypeResponseDetectionTechnique {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypeResponseDetectionTechnique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "edm" => Self::Edm,
            "document_fingerprint" => Self::DocumentFingerprint,
            "trainable_classifier" => Self::TrainableClassifier,
            "ml_document" => Self::MlDocument,
            "regex" => Self::Regex,
            "weighted_regex" => Self::WeightedRegex,
            "ml" => Self::Ml,
            "titus_tag" => Self::TitusTag,
            "wildfire" => Self::Wildfire,
            "file_property" => Self::FileProperty,
            "dictionary" => Self::Dictionary,
            "pab" => Self::Pab,
            "document_classifier" => Self::DocumentClassifier,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypeResponseDetectionTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeResponseDetectionTechnique([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_c0f50f44fff1859775b5a806`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypeResponseLicenseType {
    Standard,
    Enterprise,
    Essentials,
    Unknown(String),
}
impl DocumentTypeResponseLicenseType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Standard => "standard",
            Self::Enterprise => "enterprise",
            Self::Essentials => "essentials",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypeResponseLicenseType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypeResponseLicenseType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "standard" => Self::Standard,
            "enterprise" => Self::Enterprise,
            "essentials" => Self::Essentials,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypeResponseLicenseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeResponseLicenseType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_2c1505eae6bd468b42c6c149`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypeResponseStatus {
    Completed,
    Failed,
    InProgress,
    Available,
    Unknown(String),
}
impl DocumentTypeResponseStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::InProgress => "inProgress",
            Self::Available => "available",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypeResponseStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypeResponseStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "inProgress" => Self::InProgress,
            "available" => Self::Available,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypeResponseStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeResponseStatus([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_e3f3b6a76d0e8e1560361177`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypeResponseSupportedConfidenceLevelsItem {
    Low,
    Medium,
    High,
    Unknown(String),
}
impl DocumentTypeResponseSupportedConfidenceLevelsItem {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypeResponseSupportedConfidenceLevelsItem {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypeResponseSupportedConfidenceLevelsItem {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypeResponseSupportedConfidenceLevelsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeResponseSupportedConfidenceLevelsItem([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_17b5ffb71a852cd490f1f306`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentTypeResponseType {
    Custom,
    Predefined,
    Unknown(String),
}
impl DocumentTypeResponseType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Custom => "custom",
            Self::Predefined => "predefined",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DocumentTypeResponseType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DocumentTypeResponseType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "custom" => Self::Custom,
            "predefined" => Self::Predefined,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DocumentTypeResponseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DocumentTypeResponseType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_f1484e6ec842d80bd8f3de56`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EdmDatasetResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "region_name", default)]
    pub region_name: Patch<String>,
    #[serde(rename = "tenant_id", default)]
    pub tenant_id: Patch<String>,
    #[serde(rename = "index_status", default)]
    pub index_status: Patch<EdmDatasetResponseIndexStatus>,
    #[serde(rename = "active_fields", default)]
    pub active_fields: Patch<Vec<EdmField>>,
    #[serde(rename = "all_fields", default)]
    pub all_fields: Patch<Vec<EdmField>>,
    #[serde(rename = "audit_metadata", default)]
    pub audit_metadata: Patch<AuditResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EdmDatasetResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "region_name",
            "tenant_id",
            "index_status",
            "active_fields",
            "all_fields",
            "audit_metadata",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.region_name.is_unset() {
            map.serialize_entry("region_name", &self.region_name)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.index_status.is_unset() {
            map.serialize_entry("index_status", &self.index_status)?;
        }
        if !self.active_fields.is_unset() {
            map.serialize_entry("active_fields", &self.active_fields)?;
        }
        if !self.all_fields.is_unset() {
            map.serialize_entry("all_fields", &self.all_fields)?;
        }
        if !self.audit_metadata.is_unset() {
            map.serialize_entry("audit_metadata", &self.audit_metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EdmDatasetResponse {
    pub fn builder() -> EdmDatasetResponseBuilder {
        EdmDatasetResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_f1484e6ec842d80bd8f3de56";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EdmDatasetResponseBuilder {
    id: Patch<String>,
    name: Patch<String>,
    region_name: Patch<String>,
    tenant_id: Patch<String>,
    index_status: Patch<EdmDatasetResponseIndexStatus>,
    active_fields: Patch<Vec<EdmField>>,
    all_fields: Patch<Vec<EdmField>>,
    audit_metadata: Patch<AuditResponse>,
    extensions: Extensions<JsonValue>,
}
impl EdmDatasetResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn region_name(mut self, value: Patch<String>) -> Self {
        self.region_name = value;
        self
    }
    pub fn tenant_id(mut self, value: Patch<String>) -> Self {
        self.tenant_id = value;
        self
    }
    pub fn index_status(mut self, value: Patch<EdmDatasetResponseIndexStatus>) -> Self {
        self.index_status = value;
        self
    }
    pub fn active_fields(mut self, value: Patch<Vec<EdmField>>) -> Self {
        self.active_fields = value;
        self
    }
    pub fn all_fields(mut self, value: Patch<Vec<EdmField>>) -> Self {
        self.all_fields = value;
        self
    }
    pub fn audit_metadata(mut self, value: Patch<AuditResponse>) -> Self {
        self.audit_metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EdmDatasetResponse> {
        Ok(EdmDatasetResponse {
            id: self.id,
            name: self.name,
            region_name: self.region_name,
            tenant_id: self.tenant_id,
            index_status: self.index_status,
            active_fields: self.active_fields,
            all_fields: self.all_fields,
            audit_metadata: self.audit_metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<EdmDatasetResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EdmDatasetResponse::parse(value, mode)
    }
}
impl fmt::Debug for EdmDatasetResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EdmDatasetResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for EdmDatasetResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EdmDatasetResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_e8e6b2b9f09b19d65605d664`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EdmDatasetResponseIndexStatus {
    Failed,
    Queued,
    Success,
    Unknown(String),
}
impl EdmDatasetResponseIndexStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Failed => "failed",
            Self::Queued => "queued",
            Self::Success => "success",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EdmDatasetResponseIndexStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EdmDatasetResponseIndexStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "failed" => Self::Failed,
            "queued" => Self::Queued,
            "success" => Self::Success,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EdmDatasetResponseIndexStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EdmDatasetResponseIndexStatus([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_c6ccba06beb5fc735cf56700`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EdmField {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EdmField {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "name", "type"];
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EdmField {
    pub fn builder() -> EdmFieldBuilder {
        EdmFieldBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_c6ccba06beb5fc735cf56700";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EdmFieldBuilder {
    id: Patch<String>,
    name: Patch<String>,
    r#type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl EdmFieldBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn r#type(mut self, value: Patch<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EdmField> {
        Ok(EdmField {
            id: self.id,
            name: self.name,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<EdmField> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EdmField::parse(value, mode)
    }
}
impl fmt::Debug for EdmFieldBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EdmFieldBuilder([REDACTED])")
    }
}
impl fmt::Debug for EdmField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EdmField([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_cf1f9bd0e43a0128204e6a35`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EndpointPolicyPatchRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "type")]
    pub r#type: EndpointPolicyPatchRequestType,
    #[serde(rename = "severity")]
    pub severity: EndpointPolicyPatchRequestSeverity,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "classifiers", default)]
    pub classifiers: Patch<ClassifiersDTO>,
    #[serde(rename = "scope")]
    pub scope: ScopeDTO,
    #[serde(rename = "response")]
    pub response: ResponseDTO,
    #[serde(rename = "priority", default)]
    pub priority: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EndpointPolicyPatchRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "type",
            "severity",
            "enabled",
            "classifiers",
            "scope",
            "response",
            "priority",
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
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("severity", &self.severity)?;
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.classifiers.is_unset() {
            map.serialize_entry("classifiers", &self.classifiers)?;
        }
        map.serialize_entry("scope", &self.scope)?;
        map.serialize_entry("response", &self.response)?;
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EndpointPolicyPatchRequest {
    pub fn builder() -> EndpointPolicyPatchRequestBuilder {
        EndpointPolicyPatchRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_cf1f9bd0e43a0128204e6a35";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EndpointPolicyPatchRequestBuilder {
    name: Option<String>,
    description: Patch<String>,
    r#type: Option<EndpointPolicyPatchRequestType>,
    severity: Option<EndpointPolicyPatchRequestSeverity>,
    enabled: Option<bool>,
    classifiers: Patch<ClassifiersDTO>,
    scope: Option<ScopeDTO>,
    response: Option<ResponseDTO>,
    priority: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl EndpointPolicyPatchRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#type(mut self, value: EndpointPolicyPatchRequestType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn severity(mut self, value: EndpointPolicyPatchRequestSeverity) -> Self {
        self.severity = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn classifiers(mut self, value: Patch<ClassifiersDTO>) -> Self {
        self.classifiers = value;
        self
    }
    pub fn scope(mut self, value: ScopeDTO) -> Self {
        self.scope = Some(value);
        self
    }
    pub fn response(mut self, value: ResponseDTO) -> Self {
        self.response = Some(value);
        self
    }
    pub fn priority(mut self, value: Patch<FiniteNumber>) -> Self {
        self.priority = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EndpointPolicyPatchRequest> {
        Ok(EndpointPolicyPatchRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            severity: self
                .severity
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            classifiers: self.classifiers,
            scope: self
                .scope
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            priority: self.priority,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<EndpointPolicyPatchRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EndpointPolicyPatchRequest::parse(value, mode)
    }
}
impl fmt::Debug for EndpointPolicyPatchRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyPatchRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for EndpointPolicyPatchRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyPatchRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_369d70a556a10a4ec07e6923`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EndpointPolicyPatchRequestSeverity {
    Informational,
    Low,
    Medium,
    High,
    Critical,
    Unknown(String),
}
impl EndpointPolicyPatchRequestSeverity {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Informational => "informational",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EndpointPolicyPatchRequestSeverity {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EndpointPolicyPatchRequestSeverity {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "informational" => Self::Informational,
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            "critical" => Self::Critical,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EndpointPolicyPatchRequestSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyPatchRequestSeverity([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_572a8ce3de91031f799d781e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EndpointPolicyPatchRequestType {
    EndpointPeripheralControl,
    EndpointDataInMotion,
    Network,
    Unknown(String),
}
impl EndpointPolicyPatchRequestType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::EndpointPeripheralControl => "endpoint_peripheral_control",
            Self::EndpointDataInMotion => "endpoint_data_in_motion",
            Self::Network => "network",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EndpointPolicyPatchRequestType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EndpointPolicyPatchRequestType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "endpoint_peripheral_control" => Self::EndpointPeripheralControl,
            "endpoint_data_in_motion" => Self::EndpointDataInMotion,
            "network" => Self::Network,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EndpointPolicyPatchRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyPatchRequestType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_342b9ba011dd5907a330f218`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EndpointPolicyRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "type")]
    pub r#type: EndpointPolicyRequestType,
    #[serde(rename = "severity")]
    pub severity: EndpointPolicyRequestSeverity,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "classifiers", default)]
    pub classifiers: Patch<ClassifiersDTO>,
    #[serde(rename = "scope")]
    pub scope: ScopeDTO,
    #[serde(rename = "response")]
    pub response: ResponseDTO,
    #[serde(rename = "priority", default)]
    pub priority: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EndpointPolicyRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "type",
            "severity",
            "enabled",
            "classifiers",
            "scope",
            "response",
            "priority",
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
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("severity", &self.severity)?;
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.classifiers.is_unset() {
            map.serialize_entry("classifiers", &self.classifiers)?;
        }
        map.serialize_entry("scope", &self.scope)?;
        map.serialize_entry("response", &self.response)?;
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EndpointPolicyRequest {
    pub fn builder() -> EndpointPolicyRequestBuilder {
        EndpointPolicyRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_342b9ba011dd5907a330f218";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EndpointPolicyRequestBuilder {
    name: Option<String>,
    description: Patch<String>,
    r#type: Option<EndpointPolicyRequestType>,
    severity: Option<EndpointPolicyRequestSeverity>,
    enabled: Option<bool>,
    classifiers: Patch<ClassifiersDTO>,
    scope: Option<ScopeDTO>,
    response: Option<ResponseDTO>,
    priority: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl EndpointPolicyRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#type(mut self, value: EndpointPolicyRequestType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn severity(mut self, value: EndpointPolicyRequestSeverity) -> Self {
        self.severity = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn classifiers(mut self, value: Patch<ClassifiersDTO>) -> Self {
        self.classifiers = value;
        self
    }
    pub fn scope(mut self, value: ScopeDTO) -> Self {
        self.scope = Some(value);
        self
    }
    pub fn response(mut self, value: ResponseDTO) -> Self {
        self.response = Some(value);
        self
    }
    pub fn priority(mut self, value: Patch<FiniteNumber>) -> Self {
        self.priority = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EndpointPolicyRequest> {
        Ok(EndpointPolicyRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            severity: self
                .severity
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            classifiers: self.classifiers,
            scope: self
                .scope
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            response: self
                .response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            priority: self.priority,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<EndpointPolicyRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EndpointPolicyRequest::parse(value, mode)
    }
}
impl fmt::Debug for EndpointPolicyRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for EndpointPolicyRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_d17f79f8d8a9c500e4a557a8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EndpointPolicyRequestSeverity {
    Informational,
    Low,
    Medium,
    High,
    Critical,
    Unknown(String),
}
impl EndpointPolicyRequestSeverity {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Informational => "informational",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EndpointPolicyRequestSeverity {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EndpointPolicyRequestSeverity {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "informational" => Self::Informational,
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            "critical" => Self::Critical,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EndpointPolicyRequestSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyRequestSeverity([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_b72e438d8cae6a4603a2ffa1`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EndpointPolicyRequestType {
    EndpointPeripheralControl,
    EndpointDataInMotion,
    Network,
    Unknown(String),
}
impl EndpointPolicyRequestType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::EndpointPeripheralControl => "endpoint_peripheral_control",
            Self::EndpointDataInMotion => "endpoint_data_in_motion",
            Self::Network => "network",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EndpointPolicyRequestType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EndpointPolicyRequestType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "endpoint_peripheral_control" => Self::EndpointPeripheralControl,
            "endpoint_data_in_motion" => Self::EndpointDataInMotion,
            "network" => Self::Network,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EndpointPolicyRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyRequestType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_4c717e34f1471c7ba9f40747`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EndpointPolicyResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<EndpointPolicyResponseType>,
    #[serde(rename = "severity", default)]
    pub severity: Patch<EndpointPolicyResponseSeverity>,
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "classifiers", default)]
    pub classifiers: Patch<ClassifiersDTO>,
    #[serde(rename = "scope", default)]
    pub scope: Patch<ScopeDTO>,
    #[serde(rename = "response", default)]
    pub response: Patch<ResponseDTO>,
    #[serde(rename = "priority", default)]
    pub priority: Patch<FiniteNumber>,
    #[serde(rename = "audit_metadata", default)]
    pub audit_metadata: Patch<AuditResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EndpointPolicyResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "type",
            "severity",
            "enabled",
            "classifiers",
            "scope",
            "response",
            "priority",
            "audit_metadata",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.classifiers.is_unset() {
            map.serialize_entry("classifiers", &self.classifiers)?;
        }
        if !self.scope.is_unset() {
            map.serialize_entry("scope", &self.scope)?;
        }
        if !self.response.is_unset() {
            map.serialize_entry("response", &self.response)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        if !self.audit_metadata.is_unset() {
            map.serialize_entry("audit_metadata", &self.audit_metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EndpointPolicyResponse {
    pub fn builder() -> EndpointPolicyResponseBuilder {
        EndpointPolicyResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_4c717e34f1471c7ba9f40747";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EndpointPolicyResponseBuilder {
    id: Patch<String>,
    name: Patch<String>,
    description: Patch<String>,
    r#type: Patch<EndpointPolicyResponseType>,
    severity: Patch<EndpointPolicyResponseSeverity>,
    enabled: Patch<bool>,
    classifiers: Patch<ClassifiersDTO>,
    scope: Patch<ScopeDTO>,
    response: Patch<ResponseDTO>,
    priority: Patch<FiniteNumber>,
    audit_metadata: Patch<AuditResponse>,
    extensions: Extensions<JsonValue>,
}
impl EndpointPolicyResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#type(mut self, value: Patch<EndpointPolicyResponseType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn severity(mut self, value: Patch<EndpointPolicyResponseSeverity>) -> Self {
        self.severity = value;
        self
    }
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn classifiers(mut self, value: Patch<ClassifiersDTO>) -> Self {
        self.classifiers = value;
        self
    }
    pub fn scope(mut self, value: Patch<ScopeDTO>) -> Self {
        self.scope = value;
        self
    }
    pub fn response(mut self, value: Patch<ResponseDTO>) -> Self {
        self.response = value;
        self
    }
    pub fn priority(mut self, value: Patch<FiniteNumber>) -> Self {
        self.priority = value;
        self
    }
    pub fn audit_metadata(mut self, value: Patch<AuditResponse>) -> Self {
        self.audit_metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EndpointPolicyResponse> {
        Ok(EndpointPolicyResponse {
            id: self.id,
            name: self.name,
            description: self.description,
            r#type: self.r#type,
            severity: self.severity,
            enabled: self.enabled,
            classifiers: self.classifiers,
            scope: self.scope,
            response: self.response,
            priority: self.priority,
            audit_metadata: self.audit_metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<EndpointPolicyResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EndpointPolicyResponse::parse(value, mode)
    }
}
impl fmt::Debug for EndpointPolicyResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for EndpointPolicyResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_a6cdc01847a651b79235558a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EndpointPolicyResponseSeverity {
    Informational,
    Low,
    Medium,
    High,
    Critical,
    Unknown(String),
}
impl EndpointPolicyResponseSeverity {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Informational => "informational",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EndpointPolicyResponseSeverity {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EndpointPolicyResponseSeverity {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "informational" => Self::Informational,
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            "critical" => Self::Critical,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EndpointPolicyResponseSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyResponseSeverity([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_fcd4b1b837a7cba0176854e4`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EndpointPolicyResponseType {
    EndpointPeripheralControl,
    EndpointDataInMotion,
    Network,
    Unknown(String),
}
impl EndpointPolicyResponseType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::EndpointPeripheralControl => "endpoint_peripheral_control",
            Self::EndpointDataInMotion => "endpoint_data_in_motion",
            Self::Network => "network",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EndpointPolicyResponseType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EndpointPolicyResponseType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "endpoint_peripheral_control" => Self::EndpointPeripheralControl,
            "endpoint_data_in_motion" => Self::EndpointDataInMotion,
            "network" => Self::Network,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EndpointPolicyResponseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EndpointPolicyResponseType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_c548147e294e89904db1e3ec`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileTypesDTO {
    #[serde(rename = "any", default)]
    pub any: Patch<bool>,
    #[serde(rename = "in", default)]
    pub r#in: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileTypesDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["any", "in"];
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
        if !self.any.is_unset() {
            map.serialize_entry("any", &self.any)?;
        }
        if !self.r#in.is_unset() {
            map.serialize_entry("in", &self.r#in)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileTypesDTO {
    pub fn builder() -> FileTypesDTOBuilder {
        FileTypesDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_c548147e294e89904db1e3ec";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct FileTypesDTOBuilder {
    any: Patch<bool>,
    r#in: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl FileTypesDTOBuilder {
    pub fn any(mut self, value: Patch<bool>) -> Self {
        self.any = value;
        self
    }
    pub fn r#in(mut self, value: Patch<Vec<String>>) -> Self {
        self.r#in = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FileTypesDTO> {
        Ok(FileTypesDTO {
            any: self.any,
            r#in: self.r#in,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<FileTypesDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        FileTypesDTO::parse(value, mode)
    }
}
impl fmt::Debug for FileTypesDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileTypesDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileTypesDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileTypesDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_0ad9c0da20a59684042a22b5`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentAssignee {
    #[serde(rename = "createdAt", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "emailAddress", default)]
    pub email_address: Patch<String>,
    #[serde(rename = "firstName", default)]
    pub first_name: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "lastName", default)]
    pub last_name: Patch<String>,
    #[serde(rename = "status")]
    pub status: IncidentAssigneeStatus,
    #[serde(rename = "tenantId", default)]
    pub tenant_id: Patch<String>,
    #[serde(rename = "updatedAt", default)]
    pub updated_at: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentAssignee {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "createdAt",
            "emailAddress",
            "firstName",
            "id",
            "lastName",
            "status",
            "tenantId",
            "updatedAt",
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
        if !self.created_at.is_unset() {
            map.serialize_entry("createdAt", &self.created_at)?;
        }
        if !self.email_address.is_unset() {
            map.serialize_entry("emailAddress", &self.email_address)?;
        }
        if !self.first_name.is_unset() {
            map.serialize_entry("firstName", &self.first_name)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.last_name.is_unset() {
            map.serialize_entry("lastName", &self.last_name)?;
        }
        map.serialize_entry("status", &self.status)?;
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenantId", &self.tenant_id)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updatedAt", &self.updated_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentAssignee {
    pub fn builder() -> IncidentAssigneeBuilder {
        IncidentAssigneeBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_0ad9c0da20a59684042a22b5";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentAssigneeBuilder {
    created_at: Patch<String>,
    email_address: Patch<String>,
    first_name: Patch<String>,
    id: Patch<String>,
    last_name: Patch<String>,
    status: Option<IncidentAssigneeStatus>,
    tenant_id: Patch<String>,
    updated_at: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IncidentAssigneeBuilder {
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn email_address(mut self, value: Patch<String>) -> Self {
        self.email_address = value;
        self
    }
    pub fn first_name(mut self, value: Patch<String>) -> Self {
        self.first_name = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn last_name(mut self, value: Patch<String>) -> Self {
        self.last_name = value;
        self
    }
    pub fn status(mut self, value: IncidentAssigneeStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn tenant_id(mut self, value: Patch<String>) -> Self {
        self.tenant_id = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentAssignee> {
        Ok(IncidentAssignee {
            created_at: self.created_at,
            email_address: self.email_address,
            first_name: self.first_name,
            id: self.id,
            last_name: self.last_name,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tenant_id: self.tenant_id,
            updated_at: self.updated_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<IncidentAssignee> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentAssignee::parse(value, mode)
    }
}
impl fmt::Debug for IncidentAssigneeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentAssigneeBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentAssignee {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentAssignee([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_e71d0275188fc6d72ec748d2`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentAssigneeDTO {
    #[serde(rename = "emailAddress")]
    pub email_address: String,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(rename = "status")]
    pub status: IncidentAssigneeDTOStatus,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentAssigneeDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["emailAddress", "firstName", "id", "lastName", "status"];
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
        map.serialize_entry("emailAddress", &self.email_address)?;
        map.serialize_entry("firstName", &self.first_name)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("lastName", &self.last_name)?;
        map.serialize_entry("status", &self.status)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentAssigneeDTO {
    pub fn builder() -> IncidentAssigneeDTOBuilder {
        IncidentAssigneeDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_e71d0275188fc6d72ec748d2";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentAssigneeDTOBuilder {
    email_address: Option<String>,
    first_name: Option<String>,
    id: Patch<String>,
    last_name: Option<String>,
    status: Option<IncidentAssigneeDTOStatus>,
    extensions: Extensions<JsonValue>,
}
impl IncidentAssigneeDTOBuilder {
    pub fn email_address(mut self, value: String) -> Self {
        self.email_address = Some(value);
        self
    }
    pub fn first_name(mut self, value: String) -> Self {
        self.first_name = Some(value);
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn last_name(mut self, value: String) -> Self {
        self.last_name = Some(value);
        self
    }
    pub fn status(mut self, value: IncidentAssigneeDTOStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentAssigneeDTO> {
        Ok(IncidentAssigneeDTO {
            email_address: self
                .email_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            first_name: self
                .first_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self.id,
            last_name: self
                .last_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentAssigneeDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentAssigneeDTO::parse(value, mode)
    }
}
impl fmt::Debug for IncidentAssigneeDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentAssigneeDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentAssigneeDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentAssigneeDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_165f1118e442c2804c8a211f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncidentAssigneeDTOStatus {
    ACTIVE,
    INACTIVE,
    Unknown(String),
}
impl IncidentAssigneeDTOStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ACTIVE => "ACTIVE",
            Self::INACTIVE => "INACTIVE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for IncidentAssigneeDTOStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IncidentAssigneeDTOStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ACTIVE" => Self::ACTIVE,
            "INACTIVE" => Self::INACTIVE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IncidentAssigneeDTOStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentAssigneeDTOStatus([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_03f7a6af1cb566ceff929769`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncidentAssigneeStatus {
    ACTIVE,
    INACTIVE,
    Unknown(String),
}
impl IncidentAssigneeStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ACTIVE => "ACTIVE",
            Self::INACTIVE => "INACTIVE",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for IncidentAssigneeStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IncidentAssigneeStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ACTIVE" => Self::ACTIVE,
            "INACTIVE" => Self::INACTIVE,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IncidentAssigneeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentAssigneeStatus([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_0255b0e55e898df49142cd14`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentDTO {
    #[serde(rename = "action", default)]
    pub action: Patch<IncidentDTOAction>,
    #[serde(rename = "app_id", default)]
    pub app_id: Patch<String>,
    #[serde(rename = "app_name", default)]
    pub app_name: Patch<String>,
    #[serde(rename = "channel", default)]
    pub channel: Patch<IncidentDTOChannel>,
    #[serde(rename = "data_profile_id", default)]
    pub data_profile_id: Patch<FiniteNumber>,
    #[serde(rename = "data_profile_name", default)]
    pub data_profile_name: Patch<String>,
    #[serde(rename = "file_name", default)]
    pub file_name: Patch<String>,
    #[serde(rename = "file_sha", default)]
    pub file_sha: Patch<String>,
    #[serde(rename = "file_type", default)]
    pub file_type: Patch<String>,
    #[serde(rename = "incident_creation_time", default)]
    pub incident_creation_time: Patch<String>,
    #[serde(rename = "incident_id", default)]
    pub incident_id: Patch<String>,
    #[serde(rename = "report_id", default)]
    pub report_id: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(rename = "tenant_id", default)]
    pub tenant_id: Patch<String>,
    #[serde(rename = "user", default)]
    pub user: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "app_id",
            "app_name",
            "channel",
            "data_profile_id",
            "data_profile_name",
            "file_name",
            "file_sha",
            "file_type",
            "incident_creation_time",
            "incident_id",
            "report_id",
            "source",
            "tenant_id",
            "user",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.app_name.is_unset() {
            map.serialize_entry("app_name", &self.app_name)?;
        }
        if !self.channel.is_unset() {
            map.serialize_entry("channel", &self.channel)?;
        }
        if !self.data_profile_id.is_unset() {
            map.serialize_entry("data_profile_id", &self.data_profile_id)?;
        }
        if !self.data_profile_name.is_unset() {
            map.serialize_entry("data_profile_name", &self.data_profile_name)?;
        }
        if !self.file_name.is_unset() {
            map.serialize_entry("file_name", &self.file_name)?;
        }
        if !self.file_sha.is_unset() {
            map.serialize_entry("file_sha", &self.file_sha)?;
        }
        if !self.file_type.is_unset() {
            map.serialize_entry("file_type", &self.file_type)?;
        }
        if !self.incident_creation_time.is_unset() {
            map.serialize_entry("incident_creation_time", &self.incident_creation_time)?;
        }
        if !self.incident_id.is_unset() {
            map.serialize_entry("incident_id", &self.incident_id)?;
        }
        if !self.report_id.is_unset() {
            map.serialize_entry("report_id", &self.report_id)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentDTO {
    pub fn builder() -> IncidentDTOBuilder {
        IncidentDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_0255b0e55e898df49142cd14";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentDTOBuilder {
    action: Patch<IncidentDTOAction>,
    app_id: Patch<String>,
    app_name: Patch<String>,
    channel: Patch<IncidentDTOChannel>,
    data_profile_id: Patch<FiniteNumber>,
    data_profile_name: Patch<String>,
    file_name: Patch<String>,
    file_sha: Patch<String>,
    file_type: Patch<String>,
    incident_creation_time: Patch<String>,
    incident_id: Patch<String>,
    report_id: Patch<String>,
    source: Patch<String>,
    tenant_id: Patch<String>,
    user: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IncidentDTOBuilder {
    pub fn action(mut self, value: Patch<IncidentDTOAction>) -> Self {
        self.action = value;
        self
    }
    pub fn app_id(mut self, value: Patch<String>) -> Self {
        self.app_id = value;
        self
    }
    pub fn app_name(mut self, value: Patch<String>) -> Self {
        self.app_name = value;
        self
    }
    pub fn channel(mut self, value: Patch<IncidentDTOChannel>) -> Self {
        self.channel = value;
        self
    }
    pub fn data_profile_id(mut self, value: Patch<FiniteNumber>) -> Self {
        self.data_profile_id = value;
        self
    }
    pub fn data_profile_name(mut self, value: Patch<String>) -> Self {
        self.data_profile_name = value;
        self
    }
    pub fn file_name(mut self, value: Patch<String>) -> Self {
        self.file_name = value;
        self
    }
    pub fn file_sha(mut self, value: Patch<String>) -> Self {
        self.file_sha = value;
        self
    }
    pub fn file_type(mut self, value: Patch<String>) -> Self {
        self.file_type = value;
        self
    }
    pub fn incident_creation_time(mut self, value: Patch<String>) -> Self {
        self.incident_creation_time = value;
        self
    }
    pub fn incident_id(mut self, value: Patch<String>) -> Self {
        self.incident_id = value;
        self
    }
    pub fn report_id(mut self, value: Patch<String>) -> Self {
        self.report_id = value;
        self
    }
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn tenant_id(mut self, value: Patch<String>) -> Self {
        self.tenant_id = value;
        self
    }
    pub fn user(mut self, value: Patch<String>) -> Self {
        self.user = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentDTO> {
        Ok(IncidentDTO {
            action: self.action,
            app_id: self.app_id,
            app_name: self.app_name,
            channel: self.channel,
            data_profile_id: self.data_profile_id,
            data_profile_name: self.data_profile_name,
            file_name: self.file_name,
            file_sha: self.file_sha,
            file_type: self.file_type,
            incident_creation_time: self.incident_creation_time,
            incident_id: self.incident_id,
            report_id: self.report_id,
            source: self.source,
            tenant_id: self.tenant_id,
            user: self.user,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<IncidentDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentDTO::parse(value, mode)
    }
}
impl fmt::Debug for IncidentDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_3b167afb558fe3b4c53f7268`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncidentDTOAction {
    Alert,
    Block,
    None,
    Unknown(String),
}
impl IncidentDTOAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Alert => "alert",
            Self::Block => "block",
            Self::None => "none",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for IncidentDTOAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IncidentDTOAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "alert" => Self::Alert,
            "block" => Self::Block,
            "none" => Self::None,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IncidentDTOAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDTOAction([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_eb07279c1cb68bbbf2af05d5`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncidentDTOChannel {
    Ngfw,
    PrismaAccess,
    Unknown(String),
}
impl IncidentDTOChannel {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ngfw => "ngfw",
            Self::PrismaAccess => "prisma-access",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for IncidentDTOChannel {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IncidentDTOChannel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ngfw" => Self::Ngfw,
            "prisma-access" => Self::PrismaAccess,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IncidentDTOChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentDTOChannel([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_11054a102006669de0fd7347`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentResponse {
    #[serde(rename = "page")]
    pub page: PageData,
    #[serde(rename = "resources", default)]
    pub resources: Patch<Vec<IncidentDTO>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["page", "resources"];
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
        map.serialize_entry("page", &self.page)?;
        if !self.resources.is_unset() {
            map.serialize_entry("resources", &self.resources)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentResponse {
    pub fn builder() -> IncidentResponseBuilder {
        IncidentResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_11054a102006669de0fd7347";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentResponseBuilder {
    page: Option<PageData>,
    resources: Patch<Vec<IncidentDTO>>,
    extensions: Extensions<JsonValue>,
}
impl IncidentResponseBuilder {
    pub fn page(mut self, value: PageData) -> Self {
        self.page = Some(value);
        self
    }
    pub fn resources(mut self, value: Patch<Vec<IncidentDTO>>) -> Self {
        self.resources = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentResponse> {
        Ok(IncidentResponse {
            page: self
                .page
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            resources: self.resources,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<IncidentResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentResponse::parse(value, mode)
    }
}
impl fmt::Debug for IncidentResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_58c23bb6b1e20cf327f06590`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncidentResponseDTO {
    #[serde(rename = "action", default)]
    pub action: Patch<IncidentResponseDTOAction>,
    #[serde(rename = "app_id", default)]
    pub app_id: Patch<String>,
    #[serde(rename = "app_name", default)]
    pub app_name: Patch<String>,
    #[serde(rename = "channel", default)]
    pub channel: Patch<IncidentResponseDTOChannel>,
    #[serde(rename = "data_profile_id", default)]
    pub data_profile_id: Patch<FiniteNumber>,
    #[serde(rename = "data_profile_name", default)]
    pub data_profile_name: Patch<String>,
    #[serde(rename = "file_name", default)]
    pub file_name: Patch<String>,
    #[serde(rename = "file_sha", default)]
    pub file_sha: Patch<String>,
    #[serde(rename = "file_type", default)]
    pub file_type: Patch<String>,
    #[serde(rename = "incident_creation_time", default)]
    pub incident_creation_time: Patch<String>,
    #[serde(rename = "incident_id", default)]
    pub incident_id: Patch<String>,
    #[serde(rename = "report_id", default)]
    pub report_id: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(rename = "tenant_id", default)]
    pub tenant_id: Patch<String>,
    #[serde(rename = "user", default)]
    pub user: Patch<String>,
    #[serde(rename = "incident_feedback_status", default)]
    pub incident_feedback_status: Patch<String>,
    #[serde(rename = "incident_notes", default)]
    pub incident_notes: Patch<String>,
    #[serde(rename = "resolution_status", default)]
    pub resolution_status: Patch<String>,
    #[serde(rename = "assignee_id", default)]
    pub assignee_id: Patch<String>,
    #[serde(rename = "session_key", default)]
    pub session_key: Patch<String>,
    #[serde(rename = "snippets", default)]
    pub snippets: Patch<String>,
    #[serde(rename = "match_info", default)]
    pub match_info: Patch<MatchInfo>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncidentResponseDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "app_id",
            "app_name",
            "channel",
            "data_profile_id",
            "data_profile_name",
            "file_name",
            "file_sha",
            "file_type",
            "incident_creation_time",
            "incident_id",
            "report_id",
            "source",
            "tenant_id",
            "user",
            "incident_feedback_status",
            "incident_notes",
            "resolution_status",
            "assignee_id",
            "session_key",
            "snippets",
            "match_info",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.app_name.is_unset() {
            map.serialize_entry("app_name", &self.app_name)?;
        }
        if !self.channel.is_unset() {
            map.serialize_entry("channel", &self.channel)?;
        }
        if !self.data_profile_id.is_unset() {
            map.serialize_entry("data_profile_id", &self.data_profile_id)?;
        }
        if !self.data_profile_name.is_unset() {
            map.serialize_entry("data_profile_name", &self.data_profile_name)?;
        }
        if !self.file_name.is_unset() {
            map.serialize_entry("file_name", &self.file_name)?;
        }
        if !self.file_sha.is_unset() {
            map.serialize_entry("file_sha", &self.file_sha)?;
        }
        if !self.file_type.is_unset() {
            map.serialize_entry("file_type", &self.file_type)?;
        }
        if !self.incident_creation_time.is_unset() {
            map.serialize_entry("incident_creation_time", &self.incident_creation_time)?;
        }
        if !self.incident_id.is_unset() {
            map.serialize_entry("incident_id", &self.incident_id)?;
        }
        if !self.report_id.is_unset() {
            map.serialize_entry("report_id", &self.report_id)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        if !self.incident_feedback_status.is_unset() {
            map.serialize_entry("incident_feedback_status", &self.incident_feedback_status)?;
        }
        if !self.incident_notes.is_unset() {
            map.serialize_entry("incident_notes", &self.incident_notes)?;
        }
        if !self.resolution_status.is_unset() {
            map.serialize_entry("resolution_status", &self.resolution_status)?;
        }
        if !self.assignee_id.is_unset() {
            map.serialize_entry("assignee_id", &self.assignee_id)?;
        }
        if !self.session_key.is_unset() {
            map.serialize_entry("session_key", &self.session_key)?;
        }
        if !self.snippets.is_unset() {
            map.serialize_entry("snippets", &self.snippets)?;
        }
        if !self.match_info.is_unset() {
            map.serialize_entry("match_info", &self.match_info)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncidentResponseDTO {
    pub fn builder() -> IncidentResponseDTOBuilder {
        IncidentResponseDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_58c23bb6b1e20cf327f06590";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncidentResponseDTOBuilder {
    action: Patch<IncidentResponseDTOAction>,
    app_id: Patch<String>,
    app_name: Patch<String>,
    channel: Patch<IncidentResponseDTOChannel>,
    data_profile_id: Patch<FiniteNumber>,
    data_profile_name: Patch<String>,
    file_name: Patch<String>,
    file_sha: Patch<String>,
    file_type: Patch<String>,
    incident_creation_time: Patch<String>,
    incident_id: Patch<String>,
    report_id: Patch<String>,
    source: Patch<String>,
    tenant_id: Patch<String>,
    user: Patch<String>,
    incident_feedback_status: Patch<String>,
    incident_notes: Patch<String>,
    resolution_status: Patch<String>,
    assignee_id: Patch<String>,
    session_key: Patch<String>,
    snippets: Patch<String>,
    match_info: Patch<MatchInfo>,
    extensions: Extensions<JsonValue>,
}
impl IncidentResponseDTOBuilder {
    pub fn action(mut self, value: Patch<IncidentResponseDTOAction>) -> Self {
        self.action = value;
        self
    }
    pub fn app_id(mut self, value: Patch<String>) -> Self {
        self.app_id = value;
        self
    }
    pub fn app_name(mut self, value: Patch<String>) -> Self {
        self.app_name = value;
        self
    }
    pub fn channel(mut self, value: Patch<IncidentResponseDTOChannel>) -> Self {
        self.channel = value;
        self
    }
    pub fn data_profile_id(mut self, value: Patch<FiniteNumber>) -> Self {
        self.data_profile_id = value;
        self
    }
    pub fn data_profile_name(mut self, value: Patch<String>) -> Self {
        self.data_profile_name = value;
        self
    }
    pub fn file_name(mut self, value: Patch<String>) -> Self {
        self.file_name = value;
        self
    }
    pub fn file_sha(mut self, value: Patch<String>) -> Self {
        self.file_sha = value;
        self
    }
    pub fn file_type(mut self, value: Patch<String>) -> Self {
        self.file_type = value;
        self
    }
    pub fn incident_creation_time(mut self, value: Patch<String>) -> Self {
        self.incident_creation_time = value;
        self
    }
    pub fn incident_id(mut self, value: Patch<String>) -> Self {
        self.incident_id = value;
        self
    }
    pub fn report_id(mut self, value: Patch<String>) -> Self {
        self.report_id = value;
        self
    }
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn tenant_id(mut self, value: Patch<String>) -> Self {
        self.tenant_id = value;
        self
    }
    pub fn user(mut self, value: Patch<String>) -> Self {
        self.user = value;
        self
    }
    pub fn incident_feedback_status(mut self, value: Patch<String>) -> Self {
        self.incident_feedback_status = value;
        self
    }
    pub fn incident_notes(mut self, value: Patch<String>) -> Self {
        self.incident_notes = value;
        self
    }
    pub fn resolution_status(mut self, value: Patch<String>) -> Self {
        self.resolution_status = value;
        self
    }
    pub fn assignee_id(mut self, value: Patch<String>) -> Self {
        self.assignee_id = value;
        self
    }
    pub fn session_key(mut self, value: Patch<String>) -> Self {
        self.session_key = value;
        self
    }
    pub fn snippets(mut self, value: Patch<String>) -> Self {
        self.snippets = value;
        self
    }
    pub fn match_info(mut self, value: Patch<MatchInfo>) -> Self {
        self.match_info = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncidentResponseDTO> {
        Ok(IncidentResponseDTO {
            action: self.action,
            app_id: self.app_id,
            app_name: self.app_name,
            channel: self.channel,
            data_profile_id: self.data_profile_id,
            data_profile_name: self.data_profile_name,
            file_name: self.file_name,
            file_sha: self.file_sha,
            file_type: self.file_type,
            incident_creation_time: self.incident_creation_time,
            incident_id: self.incident_id,
            report_id: self.report_id,
            source: self.source,
            tenant_id: self.tenant_id,
            user: self.user,
            incident_feedback_status: self.incident_feedback_status,
            incident_notes: self.incident_notes,
            resolution_status: self.resolution_status,
            assignee_id: self.assignee_id,
            session_key: self.session_key,
            snippets: self.snippets,
            match_info: self.match_info,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IncidentResponseDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncidentResponseDTO::parse(value, mode)
    }
}
impl fmt::Debug for IncidentResponseDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentResponseDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncidentResponseDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentResponseDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_2561245df3553beff71dcd71`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncidentResponseDTOAction {
    Alert,
    Block,
    Unknown(String),
}
impl IncidentResponseDTOAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Alert => "alert",
            Self::Block => "block",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for IncidentResponseDTOAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IncidentResponseDTOAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "alert" => Self::Alert,
            "block" => Self::Block,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IncidentResponseDTOAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentResponseDTOAction([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_9271023915c474d9521d6844`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IncidentResponseDTOChannel {
    Ngfw,
    PrismaAccess,
    Unknown(String),
}
impl IncidentResponseDTOChannel {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ngfw => "ngfw",
            Self::PrismaAccess => "prisma-access",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for IncidentResponseDTOChannel {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IncidentResponseDTOChannel {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ngfw" => Self::Ngfw,
            "prisma-access" => Self::PrismaAccess,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IncidentResponseDTOChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncidentResponseDTOChannel([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_465f151646faf08be136e04b`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IncludedUsersDTO {
    #[serde(rename = "ids", default)]
    pub ids: Patch<Vec<UserInfoDTO>>,
    #[serde(rename = "groups", default)]
    pub groups: Patch<Vec<UserGroupDTO>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IncludedUsersDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ids", "groups"];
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
        if !self.ids.is_unset() {
            map.serialize_entry("ids", &self.ids)?;
        }
        if !self.groups.is_unset() {
            map.serialize_entry("groups", &self.groups)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IncludedUsersDTO {
    pub fn builder() -> IncludedUsersDTOBuilder {
        IncludedUsersDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_465f151646faf08be136e04b";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IncludedUsersDTOBuilder {
    ids: Patch<Vec<UserInfoDTO>>,
    groups: Patch<Vec<UserGroupDTO>>,
    extensions: Extensions<JsonValue>,
}
impl IncludedUsersDTOBuilder {
    pub fn ids(mut self, value: Patch<Vec<UserInfoDTO>>) -> Self {
        self.ids = value;
        self
    }
    pub fn groups(mut self, value: Patch<Vec<UserGroupDTO>>) -> Self {
        self.groups = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IncludedUsersDTO> {
        Ok(IncludedUsersDTO {
            ids: self.ids,
            groups: self.groups,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<IncludedUsersDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IncludedUsersDTO::parse(value, mode)
    }
}
impl fmt::Debug for IncludedUsersDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncludedUsersDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for IncludedUsersDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncludedUsersDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_79d42d100a6f451b1bf91344`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MatchInfo {
    #[serde(rename = "detection_technique", default)]
    pub detection_technique: Patch<MatchInfoDetectionTechnique>,
    #[serde(rename = "edm_columns", default)]
    pub edm_columns: Patch<Vec<String>>,
    #[serde(rename = "hcf", default)]
    pub hcf: Patch<FiniteNumber>,
    #[serde(rename = "lcf", default)]
    pub lcf: Patch<FiniteNumber>,
    #[serde(rename = "mcf", default)]
    pub mcf: Patch<FiniteNumber>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "uhcf", default)]
    pub uhcf: Patch<FiniteNumber>,
    #[serde(rename = "ulcf", default)]
    pub ulcf: Patch<FiniteNumber>,
    #[serde(rename = "umcf", default)]
    pub umcf: Patch<FiniteNumber>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MatchInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "detection_technique",
            "edm_columns",
            "hcf",
            "lcf",
            "mcf",
            "name",
            "uhcf",
            "ulcf",
            "umcf",
            "version",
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
        if !self.detection_technique.is_unset() {
            map.serialize_entry("detection_technique", &self.detection_technique)?;
        }
        if !self.edm_columns.is_unset() {
            map.serialize_entry("edm_columns", &self.edm_columns)?;
        }
        if !self.hcf.is_unset() {
            map.serialize_entry("hcf", &self.hcf)?;
        }
        if !self.lcf.is_unset() {
            map.serialize_entry("lcf", &self.lcf)?;
        }
        if !self.mcf.is_unset() {
            map.serialize_entry("mcf", &self.mcf)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.uhcf.is_unset() {
            map.serialize_entry("uhcf", &self.uhcf)?;
        }
        if !self.ulcf.is_unset() {
            map.serialize_entry("ulcf", &self.ulcf)?;
        }
        if !self.umcf.is_unset() {
            map.serialize_entry("umcf", &self.umcf)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MatchInfo {
    pub fn builder() -> MatchInfoBuilder {
        MatchInfoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_79d42d100a6f451b1bf91344";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MatchInfoBuilder {
    detection_technique: Patch<MatchInfoDetectionTechnique>,
    edm_columns: Patch<Vec<String>>,
    hcf: Patch<FiniteNumber>,
    lcf: Patch<FiniteNumber>,
    mcf: Patch<FiniteNumber>,
    name: Patch<String>,
    uhcf: Patch<FiniteNumber>,
    ulcf: Patch<FiniteNumber>,
    umcf: Patch<FiniteNumber>,
    version: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl MatchInfoBuilder {
    pub fn detection_technique(mut self, value: Patch<MatchInfoDetectionTechnique>) -> Self {
        self.detection_technique = value;
        self
    }
    pub fn edm_columns(mut self, value: Patch<Vec<String>>) -> Self {
        self.edm_columns = value;
        self
    }
    pub fn hcf(mut self, value: Patch<FiniteNumber>) -> Self {
        self.hcf = value;
        self
    }
    pub fn lcf(mut self, value: Patch<FiniteNumber>) -> Self {
        self.lcf = value;
        self
    }
    pub fn mcf(mut self, value: Patch<FiniteNumber>) -> Self {
        self.mcf = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn uhcf(mut self, value: Patch<FiniteNumber>) -> Self {
        self.uhcf = value;
        self
    }
    pub fn ulcf(mut self, value: Patch<FiniteNumber>) -> Self {
        self.ulcf = value;
        self
    }
    pub fn umcf(mut self, value: Patch<FiniteNumber>) -> Self {
        self.umcf = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MatchInfo> {
        Ok(MatchInfo {
            detection_technique: self.detection_technique,
            edm_columns: self.edm_columns,
            hcf: self.hcf,
            lcf: self.lcf,
            mcf: self.mcf,
            name: self.name,
            uhcf: self.uhcf,
            ulcf: self.ulcf,
            umcf: self.umcf,
            version: self.version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<MatchInfo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MatchInfo::parse(value, mode)
    }
}
impl fmt::Debug for MatchInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MatchInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for MatchInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MatchInfo([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_792c91f2fae53a6489df7c3c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MatchInfoDetectionTechnique {
    DocumentFingerprint,
    Edm,
    FileProperty,
    Ml,
    MlDocument,
    Regex,
    TitusTag,
    TrainableClassifier,
    WeightedRegex,
    Unknown(String),
}
impl MatchInfoDetectionTechnique {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DocumentFingerprint => "document_fingerprint",
            Self::Edm => "edm",
            Self::FileProperty => "file_property",
            Self::Ml => "ml",
            Self::MlDocument => "ml_document",
            Self::Regex => "regex",
            Self::TitusTag => "titus_tag",
            Self::TrainableClassifier => "trainable_classifier",
            Self::WeightedRegex => "weighted_regex",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for MatchInfoDetectionTechnique {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for MatchInfoDetectionTechnique {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "document_fingerprint" => Self::DocumentFingerprint,
            "edm" => Self::Edm,
            "file_property" => Self::FileProperty,
            "ml" => Self::Ml,
            "ml_document" => Self::MlDocument,
            "regex" => Self::Regex,
            "titus_tag" => Self::TitusTag,
            "trainable_classifier" => Self::TrainableClassifier,
            "weighted_regex" => Self::WeightedRegex,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for MatchInfoDetectionTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MatchInfoDetectionTechnique([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_392669bc81f7a736c034093c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NetworkSharePeripheralRequest {
    #[serde(rename = "type")]
    pub r#type: NetworkSharePeripheralRequestType,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "server_address")]
    pub server_address: String,
    #[serde(rename = "directory_path", default)]
    pub directory_path: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NetworkSharePeripheralRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "name",
            "description",
            "server_address",
            "directory_path",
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("server_address", &self.server_address)?;
        if !self.directory_path.is_unset() {
            map.serialize_entry("directory_path", &self.directory_path)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NetworkSharePeripheralRequest {
    pub fn builder() -> NetworkSharePeripheralRequestBuilder {
        NetworkSharePeripheralRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_392669bc81f7a736c034093c";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct NetworkSharePeripheralRequestBuilder {
    r#type: Option<NetworkSharePeripheralRequestType>,
    name: Option<String>,
    description: Patch<String>,
    server_address: Option<String>,
    directory_path: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl NetworkSharePeripheralRequestBuilder {
    pub fn r#type(mut self, value: NetworkSharePeripheralRequestType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn server_address(mut self, value: String) -> Self {
        self.server_address = Some(value);
        self
    }
    pub fn directory_path(mut self, value: Patch<String>) -> Self {
        self.directory_path = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NetworkSharePeripheralRequest> {
        Ok(NetworkSharePeripheralRequest {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            server_address: self
                .server_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            directory_path: self.directory_path,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<NetworkSharePeripheralRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        NetworkSharePeripheralRequest::parse(value, mode)
    }
}
impl fmt::Debug for NetworkSharePeripheralRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkSharePeripheralRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for NetworkSharePeripheralRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkSharePeripheralRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_fc9a194d9e607f1aec73602d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NetworkSharePeripheralRequestType {
    NetworkShare,
}
impl NetworkSharePeripheralRequestType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::NetworkShare => "network_share",
        }
    }
}
impl Serialize for NetworkSharePeripheralRequestType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for NetworkSharePeripheralRequestType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "network_share" => Ok(Self::NetworkShare),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for NetworkSharePeripheralRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkSharePeripheralRequestType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_1410b26b267d7db164184be8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NotIncludedUsersDTO {
    #[serde(rename = "ids", default)]
    pub ids: Patch<Vec<UserInfoDTO>>,
    #[serde(rename = "groups", default)]
    pub groups: Patch<Vec<UserGroupDTO>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NotIncludedUsersDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ids", "groups"];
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
        if !self.ids.is_unset() {
            map.serialize_entry("ids", &self.ids)?;
        }
        if !self.groups.is_unset() {
            map.serialize_entry("groups", &self.groups)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NotIncludedUsersDTO {
    pub fn builder() -> NotIncludedUsersDTOBuilder {
        NotIncludedUsersDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_1410b26b267d7db164184be8";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct NotIncludedUsersDTOBuilder {
    ids: Patch<Vec<UserInfoDTO>>,
    groups: Patch<Vec<UserGroupDTO>>,
    extensions: Extensions<JsonValue>,
}
impl NotIncludedUsersDTOBuilder {
    pub fn ids(mut self, value: Patch<Vec<UserInfoDTO>>) -> Self {
        self.ids = value;
        self
    }
    pub fn groups(mut self, value: Patch<Vec<UserGroupDTO>>) -> Self {
        self.groups = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NotIncludedUsersDTO> {
        Ok(NotIncludedUsersDTO {
            ids: self.ids,
            groups: self.groups,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<NotIncludedUsersDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        NotIncludedUsersDTO::parse(value, mode)
    }
}
impl fmt::Debug for NotIncludedUsersDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NotIncludedUsersDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for NotIncludedUsersDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NotIncludedUsersDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_a8b0cb6c1e2be9ffd338ba49`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OcrEnablementRequest {
    #[serde(rename = "ocr_enablement")]
    pub ocr_enablement: OcrEnablementRequestOcrEnablement,
    #[serde(rename = "target_service_name")]
    pub target_service_name: OcrEnablementRequestTargetServiceName,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OcrEnablementRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ocr_enablement", "target_service_name"];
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
        map.serialize_entry("ocr_enablement", &self.ocr_enablement)?;
        map.serialize_entry("target_service_name", &self.target_service_name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OcrEnablementRequest {
    pub fn builder() -> OcrEnablementRequestBuilder {
        OcrEnablementRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_a8b0cb6c1e2be9ffd338ba49";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct OcrEnablementRequestBuilder {
    ocr_enablement: Option<OcrEnablementRequestOcrEnablement>,
    target_service_name: Option<OcrEnablementRequestTargetServiceName>,
    extensions: Extensions<JsonValue>,
}
impl OcrEnablementRequestBuilder {
    pub fn ocr_enablement(mut self, value: OcrEnablementRequestOcrEnablement) -> Self {
        self.ocr_enablement = Some(value);
        self
    }
    pub fn target_service_name(mut self, value: OcrEnablementRequestTargetServiceName) -> Self {
        self.target_service_name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OcrEnablementRequest> {
        Ok(OcrEnablementRequest {
            ocr_enablement: self
                .ocr_enablement
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_service_name: self
                .target_service_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<OcrEnablementRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        OcrEnablementRequest::parse(value, mode)
    }
}
impl fmt::Debug for OcrEnablementRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OcrEnablementRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for OcrEnablementRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OcrEnablementRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_9d9b68e63c56c8fdeb1dc33c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OcrEnablementRequestOcrEnablement {
    REQUESTED,
    ENABLED,
    DISABLED,
    Unknown(String),
}
impl OcrEnablementRequestOcrEnablement {
    pub fn as_str(&self) -> &str {
        match self {
            Self::REQUESTED => "REQUESTED",
            Self::ENABLED => "ENABLED",
            Self::DISABLED => "DISABLED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for OcrEnablementRequestOcrEnablement {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for OcrEnablementRequestOcrEnablement {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "REQUESTED" => Self::REQUESTED,
            "ENABLED" => Self::ENABLED,
            "DISABLED" => Self::DISABLED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for OcrEnablementRequestOcrEnablement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OcrEnablementRequestOcrEnablement([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_260ed1ab25edd2b3e6c0a54a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OcrEnablementRequestTargetServiceName {
    Gpcs,
    Aperture,
    Redlock,
    PrismaCloud,
    PrismaSaas,
    PrismaAccess,
    Ngfw,
    Dlp,
    EmailDlp,
    CortexXdr,
    EndpointDlp,
    PrismaAccessBrowser,
    Unknown(String),
}
impl OcrEnablementRequestTargetServiceName {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpcs => "gpcs",
            Self::Aperture => "aperture",
            Self::Redlock => "redlock",
            Self::PrismaCloud => "prisma-cloud",
            Self::PrismaSaas => "prisma-saas",
            Self::PrismaAccess => "prisma-access",
            Self::Ngfw => "ngfw",
            Self::Dlp => "dlp",
            Self::EmailDlp => "email-dlp",
            Self::CortexXdr => "cortex-xdr",
            Self::EndpointDlp => "endpoint-dlp",
            Self::PrismaAccessBrowser => "prisma-access-browser",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for OcrEnablementRequestTargetServiceName {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for OcrEnablementRequestTargetServiceName {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpcs" => Self::Gpcs,
            "aperture" => Self::Aperture,
            "redlock" => Self::Redlock,
            "prisma-cloud" => Self::PrismaCloud,
            "prisma-saas" => Self::PrismaSaas,
            "prisma-access" => Self::PrismaAccess,
            "ngfw" => Self::Ngfw,
            "dlp" => Self::Dlp,
            "email-dlp" => Self::EmailDlp,
            "cortex-xdr" => Self::CortexXdr,
            "endpoint-dlp" => Self::EndpointDlp,
            "prisma-access-browser" => Self::PrismaAccessBrowser,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for OcrEnablementRequestTargetServiceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OcrEnablementRequestTargetServiceName([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_c7ddd1ee2c1c7025081941ba`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OcrEnablementResponse {
    #[serde(rename = "ocr_enablement", default)]
    pub ocr_enablement: Patch<OcrEnablementResponseOcrEnablement>,
    #[serde(rename = "ocr_enablement_banner", default)]
    pub ocr_enablement_banner: Patch<bool>,
    #[serde(rename = "service_name", default)]
    pub service_name: Patch<OcrEnablementResponseServiceName>,
    #[serde(rename = "audit_metadata", default)]
    pub audit_metadata: Patch<AuditResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OcrEnablementResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ocr_enablement",
            "ocr_enablement_banner",
            "service_name",
            "audit_metadata",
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
        if !self.ocr_enablement.is_unset() {
            map.serialize_entry("ocr_enablement", &self.ocr_enablement)?;
        }
        if !self.ocr_enablement_banner.is_unset() {
            map.serialize_entry("ocr_enablement_banner", &self.ocr_enablement_banner)?;
        }
        if !self.service_name.is_unset() {
            map.serialize_entry("service_name", &self.service_name)?;
        }
        if !self.audit_metadata.is_unset() {
            map.serialize_entry("audit_metadata", &self.audit_metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OcrEnablementResponse {
    pub fn builder() -> OcrEnablementResponseBuilder {
        OcrEnablementResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_c7ddd1ee2c1c7025081941ba";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct OcrEnablementResponseBuilder {
    ocr_enablement: Patch<OcrEnablementResponseOcrEnablement>,
    ocr_enablement_banner: Patch<bool>,
    service_name: Patch<OcrEnablementResponseServiceName>,
    audit_metadata: Patch<AuditResponse>,
    extensions: Extensions<JsonValue>,
}
impl OcrEnablementResponseBuilder {
    pub fn ocr_enablement(mut self, value: Patch<OcrEnablementResponseOcrEnablement>) -> Self {
        self.ocr_enablement = value;
        self
    }
    pub fn ocr_enablement_banner(mut self, value: Patch<bool>) -> Self {
        self.ocr_enablement_banner = value;
        self
    }
    pub fn service_name(mut self, value: Patch<OcrEnablementResponseServiceName>) -> Self {
        self.service_name = value;
        self
    }
    pub fn audit_metadata(mut self, value: Patch<AuditResponse>) -> Self {
        self.audit_metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OcrEnablementResponse> {
        Ok(OcrEnablementResponse {
            ocr_enablement: self.ocr_enablement,
            ocr_enablement_banner: self.ocr_enablement_banner,
            service_name: self.service_name,
            audit_metadata: self.audit_metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<OcrEnablementResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        OcrEnablementResponse::parse(value, mode)
    }
}
impl fmt::Debug for OcrEnablementResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OcrEnablementResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for OcrEnablementResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OcrEnablementResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_5e8bdc81bca886bebaf628f8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OcrEnablementResponseOcrEnablement {
    REQUESTED,
    ENABLED,
    DISABLED,
    Unknown(String),
}
impl OcrEnablementResponseOcrEnablement {
    pub fn as_str(&self) -> &str {
        match self {
            Self::REQUESTED => "REQUESTED",
            Self::ENABLED => "ENABLED",
            Self::DISABLED => "DISABLED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for OcrEnablementResponseOcrEnablement {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for OcrEnablementResponseOcrEnablement {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "REQUESTED" => Self::REQUESTED,
            "ENABLED" => Self::ENABLED,
            "DISABLED" => Self::DISABLED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for OcrEnablementResponseOcrEnablement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OcrEnablementResponseOcrEnablement([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_2c3bfae54c64424921a02918`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OcrEnablementResponseServiceName {
    Gpcs,
    Aperture,
    Redlock,
    PrismaCloud,
    PrismaSaas,
    PrismaAccess,
    Ngfw,
    Dlp,
    EmailDlp,
    CortexXdr,
    EndpointDlp,
    PrismaAccessBrowser,
    Unknown(String),
}
impl OcrEnablementResponseServiceName {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpcs => "gpcs",
            Self::Aperture => "aperture",
            Self::Redlock => "redlock",
            Self::PrismaCloud => "prisma-cloud",
            Self::PrismaSaas => "prisma-saas",
            Self::PrismaAccess => "prisma-access",
            Self::Ngfw => "ngfw",
            Self::Dlp => "dlp",
            Self::EmailDlp => "email-dlp",
            Self::CortexXdr => "cortex-xdr",
            Self::EndpointDlp => "endpoint-dlp",
            Self::PrismaAccessBrowser => "prisma-access-browser",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for OcrEnablementResponseServiceName {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for OcrEnablementResponseServiceName {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpcs" => Self::Gpcs,
            "aperture" => Self::Aperture,
            "redlock" => Self::Redlock,
            "prisma-cloud" => Self::PrismaCloud,
            "prisma-saas" => Self::PrismaSaas,
            "prisma-access" => Self::PrismaAccess,
            "ngfw" => Self::Ngfw,
            "dlp" => Self::Dlp,
            "email-dlp" => Self::EmailDlp,
            "cortex-xdr" => Self::CortexXdr,
            "endpoint-dlp" => Self::EndpointDlp,
            "prisma-access-browser" => Self::PrismaAccessBrowser,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for OcrEnablementResponseServiceName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OcrEnablementResponseServiceName([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_3ec017ac8b45503ffa59896e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageData {
    #[serde(rename = "number", default)]
    pub number: Patch<FiniteNumber>,
    #[serde(rename = "size", default)]
    pub size: Patch<FiniteNumber>,
    #[serde(rename = "total_elements", default)]
    pub total_elements: Patch<FiniteNumber>,
    #[serde(rename = "total_pages", default)]
    pub total_pages: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["number", "size", "total_elements", "total_pages"];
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
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("total_elements", &self.total_elements)?;
        }
        if !self.total_pages.is_unset() {
            map.serialize_entry("total_pages", &self.total_pages)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageData {
    pub fn builder() -> PageDataBuilder {
        PageDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_3ec017ac8b45503ffa59896e";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageDataBuilder {
    number: Patch<FiniteNumber>,
    size: Patch<FiniteNumber>,
    total_elements: Patch<FiniteNumber>,
    total_pages: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PageDataBuilder {
    pub fn number(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number = value;
        self
    }
    pub fn size(mut self, value: Patch<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn total_elements(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_elements = value;
        self
    }
    pub fn total_pages(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageData> {
        Ok(PageData {
            number: self.number,
            size: self.size,
            total_elements: self.total_elements,
            total_pages: self.total_pages,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PageData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageData::parse(value, mode)
    }
}
impl fmt::Debug for PageDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageData([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_4cdd176d7ab1e03ed2580ab1`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageDocumentTypeResponse {
    #[serde(rename = "totalPages", default)]
    pub total_pages: Patch<FiniteNumber>,
    #[serde(rename = "totalElements", default)]
    pub total_elements: Patch<FiniteNumber>,
    #[serde(rename = "first", default)]
    pub first: Patch<bool>,
    #[serde(rename = "last", default)]
    pub last: Patch<bool>,
    #[serde(rename = "size", default)]
    pub size: Patch<FiniteNumber>,
    #[serde(rename = "content", default)]
    pub content: Patch<Vec<DocumentTypeResponse>>,
    #[serde(rename = "number", default)]
    pub number: Patch<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Patch<SortObject>,
    #[serde(rename = "numberOfElements", default)]
    pub number_of_elements: Patch<FiniteNumber>,
    #[serde(rename = "pageable", default)]
    pub pageable: Patch<PageableObject>,
    #[serde(rename = "empty", default)]
    pub empty: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageDocumentTypeResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "totalPages",
            "totalElements",
            "first",
            "last",
            "size",
            "content",
            "number",
            "sort",
            "numberOfElements",
            "pageable",
            "empty",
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
        if !self.total_pages.is_unset() {
            map.serialize_entry("totalPages", &self.total_pages)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("totalElements", &self.total_elements)?;
        }
        if !self.first.is_unset() {
            map.serialize_entry("first", &self.first)?;
        }
        if !self.last.is_unset() {
            map.serialize_entry("last", &self.last)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.content.is_unset() {
            map.serialize_entry("content", &self.content)?;
        }
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.number_of_elements.is_unset() {
            map.serialize_entry("numberOfElements", &self.number_of_elements)?;
        }
        if !self.pageable.is_unset() {
            map.serialize_entry("pageable", &self.pageable)?;
        }
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageDocumentTypeResponse {
    pub fn builder() -> PageDocumentTypeResponseBuilder {
        PageDocumentTypeResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_4cdd176d7ab1e03ed2580ab1";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageDocumentTypeResponseBuilder {
    total_pages: Patch<FiniteNumber>,
    total_elements: Patch<FiniteNumber>,
    first: Patch<bool>,
    last: Patch<bool>,
    size: Patch<FiniteNumber>,
    content: Patch<Vec<DocumentTypeResponse>>,
    number: Patch<FiniteNumber>,
    sort: Patch<SortObject>,
    number_of_elements: Patch<FiniteNumber>,
    pageable: Patch<PageableObject>,
    empty: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl PageDocumentTypeResponseBuilder {
    pub fn total_pages(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn total_elements(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_elements = value;
        self
    }
    pub fn first(mut self, value: Patch<bool>) -> Self {
        self.first = value;
        self
    }
    pub fn last(mut self, value: Patch<bool>) -> Self {
        self.last = value;
        self
    }
    pub fn size(mut self, value: Patch<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn content(mut self, value: Patch<Vec<DocumentTypeResponse>>) -> Self {
        self.content = value;
        self
    }
    pub fn number(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number = value;
        self
    }
    pub fn sort(mut self, value: Patch<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn number_of_elements(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number_of_elements = value;
        self
    }
    pub fn pageable(mut self, value: Patch<PageableObject>) -> Self {
        self.pageable = value;
        self
    }
    pub fn empty(mut self, value: Patch<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageDocumentTypeResponse> {
        Ok(PageDocumentTypeResponse {
            total_pages: self.total_pages,
            total_elements: self.total_elements,
            first: self.first,
            last: self.last,
            size: self.size,
            content: self.content,
            number: self.number,
            sort: self.sort,
            number_of_elements: self.number_of_elements,
            pageable: self.pageable,
            empty: self.empty,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PageDocumentTypeResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageDocumentTypeResponse::parse(value, mode)
    }
}
impl fmt::Debug for PageDocumentTypeResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDocumentTypeResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageDocumentTypeResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageDocumentTypeResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_7f743f18ef7e93dee57c6659`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageEdmDatasetResponse {
    #[serde(rename = "totalPages", default)]
    pub total_pages: Patch<FiniteNumber>,
    #[serde(rename = "totalElements", default)]
    pub total_elements: Patch<FiniteNumber>,
    #[serde(rename = "first", default)]
    pub first: Patch<bool>,
    #[serde(rename = "last", default)]
    pub last: Patch<bool>,
    #[serde(rename = "size", default)]
    pub size: Patch<FiniteNumber>,
    #[serde(rename = "content", default)]
    pub content: Patch<Vec<EdmDatasetResponse>>,
    #[serde(rename = "number", default)]
    pub number: Patch<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Patch<SortObject>,
    #[serde(rename = "numberOfElements", default)]
    pub number_of_elements: Patch<FiniteNumber>,
    #[serde(rename = "pageable", default)]
    pub pageable: Patch<PageableObject>,
    #[serde(rename = "empty", default)]
    pub empty: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageEdmDatasetResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "totalPages",
            "totalElements",
            "first",
            "last",
            "size",
            "content",
            "number",
            "sort",
            "numberOfElements",
            "pageable",
            "empty",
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
        if !self.total_pages.is_unset() {
            map.serialize_entry("totalPages", &self.total_pages)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("totalElements", &self.total_elements)?;
        }
        if !self.first.is_unset() {
            map.serialize_entry("first", &self.first)?;
        }
        if !self.last.is_unset() {
            map.serialize_entry("last", &self.last)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.content.is_unset() {
            map.serialize_entry("content", &self.content)?;
        }
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.number_of_elements.is_unset() {
            map.serialize_entry("numberOfElements", &self.number_of_elements)?;
        }
        if !self.pageable.is_unset() {
            map.serialize_entry("pageable", &self.pageable)?;
        }
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageEdmDatasetResponse {
    pub fn builder() -> PageEdmDatasetResponseBuilder {
        PageEdmDatasetResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_7f743f18ef7e93dee57c6659";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageEdmDatasetResponseBuilder {
    total_pages: Patch<FiniteNumber>,
    total_elements: Patch<FiniteNumber>,
    first: Patch<bool>,
    last: Patch<bool>,
    size: Patch<FiniteNumber>,
    content: Patch<Vec<EdmDatasetResponse>>,
    number: Patch<FiniteNumber>,
    sort: Patch<SortObject>,
    number_of_elements: Patch<FiniteNumber>,
    pageable: Patch<PageableObject>,
    empty: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl PageEdmDatasetResponseBuilder {
    pub fn total_pages(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn total_elements(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_elements = value;
        self
    }
    pub fn first(mut self, value: Patch<bool>) -> Self {
        self.first = value;
        self
    }
    pub fn last(mut self, value: Patch<bool>) -> Self {
        self.last = value;
        self
    }
    pub fn size(mut self, value: Patch<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn content(mut self, value: Patch<Vec<EdmDatasetResponse>>) -> Self {
        self.content = value;
        self
    }
    pub fn number(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number = value;
        self
    }
    pub fn sort(mut self, value: Patch<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn number_of_elements(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number_of_elements = value;
        self
    }
    pub fn pageable(mut self, value: Patch<PageableObject>) -> Self {
        self.pageable = value;
        self
    }
    pub fn empty(mut self, value: Patch<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageEdmDatasetResponse> {
        Ok(PageEdmDatasetResponse {
            total_pages: self.total_pages,
            total_elements: self.total_elements,
            first: self.first,
            last: self.last,
            size: self.size,
            content: self.content,
            number: self.number,
            sort: self.sort,
            number_of_elements: self.number_of_elements,
            pageable: self.pageable,
            empty: self.empty,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PageEdmDatasetResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageEdmDatasetResponse::parse(value, mode)
    }
}
impl fmt::Debug for PageEdmDatasetResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageEdmDatasetResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageEdmDatasetResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageEdmDatasetResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_22fb6aa76aea0ab87132fcc1`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageEndpointPolicyResponse {
    #[serde(rename = "totalPages", default)]
    pub total_pages: Patch<FiniteNumber>,
    #[serde(rename = "totalElements", default)]
    pub total_elements: Patch<FiniteNumber>,
    #[serde(rename = "first", default)]
    pub first: Patch<bool>,
    #[serde(rename = "last", default)]
    pub last: Patch<bool>,
    #[serde(rename = "size", default)]
    pub size: Patch<FiniteNumber>,
    #[serde(rename = "content", default)]
    pub content: Patch<Vec<EndpointPolicyResponse>>,
    #[serde(rename = "number", default)]
    pub number: Patch<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Patch<SortObject>,
    #[serde(rename = "numberOfElements", default)]
    pub number_of_elements: Patch<FiniteNumber>,
    #[serde(rename = "pageable", default)]
    pub pageable: Patch<PageableObject>,
    #[serde(rename = "empty", default)]
    pub empty: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageEndpointPolicyResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "totalPages",
            "totalElements",
            "first",
            "last",
            "size",
            "content",
            "number",
            "sort",
            "numberOfElements",
            "pageable",
            "empty",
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
        if !self.total_pages.is_unset() {
            map.serialize_entry("totalPages", &self.total_pages)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("totalElements", &self.total_elements)?;
        }
        if !self.first.is_unset() {
            map.serialize_entry("first", &self.first)?;
        }
        if !self.last.is_unset() {
            map.serialize_entry("last", &self.last)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.content.is_unset() {
            map.serialize_entry("content", &self.content)?;
        }
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.number_of_elements.is_unset() {
            map.serialize_entry("numberOfElements", &self.number_of_elements)?;
        }
        if !self.pageable.is_unset() {
            map.serialize_entry("pageable", &self.pageable)?;
        }
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageEndpointPolicyResponse {
    pub fn builder() -> PageEndpointPolicyResponseBuilder {
        PageEndpointPolicyResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_22fb6aa76aea0ab87132fcc1";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageEndpointPolicyResponseBuilder {
    total_pages: Patch<FiniteNumber>,
    total_elements: Patch<FiniteNumber>,
    first: Patch<bool>,
    last: Patch<bool>,
    size: Patch<FiniteNumber>,
    content: Patch<Vec<EndpointPolicyResponse>>,
    number: Patch<FiniteNumber>,
    sort: Patch<SortObject>,
    number_of_elements: Patch<FiniteNumber>,
    pageable: Patch<PageableObject>,
    empty: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl PageEndpointPolicyResponseBuilder {
    pub fn total_pages(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn total_elements(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_elements = value;
        self
    }
    pub fn first(mut self, value: Patch<bool>) -> Self {
        self.first = value;
        self
    }
    pub fn last(mut self, value: Patch<bool>) -> Self {
        self.last = value;
        self
    }
    pub fn size(mut self, value: Patch<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn content(mut self, value: Patch<Vec<EndpointPolicyResponse>>) -> Self {
        self.content = value;
        self
    }
    pub fn number(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number = value;
        self
    }
    pub fn sort(mut self, value: Patch<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn number_of_elements(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number_of_elements = value;
        self
    }
    pub fn pageable(mut self, value: Patch<PageableObject>) -> Self {
        self.pageable = value;
        self
    }
    pub fn empty(mut self, value: Patch<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageEndpointPolicyResponse> {
        Ok(PageEndpointPolicyResponse {
            total_pages: self.total_pages,
            total_elements: self.total_elements,
            first: self.first,
            last: self.last,
            size: self.size,
            content: self.content,
            number: self.number,
            sort: self.sort,
            number_of_elements: self.number_of_elements,
            pageable: self.pageable,
            empty: self.empty,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PageEndpointPolicyResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageEndpointPolicyResponse::parse(value, mode)
    }
}
impl fmt::Debug for PageEndpointPolicyResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageEndpointPolicyResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageEndpointPolicyResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageEndpointPolicyResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_a4ec97ae889b77f36d4a00cb`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PagePeripheralResponse {
    #[serde(rename = "totalPages", default)]
    pub total_pages: Patch<FiniteNumber>,
    #[serde(rename = "totalElements", default)]
    pub total_elements: Patch<FiniteNumber>,
    #[serde(rename = "first", default)]
    pub first: Patch<bool>,
    #[serde(rename = "last", default)]
    pub last: Patch<bool>,
    #[serde(rename = "size", default)]
    pub size: Patch<FiniteNumber>,
    #[serde(rename = "content", default)]
    pub content: Patch<Vec<PeripheralResponse>>,
    #[serde(rename = "number", default)]
    pub number: Patch<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Patch<SortObject>,
    #[serde(rename = "numberOfElements", default)]
    pub number_of_elements: Patch<FiniteNumber>,
    #[serde(rename = "pageable", default)]
    pub pageable: Patch<PageableObject>,
    #[serde(rename = "empty", default)]
    pub empty: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PagePeripheralResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "totalPages",
            "totalElements",
            "first",
            "last",
            "size",
            "content",
            "number",
            "sort",
            "numberOfElements",
            "pageable",
            "empty",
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
        if !self.total_pages.is_unset() {
            map.serialize_entry("totalPages", &self.total_pages)?;
        }
        if !self.total_elements.is_unset() {
            map.serialize_entry("totalElements", &self.total_elements)?;
        }
        if !self.first.is_unset() {
            map.serialize_entry("first", &self.first)?;
        }
        if !self.last.is_unset() {
            map.serialize_entry("last", &self.last)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        if !self.content.is_unset() {
            map.serialize_entry("content", &self.content)?;
        }
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.number_of_elements.is_unset() {
            map.serialize_entry("numberOfElements", &self.number_of_elements)?;
        }
        if !self.pageable.is_unset() {
            map.serialize_entry("pageable", &self.pageable)?;
        }
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PagePeripheralResponse {
    pub fn builder() -> PagePeripheralResponseBuilder {
        PagePeripheralResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_a4ec97ae889b77f36d4a00cb";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PagePeripheralResponseBuilder {
    total_pages: Patch<FiniteNumber>,
    total_elements: Patch<FiniteNumber>,
    first: Patch<bool>,
    last: Patch<bool>,
    size: Patch<FiniteNumber>,
    content: Patch<Vec<PeripheralResponse>>,
    number: Patch<FiniteNumber>,
    sort: Patch<SortObject>,
    number_of_elements: Patch<FiniteNumber>,
    pageable: Patch<PageableObject>,
    empty: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl PagePeripheralResponseBuilder {
    pub fn total_pages(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_pages = value;
        self
    }
    pub fn total_elements(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_elements = value;
        self
    }
    pub fn first(mut self, value: Patch<bool>) -> Self {
        self.first = value;
        self
    }
    pub fn last(mut self, value: Patch<bool>) -> Self {
        self.last = value;
        self
    }
    pub fn size(mut self, value: Patch<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn content(mut self, value: Patch<Vec<PeripheralResponse>>) -> Self {
        self.content = value;
        self
    }
    pub fn number(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number = value;
        self
    }
    pub fn sort(mut self, value: Patch<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn number_of_elements(mut self, value: Patch<FiniteNumber>) -> Self {
        self.number_of_elements = value;
        self
    }
    pub fn pageable(mut self, value: Patch<PageableObject>) -> Self {
        self.pageable = value;
        self
    }
    pub fn empty(mut self, value: Patch<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PagePeripheralResponse> {
        Ok(PagePeripheralResponse {
            total_pages: self.total_pages,
            total_elements: self.total_elements,
            first: self.first,
            last: self.last,
            size: self.size,
            content: self.content,
            number: self.number,
            sort: self.sort,
            number_of_elements: self.number_of_elements,
            pageable: self.pageable,
            empty: self.empty,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PagePeripheralResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PagePeripheralResponse::parse(value, mode)
    }
}
impl fmt::Debug for PagePeripheralResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PagePeripheralResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PagePeripheralResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PagePeripheralResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_53257ba2580762a4d988a47d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PageableObject {
    #[serde(rename = "offset", default)]
    pub offset: Patch<FiniteNumber>,
    #[serde(rename = "sort", default)]
    pub sort: Patch<SortObject>,
    #[serde(rename = "paged", default)]
    pub paged: Patch<bool>,
    #[serde(rename = "unpaged", default)]
    pub unpaged: Patch<bool>,
    #[serde(rename = "pageNumber", default)]
    pub page_number: Patch<FiniteNumber>,
    #[serde(rename = "pageSize", default)]
    pub page_size: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PageableObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "offset",
            "sort",
            "paged",
            "unpaged",
            "pageNumber",
            "pageSize",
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
        if !self.offset.is_unset() {
            map.serialize_entry("offset", &self.offset)?;
        }
        if !self.sort.is_unset() {
            map.serialize_entry("sort", &self.sort)?;
        }
        if !self.paged.is_unset() {
            map.serialize_entry("paged", &self.paged)?;
        }
        if !self.unpaged.is_unset() {
            map.serialize_entry("unpaged", &self.unpaged)?;
        }
        if !self.page_number.is_unset() {
            map.serialize_entry("pageNumber", &self.page_number)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("pageSize", &self.page_size)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PageableObject {
    pub fn builder() -> PageableObjectBuilder {
        PageableObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_53257ba2580762a4d988a47d";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PageableObjectBuilder {
    offset: Patch<FiniteNumber>,
    sort: Patch<SortObject>,
    paged: Patch<bool>,
    unpaged: Patch<bool>,
    page_number: Patch<FiniteNumber>,
    page_size: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PageableObjectBuilder {
    pub fn offset(mut self, value: Patch<FiniteNumber>) -> Self {
        self.offset = value;
        self
    }
    pub fn sort(mut self, value: Patch<SortObject>) -> Self {
        self.sort = value;
        self
    }
    pub fn paged(mut self, value: Patch<bool>) -> Self {
        self.paged = value;
        self
    }
    pub fn unpaged(mut self, value: Patch<bool>) -> Self {
        self.unpaged = value;
        self
    }
    pub fn page_number(mut self, value: Patch<FiniteNumber>) -> Self {
        self.page_number = value;
        self
    }
    pub fn page_size(mut self, value: Patch<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PageableObject> {
        Ok(PageableObject {
            offset: self.offset,
            sort: self.sort,
            paged: self.paged,
            unpaged: self.unpaged,
            page_number: self.page_number,
            page_size: self.page_size,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PageableObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PageableObject::parse(value, mode)
    }
}
impl fmt::Debug for PageableObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageableObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for PageableObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PageableObject([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_94dd4bde1738d3c40d0421e6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PeripheralDetailsDTO {
    #[serde(rename = "any", default)]
    pub any: Patch<bool>,
    #[serde(rename = "none", default)]
    pub none: Patch<bool>,
    #[serde(rename = "in", default)]
    pub r#in: Patch<PolicyPeripheralGroupDTO>,
    #[serde(rename = "nin", default)]
    pub nin: Patch<PolicyPeripheralGroupDTO>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PeripheralDetailsDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["any", "none", "in", "nin"];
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
        if !self.any.is_unset() {
            map.serialize_entry("any", &self.any)?;
        }
        if !self.none.is_unset() {
            map.serialize_entry("none", &self.none)?;
        }
        if !self.r#in.is_unset() {
            map.serialize_entry("in", &self.r#in)?;
        }
        if !self.nin.is_unset() {
            map.serialize_entry("nin", &self.nin)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PeripheralDetailsDTO {
    pub fn builder() -> PeripheralDetailsDTOBuilder {
        PeripheralDetailsDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_94dd4bde1738d3c40d0421e6";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PeripheralDetailsDTOBuilder {
    any: Patch<bool>,
    none: Patch<bool>,
    r#in: Patch<PolicyPeripheralGroupDTO>,
    nin: Patch<PolicyPeripheralGroupDTO>,
    extensions: Extensions<JsonValue>,
}
impl PeripheralDetailsDTOBuilder {
    pub fn any(mut self, value: Patch<bool>) -> Self {
        self.any = value;
        self
    }
    pub fn none(mut self, value: Patch<bool>) -> Self {
        self.none = value;
        self
    }
    pub fn r#in(mut self, value: Patch<PolicyPeripheralGroupDTO>) -> Self {
        self.r#in = value;
        self
    }
    pub fn nin(mut self, value: Patch<PolicyPeripheralGroupDTO>) -> Self {
        self.nin = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PeripheralDetailsDTO> {
        Ok(PeripheralDetailsDTO {
            any: self.any,
            none: self.none,
            r#in: self.r#in,
            nin: self.nin,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PeripheralDetailsDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PeripheralDetailsDTO::parse(value, mode)
    }
}
impl fmt::Debug for PeripheralDetailsDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeripheralDetailsDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for PeripheralDetailsDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeripheralDetailsDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_0334cc753ffbf0de52300b66`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum PeripheralRequest {
    Variant1(UsbPeripheralRequest),
    Variant2(PrinterPeripheralRequest),
    Variant3(NetworkSharePeripheralRequest),
    Unknown(JsonValue),
}
impl fmt::Debug for PeripheralRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeripheralRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_45898cf8357e5ef8dbbd0871`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PeripheralResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<PeripheralResponseType>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "groups", default)]
    pub groups: Patch<Vec<String>>,
    #[serde(rename = "printer_type", default)]
    pub printer_type: Patch<String>,
    #[serde(rename = "vendor_id", default)]
    pub vendor_id: Patch<String>,
    #[serde(rename = "product_id", default)]
    pub product_id: Patch<String>,
    #[serde(rename = "model_name", default)]
    pub model_name: Patch<String>,
    #[serde(rename = "manufacturer_name", default)]
    pub manufacturer_name: Patch<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "printer_name", default)]
    pub printer_name: Patch<String>,
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(rename = "server_address", default)]
    pub server_address: Patch<String>,
    #[serde(rename = "directory_path", default)]
    pub directory_path: Patch<String>,
    #[serde(rename = "audit_metadata", default)]
    pub audit_metadata: Patch<AuditResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PeripheralResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "type",
            "version",
            "groups",
            "printer_type",
            "vendor_id",
            "product_id",
            "model_name",
            "manufacturer_name",
            "serial_number",
            "printer_name",
            "ip_address",
            "server_address",
            "directory_path",
            "audit_metadata",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.groups.is_unset() {
            map.serialize_entry("groups", &self.groups)?;
        }
        if !self.printer_type.is_unset() {
            map.serialize_entry("printer_type", &self.printer_type)?;
        }
        if !self.vendor_id.is_unset() {
            map.serialize_entry("vendor_id", &self.vendor_id)?;
        }
        if !self.product_id.is_unset() {
            map.serialize_entry("product_id", &self.product_id)?;
        }
        if !self.model_name.is_unset() {
            map.serialize_entry("model_name", &self.model_name)?;
        }
        if !self.manufacturer_name.is_unset() {
            map.serialize_entry("manufacturer_name", &self.manufacturer_name)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        if !self.printer_name.is_unset() {
            map.serialize_entry("printer_name", &self.printer_name)?;
        }
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        if !self.server_address.is_unset() {
            map.serialize_entry("server_address", &self.server_address)?;
        }
        if !self.directory_path.is_unset() {
            map.serialize_entry("directory_path", &self.directory_path)?;
        }
        if !self.audit_metadata.is_unset() {
            map.serialize_entry("audit_metadata", &self.audit_metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PeripheralResponse {
    pub fn builder() -> PeripheralResponseBuilder {
        PeripheralResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_45898cf8357e5ef8dbbd0871";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PeripheralResponseBuilder {
    id: Patch<String>,
    name: Patch<String>,
    description: Patch<String>,
    r#type: Patch<PeripheralResponseType>,
    version: Patch<FiniteNumber>,
    groups: Patch<Vec<String>>,
    printer_type: Patch<String>,
    vendor_id: Patch<String>,
    product_id: Patch<String>,
    model_name: Patch<String>,
    manufacturer_name: Patch<String>,
    serial_number: Patch<String>,
    printer_name: Patch<String>,
    ip_address: Patch<String>,
    server_address: Patch<String>,
    directory_path: Patch<String>,
    audit_metadata: Patch<AuditResponse>,
    extensions: Extensions<JsonValue>,
}
impl PeripheralResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#type(mut self, value: Patch<PeripheralResponseType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn groups(mut self, value: Patch<Vec<String>>) -> Self {
        self.groups = value;
        self
    }
    pub fn printer_type(mut self, value: Patch<String>) -> Self {
        self.printer_type = value;
        self
    }
    pub fn vendor_id(mut self, value: Patch<String>) -> Self {
        self.vendor_id = value;
        self
    }
    pub fn product_id(mut self, value: Patch<String>) -> Self {
        self.product_id = value;
        self
    }
    pub fn model_name(mut self, value: Patch<String>) -> Self {
        self.model_name = value;
        self
    }
    pub fn manufacturer_name(mut self, value: Patch<String>) -> Self {
        self.manufacturer_name = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn printer_name(mut self, value: Patch<String>) -> Self {
        self.printer_name = value;
        self
    }
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn server_address(mut self, value: Patch<String>) -> Self {
        self.server_address = value;
        self
    }
    pub fn directory_path(mut self, value: Patch<String>) -> Self {
        self.directory_path = value;
        self
    }
    pub fn audit_metadata(mut self, value: Patch<AuditResponse>) -> Self {
        self.audit_metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PeripheralResponse> {
        Ok(PeripheralResponse {
            id: self.id,
            name: self.name,
            description: self.description,
            r#type: self.r#type,
            version: self.version,
            groups: self.groups,
            printer_type: self.printer_type,
            vendor_id: self.vendor_id,
            product_id: self.product_id,
            model_name: self.model_name,
            manufacturer_name: self.manufacturer_name,
            serial_number: self.serial_number,
            printer_name: self.printer_name,
            ip_address: self.ip_address,
            server_address: self.server_address,
            directory_path: self.directory_path,
            audit_metadata: self.audit_metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PeripheralResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PeripheralResponse::parse(value, mode)
    }
}
impl fmt::Debug for PeripheralResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeripheralResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PeripheralResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeripheralResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_442dd08b3820ad173935779c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PeripheralResponseType {
    Usb,
    Printer,
    NetworkShare,
    Unknown(String),
}
impl PeripheralResponseType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Usb => "usb",
            Self::Printer => "printer",
            Self::NetworkShare => "network_share",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for PeripheralResponseType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for PeripheralResponseType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "usb" => Self::Usb,
            "printer" => Self::Printer,
            "network_share" => Self::NetworkShare,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for PeripheralResponseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeripheralResponseType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_6e1372effa0e4dfdaa9664f3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PolicyPeripheralGroupDTO {
    #[serde(rename = "groups", default)]
    pub groups: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PolicyPeripheralGroupDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["groups"];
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
        if !self.groups.is_unset() {
            map.serialize_entry("groups", &self.groups)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PolicyPeripheralGroupDTO {
    pub fn builder() -> PolicyPeripheralGroupDTOBuilder {
        PolicyPeripheralGroupDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_6e1372effa0e4dfdaa9664f3";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PolicyPeripheralGroupDTOBuilder {
    groups: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl PolicyPeripheralGroupDTOBuilder {
    pub fn groups(mut self, value: Patch<Vec<String>>) -> Self {
        self.groups = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PolicyPeripheralGroupDTO> {
        Ok(PolicyPeripheralGroupDTO {
            groups: self.groups,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PolicyPeripheralGroupDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PolicyPeripheralGroupDTO::parse(value, mode)
    }
}
impl fmt::Debug for PolicyPeripheralGroupDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyPeripheralGroupDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for PolicyPeripheralGroupDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyPeripheralGroupDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_cd7b9ad66e6094de34605dfe`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PolicyPeripheralsDTO {
    #[serde(rename = "usbs", default)]
    pub usbs: Patch<PeripheralDetailsDTO>,
    #[serde(rename = "printers", default)]
    pub printers: Patch<PeripheralDetailsDTO>,
    #[serde(rename = "network_shares", default)]
    pub network_shares: Patch<PeripheralDetailsDTO>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PolicyPeripheralsDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["usbs", "printers", "network_shares"];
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
        if !self.usbs.is_unset() {
            map.serialize_entry("usbs", &self.usbs)?;
        }
        if !self.printers.is_unset() {
            map.serialize_entry("printers", &self.printers)?;
        }
        if !self.network_shares.is_unset() {
            map.serialize_entry("network_shares", &self.network_shares)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PolicyPeripheralsDTO {
    pub fn builder() -> PolicyPeripheralsDTOBuilder {
        PolicyPeripheralsDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_cd7b9ad66e6094de34605dfe";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PolicyPeripheralsDTOBuilder {
    usbs: Patch<PeripheralDetailsDTO>,
    printers: Patch<PeripheralDetailsDTO>,
    network_shares: Patch<PeripheralDetailsDTO>,
    extensions: Extensions<JsonValue>,
}
impl PolicyPeripheralsDTOBuilder {
    pub fn usbs(mut self, value: Patch<PeripheralDetailsDTO>) -> Self {
        self.usbs = value;
        self
    }
    pub fn printers(mut self, value: Patch<PeripheralDetailsDTO>) -> Self {
        self.printers = value;
        self
    }
    pub fn network_shares(mut self, value: Patch<PeripheralDetailsDTO>) -> Self {
        self.network_shares = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PolicyPeripheralsDTO> {
        Ok(PolicyPeripheralsDTO {
            usbs: self.usbs,
            printers: self.printers,
            network_shares: self.network_shares,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PolicyPeripheralsDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PolicyPeripheralsDTO::parse(value, mode)
    }
}
impl fmt::Debug for PolicyPeripheralsDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyPeripheralsDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for PolicyPeripheralsDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyPeripheralsDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_af33744c0ee122106f85454f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PrinterPeripheralRequest {
    #[serde(rename = "type")]
    pub r#type: PrinterPeripheralRequestType,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "printer_type")]
    pub printer_type: String,
    #[serde(rename = "printer_name", default)]
    pub printer_name: Patch<String>,
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(rename = "vendor_id", default)]
    pub vendor_id: Patch<String>,
    #[serde(rename = "product_id", default)]
    pub product_id: Patch<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "model_name", default)]
    pub model_name: Patch<String>,
    #[serde(rename = "manufacturer_name", default)]
    pub manufacturer_name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PrinterPeripheralRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "name",
            "description",
            "printer_type",
            "printer_name",
            "ip_address",
            "vendor_id",
            "product_id",
            "serial_number",
            "model_name",
            "manufacturer_name",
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("printer_type", &self.printer_type)?;
        if !self.printer_name.is_unset() {
            map.serialize_entry("printer_name", &self.printer_name)?;
        }
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        if !self.vendor_id.is_unset() {
            map.serialize_entry("vendor_id", &self.vendor_id)?;
        }
        if !self.product_id.is_unset() {
            map.serialize_entry("product_id", &self.product_id)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        if !self.model_name.is_unset() {
            map.serialize_entry("model_name", &self.model_name)?;
        }
        if !self.manufacturer_name.is_unset() {
            map.serialize_entry("manufacturer_name", &self.manufacturer_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PrinterPeripheralRequest {
    pub fn builder() -> PrinterPeripheralRequestBuilder {
        PrinterPeripheralRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_af33744c0ee122106f85454f";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PrinterPeripheralRequestBuilder {
    r#type: Option<PrinterPeripheralRequestType>,
    name: Option<String>,
    description: Patch<String>,
    printer_type: Option<String>,
    printer_name: Patch<String>,
    ip_address: Patch<String>,
    vendor_id: Patch<String>,
    product_id: Patch<String>,
    serial_number: Patch<String>,
    model_name: Patch<String>,
    manufacturer_name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PrinterPeripheralRequestBuilder {
    pub fn r#type(mut self, value: PrinterPeripheralRequestType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn printer_type(mut self, value: String) -> Self {
        self.printer_type = Some(value);
        self
    }
    pub fn printer_name(mut self, value: Patch<String>) -> Self {
        self.printer_name = value;
        self
    }
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn vendor_id(mut self, value: Patch<String>) -> Self {
        self.vendor_id = value;
        self
    }
    pub fn product_id(mut self, value: Patch<String>) -> Self {
        self.product_id = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn model_name(mut self, value: Patch<String>) -> Self {
        self.model_name = value;
        self
    }
    pub fn manufacturer_name(mut self, value: Patch<String>) -> Self {
        self.manufacturer_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PrinterPeripheralRequest> {
        Ok(PrinterPeripheralRequest {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            printer_type: self
                .printer_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            printer_name: self.printer_name,
            ip_address: self.ip_address,
            vendor_id: self.vendor_id,
            product_id: self.product_id,
            serial_number: self.serial_number,
            model_name: self.model_name,
            manufacturer_name: self.manufacturer_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PrinterPeripheralRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PrinterPeripheralRequest::parse(value, mode)
    }
}
impl fmt::Debug for PrinterPeripheralRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PrinterPeripheralRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for PrinterPeripheralRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PrinterPeripheralRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_6e331e0716d21535987f47f1`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrinterPeripheralRequestType {
    Printer,
}
impl PrinterPeripheralRequestType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Printer => "printer",
        }
    }
}
impl Serialize for PrinterPeripheralRequestType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for PrinterPeripheralRequestType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "printer" => Ok(Self::Printer),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for PrinterPeripheralRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PrinterPeripheralRequestType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_22f11d147b4a0cbaa32ec29d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ResponseDTO {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "incident_assignee", default)]
    pub incident_assignee: Patch<String>,
    #[serde(rename = "notification", default)]
    pub notification: Patch<Vec<String>>,
    #[serde(rename = "is_end_user_coaching_enabled", default)]
    pub is_end_user_coaching_enabled: Patch<bool>,
    #[serde(rename = "euc_template_id", default)]
    pub euc_template_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ResponseDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "action",
            "incident_assignee",
            "notification",
            "is_end_user_coaching_enabled",
            "euc_template_id",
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.incident_assignee.is_unset() {
            map.serialize_entry("incident_assignee", &self.incident_assignee)?;
        }
        if !self.notification.is_unset() {
            map.serialize_entry("notification", &self.notification)?;
        }
        if !self.is_end_user_coaching_enabled.is_unset() {
            map.serialize_entry(
                "is_end_user_coaching_enabled",
                &self.is_end_user_coaching_enabled,
            )?;
        }
        if !self.euc_template_id.is_unset() {
            map.serialize_entry("euc_template_id", &self.euc_template_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ResponseDTO {
    pub fn builder() -> ResponseDTOBuilder {
        ResponseDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_22f11d147b4a0cbaa32ec29d";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ResponseDTOBuilder {
    action: Patch<String>,
    incident_assignee: Patch<String>,
    notification: Patch<Vec<String>>,
    is_end_user_coaching_enabled: Patch<bool>,
    euc_template_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ResponseDTOBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn incident_assignee(mut self, value: Patch<String>) -> Self {
        self.incident_assignee = value;
        self
    }
    pub fn notification(mut self, value: Patch<Vec<String>>) -> Self {
        self.notification = value;
        self
    }
    pub fn is_end_user_coaching_enabled(mut self, value: Patch<bool>) -> Self {
        self.is_end_user_coaching_enabled = value;
        self
    }
    pub fn euc_template_id(mut self, value: Patch<String>) -> Self {
        self.euc_template_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ResponseDTO> {
        Ok(ResponseDTO {
            action: self.action,
            incident_assignee: self.incident_assignee,
            notification: self.notification,
            is_end_user_coaching_enabled: self.is_end_user_coaching_enabled,
            euc_template_id: self.euc_template_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ResponseDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ResponseDTO::parse(value, mode)
    }
}
impl fmt::Debug for ResponseDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResponseDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for ResponseDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ResponseDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_1f57eca4ae716f8b0636b865`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScanContentResponse {
    #[serde(rename = "data_pattern_rule_1_verdict", default)]
    pub data_pattern_rule_1_verdict: Patch<ScanContentResponseDataPatternRule1Verdict>,
    #[serde(rename = "data_pattern_rule_2_verdict", default)]
    pub data_pattern_rule_2_verdict: Patch<ScanContentResponseDataPatternRule2Verdict>,
    #[serde(rename = "data_profile_name", default)]
    pub data_profile_name: Patch<String>,
    #[serde(rename = "file_name", default)]
    pub file_name: Patch<String>,
    #[serde(rename = "report_id", default)]
    pub report_id: Patch<String>,
    #[serde(rename = "scanContentRawReport", default)]
    pub scan_content_raw_report: Patch<String>,
    #[serde(rename = "tenant_id", default)]
    pub tenant_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScanContentResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "data_pattern_rule_1_verdict",
            "data_pattern_rule_2_verdict",
            "data_profile_name",
            "file_name",
            "report_id",
            "scanContentRawReport",
            "tenant_id",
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
        if !self.data_pattern_rule_1_verdict.is_unset() {
            map.serialize_entry(
                "data_pattern_rule_1_verdict",
                &self.data_pattern_rule_1_verdict,
            )?;
        }
        if !self.data_pattern_rule_2_verdict.is_unset() {
            map.serialize_entry(
                "data_pattern_rule_2_verdict",
                &self.data_pattern_rule_2_verdict,
            )?;
        }
        if !self.data_profile_name.is_unset() {
            map.serialize_entry("data_profile_name", &self.data_profile_name)?;
        }
        if !self.file_name.is_unset() {
            map.serialize_entry("file_name", &self.file_name)?;
        }
        if !self.report_id.is_unset() {
            map.serialize_entry("report_id", &self.report_id)?;
        }
        if !self.scan_content_raw_report.is_unset() {
            map.serialize_entry("scanContentRawReport", &self.scan_content_raw_report)?;
        }
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScanContentResponse {
    pub fn builder() -> ScanContentResponseBuilder {
        ScanContentResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_1f57eca4ae716f8b0636b865";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScanContentResponseBuilder {
    data_pattern_rule_1_verdict: Patch<ScanContentResponseDataPatternRule1Verdict>,
    data_pattern_rule_2_verdict: Patch<ScanContentResponseDataPatternRule2Verdict>,
    data_profile_name: Patch<String>,
    file_name: Patch<String>,
    report_id: Patch<String>,
    scan_content_raw_report: Patch<String>,
    tenant_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ScanContentResponseBuilder {
    pub fn data_pattern_rule_1_verdict(
        mut self,
        value: Patch<ScanContentResponseDataPatternRule1Verdict>,
    ) -> Self {
        self.data_pattern_rule_1_verdict = value;
        self
    }
    pub fn data_pattern_rule_2_verdict(
        mut self,
        value: Patch<ScanContentResponseDataPatternRule2Verdict>,
    ) -> Self {
        self.data_pattern_rule_2_verdict = value;
        self
    }
    pub fn data_profile_name(mut self, value: Patch<String>) -> Self {
        self.data_profile_name = value;
        self
    }
    pub fn file_name(mut self, value: Patch<String>) -> Self {
        self.file_name = value;
        self
    }
    pub fn report_id(mut self, value: Patch<String>) -> Self {
        self.report_id = value;
        self
    }
    pub fn scan_content_raw_report(mut self, value: Patch<String>) -> Self {
        self.scan_content_raw_report = value;
        self
    }
    pub fn tenant_id(mut self, value: Patch<String>) -> Self {
        self.tenant_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScanContentResponse> {
        Ok(ScanContentResponse {
            data_pattern_rule_1_verdict: self.data_pattern_rule_1_verdict,
            data_pattern_rule_2_verdict: self.data_pattern_rule_2_verdict,
            data_profile_name: self.data_profile_name,
            file_name: self.file_name,
            report_id: self.report_id,
            scan_content_raw_report: self.scan_content_raw_report,
            tenant_id: self.tenant_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ScanContentResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScanContentResponse::parse(value, mode)
    }
}
impl fmt::Debug for ScanContentResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanContentResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScanContentResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanContentResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_e17a2da1516eb3cadc8d88d9`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScanContentResponseDataPatternRule1Verdict {
    MATCHED,
    NOTEVALUATED,
    NOTMATCHED,
    Unknown(String),
}
impl ScanContentResponseDataPatternRule1Verdict {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MATCHED => "MATCHED",
            Self::NOTEVALUATED => "NOT_EVALUATED",
            Self::NOTMATCHED => "NOT_MATCHED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ScanContentResponseDataPatternRule1Verdict {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ScanContentResponseDataPatternRule1Verdict {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "MATCHED" => Self::MATCHED,
            "NOT_EVALUATED" => Self::NOTEVALUATED,
            "NOT_MATCHED" => Self::NOTMATCHED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ScanContentResponseDataPatternRule1Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanContentResponseDataPatternRule1Verdict([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_3ddff1ab0783a8aa69dd96c5`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScanContentResponseDataPatternRule2Verdict {
    MATCHED,
    NOTEVALUATED,
    NOTMATCHED,
    Unknown(String),
}
impl ScanContentResponseDataPatternRule2Verdict {
    pub fn as_str(&self) -> &str {
        match self {
            Self::MATCHED => "MATCHED",
            Self::NOTEVALUATED => "NOT_EVALUATED",
            Self::NOTMATCHED => "NOT_MATCHED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ScanContentResponseDataPatternRule2Verdict {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ScanContentResponseDataPatternRule2Verdict {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "MATCHED" => Self::MATCHED,
            "NOT_EVALUATED" => Self::NOTEVALUATED,
            "NOT_MATCHED" => Self::NOTMATCHED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ScanContentResponseDataPatternRule2Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanContentResponseDataPatternRule2Verdict([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_954f000ed86e0fd3625d1135`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ScopeDTO {
    #[serde(rename = "users", default)]
    pub users: Patch<UsersDTO>,
    #[serde(rename = "peripherals", default)]
    pub peripherals: Patch<PolicyPeripheralsDTO>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ScopeDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["users", "peripherals"];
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
        if !self.users.is_unset() {
            map.serialize_entry("users", &self.users)?;
        }
        if !self.peripherals.is_unset() {
            map.serialize_entry("peripherals", &self.peripherals)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ScopeDTO {
    pub fn builder() -> ScopeDTOBuilder {
        ScopeDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_954f000ed86e0fd3625d1135";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ScopeDTOBuilder {
    users: Patch<UsersDTO>,
    peripherals: Patch<PolicyPeripheralsDTO>,
    extensions: Extensions<JsonValue>,
}
impl ScopeDTOBuilder {
    pub fn users(mut self, value: Patch<UsersDTO>) -> Self {
        self.users = value;
        self
    }
    pub fn peripherals(mut self, value: Patch<PolicyPeripheralsDTO>) -> Self {
        self.peripherals = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ScopeDTO> {
        Ok(ScopeDTO {
            users: self.users,
            peripherals: self.peripherals,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ScopeDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ScopeDTO::parse(value, mode)
    }
}
impl fmt::Debug for ScopeDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScopeDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for ScopeDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScopeDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_78c4817d342efeaab69e08eb`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SortObject {
    #[serde(rename = "empty", default)]
    pub empty: Patch<bool>,
    #[serde(rename = "sorted", default)]
    pub sorted: Patch<bool>,
    #[serde(rename = "unsorted", default)]
    pub unsorted: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SortObject {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["empty", "sorted", "unsorted"];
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
        if !self.empty.is_unset() {
            map.serialize_entry("empty", &self.empty)?;
        }
        if !self.sorted.is_unset() {
            map.serialize_entry("sorted", &self.sorted)?;
        }
        if !self.unsorted.is_unset() {
            map.serialize_entry("unsorted", &self.unsorted)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SortObject {
    pub fn builder() -> SortObjectBuilder {
        SortObjectBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_78c4817d342efeaab69e08eb";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct SortObjectBuilder {
    empty: Patch<bool>,
    sorted: Patch<bool>,
    unsorted: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl SortObjectBuilder {
    pub fn empty(mut self, value: Patch<bool>) -> Self {
        self.empty = value;
        self
    }
    pub fn sorted(mut self, value: Patch<bool>) -> Self {
        self.sorted = value;
        self
    }
    pub fn unsorted(mut self, value: Patch<bool>) -> Self {
        self.unsorted = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SortObject> {
        Ok(SortObject {
            empty: self.empty,
            sorted: self.sorted,
            unsorted: self.unsorted,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<SortObject> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        SortObject::parse(value, mode)
    }
}
impl fmt::Debug for SortObjectBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortObjectBuilder([REDACTED])")
    }
}
impl fmt::Debug for SortObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SortObject([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_37a651a26084f69548a8e510`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UsbPeripheralRequest {
    #[serde(rename = "type")]
    pub r#type: UsbPeripheralRequestType,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "vendor_id", default)]
    pub vendor_id: Patch<String>,
    #[serde(rename = "product_id", default)]
    pub product_id: Patch<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "model_name", default)]
    pub model_name: Patch<String>,
    #[serde(rename = "manufacturer_name", default)]
    pub manufacturer_name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UsbPeripheralRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "name",
            "description",
            "vendor_id",
            "product_id",
            "serial_number",
            "model_name",
            "manufacturer_name",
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.vendor_id.is_unset() {
            map.serialize_entry("vendor_id", &self.vendor_id)?;
        }
        if !self.product_id.is_unset() {
            map.serialize_entry("product_id", &self.product_id)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        if !self.model_name.is_unset() {
            map.serialize_entry("model_name", &self.model_name)?;
        }
        if !self.manufacturer_name.is_unset() {
            map.serialize_entry("manufacturer_name", &self.manufacturer_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UsbPeripheralRequest {
    pub fn builder() -> UsbPeripheralRequestBuilder {
        UsbPeripheralRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_37a651a26084f69548a8e510";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UsbPeripheralRequestBuilder {
    r#type: Option<UsbPeripheralRequestType>,
    name: Option<String>,
    description: Patch<String>,
    vendor_id: Patch<String>,
    product_id: Patch<String>,
    serial_number: Patch<String>,
    model_name: Patch<String>,
    manufacturer_name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl UsbPeripheralRequestBuilder {
    pub fn r#type(mut self, value: UsbPeripheralRequestType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn vendor_id(mut self, value: Patch<String>) -> Self {
        self.vendor_id = value;
        self
    }
    pub fn product_id(mut self, value: Patch<String>) -> Self {
        self.product_id = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn model_name(mut self, value: Patch<String>) -> Self {
        self.model_name = value;
        self
    }
    pub fn manufacturer_name(mut self, value: Patch<String>) -> Self {
        self.manufacturer_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UsbPeripheralRequest> {
        Ok(UsbPeripheralRequest {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            vendor_id: self.vendor_id,
            product_id: self.product_id,
            serial_number: self.serial_number,
            model_name: self.model_name,
            manufacturer_name: self.manufacturer_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<UsbPeripheralRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UsbPeripheralRequest::parse(value, mode)
    }
}
impl fmt::Debug for UsbPeripheralRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UsbPeripheralRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for UsbPeripheralRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UsbPeripheralRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_ddc628fd4501e645b74b7b8e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum UsbPeripheralRequestType {
    Usb,
}
impl UsbPeripheralRequestType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Usb => "usb",
        }
    }
}
impl Serialize for UsbPeripheralRequestType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for UsbPeripheralRequestType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "usb" => Ok(Self::Usb),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for UsbPeripheralRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UsbPeripheralRequestType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_47332e1a0fc8ccadecb11bba`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserGroupDTO {
    #[serde(rename = "unique_id", default)]
    pub unique_id: Patch<String>,
    #[serde(rename = "domain", default)]
    pub domain: Patch<String>,
    #[serde(rename = "distinguished_name", default)]
    pub distinguished_name: Patch<String>,
    #[serde(rename = "group_name", default)]
    pub group_name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserGroupDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["unique_id", "domain", "distinguished_name", "group_name"];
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
        if !self.unique_id.is_unset() {
            map.serialize_entry("unique_id", &self.unique_id)?;
        }
        if !self.domain.is_unset() {
            map.serialize_entry("domain", &self.domain)?;
        }
        if !self.distinguished_name.is_unset() {
            map.serialize_entry("distinguished_name", &self.distinguished_name)?;
        }
        if !self.group_name.is_unset() {
            map.serialize_entry("group_name", &self.group_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserGroupDTO {
    pub fn builder() -> UserGroupDTOBuilder {
        UserGroupDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_47332e1a0fc8ccadecb11bba";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UserGroupDTOBuilder {
    unique_id: Patch<String>,
    domain: Patch<String>,
    distinguished_name: Patch<String>,
    group_name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl UserGroupDTOBuilder {
    pub fn unique_id(mut self, value: Patch<String>) -> Self {
        self.unique_id = value;
        self
    }
    pub fn domain(mut self, value: Patch<String>) -> Self {
        self.domain = value;
        self
    }
    pub fn distinguished_name(mut self, value: Patch<String>) -> Self {
        self.distinguished_name = value;
        self
    }
    pub fn group_name(mut self, value: Patch<String>) -> Self {
        self.group_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserGroupDTO> {
        Ok(UserGroupDTO {
            unique_id: self.unique_id,
            domain: self.domain,
            distinguished_name: self.distinguished_name,
            group_name: self.group_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<UserGroupDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UserGroupDTO::parse(value, mode)
    }
}
impl fmt::Debug for UserGroupDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroupDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserGroupDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroupDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_e375e787fae0937a7000f196`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserInfoDTO {
    #[serde(rename = "unique_id", default)]
    pub unique_id: Patch<String>,
    #[serde(rename = "domain", default)]
    pub domain: Patch<String>,
    #[serde(rename = "principal_name", default)]
    pub principal_name: Patch<String>,
    #[serde(rename = "common_name", default)]
    pub common_name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserInfoDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["unique_id", "domain", "principal_name", "common_name"];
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
        if !self.unique_id.is_unset() {
            map.serialize_entry("unique_id", &self.unique_id)?;
        }
        if !self.domain.is_unset() {
            map.serialize_entry("domain", &self.domain)?;
        }
        if !self.principal_name.is_unset() {
            map.serialize_entry("principal_name", &self.principal_name)?;
        }
        if !self.common_name.is_unset() {
            map.serialize_entry("common_name", &self.common_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserInfoDTO {
    pub fn builder() -> UserInfoDTOBuilder {
        UserInfoDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_e375e787fae0937a7000f196";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UserInfoDTOBuilder {
    unique_id: Patch<String>,
    domain: Patch<String>,
    principal_name: Patch<String>,
    common_name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl UserInfoDTOBuilder {
    pub fn unique_id(mut self, value: Patch<String>) -> Self {
        self.unique_id = value;
        self
    }
    pub fn domain(mut self, value: Patch<String>) -> Self {
        self.domain = value;
        self
    }
    pub fn principal_name(mut self, value: Patch<String>) -> Self {
        self.principal_name = value;
        self
    }
    pub fn common_name(mut self, value: Patch<String>) -> Self {
        self.common_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserInfoDTO> {
        Ok(UserInfoDTO {
            unique_id: self.unique_id,
            domain: self.domain,
            principal_name: self.principal_name,
            common_name: self.common_name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<UserInfoDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UserInfoDTO::parse(value, mode)
    }
}
impl fmt::Debug for UserInfoDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserInfoDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserInfoDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserInfoDTO([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_pan5c22_dl2_43c560b706b05247f79df708`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UsersDTO {
    #[serde(rename = "any", default)]
    pub any: Patch<bool>,
    #[serde(rename = "in", default)]
    pub r#in: Patch<IncludedUsersDTO>,
    #[serde(rename = "nin", default)]
    pub nin: Patch<NotIncludedUsersDTO>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UsersDTO {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["any", "in", "nin"];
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
        if !self.any.is_unset() {
            map.serialize_entry("any", &self.any)?;
        }
        if !self.r#in.is_unset() {
            map.serialize_entry("in", &self.r#in)?;
        }
        if !self.nin.is_unset() {
            map.serialize_entry("nin", &self.nin)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UsersDTO {
    pub fn builder() -> UsersDTOBuilder {
        UsersDTOBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pan5c22_dl2_43c560b706b05247f79df708";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UsersDTOBuilder {
    any: Patch<bool>,
    r#in: Patch<IncludedUsersDTO>,
    nin: Patch<NotIncludedUsersDTO>,
    extensions: Extensions<JsonValue>,
}
impl UsersDTOBuilder {
    pub fn any(mut self, value: Patch<bool>) -> Self {
        self.any = value;
        self
    }
    pub fn r#in(mut self, value: Patch<IncludedUsersDTO>) -> Self {
        self.r#in = value;
        self
    }
    pub fn nin(mut self, value: Patch<NotIncludedUsersDTO>) -> Self {
        self.nin = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UsersDTO> {
        Ok(UsersDTO {
            any: self.any,
            r#in: self.r#in,
            nin: self.nin,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<UsersDTO> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UsersDTO::parse(value, mode)
    }
}
impl fmt::Debug for UsersDTOBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UsersDTOBuilder([REDACTED])")
    }
}
impl fmt::Debug for UsersDTO {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UsersDTO([REDACTED])")
    }
}
