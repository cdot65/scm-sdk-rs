//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s007114`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrail {
    #[serde(rename = "target", default)]
    pub target: Optional<GatewayGuardrailDetailTarget>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "owner_id")]
    pub owner_id: String,
    #[serde(rename = "updated_by")]
    pub updated_by: Nullable<String>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "target",
            "id",
            "name",
            "slug",
            "organisation_id",
            "status",
            "owner_id",
            "updated_by",
            "created_at",
            "last_updated_at",
            "workspace_id",
            "object",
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
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        map.serialize_entry("updated_by", &self.updated_by)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrail {
    pub fn builder() -> GatewayGuardrailBuilder {
        GatewayGuardrailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007114";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailBuilder {
    target: Optional<GatewayGuardrailDetailTarget>,
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    organisation_id: Option<String>,
    status: Option<String>,
    owner_id: Option<String>,
    updated_by: Option<Nullable<String>>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    workspace_id: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailBuilder {
    pub fn target(mut self, value: Optional<GatewayGuardrailDetailTarget>) -> Self {
        self.target = value;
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
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn updated_by(mut self, value: Nullable<String>) -> Self {
        self.updated_by = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn last_updated_at(mut self, value: String) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrail> {
        Ok(GatewayGuardrail {
            target: self.target,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_by: self
                .updated_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayGuardrail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrail::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000489`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailActions {
    #[serde(rename = "deny", default)]
    pub deny: Optional<bool>,
    #[serde(rename = "async", default)]
    pub r#async: Optional<bool>,
    #[serde(rename = "on_success", default)]
    pub on_success: Optional<GatewayGuardrailActionsOnSuccess>,
    #[serde(rename = "on_fail", default)]
    pub on_fail: Optional<GatewayGuardrailActionsOnSuccess>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailActions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["deny", "async", "on_success", "on_fail"];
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
        if !self.deny.is_unset() {
            map.serialize_entry("deny", &self.deny)?;
        }
        if !self.r#async.is_unset() {
            map.serialize_entry("async", &self.r#async)?;
        }
        if !self.on_success.is_unset() {
            map.serialize_entry("on_success", &self.on_success)?;
        }
        if !self.on_fail.is_unset() {
            map.serialize_entry("on_fail", &self.on_fail)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailActions {
    pub fn builder() -> GatewayGuardrailActionsBuilder {
        GatewayGuardrailActionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000489";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailActionsBuilder {
    deny: Optional<bool>,
    r#async: Optional<bool>,
    on_success: Optional<GatewayGuardrailActionsOnSuccess>,
    on_fail: Optional<GatewayGuardrailActionsOnSuccess>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailActionsBuilder {
    pub fn deny(mut self, value: Optional<bool>) -> Self {
        self.deny = value;
        self
    }
    pub fn r#async(mut self, value: Optional<bool>) -> Self {
        self.r#async = value;
        self
    }
    pub fn on_success(mut self, value: Optional<GatewayGuardrailActionsOnSuccess>) -> Self {
        self.on_success = value;
        self
    }
    pub fn on_fail(mut self, value: Optional<GatewayGuardrailActionsOnSuccess>) -> Self {
        self.on_fail = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailActions> {
        Ok(GatewayGuardrailActions {
            deny: self.deny,
            r#async: self.r#async,
            on_success: self.on_success,
            on_fail: self.on_fail,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailActions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailActions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailActionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailActionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailActions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailActions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000498`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailActionsOnSuccess {
    #[serde(rename = "feedback", default)]
    pub feedback: Optional<GatewayGuardrailActionsOnSuccessFeedback>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailActionsOnSuccess {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["feedback"];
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
        if !self.feedback.is_unset() {
            map.serialize_entry("feedback", &self.feedback)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailActionsOnSuccess {
    pub fn builder() -> GatewayGuardrailActionsOnSuccessBuilder {
        GatewayGuardrailActionsOnSuccessBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000498";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailActionsOnSuccessBuilder {
    feedback: Optional<GatewayGuardrailActionsOnSuccessFeedback>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailActionsOnSuccessBuilder {
    pub fn feedback(mut self, value: Optional<GatewayGuardrailActionsOnSuccessFeedback>) -> Self {
        self.feedback = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailActionsOnSuccess> {
        Ok(GatewayGuardrailActionsOnSuccess {
            feedback: self.feedback,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailActionsOnSuccess> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailActionsOnSuccess::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailActionsOnSuccessBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailActionsOnSuccessBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailActionsOnSuccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailActionsOnSuccess([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000500`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailActionsOnSuccessFeedback {
    #[serde(rename = "value")]
    pub value: FiniteNumber,
    #[serde(rename = "weight")]
    pub weight: FiniteNumber,
    #[serde(rename = "metadata")]
    pub metadata: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailActionsOnSuccessFeedback {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["value", "weight", "metadata"];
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
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("weight", &self.weight)?;
        map.serialize_entry("metadata", &self.metadata)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailActionsOnSuccessFeedback {
    pub fn builder() -> GatewayGuardrailActionsOnSuccessFeedbackBuilder {
        GatewayGuardrailActionsOnSuccessFeedbackBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000500";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailActionsOnSuccessFeedbackBuilder {
    value: Option<FiniteNumber>,
    weight: Option<FiniteNumber>,
    metadata: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailActionsOnSuccessFeedbackBuilder {
    pub fn value(mut self, value: FiniteNumber) -> Self {
        self.value = Some(value);
        self
    }
    pub fn weight(mut self, value: FiniteNumber) -> Self {
        self.weight = Some(value);
        self
    }
    pub fn metadata(mut self, value: String) -> Self {
        self.metadata = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailActionsOnSuccessFeedback> {
        Ok(GatewayGuardrailActionsOnSuccessFeedback {
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            weight: self
                .weight
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self
                .metadata
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailActionsOnSuccessFeedback> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailActionsOnSuccessFeedback::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailActionsOnSuccessFeedbackBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailActionsOnSuccessFeedbackBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailActionsOnSuccessFeedback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailActionsOnSuccessFeedback([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000674`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailCatalogResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "evals")]
    pub evals: Vec<GatewayGuardrailCatalogResponseEvalsItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailCatalogResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "evals"];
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
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("evals", &self.evals)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailCatalogResponse {
    pub fn builder() -> GatewayGuardrailCatalogResponseBuilder {
        GatewayGuardrailCatalogResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000674";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailCatalogResponseBuilder {
    object: Option<String>,
    evals: Option<Vec<GatewayGuardrailCatalogResponseEvalsItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailCatalogResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn evals(mut self, value: Vec<GatewayGuardrailCatalogResponseEvalsItem>) -> Self {
        self.evals = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailCatalogResponse> {
        Ok(GatewayGuardrailCatalogResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            evals: self
                .evals
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailCatalogResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailCatalogResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailCatalogResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCatalogResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailCatalogResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCatalogResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000678`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailCatalogResponseEvalsItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "guardrailCategory")]
    pub guardrail_category: String,
    #[serde(rename = "targets", default)]
    pub targets: Optional<Vec<String>>,
    #[serde(rename = "supportedHooks", default)]
    pub supported_hooks: Optional<Vec<String>>,
    #[serde(rename = "description")]
    pub description: Vec<TypedMap<JsonValue>>,
    #[serde(rename = "parameters")]
    pub parameters: GatewayGuardrailCatalogResponseEvalsItemParameters,
    #[serde(rename = "source", default)]
    pub source: Optional<GatewayGuardrailCatalogResponseEvalsItemSource>,
    #[serde(rename = "deny", default)]
    pub deny: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailCatalogResponseEvalsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "type",
            "guardrailCategory",
            "targets",
            "supportedHooks",
            "description",
            "parameters",
            "source",
            "deny",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("guardrailCategory", &self.guardrail_category)?;
        if !self.targets.is_unset() {
            map.serialize_entry("targets", &self.targets)?;
        }
        if !self.supported_hooks.is_unset() {
            map.serialize_entry("supportedHooks", &self.supported_hooks)?;
        }
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("parameters", &self.parameters)?;
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.deny.is_unset() {
            map.serialize_entry("deny", &self.deny)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailCatalogResponseEvalsItem {
    pub fn builder() -> GatewayGuardrailCatalogResponseEvalsItemBuilder {
        GatewayGuardrailCatalogResponseEvalsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000678";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailCatalogResponseEvalsItemBuilder {
    id: Option<String>,
    name: Option<String>,
    r#type: Option<String>,
    guardrail_category: Option<String>,
    targets: Optional<Vec<String>>,
    supported_hooks: Optional<Vec<String>>,
    description: Option<Vec<TypedMap<JsonValue>>>,
    parameters: Option<GatewayGuardrailCatalogResponseEvalsItemParameters>,
    source: Optional<GatewayGuardrailCatalogResponseEvalsItemSource>,
    deny: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailCatalogResponseEvalsItemBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn guardrail_category(mut self, value: String) -> Self {
        self.guardrail_category = Some(value);
        self
    }
    pub fn targets(mut self, value: Optional<Vec<String>>) -> Self {
        self.targets = value;
        self
    }
    pub fn supported_hooks(mut self, value: Optional<Vec<String>>) -> Self {
        self.supported_hooks = value;
        self
    }
    pub fn description(mut self, value: Vec<TypedMap<JsonValue>>) -> Self {
        self.description = Some(value);
        self
    }
    pub fn parameters(mut self, value: GatewayGuardrailCatalogResponseEvalsItemParameters) -> Self {
        self.parameters = Some(value);
        self
    }
    pub fn source(
        mut self,
        value: Optional<GatewayGuardrailCatalogResponseEvalsItemSource>,
    ) -> Self {
        self.source = value;
        self
    }
    pub fn deny(mut self, value: Optional<bool>) -> Self {
        self.deny = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailCatalogResponseEvalsItem> {
        Ok(GatewayGuardrailCatalogResponseEvalsItem {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            guardrail_category: self
                .guardrail_category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            targets: self.targets,
            supported_hooks: self.supported_hooks,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parameters: self
                .parameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source: self.source,
            deny: self.deny,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailCatalogResponseEvalsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailCatalogResponseEvalsItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailCatalogResponseEvalsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCatalogResponseEvalsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailCatalogResponseEvalsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCatalogResponseEvalsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000694`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailCatalogResponseEvalsItemParameters {
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "properties")]
    pub properties: TypedMap<JsonValue>,
    #[serde(rename = "required", default)]
    pub required: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailCatalogResponseEvalsItemParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "properties", "required"];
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
        map.serialize_entry("properties", &self.properties)?;
        if !self.required.is_unset() {
            map.serialize_entry("required", &self.required)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailCatalogResponseEvalsItemParameters {
    pub fn builder() -> GatewayGuardrailCatalogResponseEvalsItemParametersBuilder {
        GatewayGuardrailCatalogResponseEvalsItemParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000694";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailCatalogResponseEvalsItemParametersBuilder {
    r#type: Option<String>,
    properties: Option<TypedMap<JsonValue>>,
    required: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailCatalogResponseEvalsItemParametersBuilder {
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn properties(mut self, value: TypedMap<JsonValue>) -> Self {
        self.properties = Some(value);
        self
    }
    pub fn required(mut self, value: Optional<Vec<String>>) -> Self {
        self.required = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailCatalogResponseEvalsItemParameters> {
        Ok(GatewayGuardrailCatalogResponseEvalsItemParameters {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            properties: self
                .properties
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            required: self.required,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailCatalogResponseEvalsItemParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailCatalogResponseEvalsItemParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailCatalogResponseEvalsItemParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCatalogResponseEvalsItemParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailCatalogResponseEvalsItemParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCatalogResponseEvalsItemParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000704`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailCatalogResponseEvalsItemSource {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailCatalogResponseEvalsItemSource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "name", "description"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("description", &self.description)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailCatalogResponseEvalsItemSource {
    pub fn builder() -> GatewayGuardrailCatalogResponseEvalsItemSourceBuilder {
        GatewayGuardrailCatalogResponseEvalsItemSourceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000704";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailCatalogResponseEvalsItemSourceBuilder {
    id: Option<String>,
    name: Option<String>,
    description: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailCatalogResponseEvalsItemSourceBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailCatalogResponseEvalsItemSource> {
        Ok(GatewayGuardrailCatalogResponseEvalsItemSource {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailCatalogResponseEvalsItemSource> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailCatalogResponseEvalsItemSource::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailCatalogResponseEvalsItemSourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCatalogResponseEvalsItemSourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailCatalogResponseEvalsItemSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCatalogResponseEvalsItemSource([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000219`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailCheck {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "parameters", default)]
    pub parameters: Optional<GatewayGuardrailCheckParameters>,
    #[serde(rename = "is_enabled", default)]
    pub is_enabled: Optional<bool>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailCheck {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "parameters", "is_enabled", "name"];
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
        map.serialize_entry("id", &self.id)?;
        if !self.parameters.is_unset() {
            map.serialize_entry("parameters", &self.parameters)?;
        }
        if !self.is_enabled.is_unset() {
            map.serialize_entry("is_enabled", &self.is_enabled)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailCheck {
    pub fn builder() -> GatewayGuardrailCheckBuilder {
        GatewayGuardrailCheckBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000219";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailCheckBuilder {
    id: Option<String>,
    parameters: Optional<GatewayGuardrailCheckParameters>,
    is_enabled: Optional<bool>,
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailCheckBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn parameters(mut self, value: Optional<GatewayGuardrailCheckParameters>) -> Self {
        self.parameters = value;
        self
    }
    pub fn is_enabled(mut self, value: Optional<bool>) -> Self {
        self.is_enabled = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailCheck> {
        Ok(GatewayGuardrailCheck {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parameters: self.parameters,
            is_enabled: self.is_enabled,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailCheck> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailCheck::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailCheckBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCheckBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCheck([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000223`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayGuardrailCheckParameters(
    Intersection<GatewayCatalogGuardrailParameters, GatewayJsonObject>,
);
impl GatewayGuardrailCheckParameters {
    pub fn new(
        left: GatewayCatalogGuardrailParameters,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayCatalogGuardrailParameters {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for GatewayGuardrailCheckParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCheckParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006247`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailCreateRequest {
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "target", default)]
    pub target: Optional<GatewayGuardrailCreateRequestTarget>,
    #[serde(rename = "checks", default)]
    pub checks: Optional<Vec<GatewayGuardrailCheck>>,
    #[serde(rename = "actions", default)]
    pub actions: Optional<GatewayGuardrailActions>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "workspace_id",
            "organisation_id",
            "name",
            "target",
            "checks",
            "actions",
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
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        if !self.checks.is_unset() {
            map.serialize_entry("checks", &self.checks)?;
        }
        if !self.actions.is_unset() {
            map.serialize_entry("actions", &self.actions)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailCreateRequest {
    pub fn builder() -> GatewayGuardrailCreateRequestBuilder {
        GatewayGuardrailCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006247";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailCreateRequestBuilder {
    workspace_id: Option<String>,
    organisation_id: Optional<String>,
    name: Option<String>,
    target: Optional<GatewayGuardrailCreateRequestTarget>,
    checks: Optional<Vec<GatewayGuardrailCheck>>,
    actions: Optional<GatewayGuardrailActions>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailCreateRequestBuilder {
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn target(mut self, value: Optional<GatewayGuardrailCreateRequestTarget>) -> Self {
        self.target = value;
        self
    }
    pub fn checks(mut self, value: Optional<Vec<GatewayGuardrailCheck>>) -> Self {
        self.checks = value;
        self
    }
    pub fn actions(mut self, value: Optional<GatewayGuardrailActions>) -> Self {
        self.actions = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailCreateRequest> {
        Ok(GatewayGuardrailCreateRequest {
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self.organisation_id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target: self.target,
            checks: self.checks,
            actions: self.actions,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006252`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayGuardrailCreateRequestTarget {
    Llm,
    McpTools,
    Unknown(String),
}
impl GatewayGuardrailCreateRequestTarget {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Llm => "llm",
            Self::McpTools => "mcp_tools",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayGuardrailCreateRequestTarget {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayGuardrailCreateRequestTarget {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "llm" => Self::Llm,
            "mcp_tools" => Self::McpTools,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayGuardrailCreateRequestTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCreateRequestTarget([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007166`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailCreateResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "version_id")]
    pub version_id: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "version_id", "slug", "object"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("version_id", &self.version_id)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailCreateResponse {
    pub fn builder() -> GatewayGuardrailCreateResponseBuilder {
        GatewayGuardrailCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007166";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailCreateResponseBuilder {
    id: Option<String>,
    version_id: Option<String>,
    slug: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailCreateResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn version_id(mut self, value: String) -> Self {
        self.version_id = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailCreateResponse> {
        Ok(GatewayGuardrailCreateResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version_id: self
                .version_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007146`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailDetail {
    #[serde(rename = "target", default)]
    pub target: Optional<GatewayGuardrailDetailTarget>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "owner_id")]
    pub owner_id: String,
    #[serde(rename = "updated_by")]
    pub updated_by: Nullable<String>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "mcp_server_mappings", default)]
    pub mcp_server_mappings: Optional<Vec<GatewayMcpServerMapping>>,
    #[serde(rename = "checks")]
    pub checks: Vec<GatewayGuardrailDetailChecksItem>,
    #[serde(rename = "actions")]
    pub actions: GatewayGuardrailDetailActions,
    #[serde(rename = "version_id")]
    pub version_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailDetail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "target",
            "id",
            "name",
            "slug",
            "organisation_id",
            "status",
            "owner_id",
            "updated_by",
            "created_at",
            "last_updated_at",
            "workspace_id",
            "object",
            "mcp_server_mappings",
            "checks",
            "actions",
            "version_id",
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
        if !self.target.is_unset() {
            map.serialize_entry("target", &self.target)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        map.serialize_entry("updated_by", &self.updated_by)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("object", &self.object)?;
        if !self.mcp_server_mappings.is_unset() {
            map.serialize_entry("mcp_server_mappings", &self.mcp_server_mappings)?;
        }
        map.serialize_entry("checks", &self.checks)?;
        map.serialize_entry("actions", &self.actions)?;
        map.serialize_entry("version_id", &self.version_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailDetail {
    pub fn builder() -> GatewayGuardrailDetailBuilder {
        GatewayGuardrailDetailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007146";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailDetailBuilder {
    target: Optional<GatewayGuardrailDetailTarget>,
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    organisation_id: Option<String>,
    status: Option<String>,
    owner_id: Option<String>,
    updated_by: Option<Nullable<String>>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    workspace_id: Option<String>,
    object: Option<String>,
    mcp_server_mappings: Optional<Vec<GatewayMcpServerMapping>>,
    checks: Option<Vec<GatewayGuardrailDetailChecksItem>>,
    actions: Option<GatewayGuardrailDetailActions>,
    version_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailDetailBuilder {
    pub fn target(mut self, value: Optional<GatewayGuardrailDetailTarget>) -> Self {
        self.target = value;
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
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn updated_by(mut self, value: Nullable<String>) -> Self {
        self.updated_by = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn last_updated_at(mut self, value: String) -> Self {
        self.last_updated_at = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn mcp_server_mappings(mut self, value: Optional<Vec<GatewayMcpServerMapping>>) -> Self {
        self.mcp_server_mappings = value;
        self
    }
    pub fn checks(mut self, value: Vec<GatewayGuardrailDetailChecksItem>) -> Self {
        self.checks = Some(value);
        self
    }
    pub fn actions(mut self, value: GatewayGuardrailDetailActions) -> Self {
        self.actions = Some(value);
        self
    }
    pub fn version_id(mut self, value: String) -> Self {
        self.version_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailDetail> {
        Ok(GatewayGuardrailDetail {
            target: self.target,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_by: self
                .updated_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            mcp_server_mappings: self.mcp_server_mappings,
            checks: self
                .checks
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            actions: self
                .actions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version_id: self
                .version_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailDetail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailDetail::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailDetailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007156`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailDetailActions {
    #[serde(rename = "deny")]
    pub deny: bool,
    #[serde(rename = "async")]
    pub r#async: bool,
    #[serde(rename = "sequential")]
    pub sequential: bool,
    #[serde(rename = "on_success", default)]
    pub on_success: Patch<GatewayGuardrailDetailActionsOnSuccess>,
    #[serde(rename = "on_fail", default)]
    pub on_fail: Patch<GatewayGuardrailDetailActionsOnSuccess>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailDetailActions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["deny", "async", "sequential", "on_success", "on_fail"];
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
        map.serialize_entry("deny", &self.deny)?;
        map.serialize_entry("async", &self.r#async)?;
        map.serialize_entry("sequential", &self.sequential)?;
        if !self.on_success.is_unset() {
            map.serialize_entry("on_success", &self.on_success)?;
        }
        if !self.on_fail.is_unset() {
            map.serialize_entry("on_fail", &self.on_fail)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailDetailActions {
    pub fn builder() -> GatewayGuardrailDetailActionsBuilder {
        GatewayGuardrailDetailActionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007156";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailDetailActionsBuilder {
    deny: Option<bool>,
    r#async: Option<bool>,
    sequential: Option<bool>,
    on_success: Patch<GatewayGuardrailDetailActionsOnSuccess>,
    on_fail: Patch<GatewayGuardrailDetailActionsOnSuccess>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailDetailActionsBuilder {
    pub fn deny(mut self, value: bool) -> Self {
        self.deny = Some(value);
        self
    }
    pub fn r#async(mut self, value: bool) -> Self {
        self.r#async = Some(value);
        self
    }
    pub fn sequential(mut self, value: bool) -> Self {
        self.sequential = Some(value);
        self
    }
    pub fn on_success(mut self, value: Patch<GatewayGuardrailDetailActionsOnSuccess>) -> Self {
        self.on_success = value;
        self
    }
    pub fn on_fail(mut self, value: Patch<GatewayGuardrailDetailActionsOnSuccess>) -> Self {
        self.on_fail = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailDetailActions> {
        Ok(GatewayGuardrailDetailActions {
            deny: self
                .deny
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#async: self
                .r#async
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sequential: self
                .sequential
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            on_success: self.on_success,
            on_fail: self.on_fail,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailDetailActions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailDetailActions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailDetailActionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailActionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailDetailActions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailActions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007139`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailDetailActionsOnSuccess {
    #[serde(rename = "feedback")]
    pub feedback: GatewayGuardrailDetailActionsOnSuccessFeedback,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailDetailActionsOnSuccess {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["feedback"];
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
        map.serialize_entry("feedback", &self.feedback)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailDetailActionsOnSuccess {
    pub fn builder() -> GatewayGuardrailDetailActionsOnSuccessBuilder {
        GatewayGuardrailDetailActionsOnSuccessBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007139";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailDetailActionsOnSuccessBuilder {
    feedback: Option<GatewayGuardrailDetailActionsOnSuccessFeedback>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailDetailActionsOnSuccessBuilder {
    pub fn feedback(mut self, value: GatewayGuardrailDetailActionsOnSuccessFeedback) -> Self {
        self.feedback = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailDetailActionsOnSuccess> {
        Ok(GatewayGuardrailDetailActionsOnSuccess {
            feedback: self
                .feedback
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailDetailActionsOnSuccess> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailDetailActionsOnSuccess::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailDetailActionsOnSuccessBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailActionsOnSuccessBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailDetailActionsOnSuccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailActionsOnSuccess([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007141`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailDetailActionsOnSuccessFeedback {
    #[serde(rename = "value")]
    pub value: FiniteNumber,
    #[serde(rename = "weight")]
    pub weight: FiniteNumber,
    #[serde(rename = "metadata")]
    pub metadata: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailDetailActionsOnSuccessFeedback {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["value", "weight", "metadata"];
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
        map.serialize_entry("value", &self.value)?;
        map.serialize_entry("weight", &self.weight)?;
        map.serialize_entry("metadata", &self.metadata)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailDetailActionsOnSuccessFeedback {
    pub fn builder() -> GatewayGuardrailDetailActionsOnSuccessFeedbackBuilder {
        GatewayGuardrailDetailActionsOnSuccessFeedbackBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007141";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailDetailActionsOnSuccessFeedbackBuilder {
    value: Option<FiniteNumber>,
    weight: Option<FiniteNumber>,
    metadata: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailDetailActionsOnSuccessFeedbackBuilder {
    pub fn value(mut self, value: FiniteNumber) -> Self {
        self.value = Some(value);
        self
    }
    pub fn weight(mut self, value: FiniteNumber) -> Self {
        self.weight = Some(value);
        self
    }
    pub fn metadata(mut self, value: String) -> Self {
        self.metadata = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailDetailActionsOnSuccessFeedback> {
        Ok(GatewayGuardrailDetailActionsOnSuccessFeedback {
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            weight: self
                .weight
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self
                .metadata
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailDetailActionsOnSuccessFeedback> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailDetailActionsOnSuccessFeedback::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailDetailActionsOnSuccessFeedbackBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailActionsOnSuccessFeedbackBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailDetailActionsOnSuccessFeedback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailActionsOnSuccessFeedback([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007150`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailDetailChecksItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "parameters")]
    pub parameters: GatewayCatalogGuardrailParameters,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "is_enabled")]
    pub is_enabled: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailDetailChecksItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "parameters", "name", "is_enabled"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("parameters", &self.parameters)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        map.serialize_entry("is_enabled", &self.is_enabled)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailDetailChecksItem {
    pub fn builder() -> GatewayGuardrailDetailChecksItemBuilder {
        GatewayGuardrailDetailChecksItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007150";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailDetailChecksItemBuilder {
    id: Option<String>,
    parameters: Option<GatewayCatalogGuardrailParameters>,
    name: Optional<String>,
    is_enabled: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailDetailChecksItemBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn parameters(mut self, value: GatewayCatalogGuardrailParameters) -> Self {
        self.parameters = Some(value);
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn is_enabled(mut self, value: bool) -> Self {
        self.is_enabled = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailDetailChecksItem> {
        Ok(GatewayGuardrailDetailChecksItem {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parameters: self
                .parameters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            is_enabled: self
                .is_enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailDetailChecksItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailDetailChecksItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailDetailChecksItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailChecksItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailDetailChecksItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailChecksItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007117`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayGuardrailDetailTarget {
    Llm,
    McpTools,
    Unknown(String),
}
impl GatewayGuardrailDetailTarget {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Llm => "llm",
            Self::McpTools => "mcp_tools",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayGuardrailDetailTarget {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayGuardrailDetailTarget {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "llm" => Self::Llm,
            "mcp_tools" => Self::McpTools,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayGuardrailDetailTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailDetailTarget([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006256`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayGuardrailUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "checks", default)]
    pub checks: Optional<Vec<GatewayGuardrailCheck>>,
    #[serde(rename = "actions", default)]
    pub actions: Optional<GatewayGuardrailActions>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayGuardrailUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "checks", "actions"];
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
        if !self.checks.is_unset() {
            map.serialize_entry("checks", &self.checks)?;
        }
        if !self.actions.is_unset() {
            map.serialize_entry("actions", &self.actions)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayGuardrailUpdateRequest {
    pub fn builder() -> GatewayGuardrailUpdateRequestBuilder {
        GatewayGuardrailUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006256";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayGuardrailUpdateRequestBuilder {
    name: Optional<String>,
    checks: Optional<Vec<GatewayGuardrailCheck>>,
    actions: Optional<GatewayGuardrailActions>,
    extensions: Extensions<JsonValue>,
}
impl GatewayGuardrailUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn checks(mut self, value: Optional<Vec<GatewayGuardrailCheck>>) -> Self {
        self.checks = value;
        self
    }
    pub fn actions(mut self, value: Optional<GatewayGuardrailActions>) -> Self {
        self.actions = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayGuardrailUpdateRequest> {
        Ok(GatewayGuardrailUpdateRequest {
            name: self.name,
            checks: self.checks,
            actions: self.actions,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayGuardrailUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayGuardrailUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayGuardrailUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayGuardrailUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayGuardrailUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006620`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayHuggingFaceConfiguration {
    #[serde(rename = "huggingface_base_url", default)]
    pub huggingface_base_url: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayHuggingFaceConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["huggingface_base_url"];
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
        if !self.huggingface_base_url.is_unset() {
            map.serialize_entry("huggingface_base_url", &self.huggingface_base_url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayHuggingFaceConfiguration {
    pub fn builder() -> GatewayHuggingFaceConfigurationBuilder {
        GatewayHuggingFaceConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006620";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayHuggingFaceConfigurationBuilder {
    huggingface_base_url: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayHuggingFaceConfigurationBuilder {
    pub fn huggingface_base_url(mut self, value: Optional<String>) -> Self {
        self.huggingface_base_url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayHuggingFaceConfiguration> {
        Ok(GatewayHuggingFaceConfiguration {
            huggingface_base_url: self.huggingface_base_url,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayHuggingFaceConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayHuggingFaceConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayHuggingFaceConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayHuggingFaceConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayHuggingFaceConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayHuggingFaceConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005941`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceAnalyticsMetrics {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(rename = "organisation_name", default)]
    pub organisation_name: Optional<String>,
    #[serde(rename = "prompt_id", default)]
    pub prompt_id: Optional<String>,
    #[serde(rename = "prompt_version_id", default)]
    pub prompt_version_id: Optional<String>,
    #[serde(rename = "config_id", default)]
    pub config_id: Optional<String>,
    #[serde(rename = "created_at", default)]
    pub created_at: Optional<String>,
    #[serde(rename = "is_success", default)]
    pub is_success: Optional<bool>,
    #[serde(rename = "ai_org", default)]
    pub ai_org: Optional<String>,
    #[serde(rename = "ai_model", default)]
    pub ai_model: Optional<String>,
    #[serde(rename = "req_units", default)]
    pub req_units: Optional<FiniteNumber>,
    #[serde(rename = "res_units", default)]
    pub res_units: Optional<FiniteNumber>,
    #[serde(rename = "total_units", default)]
    pub total_units: Optional<FiniteNumber>,
    #[serde(rename = "cost", default)]
    pub cost: Optional<FiniteNumber>,
    #[serde(rename = "cost_currency", default)]
    pub cost_currency: Optional<String>,
    #[serde(rename = "request_url", default)]
    pub request_url: Optional<String>,
    #[serde(rename = "request_method", default)]
    pub request_method: Optional<String>,
    #[serde(rename = "response_status_code", default)]
    pub response_status_code: Optional<FiniteNumber>,
    #[serde(rename = "response_time", default)]
    pub response_time: Optional<FiniteNumber>,
    #[serde(rename = "is_proxy_call", default)]
    pub is_proxy_call: Optional<bool>,
    #[serde(rename = "cache_status", default)]
    pub cache_status: Patch<String>,
    #[serde(rename = "cache_type", default)]
    pub cache_type: Patch<String>,
    #[serde(rename = "stream_mode", default)]
    pub stream_mode: Patch<FiniteNumber>,
    #[serde(rename = "retry_success_count", default)]
    pub retry_success_count: Optional<FiniteNumber>,
    #[serde(rename = "trace_id", default)]
    pub trace_id: Optional<String>,
    #[serde(rename = "span_id", default)]
    pub span_id: Optional<String>,
    #[serde(rename = "span_name", default)]
    pub span_name: Optional<String>,
    #[serde(rename = "parent_span_id", default)]
    pub parent_span_id: Optional<String>,
    #[serde(rename = "mode", default)]
    pub mode: Optional<String>,
    #[serde(rename = "virtual_key", default)]
    pub virtual_key: Optional<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<String>,
    #[serde(rename = "runtime", default)]
    pub runtime: Optional<String>,
    #[serde(rename = "runtime_version", default)]
    pub runtime_version: Optional<String>,
    #[serde(rename = "sdk_version", default)]
    pub sdk_version: Optional<String>,
    #[serde(rename = "config", default)]
    pub config: Optional<String>,
    #[serde(rename = "internal_trace_id", default)]
    pub internal_trace_id: Optional<String>,
    #[serde(rename = "last_used_option_index", default)]
    pub last_used_option_index: Optional<FiniteNumber>,
    #[serde(rename = "config_version_id", default)]
    pub config_version_id: Optional<String>,
    #[serde(rename = "prompt_slug", default)]
    pub prompt_slug: Optional<String>,
    #[serde(rename = "workspace_slug", default)]
    pub workspace_slug: Patch<String>,
    #[serde(rename = "log_store_file_path_format", default)]
    pub log_store_file_path_format: Optional<String>,
    #[serde(rename = "metadata.key", default)]
    pub metadata_key: Optional<Vec<Nullable<String>>>,
    #[serde(rename = "metadata.value", default)]
    pub metadata_value: Optional<Vec<Nullable<String>>>,
    #[serde(rename = "api_key_id", default)]
    pub api_key_id: Optional<String>,
    #[serde(rename = "request_parsing_time", default)]
    pub request_parsing_time: Optional<FiniteNumber>,
    #[serde(rename = "pre_processing_time", default)]
    pub pre_processing_time: Optional<FiniteNumber>,
    #[serde(rename = "cache_processing_time", default)]
    pub cache_processing_time: Optional<FiniteNumber>,
    #[serde(rename = "response_parsing_time", default)]
    pub response_parsing_time: Optional<FiniteNumber>,
    #[serde(rename = "gateway_processing_time", default)]
    pub gateway_processing_time: Optional<FiniteNumber>,
    #[serde(rename = "upstream_response_time", default)]
    pub upstream_response_time: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceAnalyticsMetrics {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "organisation_id",
            "organisation_name",
            "prompt_id",
            "prompt_version_id",
            "config_id",
            "created_at",
            "is_success",
            "ai_org",
            "ai_model",
            "req_units",
            "res_units",
            "total_units",
            "cost",
            "cost_currency",
            "request_url",
            "request_method",
            "response_status_code",
            "response_time",
            "is_proxy_call",
            "cache_status",
            "cache_type",
            "stream_mode",
            "retry_success_count",
            "trace_id",
            "span_id",
            "span_name",
            "parent_span_id",
            "mode",
            "virtual_key",
            "source",
            "runtime",
            "runtime_version",
            "sdk_version",
            "config",
            "internal_trace_id",
            "last_used_option_index",
            "config_version_id",
            "prompt_slug",
            "workspace_slug",
            "log_store_file_path_format",
            "metadata.key",
            "metadata.value",
            "api_key_id",
            "request_parsing_time",
            "pre_processing_time",
            "cache_processing_time",
            "response_parsing_time",
            "gateway_processing_time",
            "upstream_response_time",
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
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        if !self.organisation_name.is_unset() {
            map.serialize_entry("organisation_name", &self.organisation_name)?;
        }
        if !self.prompt_id.is_unset() {
            map.serialize_entry("prompt_id", &self.prompt_id)?;
        }
        if !self.prompt_version_id.is_unset() {
            map.serialize_entry("prompt_version_id", &self.prompt_version_id)?;
        }
        if !self.config_id.is_unset() {
            map.serialize_entry("config_id", &self.config_id)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.is_success.is_unset() {
            map.serialize_entry("is_success", &self.is_success)?;
        }
        if !self.ai_org.is_unset() {
            map.serialize_entry("ai_org", &self.ai_org)?;
        }
        if !self.ai_model.is_unset() {
            map.serialize_entry("ai_model", &self.ai_model)?;
        }
        if !self.req_units.is_unset() {
            map.serialize_entry("req_units", &self.req_units)?;
        }
        if !self.res_units.is_unset() {
            map.serialize_entry("res_units", &self.res_units)?;
        }
        if !self.total_units.is_unset() {
            map.serialize_entry("total_units", &self.total_units)?;
        }
        if !self.cost.is_unset() {
            map.serialize_entry("cost", &self.cost)?;
        }
        if !self.cost_currency.is_unset() {
            map.serialize_entry("cost_currency", &self.cost_currency)?;
        }
        if !self.request_url.is_unset() {
            map.serialize_entry("request_url", &self.request_url)?;
        }
        if !self.request_method.is_unset() {
            map.serialize_entry("request_method", &self.request_method)?;
        }
        if !self.response_status_code.is_unset() {
            map.serialize_entry("response_status_code", &self.response_status_code)?;
        }
        if !self.response_time.is_unset() {
            map.serialize_entry("response_time", &self.response_time)?;
        }
        if !self.is_proxy_call.is_unset() {
            map.serialize_entry("is_proxy_call", &self.is_proxy_call)?;
        }
        if !self.cache_status.is_unset() {
            map.serialize_entry("cache_status", &self.cache_status)?;
        }
        if !self.cache_type.is_unset() {
            map.serialize_entry("cache_type", &self.cache_type)?;
        }
        if !self.stream_mode.is_unset() {
            map.serialize_entry("stream_mode", &self.stream_mode)?;
        }
        if !self.retry_success_count.is_unset() {
            map.serialize_entry("retry_success_count", &self.retry_success_count)?;
        }
        if !self.trace_id.is_unset() {
            map.serialize_entry("trace_id", &self.trace_id)?;
        }
        if !self.span_id.is_unset() {
            map.serialize_entry("span_id", &self.span_id)?;
        }
        if !self.span_name.is_unset() {
            map.serialize_entry("span_name", &self.span_name)?;
        }
        if !self.parent_span_id.is_unset() {
            map.serialize_entry("parent_span_id", &self.parent_span_id)?;
        }
        if !self.mode.is_unset() {
            map.serialize_entry("mode", &self.mode)?;
        }
        if !self.virtual_key.is_unset() {
            map.serialize_entry("virtual_key", &self.virtual_key)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.runtime.is_unset() {
            map.serialize_entry("runtime", &self.runtime)?;
        }
        if !self.runtime_version.is_unset() {
            map.serialize_entry("runtime_version", &self.runtime_version)?;
        }
        if !self.sdk_version.is_unset() {
            map.serialize_entry("sdk_version", &self.sdk_version)?;
        }
        if !self.config.is_unset() {
            map.serialize_entry("config", &self.config)?;
        }
        if !self.internal_trace_id.is_unset() {
            map.serialize_entry("internal_trace_id", &self.internal_trace_id)?;
        }
        if !self.last_used_option_index.is_unset() {
            map.serialize_entry("last_used_option_index", &self.last_used_option_index)?;
        }
        if !self.config_version_id.is_unset() {
            map.serialize_entry("config_version_id", &self.config_version_id)?;
        }
        if !self.prompt_slug.is_unset() {
            map.serialize_entry("prompt_slug", &self.prompt_slug)?;
        }
        if !self.workspace_slug.is_unset() {
            map.serialize_entry("workspace_slug", &self.workspace_slug)?;
        }
        if !self.log_store_file_path_format.is_unset() {
            map.serialize_entry(
                "log_store_file_path_format",
                &self.log_store_file_path_format,
            )?;
        }
        if !self.metadata_key.is_unset() {
            map.serialize_entry("metadata.key", &self.metadata_key)?;
        }
        if !self.metadata_value.is_unset() {
            map.serialize_entry("metadata.value", &self.metadata_value)?;
        }
        if !self.api_key_id.is_unset() {
            map.serialize_entry("api_key_id", &self.api_key_id)?;
        }
        if !self.request_parsing_time.is_unset() {
            map.serialize_entry("request_parsing_time", &self.request_parsing_time)?;
        }
        if !self.pre_processing_time.is_unset() {
            map.serialize_entry("pre_processing_time", &self.pre_processing_time)?;
        }
        if !self.cache_processing_time.is_unset() {
            map.serialize_entry("cache_processing_time", &self.cache_processing_time)?;
        }
        if !self.response_parsing_time.is_unset() {
            map.serialize_entry("response_parsing_time", &self.response_parsing_time)?;
        }
        if !self.gateway_processing_time.is_unset() {
            map.serialize_entry("gateway_processing_time", &self.gateway_processing_time)?;
        }
        if !self.upstream_response_time.is_unset() {
            map.serialize_entry("upstream_response_time", &self.upstream_response_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceAnalyticsMetrics {
    pub fn builder() -> GatewayInferenceAnalyticsMetricsBuilder {
        GatewayInferenceAnalyticsMetricsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005941";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceAnalyticsMetricsBuilder {
    id: Optional<String>,
    organisation_id: Optional<String>,
    organisation_name: Optional<String>,
    prompt_id: Optional<String>,
    prompt_version_id: Optional<String>,
    config_id: Optional<String>,
    created_at: Optional<String>,
    is_success: Optional<bool>,
    ai_org: Optional<String>,
    ai_model: Optional<String>,
    req_units: Optional<FiniteNumber>,
    res_units: Optional<FiniteNumber>,
    total_units: Optional<FiniteNumber>,
    cost: Optional<FiniteNumber>,
    cost_currency: Optional<String>,
    request_url: Optional<String>,
    request_method: Optional<String>,
    response_status_code: Optional<FiniteNumber>,
    response_time: Optional<FiniteNumber>,
    is_proxy_call: Optional<bool>,
    cache_status: Patch<String>,
    cache_type: Patch<String>,
    stream_mode: Patch<FiniteNumber>,
    retry_success_count: Optional<FiniteNumber>,
    trace_id: Optional<String>,
    span_id: Optional<String>,
    span_name: Optional<String>,
    parent_span_id: Optional<String>,
    mode: Optional<String>,
    virtual_key: Optional<String>,
    source: Optional<String>,
    runtime: Optional<String>,
    runtime_version: Optional<String>,
    sdk_version: Optional<String>,
    config: Optional<String>,
    internal_trace_id: Optional<String>,
    last_used_option_index: Optional<FiniteNumber>,
    config_version_id: Optional<String>,
    prompt_slug: Optional<String>,
    workspace_slug: Patch<String>,
    log_store_file_path_format: Optional<String>,
    metadata_key: Optional<Vec<Nullable<String>>>,
    metadata_value: Optional<Vec<Nullable<String>>>,
    api_key_id: Optional<String>,
    request_parsing_time: Optional<FiniteNumber>,
    pre_processing_time: Optional<FiniteNumber>,
    cache_processing_time: Optional<FiniteNumber>,
    response_parsing_time: Optional<FiniteNumber>,
    gateway_processing_time: Optional<FiniteNumber>,
    upstream_response_time: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceAnalyticsMetricsBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn organisation_name(mut self, value: Optional<String>) -> Self {
        self.organisation_name = value;
        self
    }
    pub fn prompt_id(mut self, value: Optional<String>) -> Self {
        self.prompt_id = value;
        self
    }
    pub fn prompt_version_id(mut self, value: Optional<String>) -> Self {
        self.prompt_version_id = value;
        self
    }
    pub fn config_id(mut self, value: Optional<String>) -> Self {
        self.config_id = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn is_success(mut self, value: Optional<bool>) -> Self {
        self.is_success = value;
        self
    }
    pub fn ai_org(mut self, value: Optional<String>) -> Self {
        self.ai_org = value;
        self
    }
    pub fn ai_model(mut self, value: Optional<String>) -> Self {
        self.ai_model = value;
        self
    }
    pub fn req_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.req_units = value;
        self
    }
    pub fn res_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.res_units = value;
        self
    }
    pub fn total_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_units = value;
        self
    }
    pub fn cost(mut self, value: Optional<FiniteNumber>) -> Self {
        self.cost = value;
        self
    }
    pub fn cost_currency(mut self, value: Optional<String>) -> Self {
        self.cost_currency = value;
        self
    }
    pub fn request_url(mut self, value: Optional<String>) -> Self {
        self.request_url = value;
        self
    }
    pub fn request_method(mut self, value: Optional<String>) -> Self {
        self.request_method = value;
        self
    }
    pub fn response_status_code(mut self, value: Optional<FiniteNumber>) -> Self {
        self.response_status_code = value;
        self
    }
    pub fn response_time(mut self, value: Optional<FiniteNumber>) -> Self {
        self.response_time = value;
        self
    }
    pub fn is_proxy_call(mut self, value: Optional<bool>) -> Self {
        self.is_proxy_call = value;
        self
    }
    pub fn cache_status(mut self, value: Patch<String>) -> Self {
        self.cache_status = value;
        self
    }
    pub fn cache_type(mut self, value: Patch<String>) -> Self {
        self.cache_type = value;
        self
    }
    pub fn stream_mode(mut self, value: Patch<FiniteNumber>) -> Self {
        self.stream_mode = value;
        self
    }
    pub fn retry_success_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.retry_success_count = value;
        self
    }
    pub fn trace_id(mut self, value: Optional<String>) -> Self {
        self.trace_id = value;
        self
    }
    pub fn span_id(mut self, value: Optional<String>) -> Self {
        self.span_id = value;
        self
    }
    pub fn span_name(mut self, value: Optional<String>) -> Self {
        self.span_name = value;
        self
    }
    pub fn parent_span_id(mut self, value: Optional<String>) -> Self {
        self.parent_span_id = value;
        self
    }
    pub fn mode(mut self, value: Optional<String>) -> Self {
        self.mode = value;
        self
    }
    pub fn virtual_key(mut self, value: Optional<String>) -> Self {
        self.virtual_key = value;
        self
    }
    pub fn source(mut self, value: Optional<String>) -> Self {
        self.source = value;
        self
    }
    pub fn runtime(mut self, value: Optional<String>) -> Self {
        self.runtime = value;
        self
    }
    pub fn runtime_version(mut self, value: Optional<String>) -> Self {
        self.runtime_version = value;
        self
    }
    pub fn sdk_version(mut self, value: Optional<String>) -> Self {
        self.sdk_version = value;
        self
    }
    pub fn config(mut self, value: Optional<String>) -> Self {
        self.config = value;
        self
    }
    pub fn internal_trace_id(mut self, value: Optional<String>) -> Self {
        self.internal_trace_id = value;
        self
    }
    pub fn last_used_option_index(mut self, value: Optional<FiniteNumber>) -> Self {
        self.last_used_option_index = value;
        self
    }
    pub fn config_version_id(mut self, value: Optional<String>) -> Self {
        self.config_version_id = value;
        self
    }
    pub fn prompt_slug(mut self, value: Optional<String>) -> Self {
        self.prompt_slug = value;
        self
    }
    pub fn workspace_slug(mut self, value: Patch<String>) -> Self {
        self.workspace_slug = value;
        self
    }
    pub fn log_store_file_path_format(mut self, value: Optional<String>) -> Self {
        self.log_store_file_path_format = value;
        self
    }
    pub fn metadata_key(mut self, value: Optional<Vec<Nullable<String>>>) -> Self {
        self.metadata_key = value;
        self
    }
    pub fn metadata_value(mut self, value: Optional<Vec<Nullable<String>>>) -> Self {
        self.metadata_value = value;
        self
    }
    pub fn api_key_id(mut self, value: Optional<String>) -> Self {
        self.api_key_id = value;
        self
    }
    pub fn request_parsing_time(mut self, value: Optional<FiniteNumber>) -> Self {
        self.request_parsing_time = value;
        self
    }
    pub fn pre_processing_time(mut self, value: Optional<FiniteNumber>) -> Self {
        self.pre_processing_time = value;
        self
    }
    pub fn cache_processing_time(mut self, value: Optional<FiniteNumber>) -> Self {
        self.cache_processing_time = value;
        self
    }
    pub fn response_parsing_time(mut self, value: Optional<FiniteNumber>) -> Self {
        self.response_parsing_time = value;
        self
    }
    pub fn gateway_processing_time(mut self, value: Optional<FiniteNumber>) -> Self {
        self.gateway_processing_time = value;
        self
    }
    pub fn upstream_response_time(mut self, value: Optional<FiniteNumber>) -> Self {
        self.upstream_response_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceAnalyticsMetrics> {
        Ok(GatewayInferenceAnalyticsMetrics {
            id: self.id,
            organisation_id: self.organisation_id,
            organisation_name: self.organisation_name,
            prompt_id: self.prompt_id,
            prompt_version_id: self.prompt_version_id,
            config_id: self.config_id,
            created_at: self.created_at,
            is_success: self.is_success,
            ai_org: self.ai_org,
            ai_model: self.ai_model,
            req_units: self.req_units,
            res_units: self.res_units,
            total_units: self.total_units,
            cost: self.cost,
            cost_currency: self.cost_currency,
            request_url: self.request_url,
            request_method: self.request_method,
            response_status_code: self.response_status_code,
            response_time: self.response_time,
            is_proxy_call: self.is_proxy_call,
            cache_status: self.cache_status,
            cache_type: self.cache_type,
            stream_mode: self.stream_mode,
            retry_success_count: self.retry_success_count,
            trace_id: self.trace_id,
            span_id: self.span_id,
            span_name: self.span_name,
            parent_span_id: self.parent_span_id,
            mode: self.mode,
            virtual_key: self.virtual_key,
            source: self.source,
            runtime: self.runtime,
            runtime_version: self.runtime_version,
            sdk_version: self.sdk_version,
            config: self.config,
            internal_trace_id: self.internal_trace_id,
            last_used_option_index: self.last_used_option_index,
            config_version_id: self.config_version_id,
            prompt_slug: self.prompt_slug,
            workspace_slug: self.workspace_slug,
            log_store_file_path_format: self.log_store_file_path_format,
            metadata_key: self.metadata_key,
            metadata_value: self.metadata_value,
            api_key_id: self.api_key_id,
            request_parsing_time: self.request_parsing_time,
            pre_processing_time: self.pre_processing_time,
            cache_processing_time: self.cache_processing_time,
            response_parsing_time: self.response_parsing_time,
            gateway_processing_time: self.gateway_processing_time,
            upstream_response_time: self.upstream_response_time,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceAnalyticsMetrics> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceAnalyticsMetrics::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceAnalyticsMetricsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceAnalyticsMetricsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceAnalyticsMetrics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceAnalyticsMetrics([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004122`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceAnnotation {
    Variant1(GatewayInferenceFileCitation),
    Variant2(GatewayInferenceUrlCitation),
    Variant3(GatewayInferenceFilePath),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceAnnotation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceAnnotation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005718`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceBatch {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceBatchObject,
    #[serde(rename = "endpoint")]
    pub endpoint: String,
    #[serde(rename = "errors", default)]
    pub errors: Patch<GatewayInferenceBatchErrors>,
    #[serde(rename = "input_file_id")]
    pub input_file_id: String,
    #[serde(rename = "completion_window")]
    pub completion_window: String,
    #[serde(rename = "status")]
    pub status: GatewayInferenceBatchStatus,
    #[serde(rename = "output_file_id", default)]
    pub output_file_id: Patch<String>,
    #[serde(rename = "error_file_id", default)]
    pub error_file_id: Patch<String>,
    #[serde(rename = "created_at")]
    pub created_at: FiniteNumber,
    #[serde(rename = "in_progress_at", default)]
    pub in_progress_at: Patch<FiniteNumber>,
    #[serde(rename = "expires_at", default)]
    pub expires_at: Optional<FiniteNumber>,
    #[serde(rename = "finalizing_at", default)]
    pub finalizing_at: Patch<FiniteNumber>,
    #[serde(rename = "completed_at", default)]
    pub completed_at: Patch<FiniteNumber>,
    #[serde(rename = "failed_at", default)]
    pub failed_at: Patch<FiniteNumber>,
    #[serde(rename = "expired_at", default)]
    pub expired_at: Patch<FiniteNumber>,
    #[serde(rename = "cancelling_at", default)]
    pub cancelling_at: Patch<FiniteNumber>,
    #[serde(rename = "cancelled_at", default)]
    pub cancelled_at: Patch<FiniteNumber>,
    #[serde(rename = "request_counts", default)]
    pub request_counts: Optional<GatewayInferenceBatchRequestCounts>,
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<GatewayInferenceBatchMetadata>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceBatch {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "object",
            "endpoint",
            "errors",
            "input_file_id",
            "completion_window",
            "status",
            "output_file_id",
            "error_file_id",
            "created_at",
            "in_progress_at",
            "expires_at",
            "finalizing_at",
            "completed_at",
            "failed_at",
            "expired_at",
            "cancelling_at",
            "cancelled_at",
            "request_counts",
            "metadata",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("endpoint", &self.endpoint)?;
        if !self.errors.is_unset() {
            map.serialize_entry("errors", &self.errors)?;
        }
        map.serialize_entry("input_file_id", &self.input_file_id)?;
        map.serialize_entry("completion_window", &self.completion_window)?;
        map.serialize_entry("status", &self.status)?;
        if !self.output_file_id.is_unset() {
            map.serialize_entry("output_file_id", &self.output_file_id)?;
        }
        if !self.error_file_id.is_unset() {
            map.serialize_entry("error_file_id", &self.error_file_id)?;
        }
        map.serialize_entry("created_at", &self.created_at)?;
        if !self.in_progress_at.is_unset() {
            map.serialize_entry("in_progress_at", &self.in_progress_at)?;
        }
        if !self.expires_at.is_unset() {
            map.serialize_entry("expires_at", &self.expires_at)?;
        }
        if !self.finalizing_at.is_unset() {
            map.serialize_entry("finalizing_at", &self.finalizing_at)?;
        }
        if !self.completed_at.is_unset() {
            map.serialize_entry("completed_at", &self.completed_at)?;
        }
        if !self.failed_at.is_unset() {
            map.serialize_entry("failed_at", &self.failed_at)?;
        }
        if !self.expired_at.is_unset() {
            map.serialize_entry("expired_at", &self.expired_at)?;
        }
        if !self.cancelling_at.is_unset() {
            map.serialize_entry("cancelling_at", &self.cancelling_at)?;
        }
        if !self.cancelled_at.is_unset() {
            map.serialize_entry("cancelled_at", &self.cancelled_at)?;
        }
        if !self.request_counts.is_unset() {
            map.serialize_entry("request_counts", &self.request_counts)?;
        }
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceBatch {
    pub fn builder() -> GatewayInferenceBatchBuilder {
        GatewayInferenceBatchBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005718";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceBatchBuilder {
    id: Option<String>,
    object: Option<GatewayInferenceBatchObject>,
    endpoint: Option<String>,
    errors: Patch<GatewayInferenceBatchErrors>,
    input_file_id: Option<String>,
    completion_window: Option<String>,
    status: Option<GatewayInferenceBatchStatus>,
    output_file_id: Patch<String>,
    error_file_id: Patch<String>,
    created_at: Option<FiniteNumber>,
    in_progress_at: Patch<FiniteNumber>,
    expires_at: Optional<FiniteNumber>,
    finalizing_at: Patch<FiniteNumber>,
    completed_at: Patch<FiniteNumber>,
    failed_at: Patch<FiniteNumber>,
    expired_at: Patch<FiniteNumber>,
    cancelling_at: Patch<FiniteNumber>,
    cancelled_at: Patch<FiniteNumber>,
    request_counts: Optional<GatewayInferenceBatchRequestCounts>,
    metadata: Patch<GatewayInferenceBatchMetadata>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceBatchBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceBatchObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn endpoint(mut self, value: String) -> Self {
        self.endpoint = Some(value);
        self
    }
    pub fn errors(mut self, value: Patch<GatewayInferenceBatchErrors>) -> Self {
        self.errors = value;
        self
    }
    pub fn input_file_id(mut self, value: String) -> Self {
        self.input_file_id = Some(value);
        self
    }
    pub fn completion_window(mut self, value: String) -> Self {
        self.completion_window = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceBatchStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn output_file_id(mut self, value: Patch<String>) -> Self {
        self.output_file_id = value;
        self
    }
    pub fn error_file_id(mut self, value: Patch<String>) -> Self {
        self.error_file_id = value;
        self
    }
    pub fn created_at(mut self, value: FiniteNumber) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn in_progress_at(mut self, value: Patch<FiniteNumber>) -> Self {
        self.in_progress_at = value;
        self
    }
    pub fn expires_at(mut self, value: Optional<FiniteNumber>) -> Self {
        self.expires_at = value;
        self
    }
    pub fn finalizing_at(mut self, value: Patch<FiniteNumber>) -> Self {
        self.finalizing_at = value;
        self
    }
    pub fn completed_at(mut self, value: Patch<FiniteNumber>) -> Self {
        self.completed_at = value;
        self
    }
    pub fn failed_at(mut self, value: Patch<FiniteNumber>) -> Self {
        self.failed_at = value;
        self
    }
    pub fn expired_at(mut self, value: Patch<FiniteNumber>) -> Self {
        self.expired_at = value;
        self
    }
    pub fn cancelling_at(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cancelling_at = value;
        self
    }
    pub fn cancelled_at(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cancelled_at = value;
        self
    }
    pub fn request_counts(mut self, value: Optional<GatewayInferenceBatchRequestCounts>) -> Self {
        self.request_counts = value;
        self
    }
    pub fn metadata(mut self, value: Patch<GatewayInferenceBatchMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceBatch> {
        Ok(GatewayInferenceBatch {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            endpoint: self
                .endpoint
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            errors: self.errors,
            input_file_id: self
                .input_file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completion_window: self
                .completion_window
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_file_id: self.output_file_id,
            error_file_id: self.error_file_id,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            in_progress_at: self.in_progress_at,
            expires_at: self.expires_at,
            finalizing_at: self.finalizing_at,
            completed_at: self.completed_at,
            failed_at: self.failed_at,
            expired_at: self.expired_at,
            cancelling_at: self.cancelling_at,
            cancelled_at: self.cancelled_at,
            request_counts: self.request_counts,
            metadata: self.metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceBatch> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceBatch::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceBatchBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceBatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatch([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005726`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceBatchErrors {
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayInferenceBatchErrorsDataItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceBatchErrors {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "data"];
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
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceBatchErrors {
    pub fn builder() -> GatewayInferenceBatchErrorsBuilder {
        GatewayInferenceBatchErrorsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005726";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceBatchErrorsBuilder {
    object: Optional<String>,
    data: Optional<Vec<GatewayInferenceBatchErrorsDataItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceBatchErrorsBuilder {
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn data(mut self, value: Optional<Vec<GatewayInferenceBatchErrorsDataItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceBatchErrors> {
        Ok(GatewayInferenceBatchErrors {
            object: self.object,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceBatchErrors> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceBatchErrors::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceBatchErrorsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchErrorsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceBatchErrors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchErrors([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005732`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceBatchErrorsDataItem {
    #[serde(rename = "code", default)]
    pub code: Optional<String>,
    #[serde(rename = "message", default)]
    pub message: Optional<String>,
    #[serde(rename = "param", default)]
    pub param: Patch<String>,
    #[serde(rename = "line", default)]
    pub line: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceBatchErrorsDataItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["code", "message", "param", "line"];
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
        if !self.code.is_unset() {
            map.serialize_entry("code", &self.code)?;
        }
        if !self.message.is_unset() {
            map.serialize_entry("message", &self.message)?;
        }
        if !self.param.is_unset() {
            map.serialize_entry("param", &self.param)?;
        }
        if !self.line.is_unset() {
            map.serialize_entry("line", &self.line)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceBatchErrorsDataItem {
    pub fn builder() -> GatewayInferenceBatchErrorsDataItemBuilder {
        GatewayInferenceBatchErrorsDataItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005732";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceBatchErrorsDataItemBuilder {
    code: Optional<String>,
    message: Optional<String>,
    param: Patch<String>,
    line: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceBatchErrorsDataItemBuilder {
    pub fn code(mut self, value: Optional<String>) -> Self {
        self.code = value;
        self
    }
    pub fn message(mut self, value: Optional<String>) -> Self {
        self.message = value;
        self
    }
    pub fn param(mut self, value: Patch<String>) -> Self {
        self.param = value;
        self
    }
    pub fn line(mut self, value: Patch<FiniteNumber>) -> Self {
        self.line = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceBatchErrorsDataItem> {
        Ok(GatewayInferenceBatchErrorsDataItem {
            code: self.code,
            message: self.message,
            param: self.param,
            line: self.line,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceBatchErrorsDataItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceBatchErrorsDataItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceBatchErrorsDataItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchErrorsDataItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceBatchErrorsDataItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchErrorsDataItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005793`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceBatchMetadata {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceBatchMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceBatchMetadata {
    pub fn builder() -> GatewayInferenceBatchMetadataBuilder {
        GatewayInferenceBatchMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005793";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceBatchMetadataBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceBatchMetadataBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceBatchMetadata> {
        Ok(GatewayInferenceBatchMetadata {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceBatchMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceBatchMetadata::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceBatchMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceBatchMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005722`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceBatchObject {
    Batch,
}
impl GatewayInferenceBatchObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Batch => "batch",
        }
    }
}
impl Serialize for GatewayInferenceBatchObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceBatchObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "batch" => Ok(Self::Batch),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceBatchObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005786`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceBatchRequestCounts {
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "completed")]
    pub completed: FiniteNumber,
    #[serde(rename = "failed")]
    pub failed: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceBatchRequestCounts {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total", "completed", "failed"];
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
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("completed", &self.completed)?;
        map.serialize_entry("failed", &self.failed)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceBatchRequestCounts {
    pub fn builder() -> GatewayInferenceBatchRequestCountsBuilder {
        GatewayInferenceBatchRequestCountsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005786";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceBatchRequestCountsBuilder {
    total: Option<FiniteNumber>,
    completed: Option<FiniteNumber>,
    failed: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceBatchRequestCountsBuilder {
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn completed(mut self, value: FiniteNumber) -> Self {
        self.completed = Some(value);
        self
    }
    pub fn failed(mut self, value: FiniteNumber) -> Self {
        self.failed = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceBatchRequestCounts> {
        Ok(GatewayInferenceBatchRequestCounts {
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completed: self
                .completed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            failed: self
                .failed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceBatchRequestCounts> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceBatchRequestCounts::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceBatchRequestCountsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchRequestCountsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceBatchRequestCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchRequestCounts([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005746`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceBatchStatus {
    Validating,
    Failed,
    InProgress,
    Finalizing,
    Completed,
    Expired,
    Cancelling,
    Cancelled,
    Unknown(String),
}
impl GatewayInferenceBatchStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Validating => "validating",
            Self::Failed => "failed",
            Self::InProgress => "in_progress",
            Self::Finalizing => "finalizing",
            Self::Completed => "completed",
            Self::Expired => "expired",
            Self::Cancelling => "cancelling",
            Self::Cancelled => "cancelled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceBatchStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceBatchStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "validating" => Self::Validating,
            "failed" => Self::Failed,
            "in_progress" => Self::InProgress,
            "finalizing" => Self::Finalizing,
            "completed" => Self::Completed,
            "expired" => Self::Expired,
            "cancelling" => Self::Cancelling,
            "cancelled" => Self::Cancelled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceBatchStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceBatchStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003149`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionFunctionCallOption {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionFunctionCallOption {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionFunctionCallOption {
    pub fn builder() -> GatewayInferenceChatCompletionFunctionCallOptionBuilder {
        GatewayInferenceChatCompletionFunctionCallOptionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003149";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionFunctionCallOptionBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionFunctionCallOptionBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionFunctionCallOption> {
        Ok(GatewayInferenceChatCompletionFunctionCallOption {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionFunctionCallOption> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionFunctionCallOption::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionFunctionCallOptionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionFunctionCallOptionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionFunctionCallOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionFunctionCallOption([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003155`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionFunctions {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parameters", default)]
    pub parameters: Optional<GatewayInferenceFunctionParameters>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionFunctions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "parameters"];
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.parameters.is_unset() {
            map.serialize_entry("parameters", &self.parameters)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionFunctions {
    pub fn builder() -> GatewayInferenceChatCompletionFunctionsBuilder {
        GatewayInferenceChatCompletionFunctionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003155";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionFunctionsBuilder {
    description: Optional<String>,
    name: Option<String>,
    parameters: Optional<GatewayInferenceFunctionParameters>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionFunctionsBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn parameters(mut self, value: Optional<GatewayInferenceFunctionParameters>) -> Self {
        self.parameters = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionFunctions> {
        Ok(GatewayInferenceChatCompletionFunctions {
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parameters: self.parameters,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionFunctions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionFunctions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionFunctionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionFunctionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionFunctions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionFunctions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002599`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionMessageContentBlock {
    Variant1(GatewayInferenceChatCompletionRequestMessageContentPartText),
    Variant2(GatewayInferenceChatCompletionMessageContentPartThinking),
    Variant3(GatewayInferenceChatCompletionMessageContentPartRedactedThinking),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageContentBlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageContentBlock([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002611`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionMessageContentPartRedactedThinking {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceChatCompletionMessageContentPartRedactedThinkingType,
    #[serde(rename = "data")]
    pub data: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionMessageContentPartRedactedThinking {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "data"];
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
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionMessageContentPartRedactedThinking {
    pub fn builder() -> GatewayInferenceChatCompletionMessageContentPartRedactedThinkingBuilder {
        GatewayInferenceChatCompletionMessageContentPartRedactedThinkingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002611";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionMessageContentPartRedactedThinkingBuilder {
    r#type: Option<GatewayInferenceChatCompletionMessageContentPartRedactedThinkingType>,
    data: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionMessageContentPartRedactedThinkingBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceChatCompletionMessageContentPartRedactedThinkingType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn data(mut self, value: String) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceChatCompletionMessageContentPartRedactedThinking> {
        Ok(
            GatewayInferenceChatCompletionMessageContentPartRedactedThinking {
                r#type: self
                    .r#type
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                data: self
                    .data
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionMessageContentPartRedactedThinking> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionMessageContentPartRedactedThinking::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageContentPartRedactedThinkingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceChatCompletionMessageContentPartRedactedThinkingBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageContentPartRedactedThinking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageContentPartRedactedThinking([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002614`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionMessageContentPartRedactedThinkingType {
    RedactedThinking,
}
impl GatewayInferenceChatCompletionMessageContentPartRedactedThinkingType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::RedactedThinking => "redacted_thinking",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionMessageContentPartRedactedThinkingType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceChatCompletionMessageContentPartRedactedThinkingType
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "redacted_thinking" => Ok(Self::RedactedThinking),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageContentPartRedactedThinkingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceChatCompletionMessageContentPartRedactedThinkingType([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002606`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionMessageContentPartThinking {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceChatCompletionMessageContentPartThinkingType,
    #[serde(rename = "thinking")]
    pub thinking: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionMessageContentPartThinking {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "thinking"];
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
        map.serialize_entry("thinking", &self.thinking)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionMessageContentPartThinking {
    pub fn builder() -> GatewayInferenceChatCompletionMessageContentPartThinkingBuilder {
        GatewayInferenceChatCompletionMessageContentPartThinkingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002606";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionMessageContentPartThinkingBuilder {
    r#type: Option<GatewayInferenceChatCompletionMessageContentPartThinkingType>,
    thinking: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionMessageContentPartThinkingBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceChatCompletionMessageContentPartThinkingType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn thinking(mut self, value: String) -> Self {
        self.thinking = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionMessageContentPartThinking> {
        Ok(GatewayInferenceChatCompletionMessageContentPartThinking {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            thinking: self
                .thinking
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionMessageContentPartThinking> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionMessageContentPartThinking::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageContentPartThinkingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageContentPartThinkingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageContentPartThinking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageContentPartThinking([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002609`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionMessageContentPartThinkingType {
    Thinking,
}
impl GatewayInferenceChatCompletionMessageContentPartThinkingType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Thinking => "thinking",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionMessageContentPartThinkingType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionMessageContentPartThinkingType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "thinking" => Ok(Self::Thinking),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageContentPartThinkingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageContentPartThinkingType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002581`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionMessageToolCall {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceChatCompletionMessageToolCallType,
    #[serde(rename = "function")]
    pub function: GatewayInferenceChatCompletionMessageToolCallFunction,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionMessageToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "function"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("function", &self.function)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionMessageToolCall {
    pub fn builder() -> GatewayInferenceChatCompletionMessageToolCallBuilder {
        GatewayInferenceChatCompletionMessageToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002581";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionMessageToolCallBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceChatCompletionMessageToolCallType>,
    function: Option<GatewayInferenceChatCompletionMessageToolCallFunction>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionMessageToolCallBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceChatCompletionMessageToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn function(
        mut self,
        value: GatewayInferenceChatCompletionMessageToolCallFunction,
    ) -> Self {
        self.function = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionMessageToolCall> {
        Ok(GatewayInferenceChatCompletionMessageToolCall {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            function: self
                .function
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionMessageToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionMessageToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002678`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionMessageToolCallChunk {
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<GatewayInferenceChatCompletionMessageToolCallChunkType>,
    #[serde(rename = "function", default)]
    pub function: Optional<GatewayInferenceChatCompletionMessageToolCallChunkFunction>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionMessageToolCallChunk {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["index", "id", "type", "function"];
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
        map.serialize_entry("index", &self.index)?;
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.function.is_unset() {
            map.serialize_entry("function", &self.function)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionMessageToolCallChunk {
    pub fn builder() -> GatewayInferenceChatCompletionMessageToolCallChunkBuilder {
        GatewayInferenceChatCompletionMessageToolCallChunkBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002678";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionMessageToolCallChunkBuilder {
    index: Option<FiniteNumber>,
    id: Optional<String>,
    r#type: Optional<GatewayInferenceChatCompletionMessageToolCallChunkType>,
    function: Optional<GatewayInferenceChatCompletionMessageToolCallChunkFunction>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionMessageToolCallChunkBuilder {
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn r#type(
        mut self,
        value: Optional<GatewayInferenceChatCompletionMessageToolCallChunkType>,
    ) -> Self {
        self.r#type = value;
        self
    }
    pub fn function(
        mut self,
        value: Optional<GatewayInferenceChatCompletionMessageToolCallChunkFunction>,
    ) -> Self {
        self.function = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionMessageToolCallChunk> {
        Ok(GatewayInferenceChatCompletionMessageToolCallChunk {
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self.id,
            r#type: self.r#type,
            function: self.function,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionMessageToolCallChunk> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionMessageToolCallChunk::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCallChunkBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCallChunkBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCallChunk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCallChunk([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002687`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionMessageToolCallChunkFunction {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "arguments", default)]
    pub arguments: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionMessageToolCallChunkFunction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "arguments"];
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
        if !self.arguments.is_unset() {
            map.serialize_entry("arguments", &self.arguments)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionMessageToolCallChunkFunction {
    pub fn builder() -> GatewayInferenceChatCompletionMessageToolCallChunkFunctionBuilder {
        GatewayInferenceChatCompletionMessageToolCallChunkFunctionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002687";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionMessageToolCallChunkFunctionBuilder {
    name: Optional<String>,
    arguments: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionMessageToolCallChunkFunctionBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn arguments(mut self, value: Optional<String>) -> Self {
        self.arguments = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceChatCompletionMessageToolCallChunkFunction> {
        Ok(GatewayInferenceChatCompletionMessageToolCallChunkFunction {
            name: self.name,
            arguments: self.arguments,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionMessageToolCallChunkFunction> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionMessageToolCallChunkFunction::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCallChunkFunctionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCallChunkFunctionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCallChunkFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCallChunkFunction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002685`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionMessageToolCallChunkType {
    Function,
}
impl GatewayInferenceChatCompletionMessageToolCallChunkType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionMessageToolCallChunkType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionMessageToolCallChunkType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCallChunkType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCallChunkType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002586`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionMessageToolCallFunction {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "arguments")]
    pub arguments: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionMessageToolCallFunction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "arguments"];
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
        map.serialize_entry("arguments", &self.arguments)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionMessageToolCallFunction {
    pub fn builder() -> GatewayInferenceChatCompletionMessageToolCallFunctionBuilder {
        GatewayInferenceChatCompletionMessageToolCallFunctionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002586";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionMessageToolCallFunctionBuilder {
    name: Option<String>,
    arguments: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionMessageToolCallFunctionBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn arguments(mut self, value: String) -> Self {
        self.arguments = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionMessageToolCallFunction> {
        Ok(GatewayInferenceChatCompletionMessageToolCallFunction {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            arguments: self
                .arguments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionMessageToolCallFunction> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionMessageToolCallFunction::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCallFunctionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCallFunctionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCallFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCallFunction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002585`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionMessageToolCallType {
    Function,
}
impl GatewayInferenceChatCompletionMessageToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionMessageToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionMessageToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002579`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceChatCompletionMessageToolCalls(
    Sequence<GatewayInferenceChatCompletionMessageToolCall>,
);
impl GatewayInferenceChatCompletionMessageToolCalls {
    pub fn new(value: Sequence<GatewayInferenceChatCompletionMessageToolCall>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Sequence<GatewayInferenceChatCompletionMessageToolCall> {
        &self.0
    }
    pub fn into_inner(self) -> Sequence<GatewayInferenceChatCompletionMessageToolCall> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionMessageToolCalls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionMessageToolCalls([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003132`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionNamedToolChoice {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceChatCompletionNamedToolChoiceType,
    #[serde(rename = "function")]
    pub function: GatewayInferenceChatCompletionNamedToolChoiceFunction,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionNamedToolChoice {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "function"];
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
        map.serialize_entry("function", &self.function)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionNamedToolChoice {
    pub fn builder() -> GatewayInferenceChatCompletionNamedToolChoiceBuilder {
        GatewayInferenceChatCompletionNamedToolChoiceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003132";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionNamedToolChoiceBuilder {
    r#type: Option<GatewayInferenceChatCompletionNamedToolChoiceType>,
    function: Option<GatewayInferenceChatCompletionNamedToolChoiceFunction>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionNamedToolChoiceBuilder {
    pub fn r#type(mut self, value: GatewayInferenceChatCompletionNamedToolChoiceType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn function(
        mut self,
        value: GatewayInferenceChatCompletionNamedToolChoiceFunction,
    ) -> Self {
        self.function = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionNamedToolChoice> {
        Ok(GatewayInferenceChatCompletionNamedToolChoice {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            function: self
                .function
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionNamedToolChoice> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionNamedToolChoice::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionNamedToolChoiceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionNamedToolChoiceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionNamedToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionNamedToolChoice([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003136`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionNamedToolChoiceFunction {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionNamedToolChoiceFunction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionNamedToolChoiceFunction {
    pub fn builder() -> GatewayInferenceChatCompletionNamedToolChoiceFunctionBuilder {
        GatewayInferenceChatCompletionNamedToolChoiceFunctionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003136";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionNamedToolChoiceFunctionBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionNamedToolChoiceFunctionBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionNamedToolChoiceFunction> {
        Ok(GatewayInferenceChatCompletionNamedToolChoiceFunction {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionNamedToolChoiceFunction> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionNamedToolChoiceFunction::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionNamedToolChoiceFunctionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionNamedToolChoiceFunctionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionNamedToolChoiceFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionNamedToolChoiceFunction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003135`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionNamedToolChoiceType {
    Function,
}
impl GatewayInferenceChatCompletionNamedToolChoiceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionNamedToolChoiceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionNamedToolChoiceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionNamedToolChoiceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionNamedToolChoiceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002959`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestAssistantMessage {
    #[serde(rename = "content", default)]
    pub content: Patch<String>,
    #[serde(rename = "role")]
    pub role: GatewayInferenceChatCompletionRequestAssistantMessageRole,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "tool_calls", default)]
    pub tool_calls: Optional<GatewayInferenceChatCompletionMessageToolCalls>,
    #[serde(rename = "function_call", default)]
    pub function_call: Patch<GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestAssistantMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content", "role", "name", "tool_calls", "function_call"];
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
        if !self.content.is_unset() {
            map.serialize_entry("content", &self.content)?;
        }
        map.serialize_entry("role", &self.role)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.tool_calls.is_unset() {
            map.serialize_entry("tool_calls", &self.tool_calls)?;
        }
        if !self.function_call.is_unset() {
            map.serialize_entry("function_call", &self.function_call)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestAssistantMessage {
    pub fn builder() -> GatewayInferenceChatCompletionRequestAssistantMessageBuilder {
        GatewayInferenceChatCompletionRequestAssistantMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002959";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestAssistantMessageBuilder {
    content: Patch<String>,
    role: Option<GatewayInferenceChatCompletionRequestAssistantMessageRole>,
    name: Optional<String>,
    tool_calls: Optional<GatewayInferenceChatCompletionMessageToolCalls>,
    function_call: Patch<GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestAssistantMessageBuilder {
    pub fn content(mut self, value: Patch<String>) -> Self {
        self.content = value;
        self
    }
    pub fn role(
        mut self,
        value: GatewayInferenceChatCompletionRequestAssistantMessageRole,
    ) -> Self {
        self.role = Some(value);
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn tool_calls(
        mut self,
        value: Optional<GatewayInferenceChatCompletionMessageToolCalls>,
    ) -> Self {
        self.tool_calls = value;
        self
    }
    pub fn function_call(
        mut self,
        value: Patch<GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall>,
    ) -> Self {
        self.function_call = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionRequestAssistantMessage> {
        Ok(GatewayInferenceChatCompletionRequestAssistantMessage {
            content: self.content,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            tool_calls: self.tool_calls,
            function_call: self.function_call,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestAssistantMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestAssistantMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestAssistantMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestAssistantMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestAssistantMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestAssistantMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002971`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall {
    #[serde(rename = "arguments")]
    pub arguments: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["arguments", "name"];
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
        map.serialize_entry("arguments", &self.arguments)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall {
    pub fn builder() -> GatewayInferenceChatCompletionRequestAssistantMessageFunctionCallBuilder {
        GatewayInferenceChatCompletionRequestAssistantMessageFunctionCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002971";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestAssistantMessageFunctionCallBuilder {
    arguments: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestAssistantMessageFunctionCallBuilder {
    pub fn arguments(mut self, value: String) -> Self {
        self.arguments = Some(value);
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
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall> {
        Ok(
            GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall {
                arguments: self
                    .arguments
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                name: self
                    .name
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestAssistantMessageFunctionCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceChatCompletionRequestAssistantMessageFunctionCallBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestAssistantMessageFunctionCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002965`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestAssistantMessageRole {
    Assistant,
}
impl GatewayInferenceChatCompletionRequestAssistantMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Assistant => "assistant",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionRequestAssistantMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionRequestAssistantMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "assistant" => Ok(Self::Assistant),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestAssistantMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestAssistantMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002929`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestDeveloperMessage {
    #[serde(rename = "content")]
    pub content: String,
    #[serde(rename = "role")]
    pub role: GatewayInferenceChatCompletionRequestDeveloperMessageRole,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestDeveloperMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content", "role", "name"];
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
        map.serialize_entry("content", &self.content)?;
        map.serialize_entry("role", &self.role)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestDeveloperMessage {
    pub fn builder() -> GatewayInferenceChatCompletionRequestDeveloperMessageBuilder {
        GatewayInferenceChatCompletionRequestDeveloperMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002929";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestDeveloperMessageBuilder {
    content: Option<String>,
    role: Option<GatewayInferenceChatCompletionRequestDeveloperMessageRole>,
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestDeveloperMessageBuilder {
    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }
    pub fn role(
        mut self,
        value: GatewayInferenceChatCompletionRequestDeveloperMessageRole,
    ) -> Self {
        self.role = Some(value);
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionRequestDeveloperMessage> {
        Ok(GatewayInferenceChatCompletionRequestDeveloperMessage {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestDeveloperMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestDeveloperMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestDeveloperMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestDeveloperMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestDeveloperMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestDeveloperMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002933`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestDeveloperMessageRole {
    Developer,
}
impl GatewayInferenceChatCompletionRequestDeveloperMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Developer => "developer",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionRequestDeveloperMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionRequestDeveloperMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "developer" => Ok(Self::Developer),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestDeveloperMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestDeveloperMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002981`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestFunctionMessage {
    #[serde(rename = "role")]
    pub role: GatewayInferenceChatCompletionRequestFunctionMessageRole,
    #[serde(rename = "content")]
    pub content: Nullable<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestFunctionMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["role", "content", "name"];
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
        map.serialize_entry("role", &self.role)?;
        map.serialize_entry("content", &self.content)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestFunctionMessage {
    pub fn builder() -> GatewayInferenceChatCompletionRequestFunctionMessageBuilder {
        GatewayInferenceChatCompletionRequestFunctionMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002981";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestFunctionMessageBuilder {
    role: Option<GatewayInferenceChatCompletionRequestFunctionMessageRole>,
    content: Option<Nullable<String>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestFunctionMessageBuilder {
    pub fn role(mut self, value: GatewayInferenceChatCompletionRequestFunctionMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn content(mut self, value: Nullable<String>) -> Self {
        self.content = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionRequestFunctionMessage> {
        Ok(GatewayInferenceChatCompletionRequestFunctionMessage {
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestFunctionMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestFunctionMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestFunctionMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestFunctionMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestFunctionMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestFunctionMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002984`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestFunctionMessageRole {
    Function,
}
impl GatewayInferenceChatCompletionRequestFunctionMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionRequestFunctionMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionRequestFunctionMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestFunctionMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestFunctionMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002920`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestMessage {
    Variant1(GatewayInferenceChatCompletionRequestSystemMessage),
    Variant2(GatewayInferenceChatCompletionRequestDeveloperMessage),
    Variant3(GatewayInferenceChatCompletionRequestUserMessage),
    Variant4(GatewayInferenceChatCompletionRequestAssistantMessage),
    Variant5(GatewayInferenceChatCompletionRequestToolMessage),
    Variant6(GatewayInferenceChatCompletionRequestFunctionMessage),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002942`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestMessageContentPart {
    Variant1(GatewayInferenceChatCompletionRequestMessageContentPartText),
    Variant2(GatewayInferenceChatCompletionRequestMessageContentPartImage),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestMessageContentPart([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002944`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestMessageContentPartImage {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceChatCompletionRequestMessageContentPartImageType,
    #[serde(rename = "image_url")]
    pub image_url: GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestMessageContentPartImage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "image_url"];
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
        map.serialize_entry("image_url", &self.image_url)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestMessageContentPartImage {
    pub fn builder() -> GatewayInferenceChatCompletionRequestMessageContentPartImageBuilder {
        GatewayInferenceChatCompletionRequestMessageContentPartImageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002944";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestMessageContentPartImageBuilder {
    r#type: Option<GatewayInferenceChatCompletionRequestMessageContentPartImageType>,
    image_url: Option<GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestMessageContentPartImageBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceChatCompletionRequestMessageContentPartImageType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn image_url(
        mut self,
        value: GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl,
    ) -> Self {
        self.image_url = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestMessageContentPartImage> {
        Ok(
            GatewayInferenceChatCompletionRequestMessageContentPartImage {
                r#type: self
                    .r#type
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                image_url: self
                    .image_url
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestMessageContentPartImage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestMessageContentPartImage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPartImageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceChatCompletionRequestMessageContentPartImageBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPartImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestMessageContentPartImage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002948`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl {
    #[serde(rename = "url")]
    pub url: String,
    #[serde(rename = "detail", default)]
    pub detail:
        Optional<GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlDetail>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["url", "detail"];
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
        map.serialize_entry("url", &self.url)?;
        if !self.detail.is_unset() {
            map.serialize_entry("detail", &self.detail)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl {
    pub fn builder() -> GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlBuilder
    {
        GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002948";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlBuilder {
    url: Option<String>,
    detail: Optional<GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlDetail>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlBuilder {
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn detail(
        mut self,
        value: Optional<GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlDetail>,
    ) -> Self {
        self.detail = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl> {
        Ok(
            GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl {
                url: self
                    .url
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                detail: self.detail,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrl([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002952`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlDetail {
    Auto,
    Low,
    High,
    Unknown(String),
}
impl GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlDetail {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Low => "low",
            Self::High => "high",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlDetail {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlDetail
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "auto" => Self::Auto,
            "low" => Self::Low,
            "high" => Self::High,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestMessageContentPartImageImageUrlDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002947`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestMessageContentPartImageType {
    ImageUrl,
}
impl GatewayInferenceChatCompletionRequestMessageContentPartImageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ImageUrl => "image_url",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionRequestMessageContentPartImageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionRequestMessageContentPartImageType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "image_url" => Ok(Self::ImageUrl),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPartImageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestMessageContentPartImageType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002601`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestMessageContentPartText {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceChatCompletionRequestMessageContentPartTextType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestMessageContentPartText {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "text"];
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
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestMessageContentPartText {
    pub fn builder() -> GatewayInferenceChatCompletionRequestMessageContentPartTextBuilder {
        GatewayInferenceChatCompletionRequestMessageContentPartTextBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002601";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestMessageContentPartTextBuilder {
    r#type: Option<GatewayInferenceChatCompletionRequestMessageContentPartTextType>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestMessageContentPartTextBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceChatCompletionRequestMessageContentPartTextType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestMessageContentPartText> {
        Ok(
            GatewayInferenceChatCompletionRequestMessageContentPartText {
                r#type: self
                    .r#type
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                text: self
                    .text
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestMessageContentPartText> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestMessageContentPartText::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPartTextBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceChatCompletionRequestMessageContentPartTextBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPartText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestMessageContentPartText([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002604`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestMessageContentPartTextType {
    Text,
}
impl GatewayInferenceChatCompletionRequestMessageContentPartTextType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionRequestMessageContentPartTextType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionRequestMessageContentPartTextType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "text" => Ok(Self::Text),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestMessageContentPartTextType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestMessageContentPartTextType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002922`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestSystemMessage {
    #[serde(rename = "content")]
    pub content: String,
    #[serde(rename = "role")]
    pub role: GatewayInferenceChatCompletionRequestSystemMessageRole,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestSystemMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content", "role", "name"];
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
        map.serialize_entry("content", &self.content)?;
        map.serialize_entry("role", &self.role)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestSystemMessage {
    pub fn builder() -> GatewayInferenceChatCompletionRequestSystemMessageBuilder {
        GatewayInferenceChatCompletionRequestSystemMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002922";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestSystemMessageBuilder {
    content: Option<String>,
    role: Option<GatewayInferenceChatCompletionRequestSystemMessageRole>,
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestSystemMessageBuilder {
    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }
    pub fn role(mut self, value: GatewayInferenceChatCompletionRequestSystemMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionRequestSystemMessage> {
        Ok(GatewayInferenceChatCompletionRequestSystemMessage {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestSystemMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestSystemMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestSystemMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestSystemMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestSystemMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestSystemMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002926`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestSystemMessageRole {
    System,
}
impl GatewayInferenceChatCompletionRequestSystemMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::System => "system",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionRequestSystemMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionRequestSystemMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "system" => Ok(Self::System),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestSystemMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestSystemMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002975`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestToolMessage {
    #[serde(rename = "role")]
    pub role: GatewayInferenceChatCompletionRequestToolMessageRole,
    #[serde(rename = "content")]
    pub content: String,
    #[serde(rename = "tool_call_id")]
    pub tool_call_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestToolMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["role", "content", "tool_call_id"];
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
        map.serialize_entry("role", &self.role)?;
        map.serialize_entry("content", &self.content)?;
        map.serialize_entry("tool_call_id", &self.tool_call_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestToolMessage {
    pub fn builder() -> GatewayInferenceChatCompletionRequestToolMessageBuilder {
        GatewayInferenceChatCompletionRequestToolMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002975";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestToolMessageBuilder {
    role: Option<GatewayInferenceChatCompletionRequestToolMessageRole>,
    content: Option<String>,
    tool_call_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestToolMessageBuilder {
    pub fn role(mut self, value: GatewayInferenceChatCompletionRequestToolMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }
    pub fn tool_call_id(mut self, value: String) -> Self {
        self.tool_call_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionRequestToolMessage> {
        Ok(GatewayInferenceChatCompletionRequestToolMessage {
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tool_call_id: self
                .tool_call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestToolMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestToolMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestToolMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestToolMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestToolMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestToolMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002978`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestToolMessageRole {
    Tool,
}
impl GatewayInferenceChatCompletionRequestToolMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tool => "tool",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionRequestToolMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionRequestToolMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "tool" => Ok(Self::Tool),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestToolMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestToolMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002936`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionRequestUserMessage {
    #[serde(rename = "content")]
    pub content: GatewayInferenceChatCompletionRequestUserMessageContent,
    #[serde(rename = "role")]
    pub role: GatewayInferenceChatCompletionRequestUserMessageRole,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionRequestUserMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content", "role", "name"];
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
        map.serialize_entry("content", &self.content)?;
        map.serialize_entry("role", &self.role)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionRequestUserMessage {
    pub fn builder() -> GatewayInferenceChatCompletionRequestUserMessageBuilder {
        GatewayInferenceChatCompletionRequestUserMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002936";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionRequestUserMessageBuilder {
    content: Option<GatewayInferenceChatCompletionRequestUserMessageContent>,
    role: Option<GatewayInferenceChatCompletionRequestUserMessageRole>,
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionRequestUserMessageBuilder {
    pub fn content(
        mut self,
        value: GatewayInferenceChatCompletionRequestUserMessageContent,
    ) -> Self {
        self.content = Some(value);
        self
    }
    pub fn role(mut self, value: GatewayInferenceChatCompletionRequestUserMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionRequestUserMessage> {
        Ok(GatewayInferenceChatCompletionRequestUserMessage {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionRequestUserMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionRequestUserMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestUserMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestUserMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestUserMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestUserMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002939`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestUserMessageContent {
    Variant1(String),
    Variant2(Vec<GatewayInferenceChatCompletionRequestMessageContentPart>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestUserMessageContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestUserMessageContent([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002956`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionRequestUserMessageRole {
    User,
}
impl GatewayInferenceChatCompletionRequestUserMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::User => "user",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionRequestUserMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionRequestUserMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "user" => Ok(Self::User),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionRequestUserMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionRequestUserMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002573`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionResponseMessage {
    #[serde(rename = "content")]
    pub content: Nullable<String>,
    #[serde(rename = "tool_calls", default)]
    pub tool_calls: Optional<GatewayInferenceChatCompletionMessageToolCalls>,
    #[serde(rename = "role")]
    pub role: GatewayInferenceChatCompletionResponseMessageRole,
    #[serde(rename = "function_call", default)]
    pub function_call: Optional<GatewayInferenceChatCompletionResponseMessageFunctionCall>,
    #[serde(rename = "content_blocks", default)]
    pub content_blocks: Patch<Vec<GatewayInferenceChatCompletionMessageContentBlock>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionResponseMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "content",
            "tool_calls",
            "role",
            "function_call",
            "content_blocks",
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
        map.serialize_entry("content", &self.content)?;
        if !self.tool_calls.is_unset() {
            map.serialize_entry("tool_calls", &self.tool_calls)?;
        }
        map.serialize_entry("role", &self.role)?;
        if !self.function_call.is_unset() {
            map.serialize_entry("function_call", &self.function_call)?;
        }
        if !self.content_blocks.is_unset() {
            map.serialize_entry("content_blocks", &self.content_blocks)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionResponseMessage {
    pub fn builder() -> GatewayInferenceChatCompletionResponseMessageBuilder {
        GatewayInferenceChatCompletionResponseMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002573";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionResponseMessageBuilder {
    content: Option<Nullable<String>>,
    tool_calls: Optional<GatewayInferenceChatCompletionMessageToolCalls>,
    role: Option<GatewayInferenceChatCompletionResponseMessageRole>,
    function_call: Optional<GatewayInferenceChatCompletionResponseMessageFunctionCall>,
    content_blocks: Patch<Vec<GatewayInferenceChatCompletionMessageContentBlock>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionResponseMessageBuilder {
    pub fn content(mut self, value: Nullable<String>) -> Self {
        self.content = Some(value);
        self
    }
    pub fn tool_calls(
        mut self,
        value: Optional<GatewayInferenceChatCompletionMessageToolCalls>,
    ) -> Self {
        self.tool_calls = value;
        self
    }
    pub fn role(mut self, value: GatewayInferenceChatCompletionResponseMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn function_call(
        mut self,
        value: Optional<GatewayInferenceChatCompletionResponseMessageFunctionCall>,
    ) -> Self {
        self.function_call = value;
        self
    }
    pub fn content_blocks(
        mut self,
        value: Patch<Vec<GatewayInferenceChatCompletionMessageContentBlock>>,
    ) -> Self {
        self.content_blocks = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionResponseMessage> {
        Ok(GatewayInferenceChatCompletionResponseMessage {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tool_calls: self.tool_calls,
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            function_call: self.function_call,
            content_blocks: self.content_blocks,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionResponseMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionResponseMessage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionResponseMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionResponseMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionResponseMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionResponseMessage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002592`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionResponseMessageFunctionCall {
    #[serde(rename = "arguments")]
    pub arguments: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionResponseMessageFunctionCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["arguments", "name"];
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
        map.serialize_entry("arguments", &self.arguments)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionResponseMessageFunctionCall {
    pub fn builder() -> GatewayInferenceChatCompletionResponseMessageFunctionCallBuilder {
        GatewayInferenceChatCompletionResponseMessageFunctionCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002592";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionResponseMessageFunctionCallBuilder {
    arguments: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionResponseMessageFunctionCallBuilder {
    pub fn arguments(mut self, value: String) -> Self {
        self.arguments = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionResponseMessageFunctionCall> {
        Ok(GatewayInferenceChatCompletionResponseMessageFunctionCall {
            arguments: self
                .arguments
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionResponseMessageFunctionCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionResponseMessageFunctionCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionResponseMessageFunctionCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionResponseMessageFunctionCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionResponseMessageFunctionCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionResponseMessageFunctionCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002590`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionResponseMessageRole {
    Assistant,
}
impl GatewayInferenceChatCompletionResponseMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Assistant => "assistant",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionResponseMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionResponseMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "assistant" => Ok(Self::Assistant),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionResponseMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionResponseMessageRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003085`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GatewayInferenceChatCompletionStreamOptions(
    Nullable<GatewayInferenceChatCompletionStreamOptionsValueValue>,
);
impl GatewayInferenceChatCompletionStreamOptions {
    pub fn new(value: Nullable<GatewayInferenceChatCompletionStreamOptionsValueValue>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<GatewayInferenceChatCompletionStreamOptionsValueValue> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<GatewayInferenceChatCompletionStreamOptionsValueValue> {
        self.0
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionStreamOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionStreamOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003087`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionStreamOptionsValueValue {
    #[serde(rename = "include_usage", default)]
    pub include_usage: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionStreamOptionsValueValue {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["include_usage"];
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
        if !self.include_usage.is_unset() {
            map.serialize_entry("include_usage", &self.include_usage)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionStreamOptionsValueValue {
    pub fn builder() -> GatewayInferenceChatCompletionStreamOptionsValueValueBuilder {
        GatewayInferenceChatCompletionStreamOptionsValueValueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003087";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionStreamOptionsValueValueBuilder {
    include_usage: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionStreamOptionsValueValueBuilder {
    pub fn include_usage(mut self, value: Optional<bool>) -> Self {
        self.include_usage = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionStreamOptionsValueValue> {
        Ok(GatewayInferenceChatCompletionStreamOptionsValueValue {
            include_usage: self.include_usage,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionStreamOptionsValueValue> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionStreamOptionsValueValue::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionStreamOptionsValueValueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionStreamOptionsValueValueBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionStreamOptionsValueValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionStreamOptionsValueValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002663`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionStreamResponseDelta {
    #[serde(rename = "content", default)]
    pub content: Patch<String>,
    #[serde(rename = "function_call", default)]
    pub function_call: Optional<GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall>,
    #[serde(rename = "tool_calls", default)]
    pub tool_calls: Optional<Vec<GatewayInferenceChatCompletionMessageToolCallChunk>>,
    #[serde(rename = "role", default)]
    pub role: Optional<GatewayInferenceChatCompletionStreamResponseDeltaRole>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionStreamResponseDelta {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content", "function_call", "tool_calls", "role"];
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
        if !self.content.is_unset() {
            map.serialize_entry("content", &self.content)?;
        }
        if !self.function_call.is_unset() {
            map.serialize_entry("function_call", &self.function_call)?;
        }
        if !self.tool_calls.is_unset() {
            map.serialize_entry("tool_calls", &self.tool_calls)?;
        }
        if !self.role.is_unset() {
            map.serialize_entry("role", &self.role)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionStreamResponseDelta {
    pub fn builder() -> GatewayInferenceChatCompletionStreamResponseDeltaBuilder {
        GatewayInferenceChatCompletionStreamResponseDeltaBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002663";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionStreamResponseDeltaBuilder {
    content: Patch<String>,
    function_call: Optional<GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall>,
    tool_calls: Optional<Vec<GatewayInferenceChatCompletionMessageToolCallChunk>>,
    role: Optional<GatewayInferenceChatCompletionStreamResponseDeltaRole>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionStreamResponseDeltaBuilder {
    pub fn content(mut self, value: Patch<String>) -> Self {
        self.content = value;
        self
    }
    pub fn function_call(
        mut self,
        value: Optional<GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall>,
    ) -> Self {
        self.function_call = value;
        self
    }
    pub fn tool_calls(
        mut self,
        value: Optional<Vec<GatewayInferenceChatCompletionMessageToolCallChunk>>,
    ) -> Self {
        self.tool_calls = value;
        self
    }
    pub fn role(
        mut self,
        value: Optional<GatewayInferenceChatCompletionStreamResponseDeltaRole>,
    ) -> Self {
        self.role = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionStreamResponseDelta> {
        Ok(GatewayInferenceChatCompletionStreamResponseDelta {
            content: self.content,
            function_call: self.function_call,
            tool_calls: self.tool_calls,
            role: self.role,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionStreamResponseDelta> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionStreamResponseDelta::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionStreamResponseDeltaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionStreamResponseDeltaBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionStreamResponseDelta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionStreamResponseDelta([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002670`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall {
    #[serde(rename = "arguments", default)]
    pub arguments: Optional<String>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["arguments", "name"];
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
        if !self.arguments.is_unset() {
            map.serialize_entry("arguments", &self.arguments)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall {
    pub fn builder() -> GatewayInferenceChatCompletionStreamResponseDeltaFunctionCallBuilder {
        GatewayInferenceChatCompletionStreamResponseDeltaFunctionCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002670";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionStreamResponseDeltaFunctionCallBuilder {
    arguments: Optional<String>,
    name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionStreamResponseDeltaFunctionCallBuilder {
    pub fn arguments(mut self, value: Optional<String>) -> Self {
        self.arguments = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall> {
        Ok(
            GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall {
                arguments: self.arguments,
                name: self.name,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionStreamResponseDeltaFunctionCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceChatCompletionStreamResponseDeltaFunctionCallBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionStreamResponseDeltaFunctionCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002694`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionStreamResponseDeltaRole {
    System,
    User,
    Assistant,
    Tool,
    Unknown(String),
}
impl GatewayInferenceChatCompletionStreamResponseDeltaRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Tool => "tool",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionStreamResponseDeltaRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionStreamResponseDeltaRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "system" => Self::System,
            "user" => Self::User,
            "assistant" => Self::Assistant,
            "tool" => Self::Tool,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionStreamResponseDeltaRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionStreamResponseDeltaRole([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002622`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionTokenLogprob {
    #[serde(rename = "token")]
    pub token: String,
    #[serde(rename = "logprob")]
    pub logprob: FiniteNumber,
    #[serde(rename = "bytes")]
    pub bytes: Nullable<Vec<FiniteNumber>>,
    #[serde(rename = "top_logprobs")]
    pub top_logprobs: Vec<GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionTokenLogprob {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["token", "logprob", "bytes", "top_logprobs"];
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
        map.serialize_entry("token", &self.token)?;
        map.serialize_entry("logprob", &self.logprob)?;
        map.serialize_entry("bytes", &self.bytes)?;
        map.serialize_entry("top_logprobs", &self.top_logprobs)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionTokenLogprob {
    pub fn builder() -> GatewayInferenceChatCompletionTokenLogprobBuilder {
        GatewayInferenceChatCompletionTokenLogprobBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002622";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionTokenLogprobBuilder {
    token: Option<String>,
    logprob: Option<FiniteNumber>,
    bytes: Option<Nullable<Vec<FiniteNumber>>>,
    top_logprobs: Option<Vec<GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionTokenLogprobBuilder {
    pub fn token(mut self, value: String) -> Self {
        self.token = Some(value);
        self
    }
    pub fn logprob(mut self, value: FiniteNumber) -> Self {
        self.logprob = Some(value);
        self
    }
    pub fn bytes(mut self, value: Nullable<Vec<FiniteNumber>>) -> Self {
        self.bytes = Some(value);
        self
    }
    pub fn top_logprobs(
        mut self,
        value: Vec<GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem>,
    ) -> Self {
        self.top_logprobs = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionTokenLogprob> {
        Ok(GatewayInferenceChatCompletionTokenLogprob {
            token: self
                .token
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            logprob: self
                .logprob
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            bytes: self
                .bytes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            top_logprobs: self
                .top_logprobs
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionTokenLogprob> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionTokenLogprob::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionTokenLogprobBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionTokenLogprobBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionTokenLogprob {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionTokenLogprob([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002631`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem {
    #[serde(rename = "token")]
    pub token: String,
    #[serde(rename = "logprob")]
    pub logprob: FiniteNumber,
    #[serde(rename = "bytes")]
    pub bytes: Nullable<Vec<FiniteNumber>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["token", "logprob", "bytes"];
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
        map.serialize_entry("token", &self.token)?;
        map.serialize_entry("logprob", &self.logprob)?;
        map.serialize_entry("bytes", &self.bytes)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem {
    pub fn builder() -> GatewayInferenceChatCompletionTokenLogprobTopLogprobsItemBuilder {
        GatewayInferenceChatCompletionTokenLogprobTopLogprobsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002631";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionTokenLogprobTopLogprobsItemBuilder {
    token: Option<String>,
    logprob: Option<FiniteNumber>,
    bytes: Option<Nullable<Vec<FiniteNumber>>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionTokenLogprobTopLogprobsItemBuilder {
    pub fn token(mut self, value: String) -> Self {
        self.token = Some(value);
        self
    }
    pub fn logprob(mut self, value: FiniteNumber) -> Self {
        self.logprob = Some(value);
        self
    }
    pub fn bytes(mut self, value: Nullable<Vec<FiniteNumber>>) -> Self {
        self.bytes = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem> {
        Ok(GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem {
            token: self
                .token
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            logprob: self
                .logprob
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            bytes: self
                .bytes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionTokenLogprobTopLogprobsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionTokenLogprobTopLogprobsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionTokenLogprobTopLogprobsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003108`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceChatCompletionTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceChatCompletionToolType,
    #[serde(rename = "function")]
    pub function: GatewayInferenceFunctionObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceChatCompletionTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "function"];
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
        map.serialize_entry("function", &self.function)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceChatCompletionTool {
    pub fn builder() -> GatewayInferenceChatCompletionToolBuilder {
        GatewayInferenceChatCompletionToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003108";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceChatCompletionToolBuilder {
    r#type: Option<GatewayInferenceChatCompletionToolType>,
    function: Option<GatewayInferenceFunctionObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceChatCompletionToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceChatCompletionToolType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn function(mut self, value: GatewayInferenceFunctionObject) -> Self {
        self.function = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceChatCompletionTool> {
        Ok(GatewayInferenceChatCompletionTool {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            function: self
                .function
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceChatCompletionTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceChatCompletionTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003126`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionToolChoiceOption {
    Variant1(GatewayInferenceChatCompletionToolChoiceOptionVariant1),
    Variant2(GatewayInferenceChatCompletionNamedToolChoice),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceChatCompletionToolChoiceOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionToolChoiceOption([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003128`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionToolChoiceOptionVariant1 {
    None,
    Auto,
    Required,
    Unknown(String),
}
impl GatewayInferenceChatCompletionToolChoiceOptionVariant1 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Auto => "auto",
            Self::Required => "required",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionToolChoiceOptionVariant1 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionToolChoiceOptionVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "none" => Self::None,
            "auto" => Self::Auto,
            "required" => Self::Required,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionToolChoiceOptionVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionToolChoiceOptionVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003111`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceChatCompletionToolType {
    Function,
}
impl GatewayInferenceChatCompletionToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Function => "function",
        }
    }
}
impl Serialize for GatewayInferenceChatCompletionToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceChatCompletionToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "function" => Ok(Self::Function),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceChatCompletionToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceChatCompletionToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004216`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceClick {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceClickType,
    #[serde(rename = "button")]
    pub button: GatewayInferenceClickButton,
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceClick {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "button", "x", "y"];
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
        map.serialize_entry("button", &self.button)?;
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceClick {
    pub fn builder() -> GatewayInferenceClickBuilder {
        GatewayInferenceClickBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004216";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceClickBuilder {
    r#type: Option<GatewayInferenceClickType>,
    button: Option<GatewayInferenceClickButton>,
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceClickBuilder {
    pub fn r#type(mut self, value: GatewayInferenceClickType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn button(mut self, value: GatewayInferenceClickButton) -> Self {
        self.button = Some(value);
        self
    }
    pub fn x(mut self, value: FiniteNumber) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceClick> {
        Ok(GatewayInferenceClick {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            button: self
                .button
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceClick> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceClick::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceClickBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceClickBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceClick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceClick([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004220`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceClickButton {
    Left,
    Right,
    Wheel,
    Back,
    Forward,
    Unknown(String),
}
impl GatewayInferenceClickButton {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Wheel => "wheel",
            Self::Back => "back",
            Self::Forward => "forward",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceClickButton {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceClickButton {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "left" => Self::Left,
            "right" => Self::Right,
            "wheel" => Self::Wheel,
            "back" => Self::Back,
            "forward" => Self::Forward,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceClickButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceClickButton([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004219`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceClickType {
    Click,
}
impl GatewayInferenceClickType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Click => "click",
        }
    }
}
impl Serialize for GatewayInferenceClickType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceClickType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "click" => Ok(Self::Click),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceClickType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceClickType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004376`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCodeInterpreterFileOutput {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceCodeInterpreterFileOutputType,
    #[serde(rename = "files")]
    pub files: Vec<GatewayInferenceCodeInterpreterFileOutputFilesItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCodeInterpreterFileOutput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "files"];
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
        map.serialize_entry("files", &self.files)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCodeInterpreterFileOutput {
    pub fn builder() -> GatewayInferenceCodeInterpreterFileOutputBuilder {
        GatewayInferenceCodeInterpreterFileOutputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004376";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCodeInterpreterFileOutputBuilder {
    r#type: Option<GatewayInferenceCodeInterpreterFileOutputType>,
    files: Option<Vec<GatewayInferenceCodeInterpreterFileOutputFilesItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCodeInterpreterFileOutputBuilder {
    pub fn r#type(mut self, value: GatewayInferenceCodeInterpreterFileOutputType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn files(mut self, value: Vec<GatewayInferenceCodeInterpreterFileOutputFilesItem>) -> Self {
        self.files = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCodeInterpreterFileOutput> {
        Ok(GatewayInferenceCodeInterpreterFileOutput {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            files: self
                .files
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCodeInterpreterFileOutput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCodeInterpreterFileOutput::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterFileOutputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterFileOutputBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterFileOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterFileOutput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004381`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCodeInterpreterFileOutputFilesItem {
    #[serde(rename = "mime_type")]
    pub mime_type: String,
    #[serde(rename = "file_id")]
    pub file_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCodeInterpreterFileOutputFilesItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["mime_type", "file_id"];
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
        map.serialize_entry("mime_type", &self.mime_type)?;
        map.serialize_entry("file_id", &self.file_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCodeInterpreterFileOutputFilesItem {
    pub fn builder() -> GatewayInferenceCodeInterpreterFileOutputFilesItemBuilder {
        GatewayInferenceCodeInterpreterFileOutputFilesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004381";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCodeInterpreterFileOutputFilesItemBuilder {
    mime_type: Option<String>,
    file_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCodeInterpreterFileOutputFilesItemBuilder {
    pub fn mime_type(mut self, value: String) -> Self {
        self.mime_type = Some(value);
        self
    }
    pub fn file_id(mut self, value: String) -> Self {
        self.file_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCodeInterpreterFileOutputFilesItem> {
        Ok(GatewayInferenceCodeInterpreterFileOutputFilesItem {
            mime_type: self
                .mime_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_id: self
                .file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCodeInterpreterFileOutputFilesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCodeInterpreterFileOutputFilesItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterFileOutputFilesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterFileOutputFilesItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterFileOutputFilesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterFileOutputFilesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004379`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCodeInterpreterFileOutputType {
    Files,
}
impl GatewayInferenceCodeInterpreterFileOutputType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Files => "files",
        }
    }
}
impl Serialize for GatewayInferenceCodeInterpreterFileOutputType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCodeInterpreterFileOutputType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "files" => Ok(Self::Files),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterFileOutputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterFileOutputType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004371`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCodeInterpreterTextOutput {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceCodeInterpreterTextOutputType,
    #[serde(rename = "logs")]
    pub logs: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCodeInterpreterTextOutput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "logs"];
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
        map.serialize_entry("logs", &self.logs)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCodeInterpreterTextOutput {
    pub fn builder() -> GatewayInferenceCodeInterpreterTextOutputBuilder {
        GatewayInferenceCodeInterpreterTextOutputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004371";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCodeInterpreterTextOutputBuilder {
    r#type: Option<GatewayInferenceCodeInterpreterTextOutputType>,
    logs: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCodeInterpreterTextOutputBuilder {
    pub fn r#type(mut self, value: GatewayInferenceCodeInterpreterTextOutputType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn logs(mut self, value: String) -> Self {
        self.logs = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCodeInterpreterTextOutput> {
        Ok(GatewayInferenceCodeInterpreterTextOutput {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            logs: self
                .logs
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCodeInterpreterTextOutput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCodeInterpreterTextOutput::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterTextOutputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterTextOutputBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterTextOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterTextOutput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004374`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCodeInterpreterTextOutputType {
    Logs,
}
impl GatewayInferenceCodeInterpreterTextOutputType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Logs => "logs",
        }
    }
}
impl Serialize for GatewayInferenceCodeInterpreterTextOutputType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCodeInterpreterTextOutputType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "logs" => Ok(Self::Logs),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterTextOutputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterTextOutputType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004358`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCodeInterpreterToolCall {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceCodeInterpreterToolCallType,
    #[serde(rename = "code")]
    pub code: String,
    #[serde(rename = "status")]
    pub status: GatewayInferenceCodeInterpreterToolCallStatus,
    #[serde(rename = "results")]
    pub results: Vec<GatewayInferenceCodeInterpreterToolOutput>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCodeInterpreterToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "code", "status", "results"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("code", &self.code)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("results", &self.results)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCodeInterpreterToolCall {
    pub fn builder() -> GatewayInferenceCodeInterpreterToolCallBuilder {
        GatewayInferenceCodeInterpreterToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004358";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCodeInterpreterToolCallBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceCodeInterpreterToolCallType>,
    code: Option<String>,
    status: Option<GatewayInferenceCodeInterpreterToolCallStatus>,
    results: Option<Vec<GatewayInferenceCodeInterpreterToolOutput>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCodeInterpreterToolCallBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceCodeInterpreterToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceCodeInterpreterToolCallStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn results(mut self, value: Vec<GatewayInferenceCodeInterpreterToolOutput>) -> Self {
        self.results = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCodeInterpreterToolCall> {
        Ok(GatewayInferenceCodeInterpreterToolCall {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            results: self
                .results
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCodeInterpreterToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCodeInterpreterToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004364`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCodeInterpreterToolCallStatus {
    InProgress,
    Interpreting,
    Completed,
    Unknown(String),
}
impl GatewayInferenceCodeInterpreterToolCallStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Interpreting => "interpreting",
            Self::Completed => "completed",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceCodeInterpreterToolCallStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCodeInterpreterToolCallStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "interpreting" => Self::Interpreting,
            "completed" => Self::Completed,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterToolCallStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004362`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCodeInterpreterToolCallType {
    CodeInterpreterCall,
}
impl GatewayInferenceCodeInterpreterToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CodeInterpreterCall => "code_interpreter_call",
        }
    }
}
impl Serialize for GatewayInferenceCodeInterpreterToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCodeInterpreterToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "code_interpreter_call" => Ok(Self::CodeInterpreterCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceCodeInterpreterToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004369`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCodeInterpreterToolOutput {
    Variant1(GatewayInferenceCodeInterpreterTextOutput),
    Variant2(GatewayInferenceCodeInterpreterFileOutput),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCodeInterpreterToolOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCodeInterpreterToolOutput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003958`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceComparisonFilter {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceComparisonFilterType,
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "value")]
    pub value: GatewayInferenceComparisonFilterValue,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceComparisonFilter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "key", "value"];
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
        map.serialize_entry("key", &self.key)?;
        map.serialize_entry("value", &self.value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceComparisonFilter {
    pub fn builder() -> GatewayInferenceComparisonFilterBuilder {
        GatewayInferenceComparisonFilterBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003958";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceComparisonFilterBuilder {
    r#type: Option<GatewayInferenceComparisonFilterType>,
    key: Option<String>,
    value: Option<GatewayInferenceComparisonFilterValue>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceComparisonFilterBuilder {
    pub fn r#type(mut self, value: GatewayInferenceComparisonFilterType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn value(mut self, value: GatewayInferenceComparisonFilterValue) -> Self {
        self.value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceComparisonFilter> {
        Ok(GatewayInferenceComparisonFilter {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self
                .value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceComparisonFilter> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceComparisonFilter::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceComparisonFilterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComparisonFilterBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceComparisonFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComparisonFilter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003961`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceComparisonFilterType {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    Unknown(String),
}
impl GatewayInferenceComparisonFilterType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Gt => "gt",
            Self::Gte => "gte",
            Self::Lt => "lt",
            Self::Lte => "lte",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceComparisonFilterType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceComparisonFilterType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "eq" => Self::Eq,
            "ne" => Self::Ne,
            "gt" => Self::Gt,
            "gte" => Self::Gte,
            "lt" => Self::Lt,
            "lte" => Self::Lte,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceComparisonFilterType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComparisonFilterType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003969`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceComparisonFilterValue {
    Variant1(String),
    Variant2(GatewayInferenceComparisonFilterValueVariant2),
    Variant3(bool),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceComparisonFilterValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComparisonFilterValue([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003971`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayInferenceComparisonFilterValueVariant2(FiniteNumber);
impl GatewayInferenceComparisonFilterValueVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s003971",
            serde_json::to_value(&value)
                .map_err(|_| crate::Error::new(crate::ErrorKind::Validation))?,
            crate::validation::Mode::Response,
        )?;
        Ok(Self(value))
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceComparisonFilterValueVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayInferenceComparisonFilterValueVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComparisonFilterValueVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002202`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCompletionUsage {
    #[serde(rename = "completion_tokens")]
    pub completion_tokens: FiniteNumber,
    #[serde(rename = "prompt_tokens")]
    pub prompt_tokens: FiniteNumber,
    #[serde(rename = "total_tokens")]
    pub total_tokens: FiniteNumber,
    #[serde(rename = "completion_tokens_details", default)]
    pub completion_tokens_details: Patch<GatewayInferenceCompletionUsageCompletionTokensDetails>,
    #[serde(rename = "prompt_tokens_details", default)]
    pub prompt_tokens_details: Patch<GatewayInferenceCompletionUsagePromptTokensDetails>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCompletionUsage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "completion_tokens",
            "prompt_tokens",
            "total_tokens",
            "completion_tokens_details",
            "prompt_tokens_details",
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
        map.serialize_entry("completion_tokens", &self.completion_tokens)?;
        map.serialize_entry("prompt_tokens", &self.prompt_tokens)?;
        map.serialize_entry("total_tokens", &self.total_tokens)?;
        if !self.completion_tokens_details.is_unset() {
            map.serialize_entry("completion_tokens_details", &self.completion_tokens_details)?;
        }
        if !self.prompt_tokens_details.is_unset() {
            map.serialize_entry("prompt_tokens_details", &self.prompt_tokens_details)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCompletionUsage {
    pub fn builder() -> GatewayInferenceCompletionUsageBuilder {
        GatewayInferenceCompletionUsageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002202";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCompletionUsageBuilder {
    completion_tokens: Option<FiniteNumber>,
    prompt_tokens: Option<FiniteNumber>,
    total_tokens: Option<FiniteNumber>,
    completion_tokens_details: Patch<GatewayInferenceCompletionUsageCompletionTokensDetails>,
    prompt_tokens_details: Patch<GatewayInferenceCompletionUsagePromptTokensDetails>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCompletionUsageBuilder {
    pub fn completion_tokens(mut self, value: FiniteNumber) -> Self {
        self.completion_tokens = Some(value);
        self
    }
    pub fn prompt_tokens(mut self, value: FiniteNumber) -> Self {
        self.prompt_tokens = Some(value);
        self
    }
    pub fn total_tokens(mut self, value: FiniteNumber) -> Self {
        self.total_tokens = Some(value);
        self
    }
    pub fn completion_tokens_details(
        mut self,
        value: Patch<GatewayInferenceCompletionUsageCompletionTokensDetails>,
    ) -> Self {
        self.completion_tokens_details = value;
        self
    }
    pub fn prompt_tokens_details(
        mut self,
        value: Patch<GatewayInferenceCompletionUsagePromptTokensDetails>,
    ) -> Self {
        self.prompt_tokens_details = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCompletionUsage> {
        Ok(GatewayInferenceCompletionUsage {
            completion_tokens: self
                .completion_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_tokens: self
                .prompt_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_tokens: self
                .total_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            completion_tokens_details: self.completion_tokens_details,
            prompt_tokens_details: self.prompt_tokens_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCompletionUsage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCompletionUsage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCompletionUsageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompletionUsageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCompletionUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompletionUsage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002210`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCompletionUsageCompletionTokensDetails {
    #[serde(rename = "reasoning_tokens", default)]
    pub reasoning_tokens: Optional<FiniteNumber>,
    #[serde(rename = "accepted_prediction_tokens", default)]
    pub accepted_prediction_tokens: Optional<FiniteNumber>,
    #[serde(rename = "rejected_prediction_tokens", default)]
    pub rejected_prediction_tokens: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCompletionUsageCompletionTokensDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "reasoning_tokens",
            "accepted_prediction_tokens",
            "rejected_prediction_tokens",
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
        if !self.reasoning_tokens.is_unset() {
            map.serialize_entry("reasoning_tokens", &self.reasoning_tokens)?;
        }
        if !self.accepted_prediction_tokens.is_unset() {
            map.serialize_entry(
                "accepted_prediction_tokens",
                &self.accepted_prediction_tokens,
            )?;
        }
        if !self.rejected_prediction_tokens.is_unset() {
            map.serialize_entry(
                "rejected_prediction_tokens",
                &self.rejected_prediction_tokens,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCompletionUsageCompletionTokensDetails {
    pub fn builder() -> GatewayInferenceCompletionUsageCompletionTokensDetailsBuilder {
        GatewayInferenceCompletionUsageCompletionTokensDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002210";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCompletionUsageCompletionTokensDetailsBuilder {
    reasoning_tokens: Optional<FiniteNumber>,
    accepted_prediction_tokens: Optional<FiniteNumber>,
    rejected_prediction_tokens: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCompletionUsageCompletionTokensDetailsBuilder {
    pub fn reasoning_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.reasoning_tokens = value;
        self
    }
    pub fn accepted_prediction_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.accepted_prediction_tokens = value;
        self
    }
    pub fn rejected_prediction_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.rejected_prediction_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCompletionUsageCompletionTokensDetails> {
        Ok(GatewayInferenceCompletionUsageCompletionTokensDetails {
            reasoning_tokens: self.reasoning_tokens,
            accepted_prediction_tokens: self.accepted_prediction_tokens,
            rejected_prediction_tokens: self.rejected_prediction_tokens,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCompletionUsageCompletionTokensDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCompletionUsageCompletionTokensDetails::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCompletionUsageCompletionTokensDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompletionUsageCompletionTokensDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCompletionUsageCompletionTokensDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompletionUsageCompletionTokensDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002220`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCompletionUsagePromptTokensDetails {
    #[serde(rename = "cached_tokens", default)]
    pub cached_tokens: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCompletionUsagePromptTokensDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["cached_tokens"];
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
        if !self.cached_tokens.is_unset() {
            map.serialize_entry("cached_tokens", &self.cached_tokens)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCompletionUsagePromptTokensDetails {
    pub fn builder() -> GatewayInferenceCompletionUsagePromptTokensDetailsBuilder {
        GatewayInferenceCompletionUsagePromptTokensDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002220";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCompletionUsagePromptTokensDetailsBuilder {
    cached_tokens: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCompletionUsagePromptTokensDetailsBuilder {
    pub fn cached_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.cached_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCompletionUsagePromptTokensDetails> {
        Ok(GatewayInferenceCompletionUsagePromptTokensDetails {
            cached_tokens: self.cached_tokens,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCompletionUsagePromptTokensDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCompletionUsagePromptTokensDetails::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCompletionUsagePromptTokensDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompletionUsagePromptTokensDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCompletionUsagePromptTokensDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompletionUsagePromptTokensDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003973`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCompoundFilter {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceCompoundFilterType,
    #[serde(rename = "filters")]
    pub filters: Vec<GatewayInferenceCompoundFilterFiltersItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCompoundFilter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "filters"];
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
        map.serialize_entry("filters", &self.filters)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCompoundFilter {
    pub fn builder() -> GatewayInferenceCompoundFilterBuilder {
        GatewayInferenceCompoundFilterBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003973";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCompoundFilterBuilder {
    r#type: Option<GatewayInferenceCompoundFilterType>,
    filters: Option<Vec<GatewayInferenceCompoundFilterFiltersItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCompoundFilterBuilder {
    pub fn r#type(mut self, value: GatewayInferenceCompoundFilterType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn filters(mut self, value: Vec<GatewayInferenceCompoundFilterFiltersItem>) -> Self {
        self.filters = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCompoundFilter> {
        Ok(GatewayInferenceCompoundFilter {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            filters: self
                .filters
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCompoundFilter> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCompoundFilter::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCompoundFilterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompoundFilterBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCompoundFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompoundFilter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003980`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCompoundFilterFiltersItem {
    Variant1(GatewayInferenceComparisonFilter),
    Variant2(GatewayInferenceCompoundFilterFiltersItemVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCompoundFilterFiltersItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompoundFilterFiltersItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003981`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCompoundFilterFiltersItemVariant2 {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCompoundFilterFiltersItemVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCompoundFilterFiltersItemVariant2 {
    pub fn builder() -> GatewayInferenceCompoundFilterFiltersItemVariant2Builder {
        GatewayInferenceCompoundFilterFiltersItemVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s003981";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCompoundFilterFiltersItemVariant2Builder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCompoundFilterFiltersItemVariant2Builder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCompoundFilterFiltersItemVariant2> {
        Ok(GatewayInferenceCompoundFilterFiltersItemVariant2 {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCompoundFilterFiltersItemVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCompoundFilterFiltersItemVariant2::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCompoundFilterFiltersItemVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompoundFilterFiltersItemVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCompoundFilterFiltersItemVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompoundFilterFiltersItemVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003976`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCompoundFilterType {
    And,
    Or,
    Unknown(String),
}
impl GatewayInferenceCompoundFilterType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::And => "and",
            Self::Or => "or",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceCompoundFilterType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCompoundFilterType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "and" => Self::And,
            "or" => Self::Or,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceCompoundFilterType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCompoundFilterType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004214`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceComputerAction {
    Variant1(GatewayInferenceClick),
    Variant2(GatewayInferenceDoubleClick),
    Variant3(GatewayInferenceDrag),
    Variant4(GatewayInferenceKeyPress),
    Variant5(GatewayInferenceMove),
    Variant6(GatewayInferenceScreenshot),
    Variant7(GatewayInferenceScroll),
    Variant8(GatewayInferenceType),
    Variant9(GatewayInferenceWait),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceComputerAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerAction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005336`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceComputerScreenshotImage {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceComputerScreenshotImageType,
    #[serde(rename = "image_url", default)]
    pub image_url: Optional<String>,
    #[serde(rename = "file_id", default)]
    pub file_id: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceComputerScreenshotImage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "image_url", "file_id"];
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
        if !self.image_url.is_unset() {
            map.serialize_entry("image_url", &self.image_url)?;
        }
        if !self.file_id.is_unset() {
            map.serialize_entry("file_id", &self.file_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceComputerScreenshotImage {
    pub fn builder() -> GatewayInferenceComputerScreenshotImageBuilder {
        GatewayInferenceComputerScreenshotImageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005336";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceComputerScreenshotImageBuilder {
    r#type: Option<GatewayInferenceComputerScreenshotImageType>,
    image_url: Optional<String>,
    file_id: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceComputerScreenshotImageBuilder {
    pub fn r#type(mut self, value: GatewayInferenceComputerScreenshotImageType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn image_url(mut self, value: Optional<String>) -> Self {
        self.image_url = value;
        self
    }
    pub fn file_id(mut self, value: Optional<String>) -> Self {
        self.file_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceComputerScreenshotImage> {
        Ok(GatewayInferenceComputerScreenshotImage {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            image_url: self.image_url,
            file_id: self.file_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceComputerScreenshotImage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceComputerScreenshotImage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceComputerScreenshotImageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerScreenshotImageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceComputerScreenshotImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerScreenshotImage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005339`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceComputerScreenshotImageType {
    ComputerScreenshot,
}
impl GatewayInferenceComputerScreenshotImageType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerScreenshot => "computer_screenshot",
        }
    }
}
impl Serialize for GatewayInferenceComputerScreenshotImageType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceComputerScreenshotImageType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "computer_screenshot" => Ok(Self::ComputerScreenshot),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceComputerScreenshotImageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerScreenshotImageType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004003`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceComputerTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceComputerToolType,
    #[serde(rename = "display_width")]
    pub display_width: FiniteNumber,
    #[serde(rename = "display_height")]
    pub display_height: FiniteNumber,
    #[serde(rename = "environment")]
    pub environment: GatewayInferenceComputerToolEnvironment,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceComputerTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "display_width", "display_height", "environment"];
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
        map.serialize_entry("display_width", &self.display_width)?;
        map.serialize_entry("display_height", &self.display_height)?;
        map.serialize_entry("environment", &self.environment)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceComputerTool {
    pub fn builder() -> GatewayInferenceComputerToolBuilder {
        GatewayInferenceComputerToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004003";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceComputerToolBuilder {
    r#type: Option<GatewayInferenceComputerToolType>,
    display_width: Option<FiniteNumber>,
    display_height: Option<FiniteNumber>,
    environment: Option<GatewayInferenceComputerToolEnvironment>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceComputerToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceComputerToolType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn display_width(mut self, value: FiniteNumber) -> Self {
        self.display_width = Some(value);
        self
    }
    pub fn display_height(mut self, value: FiniteNumber) -> Self {
        self.display_height = Some(value);
        self
    }
    pub fn environment(mut self, value: GatewayInferenceComputerToolEnvironment) -> Self {
        self.environment = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceComputerTool> {
        Ok(GatewayInferenceComputerTool {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_width: self
                .display_width
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_height: self
                .display_height
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            environment: self
                .environment
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceComputerTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceComputerTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceComputerToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceComputerTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004208`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceComputerToolCall {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceComputerToolCallType,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "call_id")]
    pub call_id: String,
    #[serde(rename = "action")]
    pub action: GatewayInferenceComputerAction,
    #[serde(rename = "pending_safety_checks")]
    pub pending_safety_checks: Vec<GatewayInferenceComputerToolCallSafetyCheck>,
    #[serde(rename = "status")]
    pub status: GatewayInferenceComputerToolCallStatus,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceComputerToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "id",
            "call_id",
            "action",
            "pending_safety_checks",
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("call_id", &self.call_id)?;
        map.serialize_entry("action", &self.action)?;
        map.serialize_entry("pending_safety_checks", &self.pending_safety_checks)?;
        map.serialize_entry("status", &self.status)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceComputerToolCall {
    pub fn builder() -> GatewayInferenceComputerToolCallBuilder {
        GatewayInferenceComputerToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004208";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceComputerToolCallBuilder {
    r#type: Option<GatewayInferenceComputerToolCallType>,
    id: Option<String>,
    call_id: Option<String>,
    action: Option<GatewayInferenceComputerAction>,
    pending_safety_checks: Option<Vec<GatewayInferenceComputerToolCallSafetyCheck>>,
    status: Option<GatewayInferenceComputerToolCallStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceComputerToolCallBuilder {
    pub fn r#type(mut self, value: GatewayInferenceComputerToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn call_id(mut self, value: String) -> Self {
        self.call_id = Some(value);
        self
    }
    pub fn action(mut self, value: GatewayInferenceComputerAction) -> Self {
        self.action = Some(value);
        self
    }
    pub fn pending_safety_checks(
        mut self,
        value: Vec<GatewayInferenceComputerToolCallSafetyCheck>,
    ) -> Self {
        self.pending_safety_checks = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceComputerToolCallStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceComputerToolCall> {
        Ok(GatewayInferenceComputerToolCall {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            call_id: self
                .call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            pending_safety_checks: self
                .pending_safety_checks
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
    ) -> crate::Result<GatewayInferenceComputerToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceComputerToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005328`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceComputerToolCallOutputResource {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceComputerToolCallOutputResourceType,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "call_id")]
    pub call_id: String,
    #[serde(rename = "acknowledged_safety_checks", default)]
    pub acknowledged_safety_checks: Optional<Vec<GatewayInferenceComputerToolCallSafetyCheck>>,
    #[serde(rename = "output")]
    pub output: GatewayInferenceComputerScreenshotImage,
    #[serde(rename = "status", default)]
    pub status: Optional<GatewayInferenceComputerToolCallOutputResourceStatus>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceComputerToolCallOutputResource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "id",
            "call_id",
            "acknowledged_safety_checks",
            "output",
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("call_id", &self.call_id)?;
        if !self.acknowledged_safety_checks.is_unset() {
            map.serialize_entry(
                "acknowledged_safety_checks",
                &self.acknowledged_safety_checks,
            )?;
        }
        map.serialize_entry("output", &self.output)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceComputerToolCallOutputResource {
    pub fn builder() -> GatewayInferenceComputerToolCallOutputResourceBuilder {
        GatewayInferenceComputerToolCallOutputResourceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005328";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceComputerToolCallOutputResourceBuilder {
    r#type: Option<GatewayInferenceComputerToolCallOutputResourceType>,
    id: Option<String>,
    call_id: Option<String>,
    acknowledged_safety_checks: Optional<Vec<GatewayInferenceComputerToolCallSafetyCheck>>,
    output: Option<GatewayInferenceComputerScreenshotImage>,
    status: Optional<GatewayInferenceComputerToolCallOutputResourceStatus>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceComputerToolCallOutputResourceBuilder {
    pub fn r#type(mut self, value: GatewayInferenceComputerToolCallOutputResourceType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn call_id(mut self, value: String) -> Self {
        self.call_id = Some(value);
        self
    }
    pub fn acknowledged_safety_checks(
        mut self,
        value: Optional<Vec<GatewayInferenceComputerToolCallSafetyCheck>>,
    ) -> Self {
        self.acknowledged_safety_checks = value;
        self
    }
    pub fn output(mut self, value: GatewayInferenceComputerScreenshotImage) -> Self {
        self.output = Some(value);
        self
    }
    pub fn status(
        mut self,
        value: Optional<GatewayInferenceComputerToolCallOutputResourceStatus>,
    ) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceComputerToolCallOutputResource> {
        Ok(GatewayInferenceComputerToolCallOutputResource {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            call_id: self
                .call_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            acknowledged_safety_checks: self.acknowledged_safety_checks,
            output: self
                .output
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceComputerToolCallOutputResource> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceComputerToolCallOutputResource::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCallOutputResourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCallOutputResourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCallOutputResource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCallOutputResource([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005345`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceComputerToolCallOutputResourceStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceComputerToolCallOutputResourceStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceComputerToolCallOutputResourceStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceComputerToolCallOutputResourceStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCallOutputResourceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCallOutputResourceStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005331`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceComputerToolCallOutputResourceType {
    ComputerCallOutput,
}
impl GatewayInferenceComputerToolCallOutputResourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerCallOutput => "computer_call_output",
        }
    }
}
impl Serialize for GatewayInferenceComputerToolCallOutputResourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceComputerToolCallOutputResourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "computer_call_output" => Ok(Self::ComputerCallOutput),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCallOutputResourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCallOutputResourceType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004278`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceComputerToolCallSafetyCheck {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "code")]
    pub code: String,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceComputerToolCallSafetyCheck {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "code", "message"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("code", &self.code)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceComputerToolCallSafetyCheck {
    pub fn builder() -> GatewayInferenceComputerToolCallSafetyCheckBuilder {
        GatewayInferenceComputerToolCallSafetyCheckBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004278";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceComputerToolCallSafetyCheckBuilder {
    id: Option<String>,
    code: Option<String>,
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceComputerToolCallSafetyCheckBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
        self
    }
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceComputerToolCallSafetyCheck> {
        Ok(GatewayInferenceComputerToolCallSafetyCheck {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceComputerToolCallSafetyCheck> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceComputerToolCallSafetyCheck::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCallSafetyCheckBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCallSafetyCheckBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCallSafetyCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCallSafetyCheck([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004284`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceComputerToolCallStatus {
    InProgress,
    Completed,
    Incomplete,
    Unknown(String),
}
impl GatewayInferenceComputerToolCallStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Incomplete => "incomplete",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceComputerToolCallStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceComputerToolCallStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "in_progress" => Self::InProgress,
            "completed" => Self::Completed,
            "incomplete" => Self::Incomplete,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCallStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCallStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004211`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceComputerToolCallType {
    ComputerCall,
}
impl GatewayInferenceComputerToolCallType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerCall => "computer_call",
        }
    }
}
impl Serialize for GatewayInferenceComputerToolCallType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceComputerToolCallType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "computer_call" => Ok(Self::ComputerCall),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceComputerToolCallType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolCallType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004009`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceComputerToolEnvironment {
    Mac,
    Windows,
    Ubuntu,
    Browser,
    Unknown(String),
}
impl GatewayInferenceComputerToolEnvironment {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Mac => "mac",
            Self::Windows => "windows",
            Self::Ubuntu => "ubuntu",
            Self::Browser => "browser",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceComputerToolEnvironment {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceComputerToolEnvironment {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "mac" => Self::Mac,
            "windows" => Self::Windows,
            "ubuntu" => Self::Ubuntu,
            "browser" => Self::Browser,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceComputerToolEnvironment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolEnvironment([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004006`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceComputerToolType {
    ComputerUsePreview,
}
impl GatewayInferenceComputerToolType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ComputerUsePreview => "computer_use_preview",
        }
    }
}
impl Serialize for GatewayInferenceComputerToolType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceComputerToolType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "computer_use_preview" => Ok(Self::ComputerUsePreview),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceComputerToolType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceComputerToolType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004239`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCoordinate {
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCoordinate {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["x", "y"];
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
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCoordinate {
    pub fn builder() -> GatewayInferenceCoordinateBuilder {
        GatewayInferenceCoordinateBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004239";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCoordinateBuilder {
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCoordinateBuilder {
    pub fn x(mut self, value: FiniteNumber) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCoordinate> {
        Ok(GatewayInferenceCoordinate {
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCoordinate> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCoordinate::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCoordinateBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCoordinateBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCoordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCoordinate([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002916`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionRequest {
    #[serde(rename = "messages")]
    pub messages: Vec<GatewayInferenceChatCompletionRequestMessage>,
    #[serde(rename = "model")]
    pub model: GatewayInferenceCreateChatCompletionRequestModel,
    #[serde(rename = "frequency_penalty", default)]
    pub frequency_penalty: Patch<FiniteNumber>,
    #[serde(rename = "logit_bias", default)]
    pub logit_bias: Patch<GatewayInferenceCreateChatCompletionRequestLogitBias>,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<bool>,
    #[serde(rename = "top_logprobs", default)]
    pub top_logprobs: Patch<FiniteNumber>,
    #[serde(rename = "max_tokens", default)]
    pub max_tokens: Patch<FiniteNumber>,
    #[serde(rename = "max_completion_tokens", default)]
    pub max_completion_tokens: Patch<FiniteNumber>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "presence_penalty", default)]
    pub presence_penalty: Patch<FiniteNumber>,
    #[serde(rename = "response_format", default)]
    pub response_format: Optional<GatewayInferenceCreateChatCompletionRequestResponseFormat>,
    #[serde(rename = "seed", default)]
    pub seed: Patch<FiniteNumber>,
    #[serde(rename = "stop", default)]
    pub stop: Patch<GatewayInferenceCreateChatCompletionRequestStop>,
    #[serde(rename = "stream", default)]
    pub stream: Patch<bool>,
    #[serde(rename = "stream_options", default)]
    pub stream_options: Patch<GatewayInferenceChatCompletionStreamOptions>,
    #[serde(rename = "thinking", default)]
    pub thinking: Patch<GatewayInferenceCreateChatCompletionRequestThinking>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "tools", default)]
    pub tools: Optional<Vec<GatewayInferenceChatCompletionTool>>,
    #[serde(rename = "tool_choice", default)]
    pub tool_choice: Optional<GatewayInferenceChatCompletionToolChoiceOption>,
    #[serde(rename = "parallel_tool_calls", default)]
    pub parallel_tool_calls: Optional<GatewayInferenceParallelToolCalls>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(rename = "function_call", default)]
    pub function_call: Optional<GatewayInferenceCreateChatCompletionRequestFunctionCall>,
    #[serde(rename = "functions", default)]
    pub functions: Optional<Vec<GatewayInferenceChatCompletionFunctions>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "messages",
            "model",
            "frequency_penalty",
            "logit_bias",
            "logprobs",
            "top_logprobs",
            "max_tokens",
            "max_completion_tokens",
            "n",
            "presence_penalty",
            "response_format",
            "seed",
            "stop",
            "stream",
            "stream_options",
            "thinking",
            "temperature",
            "top_p",
            "tools",
            "tool_choice",
            "parallel_tool_calls",
            "user",
            "function_call",
            "functions",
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
        map.serialize_entry("messages", &self.messages)?;
        map.serialize_entry("model", &self.model)?;
        if !self.frequency_penalty.is_unset() {
            map.serialize_entry("frequency_penalty", &self.frequency_penalty)?;
        }
        if !self.logit_bias.is_unset() {
            map.serialize_entry("logit_bias", &self.logit_bias)?;
        }
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        if !self.top_logprobs.is_unset() {
            map.serialize_entry("top_logprobs", &self.top_logprobs)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.max_completion_tokens.is_unset() {
            map.serialize_entry("max_completion_tokens", &self.max_completion_tokens)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.presence_penalty.is_unset() {
            map.serialize_entry("presence_penalty", &self.presence_penalty)?;
        }
        if !self.response_format.is_unset() {
            map.serialize_entry("response_format", &self.response_format)?;
        }
        if !self.seed.is_unset() {
            map.serialize_entry("seed", &self.seed)?;
        }
        if !self.stop.is_unset() {
            map.serialize_entry("stop", &self.stop)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        if !self.stream_options.is_unset() {
            map.serialize_entry("stream_options", &self.stream_options)?;
        }
        if !self.thinking.is_unset() {
            map.serialize_entry("thinking", &self.thinking)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
        }
        if !self.tools.is_unset() {
            map.serialize_entry("tools", &self.tools)?;
        }
        if !self.tool_choice.is_unset() {
            map.serialize_entry("tool_choice", &self.tool_choice)?;
        }
        if !self.parallel_tool_calls.is_unset() {
            map.serialize_entry("parallel_tool_calls", &self.parallel_tool_calls)?;
        }
        if !self.user.is_unset() {
            map.serialize_entry("user", &self.user)?;
        }
        if !self.function_call.is_unset() {
            map.serialize_entry("function_call", &self.function_call)?;
        }
        if !self.functions.is_unset() {
            map.serialize_entry("functions", &self.functions)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionRequest {
    pub fn builder() -> GatewayInferenceCreateChatCompletionRequestBuilder {
        GatewayInferenceCreateChatCompletionRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002916";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionRequestBuilder {
    messages: Option<Vec<GatewayInferenceChatCompletionRequestMessage>>,
    model: Option<GatewayInferenceCreateChatCompletionRequestModel>,
    frequency_penalty: Patch<FiniteNumber>,
    logit_bias: Patch<GatewayInferenceCreateChatCompletionRequestLogitBias>,
    logprobs: Patch<bool>,
    top_logprobs: Patch<FiniteNumber>,
    max_tokens: Patch<FiniteNumber>,
    max_completion_tokens: Patch<FiniteNumber>,
    n: Patch<FiniteNumber>,
    presence_penalty: Patch<FiniteNumber>,
    response_format: Optional<GatewayInferenceCreateChatCompletionRequestResponseFormat>,
    seed: Patch<FiniteNumber>,
    stop: Patch<GatewayInferenceCreateChatCompletionRequestStop>,
    stream: Patch<bool>,
    stream_options: Patch<GatewayInferenceChatCompletionStreamOptions>,
    thinking: Patch<GatewayInferenceCreateChatCompletionRequestThinking>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    tools: Optional<Vec<GatewayInferenceChatCompletionTool>>,
    tool_choice: Optional<GatewayInferenceChatCompletionToolChoiceOption>,
    parallel_tool_calls: Optional<GatewayInferenceParallelToolCalls>,
    user: Optional<String>,
    function_call: Optional<GatewayInferenceCreateChatCompletionRequestFunctionCall>,
    functions: Optional<Vec<GatewayInferenceChatCompletionFunctions>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionRequestBuilder {
    pub fn messages(mut self, value: Vec<GatewayInferenceChatCompletionRequestMessage>) -> Self {
        self.messages = Some(value);
        self
    }
    pub fn model(mut self, value: GatewayInferenceCreateChatCompletionRequestModel) -> Self {
        self.model = Some(value);
        self
    }
    pub fn frequency_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.frequency_penalty = value;
        self
    }
    pub fn logit_bias(
        mut self,
        value: Patch<GatewayInferenceCreateChatCompletionRequestLogitBias>,
    ) -> Self {
        self.logit_bias = value;
        self
    }
    pub fn logprobs(mut self, value: Patch<bool>) -> Self {
        self.logprobs = value;
        self
    }
    pub fn top_logprobs(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_logprobs = value;
        self
    }
    pub fn max_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn max_completion_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_completion_tokens = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn presence_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.presence_penalty = value;
        self
    }
    pub fn response_format(
        mut self,
        value: Optional<GatewayInferenceCreateChatCompletionRequestResponseFormat>,
    ) -> Self {
        self.response_format = value;
        self
    }
    pub fn seed(mut self, value: Patch<FiniteNumber>) -> Self {
        self.seed = value;
        self
    }
    pub fn stop(mut self, value: Patch<GatewayInferenceCreateChatCompletionRequestStop>) -> Self {
        self.stop = value;
        self
    }
    pub fn stream(mut self, value: Patch<bool>) -> Self {
        self.stream = value;
        self
    }
    pub fn stream_options(
        mut self,
        value: Patch<GatewayInferenceChatCompletionStreamOptions>,
    ) -> Self {
        self.stream_options = value;
        self
    }
    pub fn thinking(
        mut self,
        value: Patch<GatewayInferenceCreateChatCompletionRequestThinking>,
    ) -> Self {
        self.thinking = value;
        self
    }
    pub fn temperature(mut self, value: Patch<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn top_p(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_p = value;
        self
    }
    pub fn tools(mut self, value: Optional<Vec<GatewayInferenceChatCompletionTool>>) -> Self {
        self.tools = value;
        self
    }
    pub fn tool_choice(
        mut self,
        value: Optional<GatewayInferenceChatCompletionToolChoiceOption>,
    ) -> Self {
        self.tool_choice = value;
        self
    }
    pub fn parallel_tool_calls(
        mut self,
        value: Optional<GatewayInferenceParallelToolCalls>,
    ) -> Self {
        self.parallel_tool_calls = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn function_call(
        mut self,
        value: Optional<GatewayInferenceCreateChatCompletionRequestFunctionCall>,
    ) -> Self {
        self.function_call = value;
        self
    }
    pub fn functions(
        mut self,
        value: Optional<Vec<GatewayInferenceChatCompletionFunctions>>,
    ) -> Self {
        self.functions = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateChatCompletionRequest> {
        Ok(GatewayInferenceCreateChatCompletionRequest {
            messages: self
                .messages
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            frequency_penalty: self.frequency_penalty,
            logit_bias: self.logit_bias,
            logprobs: self.logprobs,
            top_logprobs: self.top_logprobs,
            max_tokens: self.max_tokens,
            max_completion_tokens: self.max_completion_tokens,
            n: self.n,
            presence_penalty: self.presence_penalty,
            response_format: self.response_format,
            seed: self.seed,
            stop: self.stop,
            stream: self.stream,
            stream_options: self.stream_options,
            thinking: self.thinking,
            temperature: self.temperature,
            top_p: self.top_p,
            tools: self.tools,
            tool_choice: self.tool_choice,
            parallel_tool_calls: self.parallel_tool_calls,
            user: self.user,
            function_call: self.function_call,
            functions: self.functions,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003145`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionRequestFunctionCall {
    Variant1(GatewayInferenceCreateChatCompletionRequestFunctionCallVariant1),
    Variant2(GatewayInferenceChatCompletionFunctionCallOption),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestFunctionCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestFunctionCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003146`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionRequestFunctionCallVariant1 {
    None,
    Auto,
    Unknown(String),
}
impl GatewayInferenceCreateChatCompletionRequestFunctionCallVariant1 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Auto => "auto",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceCreateChatCompletionRequestFunctionCallVariant1 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateChatCompletionRequestFunctionCallVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "none" => Self::None,
            "auto" => Self::Auto,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestFunctionCallVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestFunctionCallVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003026`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionRequestLogitBias {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionRequestLogitBias {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionRequestLogitBias {
    pub fn builder() -> GatewayInferenceCreateChatCompletionRequestLogitBiasBuilder {
        GatewayInferenceCreateChatCompletionRequestLogitBiasBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003026";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionRequestLogitBiasBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionRequestLogitBiasBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateChatCompletionRequestLogitBias> {
        Ok(GatewayInferenceCreateChatCompletionRequestLogitBias {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionRequestLogitBias> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionRequestLogitBias::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestLogitBiasBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestLogitBiasBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestLogitBias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestLogitBias([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002988`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceCreateChatCompletionRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002990`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionRequestModelVariant2 {
    Gpt5,
    Gpt5Mini,
    Gpt5Nano,
    O4Mini,
    O3,
    O3Mini,
    O1,
    O1Mini,
    Gpt4o,
    Gpt4oMini,
    Gpt4o20240513,
    Gpt4Turbo,
    Gpt4Turbo20240409,
    Gpt40125Preview,
    Gpt4TurboPreview,
    Gpt41106Preview,
    Gpt4VisionPreview,
    Gpt4,
    Gpt40314,
    Gpt40613,
    Gpt432k,
    Gpt432k0314,
    Gpt432k0613,
    Gpt35Turbo,
    Gpt35Turbo16k,
    Gpt35Turbo0301,
    Gpt35Turbo0613,
    Gpt35Turbo1106,
    Gpt35Turbo0125,
    Gpt35Turbo16k0613,
    Unknown(String),
}
impl GatewayInferenceCreateChatCompletionRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpt5 => "gpt-5",
            Self::Gpt5Mini => "gpt-5-mini",
            Self::Gpt5Nano => "gpt-5-nano",
            Self::O4Mini => "o4-mini",
            Self::O3 => "o3",
            Self::O3Mini => "o3-mini",
            Self::O1 => "o1",
            Self::O1Mini => "o1-mini",
            Self::Gpt4o => "gpt-4o",
            Self::Gpt4oMini => "gpt-4o-mini",
            Self::Gpt4o20240513 => "gpt-4o-2024-05-13",
            Self::Gpt4Turbo => "gpt-4-turbo",
            Self::Gpt4Turbo20240409 => "gpt-4-turbo-2024-04-09",
            Self::Gpt40125Preview => "gpt-4-0125-preview",
            Self::Gpt4TurboPreview => "gpt-4-turbo-preview",
            Self::Gpt41106Preview => "gpt-4-1106-preview",
            Self::Gpt4VisionPreview => "gpt-4-vision-preview",
            Self::Gpt4 => "gpt-4",
            Self::Gpt40314 => "gpt-4-0314",
            Self::Gpt40613 => "gpt-4-0613",
            Self::Gpt432k => "gpt-4-32k",
            Self::Gpt432k0314 => "gpt-4-32k-0314",
            Self::Gpt432k0613 => "gpt-4-32k-0613",
            Self::Gpt35Turbo => "gpt-3.5-turbo",
            Self::Gpt35Turbo16k => "gpt-3.5-turbo-16k",
            Self::Gpt35Turbo0301 => "gpt-3.5-turbo-0301",
            Self::Gpt35Turbo0613 => "gpt-3.5-turbo-0613",
            Self::Gpt35Turbo1106 => "gpt-3.5-turbo-1106",
            Self::Gpt35Turbo0125 => "gpt-3.5-turbo-0125",
            Self::Gpt35Turbo16k0613 => "gpt-3.5-turbo-16k-0613",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceCreateChatCompletionRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateChatCompletionRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpt-5" => Self::Gpt5,
            "gpt-5-mini" => Self::Gpt5Mini,
            "gpt-5-nano" => Self::Gpt5Nano,
            "o4-mini" => Self::O4Mini,
            "o3" => Self::O3,
            "o3-mini" => Self::O3Mini,
            "o1" => Self::O1,
            "o1-mini" => Self::O1Mini,
            "gpt-4o" => Self::Gpt4o,
            "gpt-4o-mini" => Self::Gpt4oMini,
            "gpt-4o-2024-05-13" => Self::Gpt4o20240513,
            "gpt-4-turbo" => Self::Gpt4Turbo,
            "gpt-4-turbo-2024-04-09" => Self::Gpt4Turbo20240409,
            "gpt-4-0125-preview" => Self::Gpt40125Preview,
            "gpt-4-turbo-preview" => Self::Gpt4TurboPreview,
            "gpt-4-1106-preview" => Self::Gpt41106Preview,
            "gpt-4-vision-preview" => Self::Gpt4VisionPreview,
            "gpt-4" => Self::Gpt4,
            "gpt-4-0314" => Self::Gpt40314,
            "gpt-4-0613" => Self::Gpt40613,
            "gpt-4-32k" => Self::Gpt432k,
            "gpt-4-32k-0314" => Self::Gpt432k0314,
            "gpt-4-32k-0613" => Self::Gpt432k0613,
            "gpt-3.5-turbo" => Self::Gpt35Turbo,
            "gpt-3.5-turbo-16k" => Self::Gpt35Turbo16k,
            "gpt-3.5-turbo-0301" => Self::Gpt35Turbo0301,
            "gpt-3.5-turbo-0613" => Self::Gpt35Turbo0613,
            "gpt-3.5-turbo-1106" => Self::Gpt35Turbo1106,
            "gpt-3.5-turbo-0125" => Self::Gpt35Turbo0125,
            "gpt-3.5-turbo-16k-0613" => Self::Gpt35Turbo16k0613,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003047`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionRequestResponseFormat {
    Variant1(GatewayInferenceResponseFormatText),
    Variant2(GatewayInferenceResponseFormatJsonSchema),
    Variant3(GatewayInferenceResponseFormatJsonObject),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestResponseFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestResponseFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003076`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionRequestStop {
    Variant1(Nullable<String>),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestStop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestStop([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003093`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionRequestThinking {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceCreateChatCompletionRequestThinkingType,
    #[serde(rename = "budget_tokens", default)]
    pub budget_tokens: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionRequestThinking {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "budget_tokens"];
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
        if !self.budget_tokens.is_unset() {
            map.serialize_entry("budget_tokens", &self.budget_tokens)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionRequestThinking {
    pub fn builder() -> GatewayInferenceCreateChatCompletionRequestThinkingBuilder {
        GatewayInferenceCreateChatCompletionRequestThinkingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003093";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionRequestThinkingBuilder {
    r#type: Option<GatewayInferenceCreateChatCompletionRequestThinkingType>,
    budget_tokens: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionRequestThinkingBuilder {
    pub fn r#type(
        mut self,
        value: GatewayInferenceCreateChatCompletionRequestThinkingType,
    ) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn budget_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.budget_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateChatCompletionRequestThinking> {
        Ok(GatewayInferenceCreateChatCompletionRequestThinking {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            budget_tokens: self.budget_tokens,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionRequestThinking> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionRequestThinking::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestThinkingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestThinkingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestThinking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestThinking([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003095`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionRequestThinkingType {
    Enabled,
    Disabled,
    Unknown(String),
}
impl GatewayInferenceCreateChatCompletionRequestThinkingType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceCreateChatCompletionRequestThinkingType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateChatCompletionRequestThinkingType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "enabled" => Self::Enabled,
            "disabled" => Self::Disabled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionRequestThinkingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionRequestThinkingType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002559`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "choices")]
    pub choices: Vec<GatewayInferenceCreateChatCompletionResponseChoicesItem>,
    #[serde(rename = "created")]
    pub created: FiniteNumber,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "system_fingerprint", default)]
    pub system_fingerprint: Patch<String>,
    #[serde(rename = "object")]
    pub object: GatewayInferenceCreateChatCompletionResponseObject,
    #[serde(rename = "usage", default)]
    pub usage: Optional<GatewayInferenceCompletionUsage>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "choices",
            "created",
            "model",
            "system_fingerprint",
            "object",
            "usage",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("choices", &self.choices)?;
        map.serialize_entry("created", &self.created)?;
        map.serialize_entry("model", &self.model)?;
        if !self.system_fingerprint.is_unset() {
            map.serialize_entry("system_fingerprint", &self.system_fingerprint)?;
        }
        map.serialize_entry("object", &self.object)?;
        if !self.usage.is_unset() {
            map.serialize_entry("usage", &self.usage)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionResponse {
    pub fn builder() -> GatewayInferenceCreateChatCompletionResponseBuilder {
        GatewayInferenceCreateChatCompletionResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002559";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionResponseBuilder {
    id: Option<String>,
    choices: Option<Vec<GatewayInferenceCreateChatCompletionResponseChoicesItem>>,
    created: Option<FiniteNumber>,
    model: Option<String>,
    system_fingerprint: Patch<String>,
    object: Option<GatewayInferenceCreateChatCompletionResponseObject>,
    usage: Optional<GatewayInferenceCompletionUsage>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn choices(
        mut self,
        value: Vec<GatewayInferenceCreateChatCompletionResponseChoicesItem>,
    ) -> Self {
        self.choices = Some(value);
        self
    }
    pub fn created(mut self, value: FiniteNumber) -> Self {
        self.created = Some(value);
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn system_fingerprint(mut self, value: Patch<String>) -> Self {
        self.system_fingerprint = value;
        self
    }
    pub fn object(mut self, value: GatewayInferenceCreateChatCompletionResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn usage(mut self, value: Optional<GatewayInferenceCompletionUsage>) -> Self {
        self.usage = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateChatCompletionResponse> {
        Ok(GatewayInferenceCreateChatCompletionResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            choices: self
                .choices
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created: self
                .created
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            system_fingerprint: self.system_fingerprint,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage: self.usage,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002564`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionResponseChoicesItem {
    #[serde(rename = "finish_reason")]
    pub finish_reason: GatewayInferenceCreateChatCompletionResponseChoicesItemFinishReason,
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(rename = "message")]
    pub message: GatewayInferenceChatCompletionResponseMessage,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionResponseChoicesItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["finish_reason", "index", "message", "logprobs"];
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
        map.serialize_entry("finish_reason", &self.finish_reason)?;
        map.serialize_entry("index", &self.index)?;
        map.serialize_entry("message", &self.message)?;
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionResponseChoicesItem {
    pub fn builder() -> GatewayInferenceCreateChatCompletionResponseChoicesItemBuilder {
        GatewayInferenceCreateChatCompletionResponseChoicesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002564";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionResponseChoicesItemBuilder {
    finish_reason: Option<GatewayInferenceCreateChatCompletionResponseChoicesItemFinishReason>,
    index: Option<FiniteNumber>,
    message: Option<GatewayInferenceChatCompletionResponseMessage>,
    logprobs: Patch<GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionResponseChoicesItemBuilder {
    pub fn finish_reason(
        mut self,
        value: GatewayInferenceCreateChatCompletionResponseChoicesItemFinishReason,
    ) -> Self {
        self.finish_reason = Some(value);
        self
    }
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn message(mut self, value: GatewayInferenceChatCompletionResponseMessage) -> Self {
        self.message = Some(value);
        self
    }
    pub fn logprobs(
        mut self,
        value: Patch<GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs>,
    ) -> Self {
        self.logprobs = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateChatCompletionResponseChoicesItem> {
        Ok(GatewayInferenceCreateChatCompletionResponseChoicesItem {
            finish_reason: self
                .finish_reason
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            logprobs: self.logprobs,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionResponseChoicesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionResponseChoicesItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionResponseChoicesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionResponseChoicesItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionResponseChoicesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionResponseChoicesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002566`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionResponseChoicesItemFinishReason {
    Stop,
    Length,
    ToolCalls,
    ContentFilter,
    FunctionCall,
    Unknown(String),
}
impl GatewayInferenceCreateChatCompletionResponseChoicesItemFinishReason {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stop => "stop",
            Self::Length => "length",
            Self::ToolCalls => "tool_calls",
            Self::ContentFilter => "content_filter",
            Self::FunctionCall => "function_call",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceCreateChatCompletionResponseChoicesItemFinishReason {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateChatCompletionResponseChoicesItemFinishReason {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "stop" => Self::Stop,
            "length" => Self::Length,
            "tool_calls" => Self::ToolCalls,
            "content_filter" => Self::ContentFilter,
            "function_call" => Self::FunctionCall,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionResponseChoicesItemFinishReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateChatCompletionResponseChoicesItemFinishReason([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002618`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs {
    #[serde(rename = "content")]
    pub content: Nullable<Vec<GatewayInferenceChatCompletionTokenLogprob>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content"];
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
        map.serialize_entry("content", &self.content)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs {
    pub fn builder() -> GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobsBuilder {
        GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002618";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobsBuilder {
    content: Option<Nullable<Vec<GatewayInferenceChatCompletionTokenLogprob>>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobsBuilder {
    pub fn content(
        mut self,
        value: Nullable<Vec<GatewayInferenceChatCompletionTokenLogprob>>,
    ) -> Self {
        self.content = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs> {
        Ok(
            GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs {
                content: self
                    .content
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobsBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionResponseChoicesItemLogprobs([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002643`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionResponseObject {
    ChatCompletion,
}
impl GatewayInferenceCreateChatCompletionResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ChatCompletion => "chat.completion",
        }
    }
}
impl Serialize for GatewayInferenceCreateChatCompletionResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateChatCompletionResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "chat.completion" => Ok(Self::ChatCompletion),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002656`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionStreamResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "choices")]
    pub choices: Vec<GatewayInferenceCreateChatCompletionStreamResponseChoicesItem>,
    #[serde(rename = "created")]
    pub created: FiniteNumber,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "system_fingerprint", default)]
    pub system_fingerprint: Patch<String>,
    #[serde(rename = "object")]
    pub object: GatewayInferenceCreateChatCompletionStreamResponseObject,
    #[serde(rename = "usage", default)]
    pub usage: Patch<GatewayInferenceCreateChatCompletionStreamResponseUsage>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionStreamResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "choices",
            "created",
            "model",
            "system_fingerprint",
            "object",
            "usage",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("choices", &self.choices)?;
        map.serialize_entry("created", &self.created)?;
        map.serialize_entry("model", &self.model)?;
        if !self.system_fingerprint.is_unset() {
            map.serialize_entry("system_fingerprint", &self.system_fingerprint)?;
        }
        map.serialize_entry("object", &self.object)?;
        if !self.usage.is_unset() {
            map.serialize_entry("usage", &self.usage)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionStreamResponse {
    pub fn builder() -> GatewayInferenceCreateChatCompletionStreamResponseBuilder {
        GatewayInferenceCreateChatCompletionStreamResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002656";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionStreamResponseBuilder {
    id: Option<String>,
    choices: Option<Vec<GatewayInferenceCreateChatCompletionStreamResponseChoicesItem>>,
    created: Option<FiniteNumber>,
    model: Option<String>,
    system_fingerprint: Patch<String>,
    object: Option<GatewayInferenceCreateChatCompletionStreamResponseObject>,
    usage: Patch<GatewayInferenceCreateChatCompletionStreamResponseUsage>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionStreamResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn choices(
        mut self,
        value: Vec<GatewayInferenceCreateChatCompletionStreamResponseChoicesItem>,
    ) -> Self {
        self.choices = Some(value);
        self
    }
    pub fn created(mut self, value: FiniteNumber) -> Self {
        self.created = Some(value);
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn system_fingerprint(mut self, value: Patch<String>) -> Self {
        self.system_fingerprint = value;
        self
    }
    pub fn object(
        mut self,
        value: GatewayInferenceCreateChatCompletionStreamResponseObject,
    ) -> Self {
        self.object = Some(value);
        self
    }
    pub fn usage(
        mut self,
        value: Patch<GatewayInferenceCreateChatCompletionStreamResponseUsage>,
    ) -> Self {
        self.usage = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateChatCompletionStreamResponse> {
        Ok(GatewayInferenceCreateChatCompletionStreamResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            choices: self
                .choices
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created: self
                .created
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            system_fingerprint: self.system_fingerprint,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage: self.usage,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionStreamResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionStreamResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionStreamResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionStreamResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002661`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionStreamResponseChoicesItem {
    #[serde(rename = "delta")]
    pub delta: GatewayInferenceChatCompletionStreamResponseDelta,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs>,
    #[serde(rename = "finish_reason")]
    pub finish_reason:
        Nullable<GatewayInferenceCreateChatCompletionStreamResponseChoicesItemFinishReason>,
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionStreamResponseChoicesItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["delta", "logprobs", "finish_reason", "index"];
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
        map.serialize_entry("delta", &self.delta)?;
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        map.serialize_entry("finish_reason", &self.finish_reason)?;
        map.serialize_entry("index", &self.index)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionStreamResponseChoicesItem {
    pub fn builder() -> GatewayInferenceCreateChatCompletionStreamResponseChoicesItemBuilder {
        GatewayInferenceCreateChatCompletionStreamResponseChoicesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002661";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionStreamResponseChoicesItemBuilder {
    delta: Option<GatewayInferenceChatCompletionStreamResponseDelta>,
    logprobs: Patch<GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs>,
    finish_reason:
        Option<Nullable<GatewayInferenceCreateChatCompletionStreamResponseChoicesItemFinishReason>>,
    index: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionStreamResponseChoicesItemBuilder {
    pub fn delta(mut self, value: GatewayInferenceChatCompletionStreamResponseDelta) -> Self {
        self.delta = Some(value);
        self
    }
    pub fn logprobs(
        mut self,
        value: Patch<GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs>,
    ) -> Self {
        self.logprobs = value;
        self
    }
    pub fn finish_reason(
        mut self,
        value: Nullable<GatewayInferenceCreateChatCompletionStreamResponseChoicesItemFinishReason>,
    ) -> Self {
        self.finish_reason = Some(value);
        self
    }
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionStreamResponseChoicesItem> {
        Ok(
            GatewayInferenceCreateChatCompletionStreamResponseChoicesItem {
                delta: self
                    .delta
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                logprobs: self.logprobs,
                finish_reason: self
                    .finish_reason
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                index: self
                    .index
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionStreamResponseChoicesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionStreamResponseChoicesItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponseChoicesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateChatCompletionStreamResponseChoicesItemBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponseChoicesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionStreamResponseChoicesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002706`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionStreamResponseChoicesItemFinishReason {
    Stop,
    Length,
    ToolCalls,
    ContentFilter,
    FunctionCall,
    Unknown(String),
}
impl GatewayInferenceCreateChatCompletionStreamResponseChoicesItemFinishReason {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stop => "stop",
            Self::Length => "length",
            Self::ToolCalls => "tool_calls",
            Self::ContentFilter => "content_filter",
            Self::FunctionCall => "function_call",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceCreateChatCompletionStreamResponseChoicesItemFinishReason {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceCreateChatCompletionStreamResponseChoicesItemFinishReason
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "stop" => Self::Stop,
            "length" => Self::Length,
            "tool_calls" => Self::ToolCalls,
            "content_filter" => Self::ContentFilter,
            "function_call" => Self::FunctionCall,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponseChoicesItemFinishReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateChatCompletionStreamResponseChoicesItemFinishReason([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002701`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs {
    #[serde(rename = "content")]
    pub content: Nullable<Vec<GatewayInferenceChatCompletionTokenLogprob>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content"];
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
        map.serialize_entry("content", &self.content)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs {
    pub fn builder() -> GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobsBuilder
    {
        GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002701";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobsBuilder {
    content: Option<Nullable<Vec<GatewayInferenceChatCompletionTokenLogprob>>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobsBuilder {
    pub fn content(
        mut self,
        value: Nullable<Vec<GatewayInferenceChatCompletionTokenLogprob>>,
    ) -> Self {
        self.content = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs> {
        Ok(
            GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs {
                content: self
                    .content
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateChatCompletionStreamResponseChoicesItemLogprobs([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s002718`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateChatCompletionStreamResponseObject {
    ChatCompletionChunk,
}
impl GatewayInferenceCreateChatCompletionStreamResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ChatCompletionChunk => "chat.completion.chunk",
        }
    }
}
impl Serialize for GatewayInferenceCreateChatCompletionStreamResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateChatCompletionStreamResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "chat.completion.chunk" => Ok(Self::ChatCompletionChunk),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionStreamResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002721`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateChatCompletionStreamResponseUsage {
    #[serde(rename = "completion_tokens")]
    pub completion_tokens: FiniteNumber,
    #[serde(rename = "prompt_tokens")]
    pub prompt_tokens: FiniteNumber,
    #[serde(rename = "total_tokens")]
    pub total_tokens: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateChatCompletionStreamResponseUsage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["completion_tokens", "prompt_tokens", "total_tokens"];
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
        map.serialize_entry("completion_tokens", &self.completion_tokens)?;
        map.serialize_entry("prompt_tokens", &self.prompt_tokens)?;
        map.serialize_entry("total_tokens", &self.total_tokens)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateChatCompletionStreamResponseUsage {
    pub fn builder() -> GatewayInferenceCreateChatCompletionStreamResponseUsageBuilder {
        GatewayInferenceCreateChatCompletionStreamResponseUsageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002721";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateChatCompletionStreamResponseUsageBuilder {
    completion_tokens: Option<FiniteNumber>,
    prompt_tokens: Option<FiniteNumber>,
    total_tokens: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateChatCompletionStreamResponseUsageBuilder {
    pub fn completion_tokens(mut self, value: FiniteNumber) -> Self {
        self.completion_tokens = Some(value);
        self
    }
    pub fn prompt_tokens(mut self, value: FiniteNumber) -> Self {
        self.prompt_tokens = Some(value);
        self
    }
    pub fn total_tokens(mut self, value: FiniteNumber) -> Self {
        self.total_tokens = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateChatCompletionStreamResponseUsage> {
        Ok(GatewayInferenceCreateChatCompletionStreamResponseUsage {
            completion_tokens: self
                .completion_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_tokens: self
                .prompt_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_tokens: self
                .total_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateChatCompletionStreamResponseUsage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateChatCompletionStreamResponseUsage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponseUsageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionStreamResponseUsageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateChatCompletionStreamResponseUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateChatCompletionStreamResponseUsage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003162`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateCompletionRequest {
    #[serde(rename = "model")]
    pub model: GatewayInferenceCreateCompletionRequestModel,
    #[serde(rename = "prompt")]
    pub prompt: Nullable<GatewayInferenceCreateCompletionRequestPrompt>,
    #[serde(rename = "best_of", default)]
    pub best_of: Patch<FiniteNumber>,
    #[serde(rename = "echo", default)]
    pub echo: Patch<bool>,
    #[serde(rename = "frequency_penalty", default)]
    pub frequency_penalty: Patch<FiniteNumber>,
    #[serde(rename = "logit_bias", default)]
    pub logit_bias: Patch<GatewayInferenceCreateCompletionRequestLogitBias>,
    #[serde(rename = "logprobs", default)]
    pub logprobs: Patch<FiniteNumber>,
    #[serde(rename = "max_tokens", default)]
    pub max_tokens: Patch<FiniteNumber>,
    #[serde(rename = "n", default)]
    pub n: Patch<FiniteNumber>,
    #[serde(rename = "presence_penalty", default)]
    pub presence_penalty: Patch<FiniteNumber>,
    #[serde(rename = "seed", default)]
    pub seed: Patch<FiniteNumber>,
    #[serde(rename = "stop", default)]
    pub stop: Patch<GatewayInferenceCreateCompletionRequestStop>,
    #[serde(rename = "stream", default)]
    pub stream: Patch<bool>,
    #[serde(rename = "stream_options", default)]
    pub stream_options: Patch<GatewayInferenceChatCompletionStreamOptions>,
    #[serde(rename = "suffix", default)]
    pub suffix: Patch<String>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "user", default)]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateCompletionRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "prompt",
            "best_of",
            "echo",
            "frequency_penalty",
            "logit_bias",
            "logprobs",
            "max_tokens",
            "n",
            "presence_penalty",
            "seed",
            "stop",
            "stream",
            "stream_options",
            "suffix",
            "temperature",
            "top_p",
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
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("prompt", &self.prompt)?;
        if !self.best_of.is_unset() {
            map.serialize_entry("best_of", &self.best_of)?;
        }
        if !self.echo.is_unset() {
            map.serialize_entry("echo", &self.echo)?;
        }
        if !self.frequency_penalty.is_unset() {
            map.serialize_entry("frequency_penalty", &self.frequency_penalty)?;
        }
        if !self.logit_bias.is_unset() {
            map.serialize_entry("logit_bias", &self.logit_bias)?;
        }
        if !self.logprobs.is_unset() {
            map.serialize_entry("logprobs", &self.logprobs)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.n.is_unset() {
            map.serialize_entry("n", &self.n)?;
        }
        if !self.presence_penalty.is_unset() {
            map.serialize_entry("presence_penalty", &self.presence_penalty)?;
        }
        if !self.seed.is_unset() {
            map.serialize_entry("seed", &self.seed)?;
        }
        if !self.stop.is_unset() {
            map.serialize_entry("stop", &self.stop)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        if !self.stream_options.is_unset() {
            map.serialize_entry("stream_options", &self.stream_options)?;
        }
        if !self.suffix.is_unset() {
            map.serialize_entry("suffix", &self.suffix)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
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
impl GatewayInferenceCreateCompletionRequest {
    pub fn builder() -> GatewayInferenceCreateCompletionRequestBuilder {
        GatewayInferenceCreateCompletionRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003162";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateCompletionRequestBuilder {
    model: Option<GatewayInferenceCreateCompletionRequestModel>,
    prompt: Option<Nullable<GatewayInferenceCreateCompletionRequestPrompt>>,
    best_of: Patch<FiniteNumber>,
    echo: Patch<bool>,
    frequency_penalty: Patch<FiniteNumber>,
    logit_bias: Patch<GatewayInferenceCreateCompletionRequestLogitBias>,
    logprobs: Patch<FiniteNumber>,
    max_tokens: Patch<FiniteNumber>,
    n: Patch<FiniteNumber>,
    presence_penalty: Patch<FiniteNumber>,
    seed: Patch<FiniteNumber>,
    stop: Patch<GatewayInferenceCreateCompletionRequestStop>,
    stream: Patch<bool>,
    stream_options: Patch<GatewayInferenceChatCompletionStreamOptions>,
    suffix: Patch<String>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    user: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateCompletionRequestBuilder {
    pub fn model(mut self, value: GatewayInferenceCreateCompletionRequestModel) -> Self {
        self.model = Some(value);
        self
    }
    pub fn prompt(
        mut self,
        value: Nullable<GatewayInferenceCreateCompletionRequestPrompt>,
    ) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn best_of(mut self, value: Patch<FiniteNumber>) -> Self {
        self.best_of = value;
        self
    }
    pub fn echo(mut self, value: Patch<bool>) -> Self {
        self.echo = value;
        self
    }
    pub fn frequency_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.frequency_penalty = value;
        self
    }
    pub fn logit_bias(
        mut self,
        value: Patch<GatewayInferenceCreateCompletionRequestLogitBias>,
    ) -> Self {
        self.logit_bias = value;
        self
    }
    pub fn logprobs(mut self, value: Patch<FiniteNumber>) -> Self {
        self.logprobs = value;
        self
    }
    pub fn max_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn n(mut self, value: Patch<FiniteNumber>) -> Self {
        self.n = value;
        self
    }
    pub fn presence_penalty(mut self, value: Patch<FiniteNumber>) -> Self {
        self.presence_penalty = value;
        self
    }
    pub fn seed(mut self, value: Patch<FiniteNumber>) -> Self {
        self.seed = value;
        self
    }
    pub fn stop(mut self, value: Patch<GatewayInferenceCreateCompletionRequestStop>) -> Self {
        self.stop = value;
        self
    }
    pub fn stream(mut self, value: Patch<bool>) -> Self {
        self.stream = value;
        self
    }
    pub fn stream_options(
        mut self,
        value: Patch<GatewayInferenceChatCompletionStreamOptions>,
    ) -> Self {
        self.stream_options = value;
        self
    }
    pub fn suffix(mut self, value: Patch<String>) -> Self {
        self.suffix = value;
        self
    }
    pub fn temperature(mut self, value: Patch<FiniteNumber>) -> Self {
        self.temperature = value;
        self
    }
    pub fn top_p(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_p = value;
        self
    }
    pub fn user(mut self, value: Optional<String>) -> Self {
        self.user = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateCompletionRequest> {
        Ok(GatewayInferenceCreateCompletionRequest {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            best_of: self.best_of,
            echo: self.echo,
            frequency_penalty: self.frequency_penalty,
            logit_bias: self.logit_bias,
            logprobs: self.logprobs,
            max_tokens: self.max_tokens,
            n: self.n,
            presence_penalty: self.presence_penalty,
            seed: self.seed,
            stop: self.stop,
            stream: self.stream,
            stream_options: self.stream_options,
            suffix: self.suffix,
            temperature: self.temperature,
            top_p: self.top_p,
            user: self.user,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateCompletionRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateCompletionRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003192`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateCompletionRequestLogitBias {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateCompletionRequestLogitBias {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateCompletionRequestLogitBias {
    pub fn builder() -> GatewayInferenceCreateCompletionRequestLogitBiasBuilder {
        GatewayInferenceCreateCompletionRequestLogitBiasBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003192";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateCompletionRequestLogitBiasBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateCompletionRequestLogitBiasBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateCompletionRequestLogitBias> {
        Ok(GatewayInferenceCreateCompletionRequestLogitBias {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateCompletionRequestLogitBias> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateCompletionRequestLogitBias::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionRequestLogitBiasBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionRequestLogitBiasBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionRequestLogitBias {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionRequestLogitBias([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003165`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreateCompletionRequestModel {
    Variant1(String),
    Variant2(GatewayInferenceCreateCompletionRequestModelVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreateCompletionRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionRequestModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003167`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateCompletionRequestModelVariant2 {
    Gpt35TurboInstruct,
    Davinci002,
    Babbage002,
    Unknown(String),
}
impl GatewayInferenceCreateCompletionRequestModelVariant2 {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Gpt35TurboInstruct => "gpt-3.5-turbo-instruct",
            Self::Davinci002 => "davinci-002",
            Self::Babbage002 => "babbage-002",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceCreateCompletionRequestModelVariant2 {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateCompletionRequestModelVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "gpt-3.5-turbo-instruct" => Self::Gpt35TurboInstruct,
            "davinci-002" => Self::Davinci002,
            "babbage-002" => Self::Babbage002,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionRequestModelVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionRequestModelVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003172`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreateCompletionRequestPrompt {
    Variant1(String),
    Variant2(Vec<String>),
    Variant3(Vec<FiniteNumber>),
    Variant4(Vec<Vec<FiniteNumber>>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreateCompletionRequestPrompt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionRequestPrompt([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003211`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreateCompletionRequestStop {
    Variant1(Nullable<String>),
    Variant2(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreateCompletionRequestStop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionRequestStop([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002164`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateCompletionResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "choices")]
    pub choices: Vec<GatewayInferenceCreateCompletionResponseChoicesItem>,
    #[serde(rename = "created")]
    pub created: FiniteNumber,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "system_fingerprint", default)]
    pub system_fingerprint: Patch<String>,
    #[serde(rename = "object")]
    pub object: GatewayInferenceCreateCompletionResponseObject,
    #[serde(rename = "usage", default)]
    pub usage: Patch<GatewayInferenceCompletionUsage>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateCompletionResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "choices",
            "created",
            "model",
            "system_fingerprint",
            "object",
            "usage",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("choices", &self.choices)?;
        map.serialize_entry("created", &self.created)?;
        map.serialize_entry("model", &self.model)?;
        if !self.system_fingerprint.is_unset() {
            map.serialize_entry("system_fingerprint", &self.system_fingerprint)?;
        }
        map.serialize_entry("object", &self.object)?;
        if !self.usage.is_unset() {
            map.serialize_entry("usage", &self.usage)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateCompletionResponse {
    pub fn builder() -> GatewayInferenceCreateCompletionResponseBuilder {
        GatewayInferenceCreateCompletionResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002164";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateCompletionResponseBuilder {
    id: Option<String>,
    choices: Option<Vec<GatewayInferenceCreateCompletionResponseChoicesItem>>,
    created: Option<FiniteNumber>,
    model: Option<String>,
    system_fingerprint: Patch<String>,
    object: Option<GatewayInferenceCreateCompletionResponseObject>,
    usage: Patch<GatewayInferenceCompletionUsage>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateCompletionResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn choices(
        mut self,
        value: Vec<GatewayInferenceCreateCompletionResponseChoicesItem>,
    ) -> Self {
        self.choices = Some(value);
        self
    }
    pub fn created(mut self, value: FiniteNumber) -> Self {
        self.created = Some(value);
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn system_fingerprint(mut self, value: Patch<String>) -> Self {
        self.system_fingerprint = value;
        self
    }
    pub fn object(mut self, value: GatewayInferenceCreateCompletionResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn usage(mut self, value: Patch<GatewayInferenceCompletionUsage>) -> Self {
        self.usage = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateCompletionResponse> {
        Ok(GatewayInferenceCreateCompletionResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            choices: self
                .choices
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created: self
                .created
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            system_fingerprint: self.system_fingerprint,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage: self.usage,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateCompletionResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateCompletionResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002169`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateCompletionResponseChoicesItem {
    #[serde(rename = "finish_reason")]
    pub finish_reason: Nullable<GatewayInferenceCreateCompletionResponseChoicesItemFinishReason>,
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(rename = "logprobs")]
    pub logprobs: Nullable<GatewayInferenceCreateCompletionResponseChoicesItemLogprobs>,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateCompletionResponseChoicesItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["finish_reason", "index", "logprobs", "text"];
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
        map.serialize_entry("finish_reason", &self.finish_reason)?;
        map.serialize_entry("index", &self.index)?;
        map.serialize_entry("logprobs", &self.logprobs)?;
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateCompletionResponseChoicesItem {
    pub fn builder() -> GatewayInferenceCreateCompletionResponseChoicesItemBuilder {
        GatewayInferenceCreateCompletionResponseChoicesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002169";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateCompletionResponseChoicesItemBuilder {
    finish_reason:
        Option<Nullable<GatewayInferenceCreateCompletionResponseChoicesItemFinishReason>>,
    index: Option<FiniteNumber>,
    logprobs: Option<Nullable<GatewayInferenceCreateCompletionResponseChoicesItemLogprobs>>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateCompletionResponseChoicesItemBuilder {
    pub fn finish_reason(
        mut self,
        value: Nullable<GatewayInferenceCreateCompletionResponseChoicesItemFinishReason>,
    ) -> Self {
        self.finish_reason = Some(value);
        self
    }
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn logprobs(
        mut self,
        value: Nullable<GatewayInferenceCreateCompletionResponseChoicesItemLogprobs>,
    ) -> Self {
        self.logprobs = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateCompletionResponseChoicesItem> {
        Ok(GatewayInferenceCreateCompletionResponseChoicesItem {
            finish_reason: self
                .finish_reason
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            logprobs: self
                .logprobs
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateCompletionResponseChoicesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateCompletionResponseChoicesItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionResponseChoicesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionResponseChoicesItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionResponseChoicesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionResponseChoicesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002172`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateCompletionResponseChoicesItemFinishReason {
    Stop,
    Length,
    ContentFilter,
    Unknown(String),
}
impl GatewayInferenceCreateCompletionResponseChoicesItemFinishReason {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stop => "stop",
            Self::Length => "length",
            Self::ContentFilter => "content_filter",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayInferenceCreateCompletionResponseChoicesItemFinishReason {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateCompletionResponseChoicesItemFinishReason {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "stop" => Self::Stop,
            "length" => Self::Length,
            "content_filter" => Self::ContentFilter,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionResponseChoicesItemFinishReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionResponseChoicesItemFinishReason([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002178`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateCompletionResponseChoicesItemLogprobs {
    #[serde(rename = "text_offset", default)]
    pub text_offset: Optional<Vec<FiniteNumber>>,
    #[serde(rename = "token_logprobs", default)]
    pub token_logprobs: Optional<Vec<FiniteNumber>>,
    #[serde(rename = "tokens", default)]
    pub tokens: Optional<Vec<String>>,
    #[serde(rename = "top_logprobs", default)]
    pub top_logprobs:
        Optional<Vec<GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateCompletionResponseChoicesItemLogprobs {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["text_offset", "token_logprobs", "tokens", "top_logprobs"];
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
        if !self.text_offset.is_unset() {
            map.serialize_entry("text_offset", &self.text_offset)?;
        }
        if !self.token_logprobs.is_unset() {
            map.serialize_entry("token_logprobs", &self.token_logprobs)?;
        }
        if !self.tokens.is_unset() {
            map.serialize_entry("tokens", &self.tokens)?;
        }
        if !self.top_logprobs.is_unset() {
            map.serialize_entry("top_logprobs", &self.top_logprobs)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateCompletionResponseChoicesItemLogprobs {
    pub fn builder() -> GatewayInferenceCreateCompletionResponseChoicesItemLogprobsBuilder {
        GatewayInferenceCreateCompletionResponseChoicesItemLogprobsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002178";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateCompletionResponseChoicesItemLogprobsBuilder {
    text_offset: Optional<Vec<FiniteNumber>>,
    token_logprobs: Optional<Vec<FiniteNumber>>,
    tokens: Optional<Vec<String>>,
    top_logprobs:
        Optional<Vec<GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateCompletionResponseChoicesItemLogprobsBuilder {
    pub fn text_offset(mut self, value: Optional<Vec<FiniteNumber>>) -> Self {
        self.text_offset = value;
        self
    }
    pub fn token_logprobs(mut self, value: Optional<Vec<FiniteNumber>>) -> Self {
        self.token_logprobs = value;
        self
    }
    pub fn tokens(mut self, value: Optional<Vec<String>>) -> Self {
        self.tokens = value;
        self
    }
    pub fn top_logprobs(
        mut self,
        value: Optional<
            Vec<GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem>,
        >,
    ) -> Self {
        self.top_logprobs = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceCreateCompletionResponseChoicesItemLogprobs> {
        Ok(
            GatewayInferenceCreateCompletionResponseChoicesItemLogprobs {
                text_offset: self.text_offset,
                token_logprobs: self.token_logprobs,
                tokens: self.tokens,
                top_logprobs: self.top_logprobs,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateCompletionResponseChoicesItemLogprobs> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateCompletionResponseChoicesItemLogprobs::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionResponseChoicesItemLogprobsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateCompletionResponseChoicesItemLogprobsBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionResponseChoicesItemLogprobs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionResponseChoicesItemLogprobs([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002191`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem {
    pub fn builder()
    -> GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItemBuilder {
        GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002191";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItemBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItemBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem>
    {
        Ok(
            GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem>
    {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem::parse(
            value, mode,
        )
    }
}
impl fmt::Debug
    for GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItemBuilder
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionResponseChoicesItemLogprobsTopLogprobsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002199`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateCompletionResponseObject {
    TextCompletion,
}
impl GatewayInferenceCreateCompletionResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::TextCompletion => "text_completion",
        }
    }
}
impl Serialize for GatewayInferenceCreateCompletionResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateCompletionResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "text_completion" => Ok(Self::TextCompletion),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceCreateCompletionResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateCompletionResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003363`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateEmbeddingResponse {
    #[serde(rename = "data")]
    pub data: Vec<GatewayInferenceEmbedding>,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceCreateEmbeddingResponseObject,
    #[serde(rename = "usage")]
    pub usage: GatewayInferenceCreateEmbeddingResponseUsage,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateEmbeddingResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "model", "object", "usage"];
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
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("usage", &self.usage)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateEmbeddingResponse {
    pub fn builder() -> GatewayInferenceCreateEmbeddingResponseBuilder {
        GatewayInferenceCreateEmbeddingResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003363";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateEmbeddingResponseBuilder {
    data: Option<Vec<GatewayInferenceEmbedding>>,
    model: Option<String>,
    object: Option<GatewayInferenceCreateEmbeddingResponseObject>,
    usage: Option<GatewayInferenceCreateEmbeddingResponseUsage>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateEmbeddingResponseBuilder {
    pub fn data(mut self, value: Vec<GatewayInferenceEmbedding>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceCreateEmbeddingResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn usage(mut self, value: GatewayInferenceCreateEmbeddingResponseUsage) -> Self {
        self.usage = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateEmbeddingResponse> {
        Ok(GatewayInferenceCreateEmbeddingResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage: self
                .usage
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateEmbeddingResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateEmbeddingResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateEmbeddingResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateEmbeddingResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateEmbeddingResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateEmbeddingResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003377`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateEmbeddingResponseObject {
    List,
}
impl GatewayInferenceCreateEmbeddingResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
        }
    }
}
impl Serialize for GatewayInferenceCreateEmbeddingResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateEmbeddingResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "list" => Ok(Self::List),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceCreateEmbeddingResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateEmbeddingResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003378`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateEmbeddingResponseUsage {
    #[serde(rename = "prompt_tokens")]
    pub prompt_tokens: FiniteNumber,
    #[serde(rename = "total_tokens")]
    pub total_tokens: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateEmbeddingResponseUsage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["prompt_tokens", "total_tokens"];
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
        map.serialize_entry("prompt_tokens", &self.prompt_tokens)?;
        map.serialize_entry("total_tokens", &self.total_tokens)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateEmbeddingResponseUsage {
    pub fn builder() -> GatewayInferenceCreateEmbeddingResponseUsageBuilder {
        GatewayInferenceCreateEmbeddingResponseUsageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003378";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateEmbeddingResponseUsageBuilder {
    prompt_tokens: Option<FiniteNumber>,
    total_tokens: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateEmbeddingResponseUsageBuilder {
    pub fn prompt_tokens(mut self, value: FiniteNumber) -> Self {
        self.prompt_tokens = Some(value);
        self
    }
    pub fn total_tokens(mut self, value: FiniteNumber) -> Self {
        self.total_tokens = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateEmbeddingResponseUsage> {
        Ok(GatewayInferenceCreateEmbeddingResponseUsage {
            prompt_tokens: self
                .prompt_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_tokens: self
                .total_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateEmbeddingResponseUsage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateEmbeddingResponseUsage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateEmbeddingResponseUsageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateEmbeddingResponseUsageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateEmbeddingResponseUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateEmbeddingResponseUsage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005220`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateModerationResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "results")]
    pub results: Vec<GatewayInferenceCreateModerationResponseResultsItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateModerationResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "model", "results"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("results", &self.results)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateModerationResponse {
    pub fn builder() -> GatewayInferenceCreateModerationResponseBuilder {
        GatewayInferenceCreateModerationResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005220";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateModerationResponseBuilder {
    id: Option<String>,
    model: Option<String>,
    results: Option<Vec<GatewayInferenceCreateModerationResponseResultsItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateModerationResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn results(
        mut self,
        value: Vec<GatewayInferenceCreateModerationResponseResultsItem>,
    ) -> Self {
        self.results = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateModerationResponse> {
        Ok(GatewayInferenceCreateModerationResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            results: self
                .results
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateModerationResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateModerationResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateModerationResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateModerationResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateModerationResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateModerationResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005226`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateModerationResponseResultsItem {
    #[serde(rename = "flagged")]
    pub flagged: bool,
    #[serde(rename = "categories")]
    pub categories: GatewayInferenceCreateModerationResponseResultsItemCategories,
    #[serde(rename = "category_scores")]
    pub category_scores: GatewayInferenceCreateModerationResponseResultsItemCategoryScores,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateModerationResponseResultsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["flagged", "categories", "category_scores"];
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
        map.serialize_entry("flagged", &self.flagged)?;
        map.serialize_entry("categories", &self.categories)?;
        map.serialize_entry("category_scores", &self.category_scores)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateModerationResponseResultsItem {
    pub fn builder() -> GatewayInferenceCreateModerationResponseResultsItemBuilder {
        GatewayInferenceCreateModerationResponseResultsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005226";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateModerationResponseResultsItemBuilder {
    flagged: Option<bool>,
    categories: Option<GatewayInferenceCreateModerationResponseResultsItemCategories>,
    category_scores: Option<GatewayInferenceCreateModerationResponseResultsItemCategoryScores>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateModerationResponseResultsItemBuilder {
    pub fn flagged(mut self, value: bool) -> Self {
        self.flagged = Some(value);
        self
    }
    pub fn categories(
        mut self,
        value: GatewayInferenceCreateModerationResponseResultsItemCategories,
    ) -> Self {
        self.categories = Some(value);
        self
    }
    pub fn category_scores(
        mut self,
        value: GatewayInferenceCreateModerationResponseResultsItemCategoryScores,
    ) -> Self {
        self.category_scores = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateModerationResponseResultsItem> {
        Ok(GatewayInferenceCreateModerationResponseResultsItem {
            flagged: self
                .flagged
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            categories: self
                .categories
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            category_scores: self
                .category_scores
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateModerationResponseResultsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateModerationResponseResultsItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateModerationResponseResultsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateModerationResponseResultsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateModerationResponseResultsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateModerationResponseResultsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005229`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateModerationResponseResultsItemCategories {
    #[serde(rename = "hate")]
    pub hate: bool,
    #[serde(rename = "hate/threatening")]
    pub hate_threatening: bool,
    #[serde(rename = "harassment")]
    pub harassment: bool,
    #[serde(rename = "harassment/threatening")]
    pub harassment_threatening: bool,
    #[serde(rename = "self-harm")]
    pub self_harm: bool,
    #[serde(rename = "self-harm/intent")]
    pub self_harm_intent: bool,
    #[serde(rename = "self-harm/instructions")]
    pub self_harm_instructions: bool,
    #[serde(rename = "sexual")]
    pub sexual: bool,
    #[serde(rename = "sexual/minors")]
    pub sexual_minors: bool,
    #[serde(rename = "violence")]
    pub violence: bool,
    #[serde(rename = "violence/graphic")]
    pub violence_graphic: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateModerationResponseResultsItemCategories {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "hate",
            "hate/threatening",
            "harassment",
            "harassment/threatening",
            "self-harm",
            "self-harm/intent",
            "self-harm/instructions",
            "sexual",
            "sexual/minors",
            "violence",
            "violence/graphic",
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
        map.serialize_entry("hate", &self.hate)?;
        map.serialize_entry("hate/threatening", &self.hate_threatening)?;
        map.serialize_entry("harassment", &self.harassment)?;
        map.serialize_entry("harassment/threatening", &self.harassment_threatening)?;
        map.serialize_entry("self-harm", &self.self_harm)?;
        map.serialize_entry("self-harm/intent", &self.self_harm_intent)?;
        map.serialize_entry("self-harm/instructions", &self.self_harm_instructions)?;
        map.serialize_entry("sexual", &self.sexual)?;
        map.serialize_entry("sexual/minors", &self.sexual_minors)?;
        map.serialize_entry("violence", &self.violence)?;
        map.serialize_entry("violence/graphic", &self.violence_graphic)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateModerationResponseResultsItemCategories {
    pub fn builder() -> GatewayInferenceCreateModerationResponseResultsItemCategoriesBuilder {
        GatewayInferenceCreateModerationResponseResultsItemCategoriesBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005229";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateModerationResponseResultsItemCategoriesBuilder {
    hate: Option<bool>,
    hate_threatening: Option<bool>,
    harassment: Option<bool>,
    harassment_threatening: Option<bool>,
    self_harm: Option<bool>,
    self_harm_intent: Option<bool>,
    self_harm_instructions: Option<bool>,
    sexual: Option<bool>,
    sexual_minors: Option<bool>,
    violence: Option<bool>,
    violence_graphic: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateModerationResponseResultsItemCategoriesBuilder {
    pub fn hate(mut self, value: bool) -> Self {
        self.hate = Some(value);
        self
    }
    pub fn hate_threatening(mut self, value: bool) -> Self {
        self.hate_threatening = Some(value);
        self
    }
    pub fn harassment(mut self, value: bool) -> Self {
        self.harassment = Some(value);
        self
    }
    pub fn harassment_threatening(mut self, value: bool) -> Self {
        self.harassment_threatening = Some(value);
        self
    }
    pub fn self_harm(mut self, value: bool) -> Self {
        self.self_harm = Some(value);
        self
    }
    pub fn self_harm_intent(mut self, value: bool) -> Self {
        self.self_harm_intent = Some(value);
        self
    }
    pub fn self_harm_instructions(mut self, value: bool) -> Self {
        self.self_harm_instructions = Some(value);
        self
    }
    pub fn sexual(mut self, value: bool) -> Self {
        self.sexual = Some(value);
        self
    }
    pub fn sexual_minors(mut self, value: bool) -> Self {
        self.sexual_minors = Some(value);
        self
    }
    pub fn violence(mut self, value: bool) -> Self {
        self.violence = Some(value);
        self
    }
    pub fn violence_graphic(mut self, value: bool) -> Self {
        self.violence_graphic = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceCreateModerationResponseResultsItemCategories> {
        Ok(
            GatewayInferenceCreateModerationResponseResultsItemCategories {
                hate: self
                    .hate
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                hate_threatening: self
                    .hate_threatening
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                harassment: self
                    .harassment
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                harassment_threatening: self
                    .harassment_threatening
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                self_harm: self
                    .self_harm
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                self_harm_intent: self
                    .self_harm_intent
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                self_harm_instructions: self
                    .self_harm_instructions
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                sexual: self
                    .sexual
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                sexual_minors: self
                    .sexual_minors
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                violence: self
                    .violence
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                violence_graphic: self
                    .violence_graphic
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateModerationResponseResultsItemCategories> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateModerationResponseResultsItemCategories::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateModerationResponseResultsItemCategoriesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateModerationResponseResultsItemCategoriesBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceCreateModerationResponseResultsItemCategories {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateModerationResponseResultsItemCategories([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005242`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateModerationResponseResultsItemCategoryScores {
    #[serde(rename = "hate")]
    pub hate: FiniteNumber,
    #[serde(rename = "hate/threatening")]
    pub hate_threatening: FiniteNumber,
    #[serde(rename = "harassment")]
    pub harassment: FiniteNumber,
    #[serde(rename = "harassment/threatening")]
    pub harassment_threatening: FiniteNumber,
    #[serde(rename = "self-harm")]
    pub self_harm: FiniteNumber,
    #[serde(rename = "self-harm/intent")]
    pub self_harm_intent: FiniteNumber,
    #[serde(rename = "self-harm/instructions")]
    pub self_harm_instructions: FiniteNumber,
    #[serde(rename = "sexual")]
    pub sexual: FiniteNumber,
    #[serde(rename = "sexual/minors")]
    pub sexual_minors: FiniteNumber,
    #[serde(rename = "violence")]
    pub violence: FiniteNumber,
    #[serde(rename = "violence/graphic")]
    pub violence_graphic: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateModerationResponseResultsItemCategoryScores {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "hate",
            "hate/threatening",
            "harassment",
            "harassment/threatening",
            "self-harm",
            "self-harm/intent",
            "self-harm/instructions",
            "sexual",
            "sexual/minors",
            "violence",
            "violence/graphic",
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
        map.serialize_entry("hate", &self.hate)?;
        map.serialize_entry("hate/threatening", &self.hate_threatening)?;
        map.serialize_entry("harassment", &self.harassment)?;
        map.serialize_entry("harassment/threatening", &self.harassment_threatening)?;
        map.serialize_entry("self-harm", &self.self_harm)?;
        map.serialize_entry("self-harm/intent", &self.self_harm_intent)?;
        map.serialize_entry("self-harm/instructions", &self.self_harm_instructions)?;
        map.serialize_entry("sexual", &self.sexual)?;
        map.serialize_entry("sexual/minors", &self.sexual_minors)?;
        map.serialize_entry("violence", &self.violence)?;
        map.serialize_entry("violence/graphic", &self.violence_graphic)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateModerationResponseResultsItemCategoryScores {
    pub fn builder() -> GatewayInferenceCreateModerationResponseResultsItemCategoryScoresBuilder {
        GatewayInferenceCreateModerationResponseResultsItemCategoryScoresBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005242";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateModerationResponseResultsItemCategoryScoresBuilder {
    hate: Option<FiniteNumber>,
    hate_threatening: Option<FiniteNumber>,
    harassment: Option<FiniteNumber>,
    harassment_threatening: Option<FiniteNumber>,
    self_harm: Option<FiniteNumber>,
    self_harm_intent: Option<FiniteNumber>,
    self_harm_instructions: Option<FiniteNumber>,
    sexual: Option<FiniteNumber>,
    sexual_minors: Option<FiniteNumber>,
    violence: Option<FiniteNumber>,
    violence_graphic: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateModerationResponseResultsItemCategoryScoresBuilder {
    pub fn hate(mut self, value: FiniteNumber) -> Self {
        self.hate = Some(value);
        self
    }
    pub fn hate_threatening(mut self, value: FiniteNumber) -> Self {
        self.hate_threatening = Some(value);
        self
    }
    pub fn harassment(mut self, value: FiniteNumber) -> Self {
        self.harassment = Some(value);
        self
    }
    pub fn harassment_threatening(mut self, value: FiniteNumber) -> Self {
        self.harassment_threatening = Some(value);
        self
    }
    pub fn self_harm(mut self, value: FiniteNumber) -> Self {
        self.self_harm = Some(value);
        self
    }
    pub fn self_harm_intent(mut self, value: FiniteNumber) -> Self {
        self.self_harm_intent = Some(value);
        self
    }
    pub fn self_harm_instructions(mut self, value: FiniteNumber) -> Self {
        self.self_harm_instructions = Some(value);
        self
    }
    pub fn sexual(mut self, value: FiniteNumber) -> Self {
        self.sexual = Some(value);
        self
    }
    pub fn sexual_minors(mut self, value: FiniteNumber) -> Self {
        self.sexual_minors = Some(value);
        self
    }
    pub fn violence(mut self, value: FiniteNumber) -> Self {
        self.violence = Some(value);
        self
    }
    pub fn violence_graphic(mut self, value: FiniteNumber) -> Self {
        self.violence_graphic = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceCreateModerationResponseResultsItemCategoryScores> {
        Ok(
            GatewayInferenceCreateModerationResponseResultsItemCategoryScores {
                hate: self
                    .hate
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                hate_threatening: self
                    .hate_threatening
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                harassment: self
                    .harassment
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                harassment_threatening: self
                    .harassment_threatening
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                self_harm: self
                    .self_harm
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                self_harm_intent: self
                    .self_harm_intent
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                self_harm_instructions: self
                    .self_harm_instructions
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                sexual: self
                    .sexual
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                sexual_minors: self
                    .sexual_minors
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                violence: self
                    .violence
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                violence_graphic: self
                    .violence_graphic
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateModerationResponseResultsItemCategoryScores> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateModerationResponseResultsItemCategoryScores::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateModerationResponseResultsItemCategoryScoresBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateModerationResponseResultsItemCategoryScoresBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceCreateModerationResponseResultsItemCategoryScores {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateModerationResponseResultsItemCategoryScores([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004722`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateOcrResponse {
    #[serde(rename = "pages")]
    pub pages: Vec<GatewayInferenceOcrPage>,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "usage_info", default)]
    pub usage_info: Optional<GatewayInferenceCreateOcrResponseUsageInfo>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateOcrResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pages", "model", "usage_info"];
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
        map.serialize_entry("pages", &self.pages)?;
        map.serialize_entry("model", &self.model)?;
        if !self.usage_info.is_unset() {
            map.serialize_entry("usage_info", &self.usage_info)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateOcrResponse {
    pub fn builder() -> GatewayInferenceCreateOcrResponseBuilder {
        GatewayInferenceCreateOcrResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004722";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateOcrResponseBuilder {
    pages: Option<Vec<GatewayInferenceOcrPage>>,
    model: Option<String>,
    usage_info: Optional<GatewayInferenceCreateOcrResponseUsageInfo>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateOcrResponseBuilder {
    pub fn pages(mut self, value: Vec<GatewayInferenceOcrPage>) -> Self {
        self.pages = Some(value);
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn usage_info(
        mut self,
        value: Optional<GatewayInferenceCreateOcrResponseUsageInfo>,
    ) -> Self {
        self.usage_info = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateOcrResponse> {
        Ok(GatewayInferenceCreateOcrResponse {
            pages: self
                .pages
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage_info: self.usage_info,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateOcrResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateOcrResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateOcrResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateOcrResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateOcrResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateOcrResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004741`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateOcrResponseUsageInfo {
    #[serde(rename = "pages_processed", default)]
    pub pages_processed: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateOcrResponseUsageInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pages_processed"];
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
        if !self.pages_processed.is_unset() {
            map.serialize_entry("pages_processed", &self.pages_processed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateOcrResponseUsageInfo {
    pub fn builder() -> GatewayInferenceCreateOcrResponseUsageInfoBuilder {
        GatewayInferenceCreateOcrResponseUsageInfoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004741";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateOcrResponseUsageInfoBuilder {
    pages_processed: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateOcrResponseUsageInfoBuilder {
    pub fn pages_processed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.pages_processed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateOcrResponseUsageInfo> {
        Ok(GatewayInferenceCreateOcrResponseUsageInfo {
            pages_processed: self.pages_processed,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateOcrResponseUsageInfo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateOcrResponseUsageInfo::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateOcrResponseUsageInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateOcrResponseUsageInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateOcrResponseUsageInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateOcrResponseUsageInfo([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002557`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreatePromptCompletionResponse {
    Variant1(GatewayInferenceCreateChatCompletionResponse),
    Variant2(GatewayInferenceCreateCompletionResponse),
    Variant3(GatewayInferenceCreatePromptCompletionResponseVariant3),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreatePromptCompletionResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreatePromptCompletionResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002645`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreatePromptCompletionResponseVariant3 {
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "headers", default)]
    pub headers: Optional<GatewayInferenceCreatePromptCompletionResponseVariant3Headers>,
    #[serde(rename = "body", default)]
    pub body: Optional<GatewayInferenceCreatePromptCompletionResponseVariant3Body>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreatePromptCompletionResponseVariant3 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status", "headers", "body"];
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
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.headers.is_unset() {
            map.serialize_entry("headers", &self.headers)?;
        }
        if !self.body.is_unset() {
            map.serialize_entry("body", &self.body)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreatePromptCompletionResponseVariant3 {
    pub fn builder() -> GatewayInferenceCreatePromptCompletionResponseVariant3Builder {
        GatewayInferenceCreatePromptCompletionResponseVariant3Builder::default()
    }
    pub const SCHEMA: &'static str = "s002645";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreatePromptCompletionResponseVariant3Builder {
    status: Optional<String>,
    headers: Optional<GatewayInferenceCreatePromptCompletionResponseVariant3Headers>,
    body: Optional<GatewayInferenceCreatePromptCompletionResponseVariant3Body>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreatePromptCompletionResponseVariant3Builder {
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn headers(
        mut self,
        value: Optional<GatewayInferenceCreatePromptCompletionResponseVariant3Headers>,
    ) -> Self {
        self.headers = value;
        self
    }
    pub fn body(
        mut self,
        value: Optional<GatewayInferenceCreatePromptCompletionResponseVariant3Body>,
    ) -> Self {
        self.body = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreatePromptCompletionResponseVariant3> {
        Ok(GatewayInferenceCreatePromptCompletionResponseVariant3 {
            status: self.status,
            headers: self.headers,
            body: self.body,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreatePromptCompletionResponseVariant3> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreatePromptCompletionResponseVariant3::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreatePromptCompletionResponseVariant3Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreatePromptCompletionResponseVariant3Builder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreatePromptCompletionResponseVariant3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreatePromptCompletionResponseVariant3([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002653`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreatePromptCompletionResponseVariant3Body {
    Variant1(GatewayInferenceCreateChatCompletionResponse),
    Variant2(GatewayInferenceCreateCompletionResponse),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreatePromptCompletionResponseVariant3Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreatePromptCompletionResponseVariant3Body([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002650`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreatePromptCompletionResponseVariant3Headers {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreatePromptCompletionResponseVariant3Headers {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreatePromptCompletionResponseVariant3Headers {
    pub fn builder() -> GatewayInferenceCreatePromptCompletionResponseVariant3HeadersBuilder {
        GatewayInferenceCreatePromptCompletionResponseVariant3HeadersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002650";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreatePromptCompletionResponseVariant3HeadersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreatePromptCompletionResponseVariant3HeadersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<GatewayInferenceCreatePromptCompletionResponseVariant3Headers> {
        Ok(
            GatewayInferenceCreatePromptCompletionResponseVariant3Headers {
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreatePromptCompletionResponseVariant3Headers> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreatePromptCompletionResponseVariant3Headers::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreatePromptCompletionResponseVariant3HeadersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreatePromptCompletionResponseVariant3HeadersBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for GatewayInferenceCreatePromptCompletionResponseVariant3Headers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreatePromptCompletionResponseVariant3Headers([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002654`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreatePromptCompletionStreamResponse {
    Variant1(GatewayInferenceCreateChatCompletionStreamResponse),
    Variant2(GatewayInferenceCreateCompletionResponse),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreatePromptCompletionStreamResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreatePromptCompletionStreamResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002910`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreatePromptRenderResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: GatewayInferenceCreatePromptRenderResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreatePromptRenderResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["success", "data"];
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
        map.serialize_entry("success", &self.success)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreatePromptRenderResponse {
    pub fn builder() -> GatewayInferenceCreatePromptRenderResponseBuilder {
        GatewayInferenceCreatePromptRenderResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s002910";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreatePromptRenderResponseBuilder {
    success: Option<bool>,
    data: Option<GatewayInferenceCreatePromptRenderResponseData>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreatePromptRenderResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: GatewayInferenceCreatePromptRenderResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreatePromptRenderResponse> {
        Ok(GatewayInferenceCreatePromptRenderResponse {
            success: self
                .success
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreatePromptRenderResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreatePromptRenderResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreatePromptRenderResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreatePromptRenderResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreatePromptRenderResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreatePromptRenderResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s002915`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreatePromptRenderResponseData {
    Variant1(GatewayInferenceCreateChatCompletionRequest),
    Variant2(GatewayInferenceCreateCompletionRequest),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreatePromptRenderResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreatePromptRenderResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004674`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateRerankResponse {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "object")]
    pub object: GatewayInferenceCreateRerankResponseObject,
    #[serde(rename = "results")]
    pub results: Vec<GatewayInferenceRerankResult>,
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "usage", default)]
    pub usage: Optional<GatewayInferenceRerankUsage>,
    #[serde(rename = "provider", default)]
    pub provider: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateRerankResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "object", "results", "model", "usage", "provider"];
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
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("results", &self.results)?;
        map.serialize_entry("model", &self.model)?;
        if !self.usage.is_unset() {
            map.serialize_entry("usage", &self.usage)?;
        }
        if !self.provider.is_unset() {
            map.serialize_entry("provider", &self.provider)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateRerankResponse {
    pub fn builder() -> GatewayInferenceCreateRerankResponseBuilder {
        GatewayInferenceCreateRerankResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004674";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateRerankResponseBuilder {
    id: Optional<String>,
    object: Option<GatewayInferenceCreateRerankResponseObject>,
    results: Option<Vec<GatewayInferenceRerankResult>>,
    model: Option<String>,
    usage: Optional<GatewayInferenceRerankUsage>,
    provider: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateRerankResponseBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn object(mut self, value: GatewayInferenceCreateRerankResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn results(mut self, value: Vec<GatewayInferenceRerankResult>) -> Self {
        self.results = Some(value);
        self
    }
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn usage(mut self, value: Optional<GatewayInferenceRerankUsage>) -> Self {
        self.usage = value;
        self
    }
    pub fn provider(mut self, value: Optional<String>) -> Self {
        self.provider = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateRerankResponse> {
        Ok(GatewayInferenceCreateRerankResponse {
            id: self.id,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            results: self
                .results
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage: self.usage,
            provider: self.provider,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateRerankResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateRerankResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateRerankResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateRerankResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateRerankResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateRerankResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004679`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceCreateRerankResponseObject {
    List,
}
impl GatewayInferenceCreateRerankResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
        }
    }
}
impl Serialize for GatewayInferenceCreateRerankResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceCreateRerankResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "list" => Ok(Self::List),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceCreateRerankResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateRerankResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004797`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateTranscriptionResponseJson {
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateTranscriptionResponseJson {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["text"];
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
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateTranscriptionResponseJson {
    pub fn builder() -> GatewayInferenceCreateTranscriptionResponseJsonBuilder {
        GatewayInferenceCreateTranscriptionResponseJsonBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004797";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateTranscriptionResponseJsonBuilder {
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateTranscriptionResponseJsonBuilder {
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateTranscriptionResponseJson> {
        Ok(GatewayInferenceCreateTranscriptionResponseJson {
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateTranscriptionResponseJson> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateTranscriptionResponseJson::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateTranscriptionResponseJsonBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranscriptionResponseJsonBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateTranscriptionResponseJson {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranscriptionResponseJson([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004801`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateTranscriptionResponseVerboseJson {
    #[serde(rename = "language")]
    pub language: String,
    #[serde(rename = "duration")]
    pub duration: GatewayInferenceCreateTranscriptionResponseVerboseJsonDuration,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(rename = "words", default)]
    pub words: Optional<Vec<GatewayInferenceTranscriptionWord>>,
    #[serde(rename = "segments", default)]
    pub segments: Optional<Vec<GatewayInferenceTranscriptionSegment>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateTranscriptionResponseVerboseJson {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["language", "duration", "text", "words", "segments"];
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
        map.serialize_entry("language", &self.language)?;
        map.serialize_entry("duration", &self.duration)?;
        map.serialize_entry("text", &self.text)?;
        if !self.words.is_unset() {
            map.serialize_entry("words", &self.words)?;
        }
        if !self.segments.is_unset() {
            map.serialize_entry("segments", &self.segments)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateTranscriptionResponseVerboseJson {
    pub fn builder() -> GatewayInferenceCreateTranscriptionResponseVerboseJsonBuilder {
        GatewayInferenceCreateTranscriptionResponseVerboseJsonBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004801";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateTranscriptionResponseVerboseJsonBuilder {
    language: Option<String>,
    duration: Option<GatewayInferenceCreateTranscriptionResponseVerboseJsonDuration>,
    text: Option<String>,
    words: Optional<Vec<GatewayInferenceTranscriptionWord>>,
    segments: Optional<Vec<GatewayInferenceTranscriptionSegment>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateTranscriptionResponseVerboseJsonBuilder {
    pub fn language(mut self, value: String) -> Self {
        self.language = Some(value);
        self
    }
    pub fn duration(
        mut self,
        value: GatewayInferenceCreateTranscriptionResponseVerboseJsonDuration,
    ) -> Self {
        self.duration = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn words(mut self, value: Optional<Vec<GatewayInferenceTranscriptionWord>>) -> Self {
        self.words = value;
        self
    }
    pub fn segments(mut self, value: Optional<Vec<GatewayInferenceTranscriptionSegment>>) -> Self {
        self.segments = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateTranscriptionResponseVerboseJson> {
        Ok(GatewayInferenceCreateTranscriptionResponseVerboseJson {
            language: self
                .language
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            duration: self
                .duration
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            words: self.words,
            segments: self.segments,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateTranscriptionResponseVerboseJson> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateTranscriptionResponseVerboseJson::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateTranscriptionResponseVerboseJsonBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranscriptionResponseVerboseJsonBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateTranscriptionResponseVerboseJson {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranscriptionResponseVerboseJson([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004805`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreateTranscriptionResponseVerboseJsonDuration {
    Variant1(String),
    Variant2(GatewayInferenceCreateTranscriptionResponseVerboseJsonDurationVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreateTranscriptionResponseVerboseJsonDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranscriptionResponseVerboseJsonDuration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004807`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayInferenceCreateTranscriptionResponseVerboseJsonDurationVariant2(FiniteNumber);
impl GatewayInferenceCreateTranscriptionResponseVerboseJsonDurationVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s004807",
            serde_json::to_value(&value)
                .map_err(|_| crate::Error::new(crate::ErrorKind::Validation))?,
            crate::validation::Mode::Response,
        )?;
        Ok(Self(value))
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceCreateTranscriptionResponseVerboseJsonDurationVariant2
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayInferenceCreateTranscriptionResponseVerboseJsonDurationVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateTranscriptionResponseVerboseJsonDurationVariant2([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s004847`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateTranslationResponseJson {
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateTranslationResponseJson {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["text"];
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
        map.serialize_entry("text", &self.text)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateTranslationResponseJson {
    pub fn builder() -> GatewayInferenceCreateTranslationResponseJsonBuilder {
        GatewayInferenceCreateTranslationResponseJsonBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004847";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateTranslationResponseJsonBuilder {
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateTranslationResponseJsonBuilder {
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateTranslationResponseJson> {
        Ok(GatewayInferenceCreateTranslationResponseJson {
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateTranslationResponseJson> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateTranslationResponseJson::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateTranslationResponseJsonBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranslationResponseJsonBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateTranslationResponseJson {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranslationResponseJson([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004851`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceCreateTranslationResponseVerboseJson {
    #[serde(rename = "language")]
    pub language: String,
    #[serde(rename = "duration")]
    pub duration: GatewayInferenceCreateTranslationResponseVerboseJsonDuration,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(rename = "segments", default)]
    pub segments: Optional<Vec<GatewayInferenceTranscriptionSegment>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceCreateTranslationResponseVerboseJson {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["language", "duration", "text", "segments"];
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
        map.serialize_entry("language", &self.language)?;
        map.serialize_entry("duration", &self.duration)?;
        map.serialize_entry("text", &self.text)?;
        if !self.segments.is_unset() {
            map.serialize_entry("segments", &self.segments)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceCreateTranslationResponseVerboseJson {
    pub fn builder() -> GatewayInferenceCreateTranslationResponseVerboseJsonBuilder {
        GatewayInferenceCreateTranslationResponseVerboseJsonBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004851";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceCreateTranslationResponseVerboseJsonBuilder {
    language: Option<String>,
    duration: Option<GatewayInferenceCreateTranslationResponseVerboseJsonDuration>,
    text: Option<String>,
    segments: Optional<Vec<GatewayInferenceTranscriptionSegment>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceCreateTranslationResponseVerboseJsonBuilder {
    pub fn language(mut self, value: String) -> Self {
        self.language = Some(value);
        self
    }
    pub fn duration(
        mut self,
        value: GatewayInferenceCreateTranslationResponseVerboseJsonDuration,
    ) -> Self {
        self.duration = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn segments(mut self, value: Optional<Vec<GatewayInferenceTranscriptionSegment>>) -> Self {
        self.segments = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceCreateTranslationResponseVerboseJson> {
        Ok(GatewayInferenceCreateTranslationResponseVerboseJson {
            language: self
                .language
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            duration: self
                .duration
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            segments: self.segments,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceCreateTranslationResponseVerboseJson> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceCreateTranslationResponseVerboseJson::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceCreateTranslationResponseVerboseJsonBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranslationResponseVerboseJsonBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceCreateTranslationResponseVerboseJson {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranslationResponseVerboseJson([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004855`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceCreateTranslationResponseVerboseJsonDuration {
    Variant1(String),
    Variant2(GatewayInferenceCreateTranslationResponseVerboseJsonDurationVariant2),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceCreateTranslationResponseVerboseJsonDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceCreateTranslationResponseVerboseJsonDuration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004857`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct GatewayInferenceCreateTranslationResponseVerboseJsonDurationVariant2(FiniteNumber);
impl GatewayInferenceCreateTranslationResponseVerboseJsonDurationVariant2 {
    pub fn new(value: FiniteNumber) -> crate::Result<Self> {
        crate::validation::parse(
            "s004857",
            serde_json::to_value(&value)
                .map_err(|_| crate::Error::new(crate::ErrorKind::Validation))?,
            crate::validation::Mode::Response,
        )?;
        Ok(Self(value))
    }
    pub fn as_inner(&self) -> &FiniteNumber {
        &self.0
    }
    pub fn into_inner(self) -> FiniteNumber {
        self.0
    }
}
impl<'de> Deserialize<'de>
    for GatewayInferenceCreateTranslationResponseVerboseJsonDurationVariant2
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = FiniteNumber::deserialize(d)?;
        Self::new(value).map_err(|_| serde::de::Error::custom("number contract mismatch"))
    }
}
impl fmt::Debug for GatewayInferenceCreateTranslationResponseVerboseJsonDurationVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "GatewayInferenceCreateTranslationResponseVerboseJsonDurationVariant2([REDACTED])",
        )
    }
}

/// Native typed contract for frozen schema `s004904`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceDeleteFileResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "object")]
    pub object: GatewayInferenceDeleteFileResponseObject,
    #[serde(rename = "deleted")]
    pub deleted: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceDeleteFileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "object", "deleted"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("object", &self.object)?;
        map.serialize_entry("deleted", &self.deleted)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceDeleteFileResponse {
    pub fn builder() -> GatewayInferenceDeleteFileResponseBuilder {
        GatewayInferenceDeleteFileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004904";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceDeleteFileResponseBuilder {
    id: Option<String>,
    object: Option<GatewayInferenceDeleteFileResponseObject>,
    deleted: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceDeleteFileResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceDeleteFileResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceDeleteFileResponse> {
        Ok(GatewayInferenceDeleteFileResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            deleted: self
                .deleted
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceDeleteFileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceDeleteFileResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceDeleteFileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteFileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceDeleteFileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteFileResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004908`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceDeleteFileResponseObject {
    File,
}
impl GatewayInferenceDeleteFileResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::File => "file",
        }
    }
}
impl Serialize for GatewayInferenceDeleteFileResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceDeleteFileResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file" => Ok(Self::File),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceDeleteFileResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteFileResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005201`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceDeleteModelResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "deleted")]
    pub deleted: bool,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceDeleteModelResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "deleted", "object"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("deleted", &self.deleted)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceDeleteModelResponse {
    pub fn builder() -> GatewayInferenceDeleteModelResponseBuilder {
        GatewayInferenceDeleteModelResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005201";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceDeleteModelResponseBuilder {
    id: Option<String>,
    deleted: Option<bool>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceDeleteModelResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceDeleteModelResponse> {
        Ok(GatewayInferenceDeleteModelResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            deleted: self
                .deleted
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceDeleteModelResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceDeleteModelResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceDeleteModelResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteModelResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceDeleteModelResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteModelResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005559`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceDeleteVectorStoreFileResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "deleted")]
    pub deleted: bool,
    #[serde(rename = "object")]
    pub object: GatewayInferenceDeleteVectorStoreFileResponseObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceDeleteVectorStoreFileResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "deleted", "object"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("deleted", &self.deleted)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceDeleteVectorStoreFileResponse {
    pub fn builder() -> GatewayInferenceDeleteVectorStoreFileResponseBuilder {
        GatewayInferenceDeleteVectorStoreFileResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005559";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceDeleteVectorStoreFileResponseBuilder {
    id: Option<String>,
    deleted: Option<bool>,
    object: Option<GatewayInferenceDeleteVectorStoreFileResponseObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceDeleteVectorStoreFileResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceDeleteVectorStoreFileResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceDeleteVectorStoreFileResponse> {
        Ok(GatewayInferenceDeleteVectorStoreFileResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            deleted: self
                .deleted
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceDeleteVectorStoreFileResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceDeleteVectorStoreFileResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceDeleteVectorStoreFileResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteVectorStoreFileResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceDeleteVectorStoreFileResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteVectorStoreFileResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005564`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceDeleteVectorStoreFileResponseObject {
    VectorStoreFileDeleted,
}
impl GatewayInferenceDeleteVectorStoreFileResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::VectorStoreFileDeleted => "vector_store.file.deleted",
        }
    }
}
impl Serialize for GatewayInferenceDeleteVectorStoreFileResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceDeleteVectorStoreFileResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "vector_store.file.deleted" => Ok(Self::VectorStoreFileDeleted),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceDeleteVectorStoreFileResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteVectorStoreFileResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005478`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceDeleteVectorStoreResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "deleted")]
    pub deleted: bool,
    #[serde(rename = "object")]
    pub object: GatewayInferenceDeleteVectorStoreResponseObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceDeleteVectorStoreResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "deleted", "object"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("deleted", &self.deleted)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceDeleteVectorStoreResponse {
    pub fn builder() -> GatewayInferenceDeleteVectorStoreResponseBuilder {
        GatewayInferenceDeleteVectorStoreResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005478";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceDeleteVectorStoreResponseBuilder {
    id: Option<String>,
    deleted: Option<bool>,
    object: Option<GatewayInferenceDeleteVectorStoreResponseObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceDeleteVectorStoreResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn deleted(mut self, value: bool) -> Self {
        self.deleted = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceDeleteVectorStoreResponseObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceDeleteVectorStoreResponse> {
        Ok(GatewayInferenceDeleteVectorStoreResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            deleted: self
                .deleted
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceDeleteVectorStoreResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceDeleteVectorStoreResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceDeleteVectorStoreResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteVectorStoreResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceDeleteVectorStoreResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteVectorStoreResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005483`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceDeleteVectorStoreResponseObject {
    VectorStoreDeleted,
}
impl GatewayInferenceDeleteVectorStoreResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::VectorStoreDeleted => "vector_store.deleted",
        }
    }
}
impl Serialize for GatewayInferenceDeleteVectorStoreResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceDeleteVectorStoreResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "vector_store.deleted" => Ok(Self::VectorStoreDeleted),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceDeleteVectorStoreResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDeleteVectorStoreResponseObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004228`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceDoubleClick {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceDoubleClickType,
    #[serde(rename = "x")]
    pub x: FiniteNumber,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceDoubleClick {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "x", "y"];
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
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceDoubleClick {
    pub fn builder() -> GatewayInferenceDoubleClickBuilder {
        GatewayInferenceDoubleClickBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004228";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceDoubleClickBuilder {
    r#type: Option<GatewayInferenceDoubleClickType>,
    x: Option<FiniteNumber>,
    y: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceDoubleClickBuilder {
    pub fn r#type(mut self, value: GatewayInferenceDoubleClickType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn x(mut self, value: FiniteNumber) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceDoubleClick> {
        Ok(GatewayInferenceDoubleClick {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceDoubleClick> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceDoubleClick::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceDoubleClickBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDoubleClickBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceDoubleClick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDoubleClick([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004231`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceDoubleClickType {
    DoubleClick,
}
impl GatewayInferenceDoubleClickType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::DoubleClick => "double_click",
        }
    }
}
impl Serialize for GatewayInferenceDoubleClickType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceDoubleClickType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "double_click" => Ok(Self::DoubleClick),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceDoubleClickType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDoubleClickType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004234`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceDrag {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceDragType,
    #[serde(rename = "path")]
    pub path: Vec<GatewayInferenceCoordinate>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceDrag {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "path"];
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
        map.serialize_entry("path", &self.path)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceDrag {
    pub fn builder() -> GatewayInferenceDragBuilder {
        GatewayInferenceDragBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004234";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceDragBuilder {
    r#type: Option<GatewayInferenceDragType>,
    path: Option<Vec<GatewayInferenceCoordinate>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceDragBuilder {
    pub fn r#type(mut self, value: GatewayInferenceDragType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn path(mut self, value: Vec<GatewayInferenceCoordinate>) -> Self {
        self.path = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceDrag> {
        Ok(GatewayInferenceDrag {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            path: self
                .path
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceDrag> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceDrag::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceDragBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDragBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceDrag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDrag([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004237`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceDragType {
    Drag,
}
impl GatewayInferenceDragType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Drag => "drag",
        }
    }
}
impl Serialize for GatewayInferenceDragType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceDragType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "drag" => Ok(Self::Drag),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceDragType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceDragType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003367`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceEmbedding {
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(rename = "embedding")]
    pub embedding: GatewayInferenceEmbeddingEmbedding,
    #[serde(rename = "object")]
    pub object: GatewayInferenceEmbeddingObject,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceEmbedding {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["index", "embedding", "object"];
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
        map.serialize_entry("index", &self.index)?;
        map.serialize_entry("embedding", &self.embedding)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceEmbedding {
    pub fn builder() -> GatewayInferenceEmbeddingBuilder {
        GatewayInferenceEmbeddingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003367";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceEmbeddingBuilder {
    index: Option<FiniteNumber>,
    embedding: Option<GatewayInferenceEmbeddingEmbedding>,
    object: Option<GatewayInferenceEmbeddingObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceEmbeddingBuilder {
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn embedding(mut self, value: GatewayInferenceEmbeddingEmbedding) -> Self {
        self.embedding = Some(value);
        self
    }
    pub fn object(mut self, value: GatewayInferenceEmbeddingObject) -> Self {
        self.object = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceEmbedding> {
        Ok(GatewayInferenceEmbedding {
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            embedding: self
                .embedding
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceEmbedding> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceEmbedding::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceEmbeddingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceEmbeddingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceEmbedding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceEmbedding([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003371`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayInferenceEmbeddingEmbedding {
    Variant1(Vec<FiniteNumber>),
    Variant2(String),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayInferenceEmbeddingEmbedding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceEmbeddingEmbedding([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003375`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceEmbeddingObject {
    Embedding,
}
impl GatewayInferenceEmbeddingObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Embedding => "embedding",
        }
    }
}
impl Serialize for GatewayInferenceEmbeddingObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceEmbeddingObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "embedding" => Ok(Self::Embedding),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceEmbeddingObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceEmbeddingObject([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s005824`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFeedbackResponse {
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "message", default)]
    pub message: Optional<String>,
    #[serde(rename = "feedback_ids", default)]
    pub feedback_ids: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFeedbackResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status", "message", "feedback_ids"];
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
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.message.is_unset() {
            map.serialize_entry("message", &self.message)?;
        }
        if !self.feedback_ids.is_unset() {
            map.serialize_entry("feedback_ids", &self.feedback_ids)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFeedbackResponse {
    pub fn builder() -> GatewayInferenceFeedbackResponseBuilder {
        GatewayInferenceFeedbackResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s005824";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFeedbackResponseBuilder {
    status: Optional<String>,
    message: Optional<String>,
    feedback_ids: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFeedbackResponseBuilder {
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn message(mut self, value: Optional<String>) -> Self {
        self.message = value;
        self
    }
    pub fn feedback_ids(mut self, value: Optional<Vec<String>>) -> Self {
        self.feedback_ids = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFeedbackResponse> {
        Ok(GatewayInferenceFeedbackResponse {
            status: self.status,
            message: self.message,
            feedback_ids: self.feedback_ids,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFeedbackResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFeedbackResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFeedbackResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFeedbackResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFeedbackResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFeedbackResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004124`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFileCitation {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceFileCitationType,
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(rename = "file_id")]
    pub file_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFileCitation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "index", "file_id"];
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
        map.serialize_entry("index", &self.index)?;
        map.serialize_entry("file_id", &self.file_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFileCitation {
    pub fn builder() -> GatewayInferenceFileCitationBuilder {
        GatewayInferenceFileCitationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004124";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFileCitationBuilder {
    r#type: Option<GatewayInferenceFileCitationType>,
    index: Option<FiniteNumber>,
    file_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFileCitationBuilder {
    pub fn r#type(mut self, value: GatewayInferenceFileCitationType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn file_id(mut self, value: String) -> Self {
        self.file_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFileCitation> {
        Ok(GatewayInferenceFileCitation {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_id: self
                .file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFileCitation> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFileCitation::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFileCitationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileCitationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFileCitation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileCitation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004127`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFileCitationType {
    FileCitation,
}
impl GatewayInferenceFileCitationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FileCitation => "file_citation",
        }
    }
}
impl Serialize for GatewayInferenceFileCitationType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFileCitationType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file_citation" => Ok(Self::FileCitation),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFileCitationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileCitationType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004138`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFilePath {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceFilePathType,
    #[serde(rename = "file_id")]
    pub file_id: String,
    #[serde(rename = "index")]
    pub index: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFilePath {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "file_id", "index"];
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
        map.serialize_entry("file_id", &self.file_id)?;
        map.serialize_entry("index", &self.index)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFilePath {
    pub fn builder() -> GatewayInferenceFilePathBuilder {
        GatewayInferenceFilePathBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004138";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFilePathBuilder {
    r#type: Option<GatewayInferenceFilePathType>,
    file_id: Option<String>,
    index: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFilePathBuilder {
    pub fn r#type(mut self, value: GatewayInferenceFilePathType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn file_id(mut self, value: String) -> Self {
        self.file_id = Some(value);
        self
    }
    pub fn index(mut self, value: FiniteNumber) -> Self {
        self.index = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFilePath> {
        Ok(GatewayInferenceFilePath {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            file_id: self
                .file_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            index: self
                .index
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFilePath> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFilePath::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFilePathBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFilePathBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFilePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFilePath([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004141`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayInferenceFilePathType {
    FilePath,
}
impl GatewayInferenceFilePathType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FilePath => "file_path",
        }
    }
}
impl Serialize for GatewayInferenceFilePathType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayInferenceFilePathType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        match value.as_str() {
            "file_path" => Ok(Self::FilePath),
            _ => Err(serde::de::Error::custom("literal discriminator mismatch")),
        }
    }
}
impl fmt::Debug for GatewayInferenceFilePathType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFilePathType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s003948`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFileSearchTool {
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceFileSearchToolType,
    #[serde(rename = "vector_store_ids")]
    pub vector_store_ids: Vec<String>,
    #[serde(rename = "max_num_results", default)]
    pub max_num_results: Optional<FiniteNumber>,
    #[serde(rename = "filters", default)]
    pub filters: Optional<GatewayInferenceFileSearchToolFilters>,
    #[serde(rename = "ranking_options", default)]
    pub ranking_options: Optional<GatewayInferenceFileSearchToolRankingOptions>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFileSearchTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "type",
            "vector_store_ids",
            "max_num_results",
            "filters",
            "ranking_options",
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
        map.serialize_entry("vector_store_ids", &self.vector_store_ids)?;
        if !self.max_num_results.is_unset() {
            map.serialize_entry("max_num_results", &self.max_num_results)?;
        }
        if !self.filters.is_unset() {
            map.serialize_entry("filters", &self.filters)?;
        }
        if !self.ranking_options.is_unset() {
            map.serialize_entry("ranking_options", &self.ranking_options)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFileSearchTool {
    pub fn builder() -> GatewayInferenceFileSearchToolBuilder {
        GatewayInferenceFileSearchToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s003948";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFileSearchToolBuilder {
    r#type: Option<GatewayInferenceFileSearchToolType>,
    vector_store_ids: Option<Vec<String>>,
    max_num_results: Optional<FiniteNumber>,
    filters: Optional<GatewayInferenceFileSearchToolFilters>,
    ranking_options: Optional<GatewayInferenceFileSearchToolRankingOptions>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFileSearchToolBuilder {
    pub fn r#type(mut self, value: GatewayInferenceFileSearchToolType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn vector_store_ids(mut self, value: Vec<String>) -> Self {
        self.vector_store_ids = Some(value);
        self
    }
    pub fn max_num_results(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_num_results = value;
        self
    }
    pub fn filters(mut self, value: Optional<GatewayInferenceFileSearchToolFilters>) -> Self {
        self.filters = value;
        self
    }
    pub fn ranking_options(
        mut self,
        value: Optional<GatewayInferenceFileSearchToolRankingOptions>,
    ) -> Self {
        self.ranking_options = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFileSearchTool> {
        Ok(GatewayInferenceFileSearchTool {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vector_store_ids: self
                .vector_store_ids
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            max_num_results: self.max_num_results,
            filters: self.filters,
            ranking_options: self.ranking_options,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFileSearchTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFileSearchTool::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFileSearchTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchTool([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004153`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFileSearchToolCall {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: GatewayInferenceFileSearchToolCallType,
    #[serde(rename = "status")]
    pub status: GatewayInferenceFileSearchToolCallStatus,
    #[serde(rename = "queries")]
    pub queries: Vec<String>,
    #[serde(rename = "results", default)]
    pub results: Patch<Vec<GatewayInferenceFileSearchToolCallResultsItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFileSearchToolCall {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "type", "status", "queries", "results"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("queries", &self.queries)?;
        if !self.results.is_unset() {
            map.serialize_entry("results", &self.results)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFileSearchToolCall {
    pub fn builder() -> GatewayInferenceFileSearchToolCallBuilder {
        GatewayInferenceFileSearchToolCallBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004153";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFileSearchToolCallBuilder {
    id: Option<String>,
    r#type: Option<GatewayInferenceFileSearchToolCallType>,
    status: Option<GatewayInferenceFileSearchToolCallStatus>,
    queries: Option<Vec<String>>,
    results: Patch<Vec<GatewayInferenceFileSearchToolCallResultsItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFileSearchToolCallBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayInferenceFileSearchToolCallType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn status(mut self, value: GatewayInferenceFileSearchToolCallStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn queries(mut self, value: Vec<String>) -> Self {
        self.queries = Some(value);
        self
    }
    pub fn results(
        mut self,
        value: Patch<Vec<GatewayInferenceFileSearchToolCallResultsItem>>,
    ) -> Self {
        self.results = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFileSearchToolCall> {
        Ok(GatewayInferenceFileSearchToolCall {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            queries: self
                .queries
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            results: self.results,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFileSearchToolCall> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFileSearchToolCall::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolCallBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolCallBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolCall([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s004169`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayInferenceFileSearchToolCallResultsItem {
    #[serde(rename = "file_id", default)]
    pub file_id: Optional<String>,
    #[serde(rename = "text", default)]
    pub text: Optional<String>,
    #[serde(rename = "filename", default)]
    pub filename: Optional<String>,
    #[serde(rename = "attributes", default)]
    pub attributes: Patch<GatewayInferenceVectorStoreFileAttributes>,
    #[serde(rename = "score", default)]
    pub score: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayInferenceFileSearchToolCallResultsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["file_id", "text", "filename", "attributes", "score"];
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
        if !self.file_id.is_unset() {
            map.serialize_entry("file_id", &self.file_id)?;
        }
        if !self.text.is_unset() {
            map.serialize_entry("text", &self.text)?;
        }
        if !self.filename.is_unset() {
            map.serialize_entry("filename", &self.filename)?;
        }
        if !self.attributes.is_unset() {
            map.serialize_entry("attributes", &self.attributes)?;
        }
        if !self.score.is_unset() {
            map.serialize_entry("score", &self.score)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayInferenceFileSearchToolCallResultsItem {
    pub fn builder() -> GatewayInferenceFileSearchToolCallResultsItemBuilder {
        GatewayInferenceFileSearchToolCallResultsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s004169";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayInferenceFileSearchToolCallResultsItemBuilder {
    file_id: Optional<String>,
    text: Optional<String>,
    filename: Optional<String>,
    attributes: Patch<GatewayInferenceVectorStoreFileAttributes>,
    score: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayInferenceFileSearchToolCallResultsItemBuilder {
    pub fn file_id(mut self, value: Optional<String>) -> Self {
        self.file_id = value;
        self
    }
    pub fn text(mut self, value: Optional<String>) -> Self {
        self.text = value;
        self
    }
    pub fn filename(mut self, value: Optional<String>) -> Self {
        self.filename = value;
        self
    }
    pub fn attributes(mut self, value: Patch<GatewayInferenceVectorStoreFileAttributes>) -> Self {
        self.attributes = value;
        self
    }
    pub fn score(mut self, value: Optional<FiniteNumber>) -> Self {
        self.score = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayInferenceFileSearchToolCallResultsItem> {
        Ok(GatewayInferenceFileSearchToolCallResultsItem {
            file_id: self.file_id,
            text: self.text,
            filename: self.filename,
            attributes: self.attributes,
            score: self.score,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayInferenceFileSearchToolCallResultsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayInferenceFileSearchToolCallResultsItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolCallResultsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolCallResultsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayInferenceFileSearchToolCallResultsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayInferenceFileSearchToolCallResultsItem([REDACTED])")
    }
}
