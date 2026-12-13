//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s001653`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferenceDetailResponse {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Optional<String>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "manager_type", default)]
    pub manager_type: Optional<String>,
    #[serde(rename = "secret_path", default)]
    pub secret_path: Optional<String>,
    #[serde(rename = "secret_key", default)]
    pub secret_key: Patch<String>,
    #[serde(rename = "allow_all_workspaces", default)]
    pub allow_all_workspaces: Optional<bool>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<GatewaySecretReferenceDetailResponseTags>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "created_by", default)]
    pub created_by: Optional<String>,
    #[serde(rename = "created_at", default)]
    pub created_at: Optional<String>,
    #[serde(rename = "last_updated_at", default)]
    pub last_updated_at: Optional<String>,
    #[serde(rename = "auth_config", default)]
    pub auth_config: Optional<GatewaySecretReferenceDetailResponseAuthConfig>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferenceDetailResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "organisation_id",
            "name",
            "slug",
            "description",
            "manager_type",
            "secret_path",
            "secret_key",
            "allow_all_workspaces",
            "tags",
            "status",
            "created_by",
            "created_at",
            "last_updated_at",
            "auth_config",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.manager_type.is_unset() {
            map.serialize_entry("manager_type", &self.manager_type)?;
        }
        if !self.secret_path.is_unset() {
            map.serialize_entry("secret_path", &self.secret_path)?;
        }
        if !self.secret_key.is_unset() {
            map.serialize_entry("secret_key", &self.secret_key)?;
        }
        if !self.allow_all_workspaces.is_unset() {
            map.serialize_entry("allow_all_workspaces", &self.allow_all_workspaces)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.last_updated_at.is_unset() {
            map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        }
        if !self.auth_config.is_unset() {
            map.serialize_entry("auth_config", &self.auth_config)?;
        }
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySecretReferenceDetailResponse {
    pub fn builder() -> GatewaySecretReferenceDetailResponseBuilder {
        GatewaySecretReferenceDetailResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001653";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferenceDetailResponseBuilder {
    id: Optional<String>,
    organisation_id: Optional<String>,
    name: Optional<String>,
    slug: Optional<String>,
    description: Patch<String>,
    manager_type: Optional<String>,
    secret_path: Optional<String>,
    secret_key: Patch<String>,
    allow_all_workspaces: Optional<bool>,
    tags: Patch<GatewaySecretReferenceDetailResponseTags>,
    status: Optional<String>,
    created_by: Optional<String>,
    created_at: Optional<String>,
    last_updated_at: Optional<String>,
    auth_config: Optional<GatewaySecretReferenceDetailResponseAuthConfig>,
    object: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferenceDetailResponseBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn organisation_id(mut self, value: Optional<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn manager_type(mut self, value: Optional<String>) -> Self {
        self.manager_type = value;
        self
    }
    pub fn secret_path(mut self, value: Optional<String>) -> Self {
        self.secret_path = value;
        self
    }
    pub fn secret_key(mut self, value: Patch<String>) -> Self {
        self.secret_key = value;
        self
    }
    pub fn allow_all_workspaces(mut self, value: Optional<bool>) -> Self {
        self.allow_all_workspaces = value;
        self
    }
    pub fn tags(mut self, value: Patch<GatewaySecretReferenceDetailResponseTags>) -> Self {
        self.tags = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn last_updated_at(mut self, value: Optional<String>) -> Self {
        self.last_updated_at = value;
        self
    }
    pub fn auth_config(
        mut self,
        value: Optional<GatewaySecretReferenceDetailResponseAuthConfig>,
    ) -> Self {
        self.auth_config = value;
        self
    }
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferenceDetailResponse> {
        Ok(GatewaySecretReferenceDetailResponse {
            id: self.id,
            organisation_id: self.organisation_id,
            name: self.name,
            slug: self.slug,
            description: self.description,
            manager_type: self.manager_type,
            secret_path: self.secret_path,
            secret_key: self.secret_key,
            allow_all_workspaces: self.allow_all_workspaces,
            tags: self.tags,
            status: self.status,
            created_by: self.created_by,
            created_at: self.created_at,
            last_updated_at: self.last_updated_at,
            auth_config: self.auth_config,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferenceDetailResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferenceDetailResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferenceDetailResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferenceDetailResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferenceDetailResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferenceDetailResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001688`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferenceDetailResponseAuthConfig {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferenceDetailResponseAuthConfig {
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
impl GatewaySecretReferenceDetailResponseAuthConfig {
    pub fn builder() -> GatewaySecretReferenceDetailResponseAuthConfigBuilder {
        GatewaySecretReferenceDetailResponseAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001688";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferenceDetailResponseAuthConfigBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferenceDetailResponseAuthConfigBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferenceDetailResponseAuthConfig> {
        Ok(GatewaySecretReferenceDetailResponseAuthConfig {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferenceDetailResponseAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferenceDetailResponseAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferenceDetailResponseAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferenceDetailResponseAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferenceDetailResponseAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferenceDetailResponseAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001677`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferenceDetailResponseTags {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewaySecretReferenceDetailResponseTags {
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
impl GatewaySecretReferenceDetailResponseTags {
    pub fn builder() -> GatewaySecretReferenceDetailResponseTagsBuilder {
        GatewaySecretReferenceDetailResponseTagsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001677";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferenceDetailResponseTagsBuilder {
    extensions: Extensions<OpenValue<String>>,
}
impl GatewaySecretReferenceDetailResponseTagsBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferenceDetailResponseTags> {
        Ok(GatewaySecretReferenceDetailResponseTags {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferenceDetailResponseTags> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferenceDetailResponseTags::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferenceDetailResponseTagsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferenceDetailResponseTagsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferenceDetailResponseTags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferenceDetailResponseTags([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001532`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferenceListItem {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "manager_type", default)]
    pub manager_type: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "created_at", default)]
    pub created_at: Optional<String>,
    #[serde(rename = "last_updated_at", default)]
    pub last_updated_at: Optional<String>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferenceListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "slug",
            "manager_type",
            "status",
            "created_at",
            "last_updated_at",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.manager_type.is_unset() {
            map.serialize_entry("manager_type", &self.manager_type)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.last_updated_at.is_unset() {
            map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        }
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySecretReferenceListItem {
    pub fn builder() -> GatewaySecretReferenceListItemBuilder {
        GatewaySecretReferenceListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001532";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferenceListItemBuilder {
    id: Optional<String>,
    name: Optional<String>,
    slug: Optional<String>,
    manager_type: Optional<String>,
    status: Optional<String>,
    created_at: Optional<String>,
    last_updated_at: Optional<String>,
    object: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferenceListItemBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn manager_type(mut self, value: Optional<String>) -> Self {
        self.manager_type = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn created_at(mut self, value: Optional<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn last_updated_at(mut self, value: Optional<String>) -> Self {
        self.last_updated_at = value;
        self
    }
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferenceListItem> {
        Ok(GatewaySecretReferenceListItem {
            id: self.id,
            name: self.name,
            slug: self.slug,
            manager_type: self.manager_type,
            status: self.status,
            created_at: self.created_at,
            last_updated_at: self.last_updated_at,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferenceListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferenceListItem::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferenceListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferenceListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferenceListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferenceListItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001645`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferencesClientCreateResponse {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferencesClientCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "slug", "object"];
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
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySecretReferencesClientCreateResponse {
    pub fn builder() -> GatewaySecretReferencesClientCreateResponseBuilder {
        GatewaySecretReferencesClientCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001645";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferencesClientCreateResponseBuilder {
    id: Optional<String>,
    slug: Optional<String>,
    object: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferencesClientCreateResponseBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferencesClientCreateResponse> {
        Ok(GatewaySecretReferencesClientCreateResponse {
            id: self.id,
            slug: self.slug,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferencesClientCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferencesClientCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferencesClientCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferencesClientCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001718`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferencesClientDeleteResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferencesClientDeleteResponse {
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
impl GatewaySecretReferencesClientDeleteResponse {
    pub fn builder() -> GatewaySecretReferencesClientDeleteResponseBuilder {
        GatewaySecretReferencesClientDeleteResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001718";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferencesClientDeleteResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferencesClientDeleteResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferencesClientDeleteResponse> {
        Ok(GatewaySecretReferencesClientDeleteResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferencesClientDeleteResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferencesClientDeleteResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferencesClientDeleteResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientDeleteResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferencesClientDeleteResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientDeleteResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001517`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferencesClientListOptions {
    #[serde(rename = "manager_type", default)]
    pub manager_type: Optional<GatewaySecretReferencesClientListOptionsManagerType>,
    #[serde(rename = "tags", default)]
    pub tags: Optional<String>,
    #[serde(rename = "search", default)]
    pub search: Optional<String>,
    #[serde(rename = "current_page", default)]
    pub current_page: Optional<FiniteNumber>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferencesClientListOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "manager_type",
            "tags",
            "search",
            "current_page",
            "page_size",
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
        if !self.manager_type.is_unset() {
            map.serialize_entry("manager_type", &self.manager_type)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        if !self.search.is_unset() {
            map.serialize_entry("search", &self.search)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("current_page", &self.current_page)?;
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
impl GatewaySecretReferencesClientListOptions {
    pub fn builder() -> GatewaySecretReferencesClientListOptionsBuilder {
        GatewaySecretReferencesClientListOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001517";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferencesClientListOptionsBuilder {
    manager_type: Optional<GatewaySecretReferencesClientListOptionsManagerType>,
    tags: Optional<String>,
    search: Optional<String>,
    current_page: Optional<FiniteNumber>,
    page_size: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferencesClientListOptionsBuilder {
    pub fn manager_type(
        mut self,
        value: Optional<GatewaySecretReferencesClientListOptionsManagerType>,
    ) -> Self {
        self.manager_type = value;
        self
    }
    pub fn tags(mut self, value: Optional<String>) -> Self {
        self.tags = value;
        self
    }
    pub fn search(mut self, value: Optional<String>) -> Self {
        self.search = value;
        self
    }
    pub fn current_page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_page = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferencesClientListOptions> {
        Ok(GatewaySecretReferencesClientListOptions {
            manager_type: self.manager_type,
            tags: self.tags,
            search: self.search,
            current_page: self.current_page,
            page_size: self.page_size,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferencesClientListOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferencesClientListOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferencesClientListOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientListOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferencesClientListOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientListOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001520`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewaySecretReferencesClientListOptionsManagerType {
    AwsSm,
    AzureKv,
    HashicorpVault,
    Unknown(String),
}
impl GatewaySecretReferencesClientListOptionsManagerType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::AwsSm => "aws_sm",
            Self::AzureKv => "azure_kv",
            Self::HashicorpVault => "hashicorp_vault",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewaySecretReferencesClientListOptionsManagerType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewaySecretReferencesClientListOptionsManagerType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "aws_sm" => Self::AwsSm,
            "azure_kv" => Self::AzureKv,
            "hashicorp_vault" => Self::HashicorpVault,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewaySecretReferencesClientListOptionsManagerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientListOptionsManagerType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001550`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferencesClientListResponse {
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewaySecretReferenceListItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferencesClientListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "data"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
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
impl GatewaySecretReferencesClientListResponse {
    pub fn builder() -> GatewaySecretReferencesClientListResponseBuilder {
        GatewaySecretReferencesClientListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001550";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferencesClientListResponseBuilder {
    object: Optional<String>,
    total: Optional<FiniteNumber>,
    data: Optional<Vec<GatewaySecretReferenceListItem>>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferencesClientListResponseBuilder {
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn data(mut self, value: Optional<Vec<GatewaySecretReferenceListItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferencesClientListResponse> {
        Ok(GatewaySecretReferencesClientListResponse {
            object: self.object,
            total: self.total,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferencesClientListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferencesClientListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferencesClientListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferencesClientListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001692`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferencesClientUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "auth_config", default)]
    pub auth_config: Optional<GatewaySecretReferencesClientUpdateRequestAuthConfig>,
    #[serde(rename = "secret_path", default)]
    pub secret_path: Optional<String>,
    #[serde(rename = "secret_key", default)]
    pub secret_key: Patch<String>,
    #[serde(rename = "allow_all_workspaces", default)]
    pub allow_all_workspaces: Optional<bool>,
    #[serde(rename = "allowed_workspaces", default)]
    pub allowed_workspaces: Optional<Vec<String>>,
    #[serde(rename = "tags", default)]
    pub tags: Patch<GatewaySecretReferencesClientUpdateRequestTags>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferencesClientUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "auth_config",
            "secret_path",
            "secret_key",
            "allow_all_workspaces",
            "allowed_workspaces",
            "tags",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.auth_config.is_unset() {
            map.serialize_entry("auth_config", &self.auth_config)?;
        }
        if !self.secret_path.is_unset() {
            map.serialize_entry("secret_path", &self.secret_path)?;
        }
        if !self.secret_key.is_unset() {
            map.serialize_entry("secret_key", &self.secret_key)?;
        }
        if !self.allow_all_workspaces.is_unset() {
            map.serialize_entry("allow_all_workspaces", &self.allow_all_workspaces)?;
        }
        if !self.allowed_workspaces.is_unset() {
            map.serialize_entry("allowed_workspaces", &self.allowed_workspaces)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySecretReferencesClientUpdateRequest {
    pub fn builder() -> GatewaySecretReferencesClientUpdateRequestBuilder {
        GatewaySecretReferencesClientUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001692";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferencesClientUpdateRequestBuilder {
    name: Optional<String>,
    description: Patch<String>,
    auth_config: Optional<GatewaySecretReferencesClientUpdateRequestAuthConfig>,
    secret_path: Optional<String>,
    secret_key: Patch<String>,
    allow_all_workspaces: Optional<bool>,
    allowed_workspaces: Optional<Vec<String>>,
    tags: Patch<GatewaySecretReferencesClientUpdateRequestTags>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferencesClientUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn auth_config(
        mut self,
        value: Optional<GatewaySecretReferencesClientUpdateRequestAuthConfig>,
    ) -> Self {
        self.auth_config = value;
        self
    }
    pub fn secret_path(mut self, value: Optional<String>) -> Self {
        self.secret_path = value;
        self
    }
    pub fn secret_key(mut self, value: Patch<String>) -> Self {
        self.secret_key = value;
        self
    }
    pub fn allow_all_workspaces(mut self, value: Optional<bool>) -> Self {
        self.allow_all_workspaces = value;
        self
    }
    pub fn allowed_workspaces(mut self, value: Optional<Vec<String>>) -> Self {
        self.allowed_workspaces = value;
        self
    }
    pub fn tags(mut self, value: Patch<GatewaySecretReferencesClientUpdateRequestTags>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferencesClientUpdateRequest> {
        Ok(GatewaySecretReferencesClientUpdateRequest {
            name: self.name,
            description: self.description,
            auth_config: self.auth_config,
            secret_path: self.secret_path,
            secret_key: self.secret_key,
            allow_all_workspaces: self.allow_all_workspaces,
            allowed_workspaces: self.allowed_workspaces,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferencesClientUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferencesClientUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferencesClientUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferencesClientUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001701`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferencesClientUpdateRequestAuthConfig {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferencesClientUpdateRequestAuthConfig {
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
impl GatewaySecretReferencesClientUpdateRequestAuthConfig {
    pub fn builder() -> GatewaySecretReferencesClientUpdateRequestAuthConfigBuilder {
        GatewaySecretReferencesClientUpdateRequestAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001701";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferencesClientUpdateRequestAuthConfigBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferencesClientUpdateRequestAuthConfigBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferencesClientUpdateRequestAuthConfig> {
        Ok(GatewaySecretReferencesClientUpdateRequestAuthConfig {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferencesClientUpdateRequestAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferencesClientUpdateRequestAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferencesClientUpdateRequestAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientUpdateRequestAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferencesClientUpdateRequestAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientUpdateRequestAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001714`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferencesClientUpdateRequestTags {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<String>>,
}
impl Serialize for GatewaySecretReferencesClientUpdateRequestTags {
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
impl GatewaySecretReferencesClientUpdateRequestTags {
    pub fn builder() -> GatewaySecretReferencesClientUpdateRequestTagsBuilder {
        GatewaySecretReferencesClientUpdateRequestTagsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001714";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferencesClientUpdateRequestTagsBuilder {
    extensions: Extensions<OpenValue<String>>,
}
impl GatewaySecretReferencesClientUpdateRequestTagsBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: OpenValue<String>) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferencesClientUpdateRequestTags> {
        Ok(GatewaySecretReferencesClientUpdateRequestTags {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferencesClientUpdateRequestTags> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferencesClientUpdateRequestTags::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferencesClientUpdateRequestTagsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientUpdateRequestTagsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferencesClientUpdateRequestTags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientUpdateRequestTags([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001716`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySecretReferencesClientUpdateResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySecretReferencesClientUpdateResponse {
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
impl GatewaySecretReferencesClientUpdateResponse {
    pub fn builder() -> GatewaySecretReferencesClientUpdateResponseBuilder {
        GatewaySecretReferencesClientUpdateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001716";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySecretReferencesClientUpdateResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewaySecretReferencesClientUpdateResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySecretReferencesClientUpdateResponse> {
        Ok(GatewaySecretReferencesClientUpdateResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySecretReferencesClientUpdateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySecretReferencesClientUpdateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySecretReferencesClientUpdateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientUpdateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySecretReferencesClientUpdateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySecretReferencesClientUpdateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000247`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySentenceCountParameters {
    #[serde(rename = "minSentences", default)]
    pub min_sentences: Optional<FiniteNumber>,
    #[serde(rename = "maxSentences", default)]
    pub max_sentences: Optional<FiniteNumber>,
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySentenceCountParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["minSentences", "maxSentences", "not"];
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
        if !self.min_sentences.is_unset() {
            map.serialize_entry("minSentences", &self.min_sentences)?;
        }
        if !self.max_sentences.is_unset() {
            map.serialize_entry("maxSentences", &self.max_sentences)?;
        }
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySentenceCountParameters {
    pub fn builder() -> GatewaySentenceCountParametersBuilder {
        GatewaySentenceCountParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000247";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySentenceCountParametersBuilder {
    min_sentences: Optional<FiniteNumber>,
    max_sentences: Optional<FiniteNumber>,
    not: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySentenceCountParametersBuilder {
    pub fn min_sentences(mut self, value: Optional<FiniteNumber>) -> Self {
        self.min_sentences = value;
        self
    }
    pub fn max_sentences(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_sentences = value;
        self
    }
    pub fn not(mut self, value: Optional<bool>) -> Self {
        self.not = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySentenceCountParameters> {
        Ok(GatewaySentenceCountParameters {
            min_sentences: self.min_sentences,
            max_sentences: self.max_sentences,
            not: self.not,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySentenceCountParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySentenceCountParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySentenceCountParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySentenceCountParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySentenceCountParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySentenceCountParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006300`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayServiceApiKeyCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "scopes")]
    pub scopes: Vec<GatewayApiKeyScope>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Patch<GatewayUsageLimitInput>,
    #[serde(rename = "defaults", default)]
    pub defaults: Patch<GatewayDefaultsInput>,
    #[serde(rename = "alert_emails", default)]
    pub alert_emails: Optional<Vec<String>>,
    #[serde(rename = "expires_at", default)]
    pub expires_at: Patch<String>,
    #[serde(rename = "rotation_policy", default)]
    pub rotation_policy: Patch<GatewayApiKeyRotationPolicy>,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayServiceApiKeyCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "scopes",
            "rate_limits",
            "usage_limits",
            "defaults",
            "alert_emails",
            "expires_at",
            "rotation_policy",
            "organisation_id",
            "workspace_id",
            "type",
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
        map.serialize_entry("scopes", &self.scopes)?;
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.defaults.is_unset() {
            map.serialize_entry("defaults", &self.defaults)?;
        }
        if !self.alert_emails.is_unset() {
            map.serialize_entry("alert_emails", &self.alert_emails)?;
        }
        if !self.expires_at.is_unset() {
            map.serialize_entry("expires_at", &self.expires_at)?;
        }
        if !self.rotation_policy.is_unset() {
            map.serialize_entry("rotation_policy", &self.rotation_policy)?;
        }
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayServiceApiKeyCreateRequest {
    pub fn builder() -> GatewayServiceApiKeyCreateRequestBuilder {
        GatewayServiceApiKeyCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006300";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayServiceApiKeyCreateRequestBuilder {
    name: Option<String>,
    description: Optional<String>,
    scopes: Option<Vec<GatewayApiKeyScope>>,
    rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    usage_limits: Patch<GatewayUsageLimitInput>,
    defaults: Patch<GatewayDefaultsInput>,
    alert_emails: Optional<Vec<String>>,
    expires_at: Patch<String>,
    rotation_policy: Patch<GatewayApiKeyRotationPolicy>,
    organisation_id: Option<String>,
    workspace_id: Option<String>,
    r#type: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayServiceApiKeyCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn scopes(mut self, value: Vec<GatewayApiKeyScope>) -> Self {
        self.scopes = Some(value);
        self
    }
    pub fn rate_limits(mut self, value: Patch<Vec<GatewayRateLimitInput>>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn usage_limits(mut self, value: Patch<GatewayUsageLimitInput>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn defaults(mut self, value: Patch<GatewayDefaultsInput>) -> Self {
        self.defaults = value;
        self
    }
    pub fn alert_emails(mut self, value: Optional<Vec<String>>) -> Self {
        self.alert_emails = value;
        self
    }
    pub fn expires_at(mut self, value: Patch<String>) -> Self {
        self.expires_at = value;
        self
    }
    pub fn rotation_policy(mut self, value: Patch<GatewayApiKeyRotationPolicy>) -> Self {
        self.rotation_policy = value;
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayServiceApiKeyCreateRequest> {
        Ok(GatewayServiceApiKeyCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            scopes: self
                .scopes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limits: self.rate_limits,
            usage_limits: self.usage_limits,
            defaults: self.defaults,
            alert_emails: self.alert_emails,
            expires_at: self.expires_at,
            rotation_policy: self.rotation_policy,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayServiceApiKeyCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayServiceApiKeyCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayServiceApiKeyCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayServiceApiKeyCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayServiceApiKeyCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayServiceApiKeyCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000330`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewaySydeGuardParameters {
    #[serde(rename = "prompt_injection_threshold", default)]
    pub prompt_injection_threshold: Optional<FiniteNumber>,
    #[serde(rename = "toxicity_threshold", default)]
    pub toxicity_threshold: Optional<FiniteNumber>,
    #[serde(rename = "evasion_threshold", default)]
    pub evasion_threshold: Optional<FiniteNumber>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewaySydeGuardParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "prompt_injection_threshold",
            "toxicity_threshold",
            "evasion_threshold",
            "timeout",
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
        if !self.prompt_injection_threshold.is_unset() {
            map.serialize_entry(
                "prompt_injection_threshold",
                &self.prompt_injection_threshold,
            )?;
        }
        if !self.toxicity_threshold.is_unset() {
            map.serialize_entry("toxicity_threshold", &self.toxicity_threshold)?;
        }
        if !self.evasion_threshold.is_unset() {
            map.serialize_entry("evasion_threshold", &self.evasion_threshold)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewaySydeGuardParameters {
    pub fn builder() -> GatewaySydeGuardParametersBuilder {
        GatewaySydeGuardParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000330";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewaySydeGuardParametersBuilder {
    prompt_injection_threshold: Optional<FiniteNumber>,
    toxicity_threshold: Optional<FiniteNumber>,
    evasion_threshold: Optional<FiniteNumber>,
    timeout: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewaySydeGuardParametersBuilder {
    pub fn prompt_injection_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.prompt_injection_threshold = value;
        self
    }
    pub fn toxicity_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.toxicity_threshold = value;
        self
    }
    pub fn evasion_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.evasion_threshold = value;
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewaySydeGuardParameters> {
        Ok(GatewaySydeGuardParameters {
            prompt_injection_threshold: self.prompt_injection_threshold,
            toxicity_threshold: self.toxicity_threshold,
            evasion_threshold: self.evasion_threshold,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewaySydeGuardParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewaySydeGuardParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewaySydeGuardParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySydeGuardParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewaySydeGuardParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewaySydeGuardParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001968`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayTokenPricing {
    #[serde(rename = "price", default)]
    pub price: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayTokenPricing {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["price"];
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
        if !self.price.is_unset() {
            map.serialize_entry("price", &self.price)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayTokenPricing {
    pub fn builder() -> GatewayTokenPricingBuilder {
        GatewayTokenPricingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001968";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayTokenPricingBuilder {
    price: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayTokenPricingBuilder {
    pub fn price(mut self, value: Optional<FiniteNumber>) -> Self {
        self.price = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayTokenPricing> {
        Ok(GatewayTokenPricing {
            price: self.price,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayTokenPricing> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayTokenPricing::parse(value, mode)
    }
}
impl fmt::Debug for GatewayTokenPricingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayTokenPricingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayTokenPricing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayTokenPricing([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001183`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUpdateUsageLimitsPolicyRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "conditions", default)]
    pub conditions: Optional<Vec<GatewayRequestCondition>>,
    #[serde(rename = "credit_limit", default)]
    pub credit_limit: Optional<FiniteNumber>,
    #[serde(rename = "alert_threshold", default)]
    pub alert_threshold: Patch<FiniteNumber>,
    #[serde(rename = "periodic_reset", default)]
    pub periodic_reset: Patch<String>,
    #[serde(rename = "periodic_reset_days", default)]
    pub periodic_reset_days: Patch<FiniteNumber>,
    #[serde(rename = "next_usage_reset_at", default)]
    pub next_usage_reset_at: Patch<String>,
    #[serde(rename = "reset_usage_for_value", default)]
    pub reset_usage_for_value: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUpdateUsageLimitsPolicyRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "conditions",
            "credit_limit",
            "alert_threshold",
            "periodic_reset",
            "periodic_reset_days",
            "next_usage_reset_at",
            "reset_usage_for_value",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.conditions.is_unset() {
            map.serialize_entry("conditions", &self.conditions)?;
        }
        if !self.credit_limit.is_unset() {
            map.serialize_entry("credit_limit", &self.credit_limit)?;
        }
        if !self.alert_threshold.is_unset() {
            map.serialize_entry("alert_threshold", &self.alert_threshold)?;
        }
        if !self.periodic_reset.is_unset() {
            map.serialize_entry("periodic_reset", &self.periodic_reset)?;
        }
        if !self.periodic_reset_days.is_unset() {
            map.serialize_entry("periodic_reset_days", &self.periodic_reset_days)?;
        }
        if !self.next_usage_reset_at.is_unset() {
            map.serialize_entry("next_usage_reset_at", &self.next_usage_reset_at)?;
        }
        if !self.reset_usage_for_value.is_unset() {
            map.serialize_entry("reset_usage_for_value", &self.reset_usage_for_value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUpdateUsageLimitsPolicyRequest {
    pub fn builder() -> GatewayUpdateUsageLimitsPolicyRequestBuilder {
        GatewayUpdateUsageLimitsPolicyRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001183";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUpdateUsageLimitsPolicyRequestBuilder {
    name: Optional<String>,
    description: Patch<String>,
    conditions: Optional<Vec<GatewayRequestCondition>>,
    credit_limit: Optional<FiniteNumber>,
    alert_threshold: Patch<FiniteNumber>,
    periodic_reset: Patch<String>,
    periodic_reset_days: Patch<FiniteNumber>,
    next_usage_reset_at: Patch<String>,
    reset_usage_for_value: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUpdateUsageLimitsPolicyRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn conditions(mut self, value: Optional<Vec<GatewayRequestCondition>>) -> Self {
        self.conditions = value;
        self
    }
    pub fn credit_limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.credit_limit = value;
        self
    }
    pub fn alert_threshold(mut self, value: Patch<FiniteNumber>) -> Self {
        self.alert_threshold = value;
        self
    }
    pub fn periodic_reset(mut self, value: Patch<String>) -> Self {
        self.periodic_reset = value;
        self
    }
    pub fn periodic_reset_days(mut self, value: Patch<FiniteNumber>) -> Self {
        self.periodic_reset_days = value;
        self
    }
    pub fn next_usage_reset_at(mut self, value: Patch<String>) -> Self {
        self.next_usage_reset_at = value;
        self
    }
    pub fn reset_usage_for_value(mut self, value: Optional<String>) -> Self {
        self.reset_usage_for_value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUpdateUsageLimitsPolicyRequest> {
        Ok(GatewayUpdateUsageLimitsPolicyRequest {
            name: self.name,
            description: self.description,
            conditions: self.conditions,
            credit_limit: self.credit_limit,
            alert_threshold: self.alert_threshold,
            periodic_reset: self.periodic_reset,
            periodic_reset_days: self.periodic_reset_days,
            next_usage_reset_at: self.next_usage_reset_at,
            reset_usage_for_value: self.reset_usage_for_value,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUpdateUsageLimitsPolicyRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUpdateUsageLimitsPolicyRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUpdateUsageLimitsPolicyRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUpdateUsageLimitsPolicyRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUpdateUsageLimitsPolicyRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUpdateUsageLimitsPolicyRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000313`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUppercaseParameters {
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUppercaseParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["not"];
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
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUppercaseParameters {
    pub fn builder() -> GatewayUppercaseParametersBuilder {
        GatewayUppercaseParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000313";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUppercaseParametersBuilder {
    not: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUppercaseParametersBuilder {
    pub fn not(mut self, value: Optional<bool>) -> Self {
        self.not = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUppercaseParameters> {
        Ok(GatewayUppercaseParameters {
            not: self.not,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUppercaseParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUppercaseParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUppercaseParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUppercaseParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUppercaseParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUppercaseParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001737`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUpsertMcpServerMappingRequest {
    #[serde(rename = "run_on", default)]
    pub run_on: Optional<Vec<String>>,
    #[serde(rename = "mcp_integration_capability_ids", default)]
    pub mcp_integration_capability_ids: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUpsertMcpServerMappingRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["run_on", "mcp_integration_capability_ids"];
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
        if !self.run_on.is_unset() {
            map.serialize_entry("run_on", &self.run_on)?;
        }
        if !self.mcp_integration_capability_ids.is_unset() {
            map.serialize_entry(
                "mcp_integration_capability_ids",
                &self.mcp_integration_capability_ids,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUpsertMcpServerMappingRequest {
    pub fn builder() -> GatewayUpsertMcpServerMappingRequestBuilder {
        GatewayUpsertMcpServerMappingRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001737";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUpsertMcpServerMappingRequestBuilder {
    run_on: Optional<Vec<String>>,
    mcp_integration_capability_ids: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUpsertMcpServerMappingRequestBuilder {
    pub fn run_on(mut self, value: Optional<Vec<String>>) -> Self {
        self.run_on = value;
        self
    }
    pub fn mcp_integration_capability_ids(mut self, value: Optional<Vec<String>>) -> Self {
        self.mcp_integration_capability_ids = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUpsertMcpServerMappingRequest> {
        Ok(GatewayUpsertMcpServerMappingRequest {
            run_on: self.run_on,
            mcp_integration_capability_ids: self.mcp_integration_capability_ids,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUpsertMcpServerMappingRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUpsertMcpServerMappingRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUpsertMcpServerMappingRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUpsertMcpServerMappingRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUpsertMcpServerMappingRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUpsertMcpServerMappingRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001745`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUpsertMcpServerMappingResponse {
    #[serde(rename = "map_id")]
    pub map_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUpsertMcpServerMappingResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["map_id"];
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
        map.serialize_entry("map_id", &self.map_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUpsertMcpServerMappingResponse {
    pub fn builder() -> GatewayUpsertMcpServerMappingResponseBuilder {
        GatewayUpsertMcpServerMappingResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001745";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUpsertMcpServerMappingResponseBuilder {
    map_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUpsertMcpServerMappingResponseBuilder {
    pub fn map_id(mut self, value: String) -> Self {
        self.map_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUpsertMcpServerMappingResponse> {
        Ok(GatewayUpsertMcpServerMappingResponse {
            map_id: self
                .map_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUpsertMcpServerMappingResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUpsertMcpServerMappingResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUpsertMcpServerMappingResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUpsertMcpServerMappingResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUpsertMcpServerMappingResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUpsertMcpServerMappingResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006632`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimit {
    #[serde(rename = "credit_limit", default)]
    pub credit_limit: Optional<FiniteNumber>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "alert_threshold", default)]
    pub alert_threshold: Optional<FiniteNumber>,
    #[serde(rename = "periodic_reset", default)]
    pub periodic_reset: Patch<String>,
    #[serde(rename = "periodic_reset_days", default)]
    pub periodic_reset_days: Patch<FiniteNumber>,
    #[serde(rename = "next_usage_reset_at", default)]
    pub next_usage_reset_at: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimit {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "credit_limit",
            "type",
            "alert_threshold",
            "periodic_reset",
            "periodic_reset_days",
            "next_usage_reset_at",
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
        if !self.credit_limit.is_unset() {
            map.serialize_entry("credit_limit", &self.credit_limit)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.alert_threshold.is_unset() {
            map.serialize_entry("alert_threshold", &self.alert_threshold)?;
        }
        if !self.periodic_reset.is_unset() {
            map.serialize_entry("periodic_reset", &self.periodic_reset)?;
        }
        if !self.periodic_reset_days.is_unset() {
            map.serialize_entry("periodic_reset_days", &self.periodic_reset_days)?;
        }
        if !self.next_usage_reset_at.is_unset() {
            map.serialize_entry("next_usage_reset_at", &self.next_usage_reset_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimit {
    pub fn builder() -> GatewayUsageLimitBuilder {
        GatewayUsageLimitBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006632";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitBuilder {
    credit_limit: Optional<FiniteNumber>,
    r#type: Optional<String>,
    alert_threshold: Optional<FiniteNumber>,
    periodic_reset: Patch<String>,
    periodic_reset_days: Patch<FiniteNumber>,
    next_usage_reset_at: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitBuilder {
    pub fn credit_limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.credit_limit = value;
        self
    }
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn alert_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.alert_threshold = value;
        self
    }
    pub fn periodic_reset(mut self, value: Patch<String>) -> Self {
        self.periodic_reset = value;
        self
    }
    pub fn periodic_reset_days(mut self, value: Patch<FiniteNumber>) -> Self {
        self.periodic_reset_days = value;
        self
    }
    pub fn next_usage_reset_at(mut self, value: Patch<String>) -> Self {
        self.next_usage_reset_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimit> {
        Ok(GatewayUsageLimit {
            credit_limit: self.credit_limit,
            r#type: self.r#type,
            alert_threshold: self.alert_threshold,
            periodic_reset: self.periodic_reset,
            periodic_reset_days: self.periodic_reset_days,
            next_usage_reset_at: self.next_usage_reset_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimit> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimit::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimit([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006129`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitInput {
    #[serde(rename = "credit_limit", default)]
    pub credit_limit: Optional<FiniteNumber>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<GatewayUsageLimitInputType>,
    #[serde(rename = "alert_threshold", default)]
    pub alert_threshold: Optional<FiniteNumber>,
    #[serde(rename = "periodic_reset", default)]
    pub periodic_reset: Patch<GatewayUsageLimitInputPeriodicReset>,
    #[serde(rename = "periodic_reset_days", default)]
    pub periodic_reset_days: Patch<FiniteNumber>,
    #[serde(rename = "next_usage_reset_at", default)]
    pub next_usage_reset_at: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitInput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "credit_limit",
            "type",
            "alert_threshold",
            "periodic_reset",
            "periodic_reset_days",
            "next_usage_reset_at",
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
        if !self.credit_limit.is_unset() {
            map.serialize_entry("credit_limit", &self.credit_limit)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.alert_threshold.is_unset() {
            map.serialize_entry("alert_threshold", &self.alert_threshold)?;
        }
        if !self.periodic_reset.is_unset() {
            map.serialize_entry("periodic_reset", &self.periodic_reset)?;
        }
        if !self.periodic_reset_days.is_unset() {
            map.serialize_entry("periodic_reset_days", &self.periodic_reset_days)?;
        }
        if !self.next_usage_reset_at.is_unset() {
            map.serialize_entry("next_usage_reset_at", &self.next_usage_reset_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimitInput {
    pub fn builder() -> GatewayUsageLimitInputBuilder {
        GatewayUsageLimitInputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006129";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitInputBuilder {
    credit_limit: Optional<FiniteNumber>,
    r#type: Optional<GatewayUsageLimitInputType>,
    alert_threshold: Optional<FiniteNumber>,
    periodic_reset: Patch<GatewayUsageLimitInputPeriodicReset>,
    periodic_reset_days: Patch<FiniteNumber>,
    next_usage_reset_at: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitInputBuilder {
    pub fn credit_limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.credit_limit = value;
        self
    }
    pub fn r#type(mut self, value: Optional<GatewayUsageLimitInputType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn alert_threshold(mut self, value: Optional<FiniteNumber>) -> Self {
        self.alert_threshold = value;
        self
    }
    pub fn periodic_reset(mut self, value: Patch<GatewayUsageLimitInputPeriodicReset>) -> Self {
        self.periodic_reset = value;
        self
    }
    pub fn periodic_reset_days(mut self, value: Patch<FiniteNumber>) -> Self {
        self.periodic_reset_days = value;
        self
    }
    pub fn next_usage_reset_at(mut self, value: Patch<String>) -> Self {
        self.next_usage_reset_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitInput> {
        Ok(GatewayUsageLimitInput {
            credit_limit: self.credit_limit,
            r#type: self.r#type,
            alert_threshold: self.alert_threshold,
            periodic_reset: self.periodic_reset,
            periodic_reset_days: self.periodic_reset_days,
            next_usage_reset_at: self.next_usage_reset_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitInput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitInput::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitInputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitInputBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006141`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayUsageLimitInputPeriodicReset {
    Monthly,
    Weekly,
    Unknown(String),
}
impl GatewayUsageLimitInputPeriodicReset {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Monthly => "monthly",
            Self::Weekly => "weekly",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayUsageLimitInputPeriodicReset {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayUsageLimitInputPeriodicReset {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "monthly" => Self::Monthly,
            "weekly" => Self::Weekly,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayUsageLimitInputPeriodicReset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitInputPeriodicReset([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006136`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayUsageLimitInputType {
    Cost,
    Tokens,
    Unknown(String),
}
impl GatewayUsageLimitInputType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Cost => "cost",
            Self::Tokens => "tokens",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayUsageLimitInputType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayUsageLimitInputType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "cost" => Self::Cost,
            "tokens" => Self::Tokens,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayUsageLimitInputType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitInputType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001210`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientDeleteResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsClientDeleteResponse {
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
impl GatewayUsageLimitsClientDeleteResponse {
    pub fn builder() -> GatewayUsageLimitsClientDeleteResponseBuilder {
        GatewayUsageLimitsClientDeleteResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001210";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientDeleteResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsClientDeleteResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientDeleteResponse> {
        Ok(GatewayUsageLimitsClientDeleteResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientDeleteResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientDeleteResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientDeleteResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientDeleteResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientDeleteResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientDeleteResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001172`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientGetOptions {
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "include_usage", default)]
    pub include_usage: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsClientGetOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status", "include_usage"];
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
        if !self.include_usage.is_unset() {
            map.serialize_entry("include_usage", &self.include_usage)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimitsClientGetOptions {
    pub fn builder() -> GatewayUsageLimitsClientGetOptionsBuilder {
        GatewayUsageLimitsClientGetOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001172";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientGetOptionsBuilder {
    status: Optional<String>,
    include_usage: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsClientGetOptionsBuilder {
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn include_usage(mut self, value: Optional<bool>) -> Self {
        self.include_usage = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientGetOptions> {
        Ok(GatewayUsageLimitsClientGetOptions {
            status: self.status,
            include_usage: self.include_usage,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientGetOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientGetOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientGetOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientGetOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientGetOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientGetOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001178`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientGetResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "conditions", default)]
    pub conditions: Optional<Vec<GatewayCondition>>,
    #[serde(rename = "group_by", default)]
    pub group_by: Optional<Vec<GatewayGroupBy>>,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "credit_limit", default)]
    pub credit_limit: Optional<FiniteNumber>,
    #[serde(rename = "alert_threshold", default)]
    pub alert_threshold: Patch<FiniteNumber>,
    #[serde(rename = "periodic_reset", default)]
    pub periodic_reset: Patch<String>,
    #[serde(rename = "periodic_reset_days", default)]
    pub periodic_reset_days: Patch<FiniteNumber>,
    #[serde(rename = "next_usage_reset_at", default)]
    pub next_usage_reset_at: Patch<String>,
    #[serde(rename = "last_reset_at", default)]
    pub last_reset_at: Patch<String>,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "value_key_usage_map", default)]
    pub value_key_usage_map: Optional<GatewayUsageLimitsClientGetResponseValueKeyUsageMap>,
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsClientGetResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "conditions",
            "group_by",
            "type",
            "credit_limit",
            "alert_threshold",
            "periodic_reset",
            "periodic_reset_days",
            "next_usage_reset_at",
            "last_reset_at",
            "status",
            "workspace_id",
            "organisation_id",
            "created_at",
            "last_updated_at",
            "value_key_usage_map",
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
        map.serialize_entry("id", &self.id)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.conditions.is_unset() {
            map.serialize_entry("conditions", &self.conditions)?;
        }
        if !self.group_by.is_unset() {
            map.serialize_entry("group_by", &self.group_by)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        if !self.credit_limit.is_unset() {
            map.serialize_entry("credit_limit", &self.credit_limit)?;
        }
        if !self.alert_threshold.is_unset() {
            map.serialize_entry("alert_threshold", &self.alert_threshold)?;
        }
        if !self.periodic_reset.is_unset() {
            map.serialize_entry("periodic_reset", &self.periodic_reset)?;
        }
        if !self.periodic_reset_days.is_unset() {
            map.serialize_entry("periodic_reset_days", &self.periodic_reset_days)?;
        }
        if !self.next_usage_reset_at.is_unset() {
            map.serialize_entry("next_usage_reset_at", &self.next_usage_reset_at)?;
        }
        if !self.last_reset_at.is_unset() {
            map.serialize_entry("last_reset_at", &self.last_reset_at)?;
        }
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        if !self.value_key_usage_map.is_unset() {
            map.serialize_entry("value_key_usage_map", &self.value_key_usage_map)?;
        }
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimitsClientGetResponse {
    pub fn builder() -> GatewayUsageLimitsClientGetResponseBuilder {
        GatewayUsageLimitsClientGetResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001178";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientGetResponseBuilder {
    id: Option<String>,
    name: Patch<String>,
    conditions: Optional<Vec<GatewayCondition>>,
    group_by: Optional<Vec<GatewayGroupBy>>,
    r#type: Option<String>,
    credit_limit: Optional<FiniteNumber>,
    alert_threshold: Patch<FiniteNumber>,
    periodic_reset: Patch<String>,
    periodic_reset_days: Patch<FiniteNumber>,
    next_usage_reset_at: Patch<String>,
    last_reset_at: Patch<String>,
    status: Option<String>,
    workspace_id: Option<String>,
    organisation_id: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    value_key_usage_map: Optional<GatewayUsageLimitsClientGetResponseValueKeyUsageMap>,
    object: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsClientGetResponseBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn conditions(mut self, value: Optional<Vec<GatewayCondition>>) -> Self {
        self.conditions = value;
        self
    }
    pub fn group_by(mut self, value: Optional<Vec<GatewayGroupBy>>) -> Self {
        self.group_by = value;
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn credit_limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.credit_limit = value;
        self
    }
    pub fn alert_threshold(mut self, value: Patch<FiniteNumber>) -> Self {
        self.alert_threshold = value;
        self
    }
    pub fn periodic_reset(mut self, value: Patch<String>) -> Self {
        self.periodic_reset = value;
        self
    }
    pub fn periodic_reset_days(mut self, value: Patch<FiniteNumber>) -> Self {
        self.periodic_reset_days = value;
        self
    }
    pub fn next_usage_reset_at(mut self, value: Patch<String>) -> Self {
        self.next_usage_reset_at = value;
        self
    }
    pub fn last_reset_at(mut self, value: Patch<String>) -> Self {
        self.last_reset_at = value;
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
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
    pub fn value_key_usage_map(
        mut self,
        value: Optional<GatewayUsageLimitsClientGetResponseValueKeyUsageMap>,
    ) -> Self {
        self.value_key_usage_map = value;
        self
    }
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientGetResponse> {
        Ok(GatewayUsageLimitsClientGetResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            conditions: self.conditions,
            group_by: self.group_by,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            credit_limit: self.credit_limit,
            alert_threshold: self.alert_threshold,
            periodic_reset: self.periodic_reset,
            periodic_reset_days: self.periodic_reset_days,
            next_usage_reset_at: self.next_usage_reset_at,
            last_reset_at: self.last_reset_at,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value_key_usage_map: self.value_key_usage_map,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientGetResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientGetResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientGetResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientGetResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientGetResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientGetResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001124`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientGetResponseValueKeyUsageMap {
    #[serde(flatten)]
    pub extensions: Extensions<OpenValue<GatewayValueKeyUsage>>,
}
impl Serialize for GatewayUsageLimitsClientGetResponseValueKeyUsageMap {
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
impl GatewayUsageLimitsClientGetResponseValueKeyUsageMap {
    pub fn builder() -> GatewayUsageLimitsClientGetResponseValueKeyUsageMapBuilder {
        GatewayUsageLimitsClientGetResponseValueKeyUsageMapBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001124";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientGetResponseValueKeyUsageMapBuilder {
    extensions: Extensions<OpenValue<GatewayValueKeyUsage>>,
}
impl GatewayUsageLimitsClientGetResponseValueKeyUsageMapBuilder {
    pub fn extension(
        mut self,
        key: impl Into<String>,
        value: OpenValue<GatewayValueKeyUsage>,
    ) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientGetResponseValueKeyUsageMap> {
        Ok(GatewayUsageLimitsClientGetResponseValueKeyUsageMap {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientGetResponseValueKeyUsageMap> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientGetResponseValueKeyUsageMap::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientGetResponseValueKeyUsageMapBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientGetResponseValueKeyUsageMapBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientGetResponseValueKeyUsageMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientGetResponseValueKeyUsageMap([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001212`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientListEntitiesOptions {
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "search", default)]
    pub search: Optional<String>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "current_page", default)]
    pub current_page: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsClientListEntitiesOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status", "search", "page_size", "current_page"];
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
        if !self.search.is_unset() {
            map.serialize_entry("search", &self.search)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("current_page", &self.current_page)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimitsClientListEntitiesOptions {
    pub fn builder() -> GatewayUsageLimitsClientListEntitiesOptionsBuilder {
        GatewayUsageLimitsClientListEntitiesOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001212";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientListEntitiesOptionsBuilder {
    status: Optional<String>,
    search: Optional<String>,
    page_size: Optional<FiniteNumber>,
    current_page: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsClientListEntitiesOptionsBuilder {
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn search(mut self, value: Optional<String>) -> Self {
        self.search = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn current_page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_page = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientListEntitiesOptions> {
        Ok(GatewayUsageLimitsClientListEntitiesOptions {
            status: self.status,
            search: self.search,
            page_size: self.page_size,
            current_page: self.current_page,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientListEntitiesOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientListEntitiesOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientListEntitiesOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientListEntitiesOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientListEntitiesOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientListEntitiesOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001230`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientListEntitiesResponse {
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayUsageLimitsPolicyEntity>>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsClientListEntitiesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "data", "total"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimitsClientListEntitiesResponse {
    pub fn builder() -> GatewayUsageLimitsClientListEntitiesResponseBuilder {
        GatewayUsageLimitsClientListEntitiesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001230";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientListEntitiesResponseBuilder {
    object: Optional<String>,
    data: Optional<Vec<GatewayUsageLimitsPolicyEntity>>,
    total: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsClientListEntitiesResponseBuilder {
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn data(mut self, value: Optional<Vec<GatewayUsageLimitsPolicyEntity>>) -> Self {
        self.data = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientListEntitiesResponse> {
        Ok(GatewayUsageLimitsClientListEntitiesResponse {
            object: self.object,
            data: self.data,
            total: self.total,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientListEntitiesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientListEntitiesResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientListEntitiesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientListEntitiesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientListEntitiesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientListEntitiesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001053`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientListOptions {
    #[serde(rename = "workspace_id", default)]
    pub workspace_id: Optional<String>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "page_size", default)]
    pub page_size: Optional<FiniteNumber>,
    #[serde(rename = "current_page", default)]
    pub current_page: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsClientListOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "workspace_id",
            "status",
            "type",
            "page_size",
            "current_page",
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
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.page_size.is_unset() {
            map.serialize_entry("page_size", &self.page_size)?;
        }
        if !self.current_page.is_unset() {
            map.serialize_entry("current_page", &self.current_page)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimitsClientListOptions {
    pub fn builder() -> GatewayUsageLimitsClientListOptionsBuilder {
        GatewayUsageLimitsClientListOptionsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001053";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientListOptionsBuilder {
    workspace_id: Optional<String>,
    status: Optional<String>,
    r#type: Optional<String>,
    page_size: Optional<FiniteNumber>,
    current_page: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsClientListOptionsBuilder {
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn page_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.page_size = value;
        self
    }
    pub fn current_page(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_page = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientListOptions> {
        Ok(GatewayUsageLimitsClientListOptions {
            workspace_id: self.workspace_id,
            status: self.status,
            r#type: self.r#type,
            page_size: self.page_size,
            current_page: self.current_page,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientListOptions> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientListOptions::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientListOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientListOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientListOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientListOptions([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001125`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientListResponse {
    #[serde(rename = "object", default)]
    pub object: Optional<String>,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<GatewayUsageLimitsPolicy>>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsClientListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "data", "total"];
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
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimitsClientListResponse {
    pub fn builder() -> GatewayUsageLimitsClientListResponseBuilder {
        GatewayUsageLimitsClientListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001125";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientListResponseBuilder {
    object: Optional<String>,
    data: Optional<Vec<GatewayUsageLimitsPolicy>>,
    total: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsClientListResponseBuilder {
    pub fn object(mut self, value: Optional<String>) -> Self {
        self.object = value;
        self
    }
    pub fn data(mut self, value: Optional<Vec<GatewayUsageLimitsPolicy>>) -> Self {
        self.data = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientListResponse> {
        Ok(GatewayUsageLimitsClientListResponse {
            object: self.object,
            data: self.data,
            total: self.total,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001238`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientResetEntityResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsClientResetEntityResponse {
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
impl GatewayUsageLimitsClientResetEntityResponse {
    pub fn builder() -> GatewayUsageLimitsClientResetEntityResponseBuilder {
        GatewayUsageLimitsClientResetEntityResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001238";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientResetEntityResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsClientResetEntityResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientResetEntityResponse> {
        Ok(GatewayUsageLimitsClientResetEntityResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientResetEntityResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientResetEntityResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientResetEntityResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientResetEntityResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientResetEntityResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientResetEntityResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001208`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsClientUpdateResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsClientUpdateResponse {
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
impl GatewayUsageLimitsClientUpdateResponse {
    pub fn builder() -> GatewayUsageLimitsClientUpdateResponseBuilder {
        GatewayUsageLimitsClientUpdateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001208";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsClientUpdateResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsClientUpdateResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsClientUpdateResponse> {
        Ok(GatewayUsageLimitsClientUpdateResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsClientUpdateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsClientUpdateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsClientUpdateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientUpdateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsClientUpdateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsClientUpdateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001090`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsPolicy {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "conditions", default)]
    pub conditions: Optional<Vec<GatewayCondition>>,
    #[serde(rename = "group_by", default)]
    pub group_by: Optional<Vec<GatewayGroupBy>>,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "credit_limit", default)]
    pub credit_limit: Optional<FiniteNumber>,
    #[serde(rename = "alert_threshold", default)]
    pub alert_threshold: Patch<FiniteNumber>,
    #[serde(rename = "periodic_reset", default)]
    pub periodic_reset: Patch<String>,
    #[serde(rename = "periodic_reset_days", default)]
    pub periodic_reset_days: Patch<FiniteNumber>,
    #[serde(rename = "next_usage_reset_at", default)]
    pub next_usage_reset_at: Patch<String>,
    #[serde(rename = "last_reset_at", default)]
    pub last_reset_at: Patch<String>,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "value_key_usage_map", default)]
    pub value_key_usage_map: Optional<GatewayUsageLimitsClientGetResponseValueKeyUsageMap>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsPolicy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "conditions",
            "group_by",
            "type",
            "credit_limit",
            "alert_threshold",
            "periodic_reset",
            "periodic_reset_days",
            "next_usage_reset_at",
            "last_reset_at",
            "status",
            "workspace_id",
            "organisation_id",
            "created_at",
            "last_updated_at",
            "value_key_usage_map",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.conditions.is_unset() {
            map.serialize_entry("conditions", &self.conditions)?;
        }
        if !self.group_by.is_unset() {
            map.serialize_entry("group_by", &self.group_by)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        if !self.credit_limit.is_unset() {
            map.serialize_entry("credit_limit", &self.credit_limit)?;
        }
        if !self.alert_threshold.is_unset() {
            map.serialize_entry("alert_threshold", &self.alert_threshold)?;
        }
        if !self.periodic_reset.is_unset() {
            map.serialize_entry("periodic_reset", &self.periodic_reset)?;
        }
        if !self.periodic_reset_days.is_unset() {
            map.serialize_entry("periodic_reset_days", &self.periodic_reset_days)?;
        }
        if !self.next_usage_reset_at.is_unset() {
            map.serialize_entry("next_usage_reset_at", &self.next_usage_reset_at)?;
        }
        if !self.last_reset_at.is_unset() {
            map.serialize_entry("last_reset_at", &self.last_reset_at)?;
        }
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        if !self.value_key_usage_map.is_unset() {
            map.serialize_entry("value_key_usage_map", &self.value_key_usage_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimitsPolicy {
    pub fn builder() -> GatewayUsageLimitsPolicyBuilder {
        GatewayUsageLimitsPolicyBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001090";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsPolicyBuilder {
    id: Option<String>,
    name: Patch<String>,
    conditions: Optional<Vec<GatewayCondition>>,
    group_by: Optional<Vec<GatewayGroupBy>>,
    r#type: Option<String>,
    credit_limit: Optional<FiniteNumber>,
    alert_threshold: Patch<FiniteNumber>,
    periodic_reset: Patch<String>,
    periodic_reset_days: Patch<FiniteNumber>,
    next_usage_reset_at: Patch<String>,
    last_reset_at: Patch<String>,
    status: Option<String>,
    workspace_id: Option<String>,
    organisation_id: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    value_key_usage_map: Optional<GatewayUsageLimitsClientGetResponseValueKeyUsageMap>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsPolicyBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn conditions(mut self, value: Optional<Vec<GatewayCondition>>) -> Self {
        self.conditions = value;
        self
    }
    pub fn group_by(mut self, value: Optional<Vec<GatewayGroupBy>>) -> Self {
        self.group_by = value;
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn credit_limit(mut self, value: Optional<FiniteNumber>) -> Self {
        self.credit_limit = value;
        self
    }
    pub fn alert_threshold(mut self, value: Patch<FiniteNumber>) -> Self {
        self.alert_threshold = value;
        self
    }
    pub fn periodic_reset(mut self, value: Patch<String>) -> Self {
        self.periodic_reset = value;
        self
    }
    pub fn periodic_reset_days(mut self, value: Patch<FiniteNumber>) -> Self {
        self.periodic_reset_days = value;
        self
    }
    pub fn next_usage_reset_at(mut self, value: Patch<String>) -> Self {
        self.next_usage_reset_at = value;
        self
    }
    pub fn last_reset_at(mut self, value: Patch<String>) -> Self {
        self.last_reset_at = value;
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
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
    pub fn value_key_usage_map(
        mut self,
        value: Optional<GatewayUsageLimitsClientGetResponseValueKeyUsageMap>,
    ) -> Self {
        self.value_key_usage_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsPolicy> {
        Ok(GatewayUsageLimitsPolicy {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            conditions: self.conditions,
            group_by: self.group_by,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            credit_limit: self.credit_limit,
            alert_threshold: self.alert_threshold,
            periodic_reset: self.periodic_reset,
            periodic_reset_days: self.periodic_reset_days,
            next_usage_reset_at: self.next_usage_reset_at,
            last_reset_at: self.last_reset_at,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value_key_usage_map: self.value_key_usage_map,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsPolicy> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsPolicy::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsPolicyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsPolicyBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsPolicy([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001222`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUsageLimitsPolicyEntity {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "value_key", default)]
    pub value_key: Optional<String>,
    #[serde(rename = "current_usage", default)]
    pub current_usage: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUsageLimitsPolicyEntity {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "value_key", "current_usage"];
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
        if !self.value_key.is_unset() {
            map.serialize_entry("value_key", &self.value_key)?;
        }
        if !self.current_usage.is_unset() {
            map.serialize_entry("current_usage", &self.current_usage)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUsageLimitsPolicyEntity {
    pub fn builder() -> GatewayUsageLimitsPolicyEntityBuilder {
        GatewayUsageLimitsPolicyEntityBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001222";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUsageLimitsPolicyEntityBuilder {
    id: Optional<String>,
    value_key: Optional<String>,
    current_usage: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUsageLimitsPolicyEntityBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn value_key(mut self, value: Optional<String>) -> Self {
        self.value_key = value;
        self
    }
    pub fn current_usage(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_usage = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUsageLimitsPolicyEntity> {
        Ok(GatewayUsageLimitsPolicyEntity {
            id: self.id,
            value_key: self.value_key,
            current_usage: self.current_usage,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUsageLimitsPolicyEntity> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUsageLimitsPolicyEntity::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUsageLimitsPolicyEntityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsPolicyEntityBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUsageLimitsPolicyEntity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUsageLimitsPolicyEntity([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006320`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayUserApiKeyCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "scopes")]
    pub scopes: Vec<GatewayApiKeyScope>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Patch<GatewayUsageLimitInput>,
    #[serde(rename = "defaults", default)]
    pub defaults: Patch<GatewayDefaultsInput>,
    #[serde(rename = "alert_emails", default)]
    pub alert_emails: Optional<Vec<String>>,
    #[serde(rename = "expires_at", default)]
    pub expires_at: Patch<String>,
    #[serde(rename = "rotation_policy", default)]
    pub rotation_policy: Patch<GatewayApiKeyRotationPolicy>,
    #[serde(rename = "organisation_id")]
    pub organisation_id: String,
    #[serde(rename = "workspace_id")]
    pub workspace_id: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "user_id")]
    pub user_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayUserApiKeyCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "scopes",
            "rate_limits",
            "usage_limits",
            "defaults",
            "alert_emails",
            "expires_at",
            "rotation_policy",
            "organisation_id",
            "workspace_id",
            "type",
            "user_id",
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
        map.serialize_entry("scopes", &self.scopes)?;
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.defaults.is_unset() {
            map.serialize_entry("defaults", &self.defaults)?;
        }
        if !self.alert_emails.is_unset() {
            map.serialize_entry("alert_emails", &self.alert_emails)?;
        }
        if !self.expires_at.is_unset() {
            map.serialize_entry("expires_at", &self.expires_at)?;
        }
        if !self.rotation_policy.is_unset() {
            map.serialize_entry("rotation_policy", &self.rotation_policy)?;
        }
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("user_id", &self.user_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayUserApiKeyCreateRequest {
    pub fn builder() -> GatewayUserApiKeyCreateRequestBuilder {
        GatewayUserApiKeyCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006320";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayUserApiKeyCreateRequestBuilder {
    name: Option<String>,
    description: Optional<String>,
    scopes: Option<Vec<GatewayApiKeyScope>>,
    rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    usage_limits: Patch<GatewayUsageLimitInput>,
    defaults: Patch<GatewayDefaultsInput>,
    alert_emails: Optional<Vec<String>>,
    expires_at: Patch<String>,
    rotation_policy: Patch<GatewayApiKeyRotationPolicy>,
    organisation_id: Option<String>,
    workspace_id: Option<String>,
    r#type: Option<String>,
    user_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayUserApiKeyCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn scopes(mut self, value: Vec<GatewayApiKeyScope>) -> Self {
        self.scopes = Some(value);
        self
    }
    pub fn rate_limits(mut self, value: Patch<Vec<GatewayRateLimitInput>>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn usage_limits(mut self, value: Patch<GatewayUsageLimitInput>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn defaults(mut self, value: Patch<GatewayDefaultsInput>) -> Self {
        self.defaults = value;
        self
    }
    pub fn alert_emails(mut self, value: Optional<Vec<String>>) -> Self {
        self.alert_emails = value;
        self
    }
    pub fn expires_at(mut self, value: Patch<String>) -> Self {
        self.expires_at = value;
        self
    }
    pub fn rotation_policy(mut self, value: Patch<GatewayApiKeyRotationPolicy>) -> Self {
        self.rotation_policy = value;
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: String) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn user_id(mut self, value: String) -> Self {
        self.user_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayUserApiKeyCreateRequest> {
        Ok(GatewayUserApiKeyCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            scopes: self
                .scopes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limits: self.rate_limits,
            usage_limits: self.usage_limits,
            defaults: self.defaults,
            alert_emails: self.alert_emails,
            expires_at: self.expires_at,
            rotation_policy: self.rotation_policy,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_id: self
                .user_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayUserApiKeyCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayUserApiKeyCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayUserApiKeyCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUserApiKeyCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayUserApiKeyCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayUserApiKeyCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000287`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayValidUrlsParameters {
    #[serde(rename = "onlyDNS", default)]
    pub only_dns: Optional<bool>,
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayValidUrlsParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["onlyDNS", "not"];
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
        if !self.only_dns.is_unset() {
            map.serialize_entry("onlyDNS", &self.only_dns)?;
        }
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayValidUrlsParameters {
    pub fn builder() -> GatewayValidUrlsParametersBuilder {
        GatewayValidUrlsParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000287";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayValidUrlsParametersBuilder {
    only_dns: Optional<bool>,
    not: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayValidUrlsParametersBuilder {
    pub fn only_dns(mut self, value: Optional<bool>) -> Self {
        self.only_dns = value;
        self
    }
    pub fn not(mut self, value: Optional<bool>) -> Self {
        self.not = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayValidUrlsParameters> {
        Ok(GatewayValidUrlsParameters {
            only_dns: self.only_dns,
            not: self.not,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayValidUrlsParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayValidUrlsParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayValidUrlsParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayValidUrlsParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayValidUrlsParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayValidUrlsParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s001080`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayValueKeyUsage {
    #[serde(rename = "current_usage", default)]
    pub current_usage: Optional<FiniteNumber>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "is_threshold_alerts_sent", default)]
    pub is_threshold_alerts_sent: Optional<bool>,
    #[serde(rename = "is_exhausted_alerts_sent", default)]
    pub is_exhausted_alerts_sent: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayValueKeyUsage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "current_usage",
            "status",
            "is_threshold_alerts_sent",
            "is_exhausted_alerts_sent",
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
        if !self.current_usage.is_unset() {
            map.serialize_entry("current_usage", &self.current_usage)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.is_threshold_alerts_sent.is_unset() {
            map.serialize_entry("is_threshold_alerts_sent", &self.is_threshold_alerts_sent)?;
        }
        if !self.is_exhausted_alerts_sent.is_unset() {
            map.serialize_entry("is_exhausted_alerts_sent", &self.is_exhausted_alerts_sent)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayValueKeyUsage {
    pub fn builder() -> GatewayValueKeyUsageBuilder {
        GatewayValueKeyUsageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s001080";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayValueKeyUsageBuilder {
    current_usage: Optional<FiniteNumber>,
    status: Optional<String>,
    is_threshold_alerts_sent: Optional<bool>,
    is_exhausted_alerts_sent: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayValueKeyUsageBuilder {
    pub fn current_usage(mut self, value: Optional<FiniteNumber>) -> Self {
        self.current_usage = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn is_threshold_alerts_sent(mut self, value: Optional<bool>) -> Self {
        self.is_threshold_alerts_sent = value;
        self
    }
    pub fn is_exhausted_alerts_sent(mut self, value: Optional<bool>) -> Self {
        self.is_exhausted_alerts_sent = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayValueKeyUsage> {
        Ok(GatewayValueKeyUsage {
            current_usage: self.current_usage,
            status: self.status,
            is_threshold_alerts_sent: self.is_threshold_alerts_sent,
            is_exhausted_alerts_sent: self.is_exhausted_alerts_sent,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayValueKeyUsage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayValueKeyUsage::parse(value, mode)
    }
}
impl fmt::Debug for GatewayValueKeyUsageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayValueKeyUsageBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayValueKeyUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayValueKeyUsage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006598`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayVertexAIConfiguration {
    #[serde(rename = "vertex_auth_type")]
    pub vertex_auth_type: GatewayVertexAIConfigurationVertexAuthType,
    #[serde(rename = "vertex_region")]
    pub vertex_region: String,
    #[serde(rename = "vertex_project_id", default)]
    pub vertex_project_id: Optional<String>,
    #[serde(rename = "vertex_service_account_json", default)]
    pub vertex_service_account_json: Optional<GatewayJsonObject>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayVertexAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "vertex_auth_type",
            "vertex_region",
            "vertex_project_id",
            "vertex_service_account_json",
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
        map.serialize_entry("vertex_auth_type", &self.vertex_auth_type)?;
        map.serialize_entry("vertex_region", &self.vertex_region)?;
        if !self.vertex_project_id.is_unset() {
            map.serialize_entry("vertex_project_id", &self.vertex_project_id)?;
        }
        if !self.vertex_service_account_json.is_unset() {
            map.serialize_entry(
                "vertex_service_account_json",
                &self.vertex_service_account_json,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayVertexAIConfiguration {
    pub fn builder() -> GatewayVertexAIConfigurationBuilder {
        GatewayVertexAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006598";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayVertexAIConfigurationBuilder {
    vertex_auth_type: Option<GatewayVertexAIConfigurationVertexAuthType>,
    vertex_region: Option<String>,
    vertex_project_id: Optional<String>,
    vertex_service_account_json: Optional<GatewayJsonObject>,
    extensions: Extensions<JsonValue>,
}
impl GatewayVertexAIConfigurationBuilder {
    pub fn vertex_auth_type(mut self, value: GatewayVertexAIConfigurationVertexAuthType) -> Self {
        self.vertex_auth_type = Some(value);
        self
    }
    pub fn vertex_region(mut self, value: String) -> Self {
        self.vertex_region = Some(value);
        self
    }
    pub fn vertex_project_id(mut self, value: Optional<String>) -> Self {
        self.vertex_project_id = value;
        self
    }
    pub fn vertex_service_account_json(mut self, value: Optional<GatewayJsonObject>) -> Self {
        self.vertex_service_account_json = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayVertexAIConfiguration> {
        Ok(GatewayVertexAIConfiguration {
            vertex_auth_type: self
                .vertex_auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vertex_region: self
                .vertex_region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            vertex_project_id: self.vertex_project_id,
            vertex_service_account_json: self.vertex_service_account_json,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayVertexAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayVertexAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayVertexAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayVertexAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayVertexAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayVertexAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006599`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayVertexAIConfigurationVertexAuthType {
    Basic,
    ServiceAccount,
    Unknown(String),
}
impl GatewayVertexAIConfigurationVertexAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Basic => "basic",
            Self::ServiceAccount => "serviceAccount",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GatewayVertexAIConfigurationVertexAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GatewayVertexAIConfigurationVertexAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "basic" => Self::Basic,
            "serviceAccount" => Self::ServiceAccount,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GatewayVertexAIConfigurationVertexAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayVertexAIConfigurationVertexAuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000298`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWebhookParameters {
    #[serde(rename = "webhookURL")]
    pub webhook_url: String,
    #[serde(rename = "headers", default)]
    pub headers: Optional<GatewayWebhookParametersHeaders>,
    #[serde(rename = "timeout", default)]
    pub timeout: Optional<FiniteNumber>,
    #[serde(rename = "failOnError", default)]
    pub fail_on_error: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWebhookParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["webhookURL", "headers", "timeout", "failOnError"];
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
        map.serialize_entry("webhookURL", &self.webhook_url)?;
        if !self.headers.is_unset() {
            map.serialize_entry("headers", &self.headers)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.fail_on_error.is_unset() {
            map.serialize_entry("failOnError", &self.fail_on_error)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWebhookParameters {
    pub fn builder() -> GatewayWebhookParametersBuilder {
        GatewayWebhookParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000298";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWebhookParametersBuilder {
    webhook_url: Option<String>,
    headers: Optional<GatewayWebhookParametersHeaders>,
    timeout: Optional<FiniteNumber>,
    fail_on_error: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWebhookParametersBuilder {
    pub fn webhook_url(mut self, value: String) -> Self {
        self.webhook_url = Some(value);
        self
    }
    pub fn headers(mut self, value: Optional<GatewayWebhookParametersHeaders>) -> Self {
        self.headers = value;
        self
    }
    pub fn timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.timeout = value;
        self
    }
    pub fn fail_on_error(mut self, value: Optional<bool>) -> Self {
        self.fail_on_error = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWebhookParameters> {
        Ok(GatewayWebhookParameters {
            webhook_url: self
                .webhook_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            headers: self.headers,
            timeout: self.timeout,
            fail_on_error: self.fail_on_error,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWebhookParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWebhookParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWebhookParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWebhookParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWebhookParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWebhookParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000302`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWebhookParametersHeaders {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWebhookParametersHeaders {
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
impl GatewayWebhookParametersHeaders {
    pub fn builder() -> GatewayWebhookParametersHeadersBuilder {
        GatewayWebhookParametersHeadersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000302";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWebhookParametersHeadersBuilder {
    extensions: Extensions<JsonValue>,
}
impl GatewayWebhookParametersHeadersBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWebhookParametersHeaders> {
        Ok(GatewayWebhookParametersHeaders {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWebhookParametersHeaders> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWebhookParametersHeaders::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWebhookParametersHeadersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWebhookParametersHeadersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWebhookParametersHeaders {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWebhookParametersHeaders([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000255`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWordCountParameters {
    #[serde(rename = "minWords", default)]
    pub min_words: Optional<FiniteNumber>,
    #[serde(rename = "maxWords", default)]
    pub max_words: Optional<FiniteNumber>,
    #[serde(rename = "not", default)]
    pub not: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWordCountParameters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["minWords", "maxWords", "not"];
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
        if !self.min_words.is_unset() {
            map.serialize_entry("minWords", &self.min_words)?;
        }
        if !self.max_words.is_unset() {
            map.serialize_entry("maxWords", &self.max_words)?;
        }
        if !self.not.is_unset() {
            map.serialize_entry("not", &self.not)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWordCountParameters {
    pub fn builder() -> GatewayWordCountParametersBuilder {
        GatewayWordCountParametersBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000255";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWordCountParametersBuilder {
    min_words: Optional<FiniteNumber>,
    max_words: Optional<FiniteNumber>,
    not: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWordCountParametersBuilder {
    pub fn min_words(mut self, value: Optional<FiniteNumber>) -> Self {
        self.min_words = value;
        self
    }
    pub fn max_words(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_words = value;
        self
    }
    pub fn not(mut self, value: Optional<bool>) -> Self {
        self.not = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWordCountParameters> {
        Ok(GatewayWordCountParameters {
            min_words: self.min_words,
            max_words: self.max_words,
            not: self.not,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWordCountParameters> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWordCountParameters::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWordCountParametersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWordCountParametersBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWordCountParameters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWordCountParameters([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006618`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkersAIConfiguration {
    #[serde(rename = "workers_ai_account_id")]
    pub workers_ai_account_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkersAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["workers_ai_account_id"];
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
        map.serialize_entry("workers_ai_account_id", &self.workers_ai_account_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWorkersAIConfiguration {
    pub fn builder() -> GatewayWorkersAIConfigurationBuilder {
        GatewayWorkersAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006618";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWorkersAIConfigurationBuilder {
    workers_ai_account_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkersAIConfigurationBuilder {
    pub fn workers_ai_account_id(mut self, value: String) -> Self {
        self.workers_ai_account_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWorkersAIConfiguration> {
        Ok(GatewayWorkersAIConfiguration {
            workers_ai_account_id: self
                .workers_ai_account_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWorkersAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWorkersAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWorkersAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkersAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkersAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkersAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006967`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkspace {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "icon")]
    pub icon: Nullable<String>,
    #[serde(rename = "description")]
    pub description: Nullable<String>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "is_default")]
    pub is_default: FiniteNumber,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "scope_name")]
    pub scope_name: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkspace {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "slug",
            "name",
            "icon",
            "description",
            "created_at",
            "last_updated_at",
            "is_default",
            "status",
            "scope_name",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("icon", &self.icon)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("is_default", &self.is_default)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("scope_name", &self.scope_name)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWorkspace {
    pub fn builder() -> GatewayWorkspaceBuilder {
        GatewayWorkspaceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006967";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWorkspaceBuilder {
    id: Option<String>,
    slug: Option<String>,
    name: Option<String>,
    icon: Option<Nullable<String>>,
    description: Option<Nullable<String>>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    is_default: Option<FiniteNumber>,
    status: Option<String>,
    scope_name: Option<String>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkspaceBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn icon(mut self, value: Nullable<String>) -> Self {
        self.icon = Some(value);
        self
    }
    pub fn description(mut self, value: Nullable<String>) -> Self {
        self.description = Some(value);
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
    pub fn is_default(mut self, value: FiniteNumber) -> Self {
        self.is_default = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn scope_name(mut self, value: String) -> Self {
        self.scope_name = Some(value);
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
    pub fn build(self) -> crate::Result<GatewayWorkspace> {
        Ok(GatewayWorkspace {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            icon: self
                .icon
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self
                .is_default
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scope_name: self
                .scope_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GatewayWorkspace> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWorkspace::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWorkspaceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkspace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspace([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006170`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkspaceBinding {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Patch<Vec<GatewayUsageLimitInput>>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    #[serde(rename = "reset_usage", default)]
    pub reset_usage: Optional<bool>,
    #[serde(rename = "create_default_provider", default)]
    pub create_default_provider: Optional<bool>,
    #[serde(rename = "default_provider_slug", default)]
    pub default_provider_slug: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkspaceBinding {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "enabled",
            "usage_limits",
            "rate_limits",
            "reset_usage",
            "create_default_provider",
            "default_provider_slug",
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
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        if !self.reset_usage.is_unset() {
            map.serialize_entry("reset_usage", &self.reset_usage)?;
        }
        if !self.create_default_provider.is_unset() {
            map.serialize_entry("create_default_provider", &self.create_default_provider)?;
        }
        if !self.default_provider_slug.is_unset() {
            map.serialize_entry("default_provider_slug", &self.default_provider_slug)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWorkspaceBinding {
    pub fn builder() -> GatewayWorkspaceBindingBuilder {
        GatewayWorkspaceBindingBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006170";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWorkspaceBindingBuilder {
    id: Option<String>,
    enabled: Option<bool>,
    usage_limits: Patch<Vec<GatewayUsageLimitInput>>,
    rate_limits: Patch<Vec<GatewayRateLimitInput>>,
    reset_usage: Optional<bool>,
    create_default_provider: Optional<bool>,
    default_provider_slug: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkspaceBindingBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn usage_limits(mut self, value: Patch<Vec<GatewayUsageLimitInput>>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn rate_limits(mut self, value: Patch<Vec<GatewayRateLimitInput>>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn reset_usage(mut self, value: Optional<bool>) -> Self {
        self.reset_usage = value;
        self
    }
    pub fn create_default_provider(mut self, value: Optional<bool>) -> Self {
        self.create_default_provider = value;
        self
    }
    pub fn default_provider_slug(mut self, value: Optional<String>) -> Self {
        self.default_provider_slug = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWorkspaceBinding> {
        Ok(GatewayWorkspaceBinding {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage_limits: self.usage_limits,
            rate_limits: self.rate_limits,
            reset_usage: self.reset_usage,
            create_default_provider: self.create_default_provider,
            default_provider_slug: self.default_provider_slug,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWorkspaceBinding> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWorkspaceBinding::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWorkspaceBindingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceBindingBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkspaceBinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceBinding([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006184`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkspaceCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "scope_name")]
    pub scope_name: String,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "icon", default)]
    pub icon: Optional<String>,
    #[serde(rename = "defaults", default)]
    pub defaults: Optional<GatewayDefaultsInput>,
    #[serde(rename = "users", default)]
    pub users: Optional<Vec<String>>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Optional<Vec<GatewayUsageLimitInput>>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Optional<Vec<GatewayRateLimitInput>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkspaceCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "scope_name",
            "description",
            "icon",
            "defaults",
            "users",
            "usage_limits",
            "rate_limits",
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
        map.serialize_entry("scope_name", &self.scope_name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.icon.is_unset() {
            map.serialize_entry("icon", &self.icon)?;
        }
        if !self.defaults.is_unset() {
            map.serialize_entry("defaults", &self.defaults)?;
        }
        if !self.users.is_unset() {
            map.serialize_entry("users", &self.users)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWorkspaceCreateRequest {
    pub fn builder() -> GatewayWorkspaceCreateRequestBuilder {
        GatewayWorkspaceCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006184";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWorkspaceCreateRequestBuilder {
    name: Option<String>,
    scope_name: Option<String>,
    description: Optional<String>,
    icon: Optional<String>,
    defaults: Optional<GatewayDefaultsInput>,
    users: Optional<Vec<String>>,
    usage_limits: Optional<Vec<GatewayUsageLimitInput>>,
    rate_limits: Optional<Vec<GatewayRateLimitInput>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkspaceCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn scope_name(mut self, value: String) -> Self {
        self.scope_name = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn icon(mut self, value: Optional<String>) -> Self {
        self.icon = value;
        self
    }
    pub fn defaults(mut self, value: Optional<GatewayDefaultsInput>) -> Self {
        self.defaults = value;
        self
    }
    pub fn users(mut self, value: Optional<Vec<String>>) -> Self {
        self.users = value;
        self
    }
    pub fn usage_limits(mut self, value: Optional<Vec<GatewayUsageLimitInput>>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn rate_limits(mut self, value: Optional<Vec<GatewayRateLimitInput>>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWorkspaceCreateRequest> {
        Ok(GatewayWorkspaceCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scope_name: self
                .scope_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            icon: self.icon,
            defaults: self.defaults,
            users: self.users,
            usage_limits: self.usage_limits,
            rate_limits: self.rate_limits,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWorkspaceCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWorkspaceCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWorkspaceCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkspaceCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007025`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkspaceCreateResponse {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "description")]
    pub description: Nullable<String>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "scope_name")]
    pub scope_name: String,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "defaults", default)]
    pub defaults: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "users", default)]
    pub users: Optional<Vec<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkspaceCreateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "slug",
            "description",
            "created_at",
            "last_updated_at",
            "scope_name",
            "object",
            "defaults",
            "users",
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
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("scope_name", &self.scope_name)?;
        map.serialize_entry("object", &self.object)?;
        if !self.defaults.is_unset() {
            map.serialize_entry("defaults", &self.defaults)?;
        }
        if !self.users.is_unset() {
            map.serialize_entry("users", &self.users)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWorkspaceCreateResponse {
    pub fn builder() -> GatewayWorkspaceCreateResponseBuilder {
        GatewayWorkspaceCreateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007025";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWorkspaceCreateResponseBuilder {
    id: Option<String>,
    name: Option<String>,
    slug: Option<String>,
    description: Option<Nullable<String>>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    scope_name: Option<String>,
    object: Option<String>,
    defaults: Patch<TypedMap<JsonValue>>,
    users: Optional<Vec<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkspaceCreateResponseBuilder {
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
    pub fn description(mut self, value: Nullable<String>) -> Self {
        self.description = Some(value);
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
    pub fn scope_name(mut self, value: String) -> Self {
        self.scope_name = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn defaults(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.defaults = value;
        self
    }
    pub fn users(mut self, value: Optional<Vec<JsonValue>>) -> Self {
        self.users = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWorkspaceCreateResponse> {
        Ok(GatewayWorkspaceCreateResponse {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scope_name: self
                .scope_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            defaults: self.defaults,
            users: self.users,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWorkspaceCreateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWorkspaceCreateResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWorkspaceCreateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceCreateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkspaceCreateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceCreateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006982`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkspaceDetail {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description")]
    pub description: Nullable<String>,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "is_default")]
    pub is_default: FiniteNumber,
    #[serde(rename = "slug")]
    pub slug: String,
    #[serde(rename = "icon")]
    pub icon: Nullable<String>,
    #[serde(rename = "defaults")]
    pub defaults: Nullable<TypedMap<JsonValue>>,
    #[serde(rename = "usage_limits")]
    pub usage_limits: Nullable<GatewayWorkspaceDetailUsageLimits>,
    #[serde(rename = "rate_limits")]
    pub rate_limits: Nullable<GatewayWorkspaceDetailRateLimits>,
    #[serde(rename = "security_settings", default)]
    pub security_settings: Optional<TypedMap<bool>>,
    #[serde(rename = "data_plane_security_settings", default)]
    pub data_plane_security_settings: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "settings", default)]
    pub settings: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "status", default)]
    pub status: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkspaceDetail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "created_at",
            "last_updated_at",
            "is_default",
            "slug",
            "icon",
            "defaults",
            "usage_limits",
            "rate_limits",
            "security_settings",
            "data_plane_security_settings",
            "settings",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("is_default", &self.is_default)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("icon", &self.icon)?;
        map.serialize_entry("defaults", &self.defaults)?;
        map.serialize_entry("usage_limits", &self.usage_limits)?;
        map.serialize_entry("rate_limits", &self.rate_limits)?;
        if !self.security_settings.is_unset() {
            map.serialize_entry("security_settings", &self.security_settings)?;
        }
        if !self.data_plane_security_settings.is_unset() {
            map.serialize_entry(
                "data_plane_security_settings",
                &self.data_plane_security_settings,
            )?;
        }
        if !self.settings.is_unset() {
            map.serialize_entry("settings", &self.settings)?;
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
impl GatewayWorkspaceDetail {
    pub fn builder() -> GatewayWorkspaceDetailBuilder {
        GatewayWorkspaceDetailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006982";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWorkspaceDetailBuilder {
    id: Option<String>,
    name: Option<String>,
    description: Option<Nullable<String>>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    is_default: Option<FiniteNumber>,
    slug: Option<String>,
    icon: Option<Nullable<String>>,
    defaults: Option<Nullable<TypedMap<JsonValue>>>,
    usage_limits: Option<Nullable<GatewayWorkspaceDetailUsageLimits>>,
    rate_limits: Option<Nullable<GatewayWorkspaceDetailRateLimits>>,
    security_settings: Optional<TypedMap<bool>>,
    data_plane_security_settings: Optional<TypedMap<JsonValue>>,
    settings: Optional<TypedMap<JsonValue>>,
    status: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkspaceDetailBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Nullable<String>) -> Self {
        self.description = Some(value);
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
    pub fn is_default(mut self, value: FiniteNumber) -> Self {
        self.is_default = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn icon(mut self, value: Nullable<String>) -> Self {
        self.icon = Some(value);
        self
    }
    pub fn defaults(mut self, value: Nullable<TypedMap<JsonValue>>) -> Self {
        self.defaults = Some(value);
        self
    }
    pub fn usage_limits(mut self, value: Nullable<GatewayWorkspaceDetailUsageLimits>) -> Self {
        self.usage_limits = Some(value);
        self
    }
    pub fn rate_limits(mut self, value: Nullable<GatewayWorkspaceDetailRateLimits>) -> Self {
        self.rate_limits = Some(value);
        self
    }
    pub fn security_settings(mut self, value: Optional<TypedMap<bool>>) -> Self {
        self.security_settings = value;
        self
    }
    pub fn data_plane_security_settings(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.data_plane_security_settings = value;
        self
    }
    pub fn settings(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.settings = value;
        self
    }
    pub fn status(mut self, value: Patch<String>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWorkspaceDetail> {
        Ok(GatewayWorkspaceDetail {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self
                .is_default
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            icon: self
                .icon
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            defaults: self
                .defaults
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage_limits: self
                .usage_limits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limits: self
                .rate_limits
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            security_settings: self.security_settings,
            data_plane_security_settings: self.data_plane_security_settings,
            settings: self.settings,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWorkspaceDetail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWorkspaceDetail::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWorkspaceDetailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceDetailBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkspaceDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007005`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayWorkspaceDetailRateLimits {
    Variant1(Vec<GatewayRateLimit>),
    Variant2(TypedMap<JsonValue>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayWorkspaceDetailRateLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceDetailRateLimits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006999`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum GatewayWorkspaceDetailUsageLimits {
    Variant1(Vec<GatewayUsageLimit>),
    Variant2(TypedMap<JsonValue>),
    Unknown(JsonValue),
}
impl fmt::Debug for GatewayWorkspaceDetailUsageLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceDetailUsageLimits([REDACTED])")
    }
}

/// Native typed contract for frozen schema `ts_t002476`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkspaceProvisionRequest {
    #[serde(rename = "defaults", default)]
    pub defaults: Optional<GatewayWorkspaceProvisionRequestDefaults>,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "icon", default)]
    pub icon: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Optional<Vec<GatewayRateLimitInput>>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Optional<Vec<GatewayApiKeyRotationPolicy>>,
    #[serde(rename = "users", default)]
    pub users: Optional<Vec<String>>,
    #[serde(rename = "scope_name", default)]
    pub scope_name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkspaceProvisionRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "defaults",
            "description",
            "icon",
            "name",
            "rate_limits",
            "usage_limits",
            "users",
            "scope_name",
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
        if !self.defaults.is_unset() {
            map.serialize_entry("defaults", &self.defaults)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.icon.is_unset() {
            map.serialize_entry("icon", &self.icon)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.users.is_unset() {
            map.serialize_entry("users", &self.users)?;
        }
        if !self.scope_name.is_unset() {
            map.serialize_entry("scope_name", &self.scope_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWorkspaceProvisionRequest {
    pub fn builder() -> GatewayWorkspaceProvisionRequestBuilder {
        GatewayWorkspaceProvisionRequestBuilder::default()
    }
}
#[derive(Default)]
pub struct GatewayWorkspaceProvisionRequestBuilder {
    defaults: Optional<GatewayWorkspaceProvisionRequestDefaults>,
    description: Optional<String>,
    icon: Optional<String>,
    name: Option<String>,
    rate_limits: Optional<Vec<GatewayRateLimitInput>>,
    usage_limits: Optional<Vec<GatewayApiKeyRotationPolicy>>,
    users: Optional<Vec<String>>,
    scope_name: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkspaceProvisionRequestBuilder {
    pub fn defaults(mut self, value: Optional<GatewayWorkspaceProvisionRequestDefaults>) -> Self {
        self.defaults = value;
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn icon(mut self, value: Optional<String>) -> Self {
        self.icon = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rate_limits(mut self, value: Optional<Vec<GatewayRateLimitInput>>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn usage_limits(mut self, value: Optional<Vec<GatewayApiKeyRotationPolicy>>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn users(mut self, value: Optional<Vec<String>>) -> Self {
        self.users = value;
        self
    }
    pub fn scope_name(mut self, value: Optional<String>) -> Self {
        self.scope_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWorkspaceProvisionRequest> {
        Ok(GatewayWorkspaceProvisionRequest {
            defaults: self.defaults,
            description: self.description,
            icon: self.icon,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limits: self.rate_limits,
            usage_limits: self.usage_limits,
            users: self.users,
            scope_name: self.scope_name,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayWorkspaceProvisionRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceProvisionRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkspaceProvisionRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceProvisionRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `ts_t002447_inner`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkspaceProvisionRequestDefaults {
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<TypedMap<GatewayJsonValue>>,
    #[serde(rename = "config_id", default)]
    pub config_id: Optional<String>,
    #[serde(rename = "allow_config_override", default)]
    pub allow_config_override: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkspaceProvisionRequestDefaults {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["metadata", "config_id", "allow_config_override"];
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
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        if !self.config_id.is_unset() {
            map.serialize_entry("config_id", &self.config_id)?;
        }
        if !self.allow_config_override.is_unset() {
            map.serialize_entry("allow_config_override", &self.allow_config_override)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWorkspaceProvisionRequestDefaults {
    pub fn builder() -> GatewayWorkspaceProvisionRequestDefaultsBuilder {
        GatewayWorkspaceProvisionRequestDefaultsBuilder::default()
    }
}
#[derive(Default)]
pub struct GatewayWorkspaceProvisionRequestDefaultsBuilder {
    metadata: Optional<TypedMap<GatewayJsonValue>>,
    config_id: Optional<String>,
    allow_config_override: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkspaceProvisionRequestDefaultsBuilder {
    pub fn metadata(mut self, value: Optional<TypedMap<GatewayJsonValue>>) -> Self {
        self.metadata = value;
        self
    }
    pub fn config_id(mut self, value: Optional<String>) -> Self {
        self.config_id = value;
        self
    }
    pub fn allow_config_override(mut self, value: Optional<bool>) -> Self {
        self.allow_config_override = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWorkspaceProvisionRequestDefaults> {
        Ok(GatewayWorkspaceProvisionRequestDefaults {
            metadata: self.metadata,
            config_id: self.config_id,
            allow_config_override: self.allow_config_override,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayWorkspaceProvisionRequestDefaultsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceProvisionRequestDefaultsBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkspaceProvisionRequestDefaults {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceProvisionRequestDefaults([REDACTED])")
    }
}

/// Native typed contract for frozen schema `ts_t002481`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkspaceProvisionResult {
    #[serde(rename = "scope")]
    pub scope: IamScope,
    #[serde(rename = "scopeCreated")]
    pub scope_created: GatewayInferenceInputParallelToolCalls,
    #[serde(rename = "workspace")]
    pub workspace: GatewayWorkspaceCreateResponse,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkspaceProvisionResult {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["scope", "scopeCreated", "workspace"];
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
        map.serialize_entry("scope", &self.scope)?;
        map.serialize_entry("scopeCreated", &self.scope_created)?;
        map.serialize_entry("workspace", &self.workspace)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWorkspaceProvisionResult {
    pub fn builder() -> GatewayWorkspaceProvisionResultBuilder {
        GatewayWorkspaceProvisionResultBuilder::default()
    }
}
#[derive(Default)]
pub struct GatewayWorkspaceProvisionResultBuilder {
    scope: Option<IamScope>,
    scope_created: Option<GatewayInferenceInputParallelToolCalls>,
    workspace: Option<GatewayWorkspaceCreateResponse>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkspaceProvisionResultBuilder {
    pub fn scope(mut self, value: IamScope) -> Self {
        self.scope = Some(value);
        self
    }
    pub fn scope_created(mut self, value: GatewayInferenceInputParallelToolCalls) -> Self {
        self.scope_created = Some(value);
        self
    }
    pub fn workspace(mut self, value: GatewayWorkspaceCreateResponse) -> Self {
        self.workspace = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWorkspaceProvisionResult> {
        Ok(GatewayWorkspaceProvisionResult {
            scope: self
                .scope
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scope_created: self
                .scope_created
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace: self
                .workspace
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GatewayWorkspaceProvisionResultBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceProvisionResultBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkspaceProvisionResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceProvisionResult([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006197`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWorkspaceUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Optional<String>,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "icon", default)]
    pub icon: Optional<String>,
    #[serde(rename = "defaults", default)]
    pub defaults: Optional<GatewayDefaultsInput>,
    #[serde(rename = "usage_limits", default)]
    pub usage_limits: Optional<Vec<GatewayUsageLimitInput>>,
    #[serde(rename = "rate_limits", default)]
    pub rate_limits: Optional<Vec<GatewayRateLimitInput>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWorkspaceUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "icon",
            "defaults",
            "usage_limits",
            "rate_limits",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.icon.is_unset() {
            map.serialize_entry("icon", &self.icon)?;
        }
        if !self.defaults.is_unset() {
            map.serialize_entry("defaults", &self.defaults)?;
        }
        if !self.usage_limits.is_unset() {
            map.serialize_entry("usage_limits", &self.usage_limits)?;
        }
        if !self.rate_limits.is_unset() {
            map.serialize_entry("rate_limits", &self.rate_limits)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GatewayWorkspaceUpdateRequest {
    pub fn builder() -> GatewayWorkspaceUpdateRequestBuilder {
        GatewayWorkspaceUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006197";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWorkspaceUpdateRequestBuilder {
    name: Optional<String>,
    description: Optional<String>,
    icon: Optional<String>,
    defaults: Optional<GatewayDefaultsInput>,
    usage_limits: Optional<Vec<GatewayUsageLimitInput>>,
    rate_limits: Optional<Vec<GatewayRateLimitInput>>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWorkspaceUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn icon(mut self, value: Optional<String>) -> Self {
        self.icon = value;
        self
    }
    pub fn defaults(mut self, value: Optional<GatewayDefaultsInput>) -> Self {
        self.defaults = value;
        self
    }
    pub fn usage_limits(mut self, value: Optional<Vec<GatewayUsageLimitInput>>) -> Self {
        self.usage_limits = value;
        self
    }
    pub fn rate_limits(mut self, value: Optional<Vec<GatewayRateLimitInput>>) -> Self {
        self.rate_limits = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWorkspaceUpdateRequest> {
        Ok(GatewayWorkspaceUpdateRequest {
            name: self.name,
            description: self.description,
            icon: self.icon,
            defaults: self.defaults,
            usage_limits: self.usage_limits,
            rate_limits: self.rate_limits,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWorkspaceUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWorkspaceUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWorkspaceUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWorkspaceUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWorkspaceUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006936`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GatewayWriteResponse {
    #[serde(rename = "id", default)]
    pub id: Optional<String>,
    #[serde(rename = "slug", default)]
    pub slug: Optional<String>,
    #[serde(rename = "version_id", default)]
    pub version_id: Optional<String>,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "data", default)]
    pub data: Patch<GatewayApiKeyCreateResponseData>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GatewayWriteResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "slug", "version_id", "success", "data"];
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
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.version_id.is_unset() {
            map.serialize_entry("version_id", &self.version_id)?;
        }
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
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
impl GatewayWriteResponse {
    pub fn builder() -> GatewayWriteResponseBuilder {
        GatewayWriteResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006936";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GatewayWriteResponseBuilder {
    id: Optional<String>,
    slug: Optional<String>,
    version_id: Optional<String>,
    success: Optional<bool>,
    data: Patch<GatewayApiKeyCreateResponseData>,
    extensions: Extensions<JsonValue>,
}
impl GatewayWriteResponseBuilder {
    pub fn id(mut self, value: Optional<String>) -> Self {
        self.id = value;
        self
    }
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn version_id(mut self, value: Optional<String>) -> Self {
        self.version_id = value;
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn data(mut self, value: Patch<GatewayApiKeyCreateResponseData>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GatewayWriteResponse> {
        Ok(GatewayWriteResponse {
            id: self.id,
            slug: self.slug,
            version_id: self.version_id,
            success: self.success,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GatewayWriteResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GatewayWriteResponse::parse(value, mode)
    }
}
impl fmt::Debug for GatewayWriteResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWriteResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GatewayWriteResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GatewayWriteResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006880`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GroupListResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "is_quota_exceeded")]
    pub is_quota_exceeded: bool,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "data")]
    pub data: Vec<GatewayGroupRow>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GroupListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "is_quota_exceeded", "total", "data"];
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
        map.serialize_entry("is_quota_exceeded", &self.is_quota_exceeded)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GroupListResponse {
    pub fn builder() -> GroupListResponseBuilder {
        GroupListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006880";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GroupListResponseBuilder {
    object: Option<String>,
    is_quota_exceeded: Option<bool>,
    total: Option<FiniteNumber>,
    data: Option<Vec<GatewayGroupRow>>,
    extensions: Extensions<JsonValue>,
}
impl GroupListResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn is_quota_exceeded(mut self, value: bool) -> Self {
        self.is_quota_exceeded = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<GatewayGroupRow>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GroupListResponse> {
        Ok(GroupListResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_quota_exceeded: self
                .is_quota_exceeded
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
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
    ) -> crate::Result<GroupListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GroupListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GroupListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GroupListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GroupListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GroupListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000592`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GroupedErrorsResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: GroupedErrorsResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GroupedErrorsResponse {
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
impl GroupedErrorsResponse {
    pub fn builder() -> GroupedErrorsResponseBuilder {
        GroupedErrorsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000592";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GroupedErrorsResponseBuilder {
    success: Option<bool>,
    data: Option<GroupedErrorsResponseData>,
    extensions: Extensions<JsonValue>,
}
impl GroupedErrorsResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: GroupedErrorsResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GroupedErrorsResponse> {
        Ok(GroupedErrorsResponse {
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
    ) -> crate::Result<GroupedErrorsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GroupedErrorsResponse::parse(value, mode)
    }
}
impl fmt::Debug for GroupedErrorsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GroupedErrorsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GroupedErrorsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GroupedErrorsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000595`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GroupedErrorsResponseData {
    #[serde(rename = "trend")]
    pub trend: Vec<GroupedErrorsResponseDataTrendItem>,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GroupedErrorsResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["trend", "total", "isQuotaExceeded"];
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
        map.serialize_entry("trend", &self.trend)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GroupedErrorsResponseData {
    pub fn builder() -> GroupedErrorsResponseDataBuilder {
        GroupedErrorsResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000595";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GroupedErrorsResponseDataBuilder {
    trend: Option<Vec<GroupedErrorsResponseDataTrendItem>>,
    total: Option<FiniteNumber>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl GroupedErrorsResponseDataBuilder {
    pub fn trend(mut self, value: Vec<GroupedErrorsResponseDataTrendItem>) -> Self {
        self.trend = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn is_quota_exceeded(mut self, value: bool) -> Self {
        self.is_quota_exceeded = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GroupedErrorsResponseData> {
        Ok(GroupedErrorsResponseData {
            trend: self
                .trend
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_quota_exceeded: self
                .is_quota_exceeded
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GroupedErrorsResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GroupedErrorsResponseData::parse(value, mode)
    }
}
impl fmt::Debug for GroupedErrorsResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GroupedErrorsResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for GroupedErrorsResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GroupedErrorsResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s000598`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GroupedErrorsResponseDataTrendItem {
    #[serde(rename = "x")]
    pub x: String,
    #[serde(rename = "y")]
    pub y: Vec<ErrorCategoryTrendsResponseDataTrendItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GroupedErrorsResponseDataTrendItem {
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
impl GroupedErrorsResponseDataTrendItem {
    pub fn builder() -> GroupedErrorsResponseDataTrendItemBuilder {
        GroupedErrorsResponseDataTrendItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s000598";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GroupedErrorsResponseDataTrendItemBuilder {
    x: Option<String>,
    y: Option<Vec<ErrorCategoryTrendsResponseDataTrendItem>>,
    extensions: Extensions<JsonValue>,
}
impl GroupedErrorsResponseDataTrendItemBuilder {
    pub fn x(mut self, value: String) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: Vec<ErrorCategoryTrendsResponseDataTrendItem>) -> Self {
        self.y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GroupedErrorsResponseDataTrendItem> {
        Ok(GroupedErrorsResponseDataTrendItem {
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
    ) -> crate::Result<GroupedErrorsResponseDataTrendItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GroupedErrorsResponseDataTrendItem::parse(value, mode)
    }
}
impl fmt::Debug for GroupedErrorsResponseDataTrendItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GroupedErrorsResponseDataTrendItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for GroupedErrorsResponseDataTrendItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GroupedErrorsResponseDataTrendItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006704`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LatencyChartResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: LatencyChartResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LatencyChartResponse {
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
impl LatencyChartResponse {
    pub fn builder() -> LatencyChartResponseBuilder {
        LatencyChartResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006704";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LatencyChartResponseBuilder {
    success: Option<bool>,
    data: Option<LatencyChartResponseData>,
    extensions: Extensions<JsonValue>,
}
impl LatencyChartResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: LatencyChartResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LatencyChartResponse> {
        Ok(LatencyChartResponse {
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
    ) -> crate::Result<LatencyChartResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LatencyChartResponse::parse(value, mode)
    }
}
impl fmt::Debug for LatencyChartResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LatencyChartResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for LatencyChartResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LatencyChartResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006707`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LatencyChartResponseData {
    #[serde(rename = "records")]
    pub records: Vec<LatencyChartResponseDataRecordsItem>,
    #[serde(rename = "total")]
    pub total: Nullable<FiniteNumber>,
    #[serde(rename = "p50")]
    pub p50: Nullable<FiniteNumber>,
    #[serde(rename = "p90")]
    pub p90: Nullable<FiniteNumber>,
    #[serde(rename = "p99")]
    pub p99: Nullable<FiniteNumber>,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LatencyChartResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["records", "total", "p50", "p90", "p99", "isQuotaExceeded"];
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
        map.serialize_entry("records", &self.records)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("p50", &self.p50)?;
        map.serialize_entry("p90", &self.p90)?;
        map.serialize_entry("p99", &self.p99)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LatencyChartResponseData {
    pub fn builder() -> LatencyChartResponseDataBuilder {
        LatencyChartResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006707";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LatencyChartResponseDataBuilder {
    records: Option<Vec<LatencyChartResponseDataRecordsItem>>,
    total: Option<Nullable<FiniteNumber>>,
    p50: Option<Nullable<FiniteNumber>>,
    p90: Option<Nullable<FiniteNumber>>,
    p99: Option<Nullable<FiniteNumber>>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl LatencyChartResponseDataBuilder {
    pub fn records(mut self, value: Vec<LatencyChartResponseDataRecordsItem>) -> Self {
        self.records = Some(value);
        self
    }
    pub fn total(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.total = Some(value);
        self
    }
    pub fn p50(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.p50 = Some(value);
        self
    }
    pub fn p90(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.p90 = Some(value);
        self
    }
    pub fn p99(mut self, value: Nullable<FiniteNumber>) -> Self {
        self.p99 = Some(value);
        self
    }
    pub fn is_quota_exceeded(mut self, value: bool) -> Self {
        self.is_quota_exceeded = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LatencyChartResponseData> {
        Ok(LatencyChartResponseData {
            records: self
                .records
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            p50: self
                .p50
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            p90: self
                .p90
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            p99: self
                .p99
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_quota_exceeded: self
                .is_quota_exceeded
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<LatencyChartResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LatencyChartResponseData::parse(value, mode)
    }
}
impl fmt::Debug for LatencyChartResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LatencyChartResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for LatencyChartResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LatencyChartResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006710`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LatencyChartResponseDataRecordsItem {
    #[serde(rename = "x")]
    pub x: String,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(rename = "p50")]
    pub p50: FiniteNumber,
    #[serde(rename = "p90")]
    pub p90: FiniteNumber,
    #[serde(rename = "p99")]
    pub p99: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LatencyChartResponseDataRecordsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["x", "y", "p50", "p90", "p99"];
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
        map.serialize_entry("p50", &self.p50)?;
        map.serialize_entry("p90", &self.p90)?;
        map.serialize_entry("p99", &self.p99)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LatencyChartResponseDataRecordsItem {
    pub fn builder() -> LatencyChartResponseDataRecordsItemBuilder {
        LatencyChartResponseDataRecordsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006710";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LatencyChartResponseDataRecordsItemBuilder {
    x: Option<String>,
    y: Option<FiniteNumber>,
    p50: Option<FiniteNumber>,
    p90: Option<FiniteNumber>,
    p99: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl LatencyChartResponseDataRecordsItemBuilder {
    pub fn x(mut self, value: String) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn p50(mut self, value: FiniteNumber) -> Self {
        self.p50 = Some(value);
        self
    }
    pub fn p90(mut self, value: FiniteNumber) -> Self {
        self.p90 = Some(value);
        self
    }
    pub fn p99(mut self, value: FiniteNumber) -> Self {
        self.p99 = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LatencyChartResponseDataRecordsItem> {
        Ok(LatencyChartResponseDataRecordsItem {
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            p50: self
                .p50
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            p90: self
                .p90
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            p99: self
                .p99
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<LatencyChartResponseDataRecordsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LatencyChartResponseDataRecordsItem::parse(value, mode)
    }
}
impl fmt::Debug for LatencyChartResponseDataRecordsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LatencyChartResponseDataRecordsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for LatencyChartResponseDataRecordsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LatencyChartResponseDataRecordsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007260`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListApiKeysResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayApiKey>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListApiKeysResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListApiKeysResponse {
    pub fn builder() -> ListApiKeysResponseBuilder {
        ListApiKeysResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007260";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListApiKeysResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<GatewayApiKey>>,
    extensions: Extensions<JsonValue>,
}
impl ListApiKeysResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayApiKey>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListApiKeysResponse> {
        Ok(ListApiKeysResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListApiKeysResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListApiKeysResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListApiKeysResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListApiKeysResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListApiKeysResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListApiKeysResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007358`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListCatalogProvidersResponse {
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayCatalogProvider>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListCatalogProvidersResponse {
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
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListCatalogProvidersResponse {
    pub fn builder() -> ListCatalogProvidersResponseBuilder {
        ListCatalogProvidersResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007358";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListCatalogProvidersResponseBuilder {
    success: Optional<bool>,
    data: Option<Vec<GatewayCatalogProvider>>,
    extensions: Extensions<JsonValue>,
}
impl ListCatalogProvidersResponseBuilder {
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayCatalogProvider>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListCatalogProvidersResponse> {
        Ok(ListCatalogProvidersResponse {
            success: self.success,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListCatalogProvidersResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListCatalogProvidersResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListCatalogProvidersResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCatalogProvidersResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListCatalogProvidersResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListCatalogProvidersResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007090`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListConfigVersionsResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayConfigVersion>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListConfigVersionsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListConfigVersionsResponse {
    pub fn builder() -> ListConfigVersionsResponseBuilder {
        ListConfigVersionsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007090";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListConfigVersionsResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<GatewayConfigVersion>>,
    extensions: Extensions<JsonValue>,
}
impl ListConfigVersionsResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayConfigVersion>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListConfigVersionsResponse> {
        Ok(ListConfigVersionsResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListConfigVersionsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListConfigVersionsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListConfigVersionsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListConfigVersionsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListConfigVersionsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListConfigVersionsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007067`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListConfigsResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayConfig>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListConfigsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListConfigsResponse {
    pub fn builder() -> ListConfigsResponseBuilder {
        ListConfigsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007067";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListConfigsResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<GatewayConfig>>,
    extensions: Extensions<JsonValue>,
}
impl ListConfigsResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayConfig>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListConfigsResponse> {
        Ok(ListConfigsResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListConfigsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListConfigsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListConfigsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListConfigsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListConfigsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListConfigsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007668`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListDeploymentsResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayDeployment>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListDeploymentsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListDeploymentsResponse {
    pub fn builder() -> ListDeploymentsResponseBuilder {
        ListDeploymentsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007668";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListDeploymentsResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<GatewayDeployment>>,
    extensions: Extensions<JsonValue>,
}
impl ListDeploymentsResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayDeployment>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListDeploymentsResponse> {
        Ok(ListDeploymentsResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListDeploymentsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListDeploymentsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListDeploymentsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListDeploymentsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListDeploymentsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListDeploymentsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007130`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListGuardrailsResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayGuardrail>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListGuardrailsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListGuardrailsResponse {
    pub fn builder() -> ListGuardrailsResponseBuilder {
        ListGuardrailsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007130";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListGuardrailsResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<GatewayGuardrail>>,
    extensions: Extensions<JsonValue>,
}
impl ListGuardrailsResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayGuardrail>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListGuardrailsResponse> {
        Ok(ListGuardrailsResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListGuardrailsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListGuardrailsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListGuardrailsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListGuardrailsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListGuardrailsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListGuardrailsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007334`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListIntegrationsResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayIntegration>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListIntegrationsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListIntegrationsResponse {
    pub fn builder() -> ListIntegrationsResponseBuilder {
        ListIntegrationsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007334";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListIntegrationsResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<GatewayIntegration>>,
    extensions: Extensions<JsonValue>,
}
impl ListIntegrationsResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayIntegration>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListIntegrationsResponse> {
        Ok(ListIntegrationsResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListIntegrationsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListIntegrationsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListIntegrationsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListIntegrationsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListIntegrationsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListIntegrationsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007449`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListMcpIntegrationsResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<McpIntegration>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListMcpIntegrationsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListMcpIntegrationsResponse {
    pub fn builder() -> ListMcpIntegrationsResponseBuilder {
        ListMcpIntegrationsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007449";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListMcpIntegrationsResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<McpIntegration>>,
    extensions: Extensions<JsonValue>,
}
impl ListMcpIntegrationsResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<McpIntegration>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListMcpIntegrationsResponse> {
        Ok(ListMcpIntegrationsResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListMcpIntegrationsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListMcpIntegrationsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListMcpIntegrationsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListMcpIntegrationsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListMcpIntegrationsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListMcpIntegrationsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007692`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListPluginsResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayPlugin>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListPluginsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListPluginsResponse {
    pub fn builder() -> ListPluginsResponseBuilder {
        ListPluginsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007692";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListPluginsResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<GatewayPlugin>>,
    extensions: Extensions<JsonValue>,
}
impl ListPluginsResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayPlugin>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListPluginsResponse> {
        Ok(ListPluginsResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListPluginsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListPluginsResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListPluginsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListPluginsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListPluginsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListPluginsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007205`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListProvidersResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayProvider>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListProvidersResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListProvidersResponse {
    pub fn builder() -> ListProvidersResponseBuilder {
        ListProvidersResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007205";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListProvidersResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<GatewayProvider>>,
    extensions: Extensions<JsonValue>,
}
impl ListProvidersResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayProvider>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListProvidersResponse> {
        Ok(ListProvidersResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListProvidersResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListProvidersResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListProvidersResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListProvidersResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListProvidersResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListProvidersResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007044`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListWorkspacesResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "success", default)]
    pub success: Optional<bool>,
    #[serde(rename = "has_more", default)]
    pub has_more: Optional<bool>,
    #[serde(rename = "data")]
    pub data: Vec<GatewayWorkspace>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListWorkspacesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "total", "success", "has_more", "data"];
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
        map.serialize_entry("total", &self.total)?;
        if !self.success.is_unset() {
            map.serialize_entry("success", &self.success)?;
        }
        if !self.has_more.is_unset() {
            map.serialize_entry("has_more", &self.has_more)?;
        }
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListWorkspacesResponse {
    pub fn builder() -> ListWorkspacesResponseBuilder {
        ListWorkspacesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007044";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListWorkspacesResponseBuilder {
    object: Option<String>,
    total: Option<FiniteNumber>,
    success: Optional<bool>,
    has_more: Optional<bool>,
    data: Option<Vec<GatewayWorkspace>>,
    extensions: Extensions<JsonValue>,
}
impl ListWorkspacesResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn success(mut self, value: Optional<bool>) -> Self {
        self.success = value;
        self
    }
    pub fn has_more(mut self, value: Optional<bool>) -> Self {
        self.has_more = value;
        self
    }
    pub fn data(mut self, value: Vec<GatewayWorkspace>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListWorkspacesResponse> {
        Ok(ListWorkspacesResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            success: self.success,
            has_more: self.has_more,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListWorkspacesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListWorkspacesResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListWorkspacesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListWorkspacesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListWorkspacesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListWorkspacesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007421`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct McpIntegration {
    pub slug: Optional<String>,
    pub workspace_id: Patch<String>,
    pub description: Patch<String>,
    pub workspaces_count: Patch<FiniteNumber>,
    pub secret_mappings: Patch<Vec<GatewayCatalogSecretMapping>>,
    pub id: String,
    pub organisation_id: String,
    pub name: String,
    pub owner_id: String,
    pub status: String,
    pub r#type: String,
    pub url: String,
    pub auth_type: String,
    pub transport: String,
    pub configurations: String,
    pub created_at: String,
    pub last_updated_at: String,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for McpIntegration {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "slug", default)]
            slug: Optional<String>,
            #[serde(rename = "workspace_id", default)]
            workspace_id: Patch<String>,
            #[serde(rename = "description", default)]
            description: Patch<String>,
            #[serde(rename = "workspaces_count", default)]
            workspaces_count: Patch<FiniteNumber>,
            #[serde(rename = "secret_mappings", default)]
            secret_mappings: Patch<Vec<GatewayCatalogSecretMapping>>,
            #[serde(rename = "id")]
            id: String,
            #[serde(rename = "organisation_id")]
            organisation_id: String,
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "owner_id")]
            owner_id: String,
            #[serde(rename = "status")]
            status: String,
            #[serde(rename = "type")]
            r#type: String,
            #[serde(rename = "url")]
            url: String,
            #[serde(rename = "auth_type")]
            auth_type: String,
            #[serde(rename = "transport")]
            transport: String,
            #[serde(rename = "configurations")]
            configurations: String,
            #[serde(rename = "created_at")]
            created_at: String,
            #[serde(rename = "last_updated_at")]
            last_updated_at: String,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            slug: baseline.slug,
            workspace_id: baseline.workspace_id,
            description: baseline.description,
            workspaces_count: baseline.workspaces_count,
            secret_mappings: baseline.secret_mappings,
            id: baseline.id,
            organisation_id: baseline.organisation_id,
            name: baseline.name,
            owner_id: baseline.owner_id,
            status: baseline.status,
            r#type: baseline.r#type,
            url: baseline.url,
            auth_type: baseline.auth_type,
            transport: baseline.transport,
            configurations: baseline.configurations,
            created_at: baseline.created_at,
            last_updated_at: baseline.last_updated_at,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for McpIntegration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "slug",
            "workspace_id",
            "description",
            "workspaces_count",
            "secret_mappings",
            "id",
            "organisation_id",
            "name",
            "owner_id",
            "status",
            "type",
            "url",
            "auth_type",
            "transport",
            "configurations",
            "created_at",
            "last_updated_at",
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
        if !self.slug.is_unset() {
            map.serialize_entry("slug", &self.slug)?;
        }
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.workspaces_count.is_unset() {
            map.serialize_entry("workspaces_count", &self.workspaces_count)?;
        }
        if !self.secret_mappings.is_unset() {
            map.serialize_entry("secret_mappings", &self.secret_mappings)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("url", &self.url)?;
        map.serialize_entry("auth_type", &self.auth_type)?;
        map.serialize_entry("transport", &self.transport)?;
        map.serialize_entry("configurations", &self.configurations)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegration {
    pub fn builder() -> McpIntegrationBuilder {
        McpIntegrationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007421";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationBuilder {
    slug: Optional<String>,
    workspace_id: Patch<String>,
    description: Patch<String>,
    workspaces_count: Patch<FiniteNumber>,
    secret_mappings: Patch<Vec<GatewayCatalogSecretMapping>>,
    id: Option<String>,
    organisation_id: Option<String>,
    name: Option<String>,
    owner_id: Option<String>,
    status: Option<String>,
    r#type: Option<String>,
    url: Option<String>,
    auth_type: Option<String>,
    transport: Option<String>,
    configurations: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationBuilder {
    pub fn slug(mut self, value: Optional<String>) -> Self {
        self.slug = value;
        self
    }
    pub fn workspace_id(mut self, value: Patch<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn workspaces_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.workspaces_count = value;
        self
    }
    pub fn secret_mappings(mut self, value: Patch<Vec<GatewayCatalogSecretMapping>>) -> Self {
        self.secret_mappings = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn auth_type(mut self, value: String) -> Self {
        self.auth_type = Some(value);
        self
    }
    pub fn transport(mut self, value: String) -> Self {
        self.transport = Some(value);
        self
    }
    pub fn configurations(mut self, value: String) -> Self {
        self.configurations = Some(value);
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
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegration> {
        Ok(McpIntegration {
            slug: self.slug,
            workspace_id: self.workspace_id,
            description: self.description,
            workspaces_count: self.workspaces_count,
            secret_mappings: self.secret_mappings,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            auth_type: self
                .auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transport: self
                .transport
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            configurations: self
                .configurations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<McpIntegration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegration::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegration([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006452`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationCapabilitiesBulkUpdateRequest {
    #[serde(rename = "capabilities")]
    pub capabilities: Vec<McpIntegrationCapabilityUpdate>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationCapabilitiesBulkUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["capabilities"];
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
        map.serialize_entry("capabilities", &self.capabilities)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationCapabilitiesBulkUpdateRequest {
    pub fn builder() -> McpIntegrationCapabilitiesBulkUpdateRequestBuilder {
        McpIntegrationCapabilitiesBulkUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006452";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationCapabilitiesBulkUpdateRequestBuilder {
    capabilities: Option<Vec<McpIntegrationCapabilityUpdate>>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationCapabilitiesBulkUpdateRequestBuilder {
    pub fn capabilities(mut self, value: Vec<McpIntegrationCapabilityUpdate>) -> Self {
        self.capabilities = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationCapabilitiesBulkUpdateRequest> {
        Ok(McpIntegrationCapabilitiesBulkUpdateRequest {
            capabilities: self
                .capabilities
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationCapabilitiesBulkUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationCapabilitiesBulkUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesBulkUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesBulkUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesBulkUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesBulkUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007533`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationCapabilitiesResponse {
    #[serde(rename = "object")]
    pub object: String,
    #[serde(rename = "counts")]
    pub counts: McpIntegrationCapabilitiesResponseCounts,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "has_more")]
    pub has_more: bool,
    #[serde(rename = "data")]
    pub data: Vec<McpIntegrationCapability>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationCapabilitiesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["object", "counts", "total", "has_more", "data"];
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
        map.serialize_entry("counts", &self.counts)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("has_more", &self.has_more)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationCapabilitiesResponse {
    pub fn builder() -> McpIntegrationCapabilitiesResponseBuilder {
        McpIntegrationCapabilitiesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007533";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationCapabilitiesResponseBuilder {
    object: Option<String>,
    counts: Option<McpIntegrationCapabilitiesResponseCounts>,
    total: Option<FiniteNumber>,
    has_more: Option<bool>,
    data: Option<Vec<McpIntegrationCapability>>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationCapabilitiesResponseBuilder {
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn counts(mut self, value: McpIntegrationCapabilitiesResponseCounts) -> Self {
        self.counts = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<McpIntegrationCapability>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationCapabilitiesResponse> {
        Ok(McpIntegrationCapabilitiesResponse {
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            counts: self
                .counts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            has_more: self
                .has_more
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
    ) -> crate::Result<McpIntegrationCapabilitiesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationCapabilitiesResponse::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007536`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationCapabilitiesResponseCounts {
    #[serde(rename = "tools", default)]
    pub tools: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    #[serde(rename = "prompts", default)]
    pub prompts: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    #[serde(rename = "resources", default)]
    pub resources: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    #[serde(rename = "resource_templates", default)]
    pub resource_templates: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationCapabilitiesResponseCounts {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["tools", "prompts", "resources", "resource_templates"];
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
        if !self.tools.is_unset() {
            map.serialize_entry("tools", &self.tools)?;
        }
        if !self.prompts.is_unset() {
            map.serialize_entry("prompts", &self.prompts)?;
        }
        if !self.resources.is_unset() {
            map.serialize_entry("resources", &self.resources)?;
        }
        if !self.resource_templates.is_unset() {
            map.serialize_entry("resource_templates", &self.resource_templates)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationCapabilitiesResponseCounts {
    pub fn builder() -> McpIntegrationCapabilitiesResponseCountsBuilder {
        McpIntegrationCapabilitiesResponseCountsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007536";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationCapabilitiesResponseCountsBuilder {
    tools: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    prompts: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    resources: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    resource_templates: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationCapabilitiesResponseCountsBuilder {
    pub fn tools(mut self, value: Optional<McpIntegrationCapabilitiesResponseCountsTools>) -> Self {
        self.tools = value;
        self
    }
    pub fn prompts(
        mut self,
        value: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    ) -> Self {
        self.prompts = value;
        self
    }
    pub fn resources(
        mut self,
        value: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    ) -> Self {
        self.resources = value;
        self
    }
    pub fn resource_templates(
        mut self,
        value: Optional<McpIntegrationCapabilitiesResponseCountsTools>,
    ) -> Self {
        self.resource_templates = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationCapabilitiesResponseCounts> {
        Ok(McpIntegrationCapabilitiesResponseCounts {
            tools: self.tools,
            prompts: self.prompts,
            resources: self.resources,
            resource_templates: self.resource_templates,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationCapabilitiesResponseCounts> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationCapabilitiesResponseCounts::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesResponseCountsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesResponseCountsBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesResponseCounts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesResponseCounts([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007482`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationCapabilitiesResponseCountsTools {
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "enabled")]
    pub enabled: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationCapabilitiesResponseCountsTools {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total", "enabled"];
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
        map.serialize_entry("enabled", &self.enabled)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationCapabilitiesResponseCountsTools {
    pub fn builder() -> McpIntegrationCapabilitiesResponseCountsToolsBuilder {
        McpIntegrationCapabilitiesResponseCountsToolsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007482";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationCapabilitiesResponseCountsToolsBuilder {
    total: Option<FiniteNumber>,
    enabled: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationCapabilitiesResponseCountsToolsBuilder {
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn enabled(mut self, value: FiniteNumber) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationCapabilitiesResponseCountsTools> {
        Ok(McpIntegrationCapabilitiesResponseCountsTools {
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationCapabilitiesResponseCountsTools> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationCapabilitiesResponseCountsTools::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesResponseCountsToolsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesResponseCountsToolsBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesResponseCountsTools {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesResponseCountsTools([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007545`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationCapabilitiesUpdateResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationCapabilitiesUpdateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["success"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationCapabilitiesUpdateResponse {
    pub fn builder() -> McpIntegrationCapabilitiesUpdateResponseBuilder {
        McpIntegrationCapabilitiesUpdateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007545";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationCapabilitiesUpdateResponseBuilder {
    success: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationCapabilitiesUpdateResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationCapabilitiesUpdateResponse> {
        Ok(McpIntegrationCapabilitiesUpdateResponse {
            success: self
                .success
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationCapabilitiesUpdateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationCapabilitiesUpdateResponse::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesUpdateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesUpdateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationCapabilitiesUpdateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilitiesUpdateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007486`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationCapability {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: String,
    #[serde(rename = "title")]
    pub title: Nullable<String>,
    #[serde(rename = "description")]
    pub description: Nullable<String>,
    #[serde(rename = "icons")]
    pub icons: Nullable<Vec<JsonValue>>,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "last_updated_at")]
    pub last_updated_at: String,
    #[serde(rename = "input_schema")]
    pub input_schema: Nullable<TypedMap<JsonValue>>,
    #[serde(rename = "output_schema")]
    pub output_schema: Nullable<TypedMap<JsonValue>>,
    #[serde(rename = "execution")]
    pub execution: Nullable<TypedMap<JsonValue>>,
    #[serde(rename = "arguments", default)]
    pub arguments: Patch<Vec<JsonValue>>,
    #[serde(rename = "uri", default)]
    pub uri: Patch<String>,
    #[serde(rename = "uri_template", default)]
    pub uri_template: Patch<String>,
    #[serde(rename = "mime_type", default)]
    pub mime_type: Patch<String>,
    #[serde(rename = "size", default)]
    pub size: Patch<FiniteNumber>,
    #[serde(rename = "annotations")]
    pub annotations: Nullable<TypedMap<JsonValue>>,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationCapability {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "type",
            "title",
            "description",
            "icons",
            "enabled",
            "created_at",
            "last_updated_at",
            "input_schema",
            "output_schema",
            "execution",
            "arguments",
            "uri",
            "uri_template",
            "mime_type",
            "size",
            "annotations",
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("title", &self.title)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("icons", &self.icons)?;
        map.serialize_entry("enabled", &self.enabled)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("input_schema", &self.input_schema)?;
        map.serialize_entry("output_schema", &self.output_schema)?;
        map.serialize_entry("execution", &self.execution)?;
        if !self.arguments.is_unset() {
            map.serialize_entry("arguments", &self.arguments)?;
        }
        if !self.uri.is_unset() {
            map.serialize_entry("uri", &self.uri)?;
        }
        if !self.uri_template.is_unset() {
            map.serialize_entry("uri_template", &self.uri_template)?;
        }
        if !self.mime_type.is_unset() {
            map.serialize_entry("mime_type", &self.mime_type)?;
        }
        if !self.size.is_unset() {
            map.serialize_entry("size", &self.size)?;
        }
        map.serialize_entry("annotations", &self.annotations)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationCapability {
    pub fn builder() -> McpIntegrationCapabilityBuilder {
        McpIntegrationCapabilityBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007486";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationCapabilityBuilder {
    name: Option<String>,
    r#type: Option<String>,
    title: Option<Nullable<String>>,
    description: Option<Nullable<String>>,
    icons: Option<Nullable<Vec<JsonValue>>>,
    enabled: Option<bool>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    input_schema: Option<Nullable<TypedMap<JsonValue>>>,
    output_schema: Option<Nullable<TypedMap<JsonValue>>>,
    execution: Option<Nullable<TypedMap<JsonValue>>>,
    arguments: Patch<Vec<JsonValue>>,
    uri: Patch<String>,
    uri_template: Patch<String>,
    mime_type: Patch<String>,
    size: Patch<FiniteNumber>,
    annotations: Option<Nullable<TypedMap<JsonValue>>>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationCapabilityBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn title(mut self, value: Nullable<String>) -> Self {
        self.title = Some(value);
        self
    }
    pub fn description(mut self, value: Nullable<String>) -> Self {
        self.description = Some(value);
        self
    }
    pub fn icons(mut self, value: Nullable<Vec<JsonValue>>) -> Self {
        self.icons = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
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
    pub fn input_schema(mut self, value: Nullable<TypedMap<JsonValue>>) -> Self {
        self.input_schema = Some(value);
        self
    }
    pub fn output_schema(mut self, value: Nullable<TypedMap<JsonValue>>) -> Self {
        self.output_schema = Some(value);
        self
    }
    pub fn execution(mut self, value: Nullable<TypedMap<JsonValue>>) -> Self {
        self.execution = Some(value);
        self
    }
    pub fn arguments(mut self, value: Patch<Vec<JsonValue>>) -> Self {
        self.arguments = value;
        self
    }
    pub fn uri(mut self, value: Patch<String>) -> Self {
        self.uri = value;
        self
    }
    pub fn uri_template(mut self, value: Patch<String>) -> Self {
        self.uri_template = value;
        self
    }
    pub fn mime_type(mut self, value: Patch<String>) -> Self {
        self.mime_type = value;
        self
    }
    pub fn size(mut self, value: Patch<FiniteNumber>) -> Self {
        self.size = value;
        self
    }
    pub fn annotations(mut self, value: Nullable<TypedMap<JsonValue>>) -> Self {
        self.annotations = Some(value);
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
    pub fn build(self) -> crate::Result<McpIntegrationCapability> {
        Ok(McpIntegrationCapability {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            title: self
                .title
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            icons: self
                .icons
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            input_schema: self
                .input_schema
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output_schema: self
                .output_schema
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            execution: self
                .execution
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            arguments: self.arguments,
            uri: self.uri,
            uri_template: self.uri_template,
            mime_type: self.mime_type,
            size: self.size,
            annotations: self
                .annotations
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
    ) -> crate::Result<McpIntegrationCapability> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationCapability::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationCapabilityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilityBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationCapability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapability([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006448`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationCapabilityUpdate {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: GatewayMutableMcpCapabilityType,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationCapabilityUpdate {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "type", "enabled"];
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
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("enabled", &self.enabled)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationCapabilityUpdate {
    pub fn builder() -> McpIntegrationCapabilityUpdateBuilder {
        McpIntegrationCapabilityUpdateBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006448";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationCapabilityUpdateBuilder {
    name: Option<String>,
    r#type: Option<GatewayMutableMcpCapabilityType>,
    enabled: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationCapabilityUpdateBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: GatewayMutableMcpCapabilityType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationCapabilityUpdate> {
        Ok(McpIntegrationCapabilityUpdate {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationCapabilityUpdate> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationCapabilityUpdate::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationCapabilityUpdateBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilityUpdateBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationCapabilityUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCapabilityUpdate([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006420`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct McpIntegrationCreateRequest {
    pub name: String,
    pub organisation_id: String,
    pub workspace_id: Optional<String>,
    pub slug: String,
    pub url: String,
    pub auth_type: GatewayMcpAuthType,
    pub transport: GatewayMcpTransport,
    pub description: Patch<String>,
    pub configurations: Optional<McpIntegrationCreateRequestConfigurations>,
    pub secret_mappings: Optional<Vec<GatewaySecretMapping>>,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for McpIntegrationCreateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "organisation_id")]
            organisation_id: String,
            #[serde(rename = "workspace_id", default)]
            workspace_id: Optional<String>,
            #[serde(rename = "slug")]
            slug: String,
            #[serde(rename = "url")]
            url: String,
            #[serde(rename = "auth_type")]
            auth_type: GatewayMcpAuthType,
            #[serde(rename = "transport")]
            transport: GatewayMcpTransport,
            #[serde(rename = "description", default)]
            description: Patch<String>,
            #[serde(rename = "configurations", default)]
            configurations: Optional<McpIntegrationCreateRequestConfigurations>,
            #[serde(rename = "secret_mappings", default)]
            secret_mappings: Optional<Vec<GatewaySecretMapping>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            name: baseline.name,
            organisation_id: baseline.organisation_id,
            workspace_id: baseline.workspace_id,
            slug: baseline.slug,
            url: baseline.url,
            auth_type: baseline.auth_type,
            transport: baseline.transport,
            description: baseline.description,
            configurations: baseline.configurations,
            secret_mappings: baseline.secret_mappings,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for McpIntegrationCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "organisation_id",
            "workspace_id",
            "slug",
            "url",
            "auth_type",
            "transport",
            "description",
            "configurations",
            "secret_mappings",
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
        map.serialize_entry("organisation_id", &self.organisation_id)?;
        if !self.workspace_id.is_unset() {
            map.serialize_entry("workspace_id", &self.workspace_id)?;
        }
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("url", &self.url)?;
        map.serialize_entry("auth_type", &self.auth_type)?;
        map.serialize_entry("transport", &self.transport)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.configurations.is_unset() {
            map.serialize_entry("configurations", &self.configurations)?;
        }
        if !self.secret_mappings.is_unset() {
            map.serialize_entry("secret_mappings", &self.secret_mappings)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationCreateRequest {
    pub fn builder() -> McpIntegrationCreateRequestBuilder {
        McpIntegrationCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pk8e5_s006420";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationCreateRequestBuilder {
    name: Option<String>,
    organisation_id: Option<String>,
    workspace_id: Optional<String>,
    slug: Option<String>,
    url: Option<String>,
    auth_type: Option<GatewayMcpAuthType>,
    transport: Option<GatewayMcpTransport>,
    description: Patch<String>,
    configurations: Optional<McpIntegrationCreateRequestConfigurations>,
    secret_mappings: Optional<Vec<GatewaySecretMapping>>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn organisation_id(mut self, value: String) -> Self {
        self.organisation_id = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: Optional<String>) -> Self {
        self.workspace_id = value;
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn auth_type(mut self, value: GatewayMcpAuthType) -> Self {
        self.auth_type = Some(value);
        self
    }
    pub fn transport(mut self, value: GatewayMcpTransport) -> Self {
        self.transport = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn configurations(
        mut self,
        value: Optional<McpIntegrationCreateRequestConfigurations>,
    ) -> Self {
        self.configurations = value;
        self
    }
    pub fn secret_mappings(mut self, value: Optional<Vec<GatewaySecretMapping>>) -> Self {
        self.secret_mappings = value;
        self
    }
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationCreateRequest> {
        Ok(McpIntegrationCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            organisation_id: self
                .organisation_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self.workspace_id,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            auth_type: self
                .auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transport: self
                .transport
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            configurations: self.configurations,
            secret_mappings: self.secret_mappings,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006430`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct McpIntegrationCreateRequestConfigurations(
    Intersection<GatewayCatalogMcpConfiguration, GatewayJsonObject>,
);
impl McpIntegrationCreateRequestConfigurations {
    pub fn new(
        left: GatewayCatalogMcpConfiguration,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayCatalogMcpConfiguration {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for McpIntegrationCreateRequestConfigurations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationCreateRequestConfigurations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007458`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct McpIntegrationDetail {
    pub id: String,
    pub name: String,
    pub description: Nullable<String>,
    pub owner_id: String,
    pub status: String,
    pub created_at: String,
    pub last_updated_at: String,
    pub configurations: GatewayCatalogMcpConfiguration,
    pub global_workspace_access: Nullable<McpIntegrationDetailGlobalWorkspaceAccess>,
    pub workspace_id: Nullable<String>,
    pub slug: String,
    pub url: String,
    pub auth_type: String,
    pub transport: String,
    pub r#type: String,
    pub secret_mappings: Nullable<Vec<GatewayCatalogSecretMapping>>,
    pub object: String,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for McpIntegrationDetail {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "id")]
            id: String,
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "description")]
            description: Nullable<String>,
            #[serde(rename = "owner_id")]
            owner_id: String,
            #[serde(rename = "status")]
            status: String,
            #[serde(rename = "created_at")]
            created_at: String,
            #[serde(rename = "last_updated_at")]
            last_updated_at: String,
            #[serde(rename = "configurations")]
            configurations: GatewayCatalogMcpConfiguration,
            #[serde(rename = "global_workspace_access")]
            global_workspace_access: Nullable<McpIntegrationDetailGlobalWorkspaceAccess>,
            #[serde(rename = "workspace_id")]
            workspace_id: Nullable<String>,
            #[serde(rename = "slug")]
            slug: String,
            #[serde(rename = "url")]
            url: String,
            #[serde(rename = "auth_type")]
            auth_type: String,
            #[serde(rename = "transport")]
            transport: String,
            #[serde(rename = "type")]
            r#type: String,
            #[serde(rename = "secret_mappings")]
            secret_mappings: Nullable<Vec<GatewayCatalogSecretMapping>>,
            #[serde(rename = "object")]
            object: String,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            id: baseline.id,
            name: baseline.name,
            description: baseline.description,
            owner_id: baseline.owner_id,
            status: baseline.status,
            created_at: baseline.created_at,
            last_updated_at: baseline.last_updated_at,
            configurations: baseline.configurations,
            global_workspace_access: baseline.global_workspace_access,
            workspace_id: baseline.workspace_id,
            slug: baseline.slug,
            url: baseline.url,
            auth_type: baseline.auth_type,
            transport: baseline.transport,
            r#type: baseline.r#type,
            secret_mappings: baseline.secret_mappings,
            object: baseline.object,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for McpIntegrationDetail {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "owner_id",
            "status",
            "created_at",
            "last_updated_at",
            "configurations",
            "global_workspace_access",
            "workspace_id",
            "slug",
            "url",
            "auth_type",
            "transport",
            "type",
            "secret_mappings",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("owner_id", &self.owner_id)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("last_updated_at", &self.last_updated_at)?;
        map.serialize_entry("configurations", &self.configurations)?;
        map.serialize_entry("global_workspace_access", &self.global_workspace_access)?;
        map.serialize_entry("workspace_id", &self.workspace_id)?;
        map.serialize_entry("slug", &self.slug)?;
        map.serialize_entry("url", &self.url)?;
        map.serialize_entry("auth_type", &self.auth_type)?;
        map.serialize_entry("transport", &self.transport)?;
        map.serialize_entry("type", &self.r#type)?;
        map.serialize_entry("secret_mappings", &self.secret_mappings)?;
        map.serialize_entry("object", &self.object)?;
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationDetail {
    pub fn builder() -> McpIntegrationDetailBuilder {
        McpIntegrationDetailBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007458";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationDetailBuilder {
    id: Option<String>,
    name: Option<String>,
    description: Option<Nullable<String>>,
    owner_id: Option<String>,
    status: Option<String>,
    created_at: Option<String>,
    last_updated_at: Option<String>,
    configurations: Option<GatewayCatalogMcpConfiguration>,
    global_workspace_access: Option<Nullable<McpIntegrationDetailGlobalWorkspaceAccess>>,
    workspace_id: Option<Nullable<String>>,
    slug: Option<String>,
    url: Option<String>,
    auth_type: Option<String>,
    transport: Option<String>,
    r#type: Option<String>,
    secret_mappings: Option<Nullable<Vec<GatewayCatalogSecretMapping>>>,
    object: Option<String>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationDetailBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Nullable<String>) -> Self {
        self.description = Some(value);
        self
    }
    pub fn owner_id(mut self, value: String) -> Self {
        self.owner_id = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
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
    pub fn configurations(mut self, value: GatewayCatalogMcpConfiguration) -> Self {
        self.configurations = Some(value);
        self
    }
    pub fn global_workspace_access(
        mut self,
        value: Nullable<McpIntegrationDetailGlobalWorkspaceAccess>,
    ) -> Self {
        self.global_workspace_access = Some(value);
        self
    }
    pub fn workspace_id(mut self, value: Nullable<String>) -> Self {
        self.workspace_id = Some(value);
        self
    }
    pub fn slug(mut self, value: String) -> Self {
        self.slug = Some(value);
        self
    }
    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }
    pub fn auth_type(mut self, value: String) -> Self {
        self.auth_type = Some(value);
        self
    }
    pub fn transport(mut self, value: String) -> Self {
        self.transport = Some(value);
        self
    }
    pub fn r#type(mut self, value: String) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn secret_mappings(mut self, value: Nullable<Vec<GatewayCatalogSecretMapping>>) -> Self {
        self.secret_mappings = Some(value);
        self
    }
    pub fn object(mut self, value: String) -> Self {
        self.object = Some(value);
        self
    }
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationDetail> {
        Ok(McpIntegrationDetail {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            owner_id: self
                .owner_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_updated_at: self
                .last_updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            configurations: self
                .configurations
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            global_workspace_access: self
                .global_workspace_access
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slug: self
                .slug
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            url: self
                .url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            auth_type: self
                .auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transport: self
                .transport
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secret_mappings: self
                .secret_mappings
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            object: self
                .object
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationDetail> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationDetail::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationDetailBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationDetailBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationDetail([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007469`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationDetailGlobalWorkspaceAccess {
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationDetailGlobalWorkspaceAccess {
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
impl McpIntegrationDetailGlobalWorkspaceAccess {
    pub fn builder() -> McpIntegrationDetailGlobalWorkspaceAccessBuilder {
        McpIntegrationDetailGlobalWorkspaceAccessBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007469";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationDetailGlobalWorkspaceAccessBuilder {
    enabled: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationDetailGlobalWorkspaceAccessBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationDetailGlobalWorkspaceAccess> {
        Ok(McpIntegrationDetailGlobalWorkspaceAccess {
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationDetailGlobalWorkspaceAccess> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationDetailGlobalWorkspaceAccess::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationDetailGlobalWorkspaceAccessBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationDetailGlobalWorkspaceAccessBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationDetailGlobalWorkspaceAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationDetailGlobalWorkspaceAccess([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007550`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationMetadata {
    #[serde(rename = "server_name")]
    pub server_name: String,
    #[serde(rename = "server_version")]
    pub server_version: String,
    #[serde(rename = "title")]
    pub title: Nullable<String>,
    #[serde(rename = "description")]
    pub description: Nullable<String>,
    #[serde(rename = "website_url")]
    pub website_url: Nullable<String>,
    #[serde(rename = "icons", default)]
    pub icons: Patch<JsonValue>,
    #[serde(rename = "protocol_version")]
    pub protocol_version: Nullable<String>,
    #[serde(rename = "capability_flags")]
    pub capability_flags: TypedMap<JsonValue>,
    #[serde(rename = "instructions")]
    pub instructions: Nullable<String>,
    #[serde(rename = "sync_status")]
    pub sync_status: String,
    #[serde(rename = "last_synced_at")]
    pub last_synced_at: Nullable<String>,
    #[serde(rename = "sync_error")]
    pub sync_error: Nullable<String>,
    #[serde(rename = "object")]
    pub object: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "server_name",
            "server_version",
            "title",
            "description",
            "website_url",
            "icons",
            "protocol_version",
            "capability_flags",
            "instructions",
            "sync_status",
            "last_synced_at",
            "sync_error",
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
        map.serialize_entry("server_name", &self.server_name)?;
        map.serialize_entry("server_version", &self.server_version)?;
        map.serialize_entry("title", &self.title)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("website_url", &self.website_url)?;
        if !self.icons.is_unset() {
            map.serialize_entry("icons", &self.icons)?;
        }
        map.serialize_entry("protocol_version", &self.protocol_version)?;
        map.serialize_entry("capability_flags", &self.capability_flags)?;
        map.serialize_entry("instructions", &self.instructions)?;
        map.serialize_entry("sync_status", &self.sync_status)?;
        map.serialize_entry("last_synced_at", &self.last_synced_at)?;
        map.serialize_entry("sync_error", &self.sync_error)?;
        map.serialize_entry("object", &self.object)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationMetadata {
    pub fn builder() -> McpIntegrationMetadataBuilder {
        McpIntegrationMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007550";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationMetadataBuilder {
    server_name: Option<String>,
    server_version: Option<String>,
    title: Option<Nullable<String>>,
    description: Option<Nullable<String>>,
    website_url: Option<Nullable<String>>,
    icons: Patch<JsonValue>,
    protocol_version: Option<Nullable<String>>,
    capability_flags: Option<TypedMap<JsonValue>>,
    instructions: Option<Nullable<String>>,
    sync_status: Option<String>,
    last_synced_at: Option<Nullable<String>>,
    sync_error: Option<Nullable<String>>,
    object: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationMetadataBuilder {
    pub fn server_name(mut self, value: String) -> Self {
        self.server_name = Some(value);
        self
    }
    pub fn server_version(mut self, value: String) -> Self {
        self.server_version = Some(value);
        self
    }
    pub fn title(mut self, value: Nullable<String>) -> Self {
        self.title = Some(value);
        self
    }
    pub fn description(mut self, value: Nullable<String>) -> Self {
        self.description = Some(value);
        self
    }
    pub fn website_url(mut self, value: Nullable<String>) -> Self {
        self.website_url = Some(value);
        self
    }
    pub fn icons(mut self, value: Patch<JsonValue>) -> Self {
        self.icons = value;
        self
    }
    pub fn protocol_version(mut self, value: Nullable<String>) -> Self {
        self.protocol_version = Some(value);
        self
    }
    pub fn capability_flags(mut self, value: TypedMap<JsonValue>) -> Self {
        self.capability_flags = Some(value);
        self
    }
    pub fn instructions(mut self, value: Nullable<String>) -> Self {
        self.instructions = Some(value);
        self
    }
    pub fn sync_status(mut self, value: String) -> Self {
        self.sync_status = Some(value);
        self
    }
    pub fn last_synced_at(mut self, value: Nullable<String>) -> Self {
        self.last_synced_at = Some(value);
        self
    }
    pub fn sync_error(mut self, value: Nullable<String>) -> Self {
        self.sync_error = Some(value);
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
    pub fn build(self) -> crate::Result<McpIntegrationMetadata> {
        Ok(McpIntegrationMetadata {
            server_name: self
                .server_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            server_version: self
                .server_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            title: self
                .title
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            website_url: self
                .website_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            icons: self.icons,
            protocol_version: self
                .protocol_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            capability_flags: self
                .capability_flags
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            instructions: self
                .instructions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sync_status: self
                .sync_status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_synced_at: self
                .last_synced_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sync_error: self
                .sync_error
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
    ) -> crate::Result<McpIntegrationMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationMetadata::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006433`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct McpIntegrationUpdateRequest {
    pub name: Optional<String>,
    pub description: Patch<String>,
    pub configurations: Optional<McpIntegrationUpdateRequestConfigurations>,
    pub url: Optional<String>,
    pub auth_type: Optional<GatewayMcpAuthType>,
    pub transport: Optional<GatewayMcpTransport>,
    pub secret_mappings: Optional<Vec<GatewaySecretMapping>>,
    pub tags: Patch<TypedMap<String>>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for McpIntegrationUpdateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut tags: Patch<TypedMap<String>> = Default::default();
        if let Some(value) = raw.remove("tags") {
            match crate::json_decode::from_value::<Patch<TypedMap<String>>>(value.clone()) {
                Ok(value) => tags = value,
                Err(_) => {
                    raw.insert("tags".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "name", default)]
            name: Optional<String>,
            #[serde(rename = "description", default)]
            description: Patch<String>,
            #[serde(rename = "configurations", default)]
            configurations: Optional<McpIntegrationUpdateRequestConfigurations>,
            #[serde(rename = "url", default)]
            url: Optional<String>,
            #[serde(rename = "auth_type", default)]
            auth_type: Optional<GatewayMcpAuthType>,
            #[serde(rename = "transport", default)]
            transport: Optional<GatewayMcpTransport>,
            #[serde(rename = "secret_mappings", default)]
            secret_mappings: Optional<Vec<GatewaySecretMapping>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            name: baseline.name,
            description: baseline.description,
            configurations: baseline.configurations,
            url: baseline.url,
            auth_type: baseline.auth_type,
            transport: baseline.transport,
            secret_mappings: baseline.secret_mappings,
            tags,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for McpIntegrationUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "configurations",
            "url",
            "auth_type",
            "transport",
            "secret_mappings",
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.configurations.is_unset() {
            map.serialize_entry("configurations", &self.configurations)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.auth_type.is_unset() {
            map.serialize_entry("auth_type", &self.auth_type)?;
        }
        if !self.transport.is_unset() {
            map.serialize_entry("transport", &self.transport)?;
        }
        if !self.secret_mappings.is_unset() {
            map.serialize_entry("secret_mappings", &self.secret_mappings)?;
        }
        if !self.tags.is_unset() {
            map.serialize_entry("tags", &self.tags)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "tags" && !self.tags.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationUpdateRequest {
    pub fn builder() -> McpIntegrationUpdateRequestBuilder {
        McpIntegrationUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_pk8e5_s006433";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationUpdateRequestBuilder {
    name: Optional<String>,
    description: Patch<String>,
    configurations: Optional<McpIntegrationUpdateRequestConfigurations>,
    url: Optional<String>,
    auth_type: Optional<GatewayMcpAuthType>,
    transport: Optional<GatewayMcpTransport>,
    secret_mappings: Optional<Vec<GatewaySecretMapping>>,
    tags: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationUpdateRequestBuilder {
    pub fn name(mut self, value: Optional<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn configurations(
        mut self,
        value: Optional<McpIntegrationUpdateRequestConfigurations>,
    ) -> Self {
        self.configurations = value;
        self
    }
    pub fn url(mut self, value: Optional<String>) -> Self {
        self.url = value;
        self
    }
    pub fn auth_type(mut self, value: Optional<GatewayMcpAuthType>) -> Self {
        self.auth_type = value;
        self
    }
    pub fn transport(mut self, value: Optional<GatewayMcpTransport>) -> Self {
        self.transport = value;
        self
    }
    pub fn secret_mappings(mut self, value: Optional<Vec<GatewaySecretMapping>>) -> Self {
        self.secret_mappings = value;
        self
    }
    pub fn tags(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.tags = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationUpdateRequest> {
        Ok(McpIntegrationUpdateRequest {
            name: self.name,
            description: self.description,
            configurations: self.configurations,
            url: self.url,
            auth_type: self.auth_type,
            transport: self.transport,
            secret_mappings: self.secret_mappings,
            tags: self.tags,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006441`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct McpIntegrationUpdateRequestConfigurations(
    Intersection<GatewayCatalogMcpConfiguration, GatewayJsonObject>,
);
impl McpIntegrationUpdateRequestConfigurations {
    pub fn new(
        left: GatewayCatalogMcpConfiguration,
        right: GatewayJsonObject,
    ) -> crate::Result<Self> {
        Intersection::new(left, right).map(Self)
    }
    pub fn left(&self) -> &GatewayCatalogMcpConfiguration {
        self.0.left()
    }
    pub fn right(&self) -> &GatewayJsonObject {
        self.0.right()
    }
}
impl fmt::Debug for McpIntegrationUpdateRequestConfigurations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationUpdateRequestConfigurations([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006455`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationWorkspacesBulkUpdateRequest {
    #[serde(rename = "workspaces", default)]
    pub workspaces: Optional<Vec<McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem>>,
    #[serde(rename = "global_workspace_access", default)]
    pub global_workspace_access:
        Patch<McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess>,
    #[serde(rename = "override_existing_workspace_access", default)]
    pub override_existing_workspace_access: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationWorkspacesBulkUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "workspaces",
            "global_workspace_access",
            "override_existing_workspace_access",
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
        if !self.workspaces.is_unset() {
            map.serialize_entry("workspaces", &self.workspaces)?;
        }
        if !self.global_workspace_access.is_unset() {
            map.serialize_entry("global_workspace_access", &self.global_workspace_access)?;
        }
        if !self.override_existing_workspace_access.is_unset() {
            map.serialize_entry(
                "override_existing_workspace_access",
                &self.override_existing_workspace_access,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationWorkspacesBulkUpdateRequest {
    pub fn builder() -> McpIntegrationWorkspacesBulkUpdateRequestBuilder {
        McpIntegrationWorkspacesBulkUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006455";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationWorkspacesBulkUpdateRequestBuilder {
    workspaces: Optional<Vec<McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem>>,
    global_workspace_access: Patch<McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess>,
    override_existing_workspace_access: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationWorkspacesBulkUpdateRequestBuilder {
    pub fn workspaces(
        mut self,
        value: Optional<Vec<McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem>>,
    ) -> Self {
        self.workspaces = value;
        self
    }
    pub fn global_workspace_access(
        mut self,
        value: Patch<McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess>,
    ) -> Self {
        self.global_workspace_access = value;
        self
    }
    pub fn override_existing_workspace_access(mut self, value: Optional<bool>) -> Self {
        self.override_existing_workspace_access = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationWorkspacesBulkUpdateRequest> {
        Ok(McpIntegrationWorkspacesBulkUpdateRequest {
            workspaces: self.workspaces,
            global_workspace_access: self.global_workspace_access,
            override_existing_workspace_access: self.override_existing_workspace_access,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationWorkspacesBulkUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationWorkspacesBulkUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationWorkspacesBulkUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationWorkspacesBulkUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationWorkspacesBulkUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationWorkspacesBulkUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006465`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess {
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess {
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
impl McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess {
    pub fn builder() -> McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccessBuilder {
        McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccessBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006465";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccessBuilder {
    enabled: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccessBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(
        self,
    ) -> crate::Result<McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess> {
        Ok(
            McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess {
                enabled: self
                    .enabled
                    .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
                extensions: self.extensions,
            },
        )
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccessBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccessBuilder([REDACTED])",
        )
    }
}
impl fmt::Debug for McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationWorkspacesBulkUpdateRequestGlobalWorkspaceAccess([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006460`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "enabled"];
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
        map.serialize_entry("enabled", &self.enabled)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem {
    pub fn builder() -> McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItemBuilder {
        McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006460";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItemBuilder {
    id: Option<String>,
    enabled: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItemBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem> {
        Ok(McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationWorkspacesBulkUpdateRequestWorkspacesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007548`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct McpIntegrationWorkspacesUpdateResponse {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for McpIntegrationWorkspacesUpdateResponse {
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
impl McpIntegrationWorkspacesUpdateResponse {
    pub fn builder() -> McpIntegrationWorkspacesUpdateResponseBuilder {
        McpIntegrationWorkspacesUpdateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007548";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct McpIntegrationWorkspacesUpdateResponseBuilder {
    extensions: Extensions<JsonValue>,
}
impl McpIntegrationWorkspacesUpdateResponseBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<McpIntegrationWorkspacesUpdateResponse> {
        Ok(McpIntegrationWorkspacesUpdateResponse {
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<McpIntegrationWorkspacesUpdateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        McpIntegrationWorkspacesUpdateResponse::parse(value, mode)
    }
}
impl fmt::Debug for McpIntegrationWorkspacesUpdateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationWorkspacesUpdateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for McpIntegrationWorkspacesUpdateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("McpIntegrationWorkspacesUpdateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s007701`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OrganisationSelfResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: TypedMap<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OrganisationSelfResponse {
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
impl OrganisationSelfResponse {
    pub fn builder() -> OrganisationSelfResponseBuilder {
        OrganisationSelfResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s007701";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct OrganisationSelfResponseBuilder {
    success: Option<bool>,
    data: Option<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl OrganisationSelfResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: TypedMap<JsonValue>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OrganisationSelfResponse> {
        Ok(OrganisationSelfResponse {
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
    ) -> crate::Result<OrganisationSelfResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        OrganisationSelfResponse::parse(value, mode)
    }
}
impl fmt::Debug for OrganisationSelfResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OrganisationSelfResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for OrganisationSelfResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OrganisationSelfResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006817`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RescuedRetriesResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: RescuedRetriesResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RescuedRetriesResponse {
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
impl RescuedRetriesResponse {
    pub fn builder() -> RescuedRetriesResponseBuilder {
        RescuedRetriesResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006817";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RescuedRetriesResponseBuilder {
    success: Option<bool>,
    data: Option<RescuedRetriesResponseData>,
    extensions: Extensions<JsonValue>,
}
impl RescuedRetriesResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: RescuedRetriesResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RescuedRetriesResponse> {
        Ok(RescuedRetriesResponse {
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
    ) -> crate::Result<RescuedRetriesResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RescuedRetriesResponse::parse(value, mode)
    }
}
impl fmt::Debug for RescuedRetriesResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RescuedRetriesResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for RescuedRetriesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RescuedRetriesResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006820`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RescuedRetriesResponseData {
    #[serde(rename = "trend")]
    pub trend: Vec<RescuedRetriesResponseDataTrendItem>,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "trends")]
    pub trends: Vec<RescuedRetriesResponseDataTrendsItem>,
    #[serde(rename = "retryTotal")]
    pub retry_total: FiniteNumber,
    #[serde(rename = "fallbackTotal")]
    pub fallback_total: FiniteNumber,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RescuedRetriesResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "trend",
            "total",
            "trends",
            "retryTotal",
            "fallbackTotal",
            "isQuotaExceeded",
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
        map.serialize_entry("trend", &self.trend)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("trends", &self.trends)?;
        map.serialize_entry("retryTotal", &self.retry_total)?;
        map.serialize_entry("fallbackTotal", &self.fallback_total)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RescuedRetriesResponseData {
    pub fn builder() -> RescuedRetriesResponseDataBuilder {
        RescuedRetriesResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006820";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RescuedRetriesResponseDataBuilder {
    trend: Option<Vec<RescuedRetriesResponseDataTrendItem>>,
    total: Option<FiniteNumber>,
    trends: Option<Vec<RescuedRetriesResponseDataTrendsItem>>,
    retry_total: Option<FiniteNumber>,
    fallback_total: Option<FiniteNumber>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl RescuedRetriesResponseDataBuilder {
    pub fn trend(mut self, value: Vec<RescuedRetriesResponseDataTrendItem>) -> Self {
        self.trend = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn trends(mut self, value: Vec<RescuedRetriesResponseDataTrendsItem>) -> Self {
        self.trends = Some(value);
        self
    }
    pub fn retry_total(mut self, value: FiniteNumber) -> Self {
        self.retry_total = Some(value);
        self
    }
    pub fn fallback_total(mut self, value: FiniteNumber) -> Self {
        self.fallback_total = Some(value);
        self
    }
    pub fn is_quota_exceeded(mut self, value: bool) -> Self {
        self.is_quota_exceeded = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RescuedRetriesResponseData> {
        Ok(RescuedRetriesResponseData {
            trend: self
                .trend
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            trends: self
                .trends
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            retry_total: self
                .retry_total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            fallback_total: self
                .fallback_total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_quota_exceeded: self
                .is_quota_exceeded
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RescuedRetriesResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RescuedRetriesResponseData::parse(value, mode)
    }
}
impl fmt::Debug for RescuedRetriesResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RescuedRetriesResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for RescuedRetriesResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RescuedRetriesResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006823`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RescuedRetriesResponseDataTrendItem {
    #[serde(rename = "x")]
    pub x: String,
    #[serde(rename = "y")]
    pub y: Vec<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RescuedRetriesResponseDataTrendItem {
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
impl RescuedRetriesResponseDataTrendItem {
    pub fn builder() -> RescuedRetriesResponseDataTrendItemBuilder {
        RescuedRetriesResponseDataTrendItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006823";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RescuedRetriesResponseDataTrendItemBuilder {
    x: Option<String>,
    y: Option<Vec<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl RescuedRetriesResponseDataTrendItemBuilder {
    pub fn x(mut self, value: String) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: Vec<JsonValue>) -> Self {
        self.y = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RescuedRetriesResponseDataTrendItem> {
        Ok(RescuedRetriesResponseDataTrendItem {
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
    ) -> crate::Result<RescuedRetriesResponseDataTrendItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RescuedRetriesResponseDataTrendItem::parse(value, mode)
    }
}
impl fmt::Debug for RescuedRetriesResponseDataTrendItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RescuedRetriesResponseDataTrendItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for RescuedRetriesResponseDataTrendItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RescuedRetriesResponseDataTrendItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006830`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RescuedRetriesResponseDataTrendsItem {
    #[serde(rename = "x")]
    pub x: String,
    #[serde(rename = "retry")]
    pub retry: Vec<JsonValue>,
    #[serde(rename = "fallback")]
    pub fallback: Vec<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RescuedRetriesResponseDataTrendsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["x", "retry", "fallback"];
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
        map.serialize_entry("retry", &self.retry)?;
        map.serialize_entry("fallback", &self.fallback)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RescuedRetriesResponseDataTrendsItem {
    pub fn builder() -> RescuedRetriesResponseDataTrendsItemBuilder {
        RescuedRetriesResponseDataTrendsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006830";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct RescuedRetriesResponseDataTrendsItemBuilder {
    x: Option<String>,
    retry: Option<Vec<JsonValue>>,
    fallback: Option<Vec<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl RescuedRetriesResponseDataTrendsItemBuilder {
    pub fn x(mut self, value: String) -> Self {
        self.x = Some(value);
        self
    }
    pub fn retry(mut self, value: Vec<JsonValue>) -> Self {
        self.retry = Some(value);
        self
    }
    pub fn fallback(mut self, value: Vec<JsonValue>) -> Self {
        self.fallback = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RescuedRetriesResponseDataTrendsItem> {
        Ok(RescuedRetriesResponseDataTrendsItem {
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            retry: self
                .retry
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            fallback: self
                .fallback
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<RescuedRetriesResponseDataTrendsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        RescuedRetriesResponseDataTrendsItem::parse(value, mode)
    }
}
impl fmt::Debug for RescuedRetriesResponseDataTrendsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RescuedRetriesResponseDataTrendsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for RescuedRetriesResponseDataTrendsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RescuedRetriesResponseDataTrendsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006725`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TokensChartResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: TokensChartResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TokensChartResponse {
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
impl TokensChartResponse {
    pub fn builder() -> TokensChartResponseBuilder {
        TokensChartResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006725";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TokensChartResponseBuilder {
    success: Option<bool>,
    data: Option<TokensChartResponseData>,
    extensions: Extensions<JsonValue>,
}
impl TokensChartResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: TokensChartResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TokensChartResponse> {
        Ok(TokensChartResponse {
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
    ) -> crate::Result<TokensChartResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TokensChartResponse::parse(value, mode)
    }
}
impl fmt::Debug for TokensChartResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokensChartResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for TokensChartResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokensChartResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006728`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TokensChartResponseData {
    #[serde(rename = "records")]
    pub records: Vec<TokensChartResponseDataRecordsItem>,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "avg")]
    pub avg: FiniteNumber,
    #[serde(rename = "total_request_units")]
    pub total_request_units: FiniteNumber,
    #[serde(rename = "total_response_units")]
    pub total_response_units: FiniteNumber,
    #[serde(rename = "total_llm_request_units", default)]
    pub total_llm_request_units: Optional<FiniteNumber>,
    #[serde(rename = "total_llm_response_units", default)]
    pub total_llm_response_units: Optional<FiniteNumber>,
    #[serde(rename = "total_mcp_request_units", default)]
    pub total_mcp_request_units: Optional<FiniteNumber>,
    #[serde(rename = "total_mcp_response_units", default)]
    pub total_mcp_response_units: Optional<FiniteNumber>,
    #[serde(rename = "total_a2a_request_units", default)]
    pub total_a2a_request_units: Optional<FiniteNumber>,
    #[serde(rename = "total_a2a_response_units", default)]
    pub total_a2a_response_units: Optional<FiniteNumber>,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TokensChartResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "records",
            "total",
            "avg",
            "total_request_units",
            "total_response_units",
            "total_llm_request_units",
            "total_llm_response_units",
            "total_mcp_request_units",
            "total_mcp_response_units",
            "total_a2a_request_units",
            "total_a2a_response_units",
            "isQuotaExceeded",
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
        map.serialize_entry("records", &self.records)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("avg", &self.avg)?;
        map.serialize_entry("total_request_units", &self.total_request_units)?;
        map.serialize_entry("total_response_units", &self.total_response_units)?;
        if !self.total_llm_request_units.is_unset() {
            map.serialize_entry("total_llm_request_units", &self.total_llm_request_units)?;
        }
        if !self.total_llm_response_units.is_unset() {
            map.serialize_entry("total_llm_response_units", &self.total_llm_response_units)?;
        }
        if !self.total_mcp_request_units.is_unset() {
            map.serialize_entry("total_mcp_request_units", &self.total_mcp_request_units)?;
        }
        if !self.total_mcp_response_units.is_unset() {
            map.serialize_entry("total_mcp_response_units", &self.total_mcp_response_units)?;
        }
        if !self.total_a2a_request_units.is_unset() {
            map.serialize_entry("total_a2a_request_units", &self.total_a2a_request_units)?;
        }
        if !self.total_a2a_response_units.is_unset() {
            map.serialize_entry("total_a2a_response_units", &self.total_a2a_response_units)?;
        }
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TokensChartResponseData {
    pub fn builder() -> TokensChartResponseDataBuilder {
        TokensChartResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006728";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TokensChartResponseDataBuilder {
    records: Option<Vec<TokensChartResponseDataRecordsItem>>,
    total: Option<FiniteNumber>,
    avg: Option<FiniteNumber>,
    total_request_units: Option<FiniteNumber>,
    total_response_units: Option<FiniteNumber>,
    total_llm_request_units: Optional<FiniteNumber>,
    total_llm_response_units: Optional<FiniteNumber>,
    total_mcp_request_units: Optional<FiniteNumber>,
    total_mcp_response_units: Optional<FiniteNumber>,
    total_a2a_request_units: Optional<FiniteNumber>,
    total_a2a_response_units: Optional<FiniteNumber>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl TokensChartResponseDataBuilder {
    pub fn records(mut self, value: Vec<TokensChartResponseDataRecordsItem>) -> Self {
        self.records = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn avg(mut self, value: FiniteNumber) -> Self {
        self.avg = Some(value);
        self
    }
    pub fn total_request_units(mut self, value: FiniteNumber) -> Self {
        self.total_request_units = Some(value);
        self
    }
    pub fn total_response_units(mut self, value: FiniteNumber) -> Self {
        self.total_response_units = Some(value);
        self
    }
    pub fn total_llm_request_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_llm_request_units = value;
        self
    }
    pub fn total_llm_response_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_llm_response_units = value;
        self
    }
    pub fn total_mcp_request_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_mcp_request_units = value;
        self
    }
    pub fn total_mcp_response_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_mcp_response_units = value;
        self
    }
    pub fn total_a2a_request_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_a2a_request_units = value;
        self
    }
    pub fn total_a2a_response_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_a2a_response_units = value;
        self
    }
    pub fn is_quota_exceeded(mut self, value: bool) -> Self {
        self.is_quota_exceeded = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TokensChartResponseData> {
        Ok(TokensChartResponseData {
            records: self
                .records
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            avg: self
                .avg
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_request_units: self
                .total_request_units
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_response_units: self
                .total_response_units
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_llm_request_units: self.total_llm_request_units,
            total_llm_response_units: self.total_llm_response_units,
            total_mcp_request_units: self.total_mcp_request_units,
            total_mcp_response_units: self.total_mcp_response_units,
            total_a2a_request_units: self.total_a2a_request_units,
            total_a2a_response_units: self.total_a2a_response_units,
            is_quota_exceeded: self
                .is_quota_exceeded
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TokensChartResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TokensChartResponseData::parse(value, mode)
    }
}
impl fmt::Debug for TokensChartResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokensChartResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for TokensChartResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokensChartResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006731`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TokensChartResponseDataRecordsItem {
    #[serde(rename = "x")]
    pub x: String,
    #[serde(rename = "y")]
    pub y: FiniteNumber,
    #[serde(rename = "total_request_units")]
    pub total_request_units: FiniteNumber,
    #[serde(rename = "total_response_units")]
    pub total_response_units: FiniteNumber,
    #[serde(rename = "llm_request_units", default)]
    pub llm_request_units: Optional<FiniteNumber>,
    #[serde(rename = "llm_response_units", default)]
    pub llm_response_units: Optional<FiniteNumber>,
    #[serde(rename = "mcp_request_units", default)]
    pub mcp_request_units: Optional<FiniteNumber>,
    #[serde(rename = "mcp_response_units", default)]
    pub mcp_response_units: Optional<FiniteNumber>,
    #[serde(rename = "a2a_request_units", default)]
    pub a2a_request_units: Optional<FiniteNumber>,
    #[serde(rename = "a2a_response_units", default)]
    pub a2a_response_units: Optional<FiniteNumber>,
    #[serde(rename = "avg")]
    pub avg: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TokensChartResponseDataRecordsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "x",
            "y",
            "total_request_units",
            "total_response_units",
            "llm_request_units",
            "llm_response_units",
            "mcp_request_units",
            "mcp_response_units",
            "a2a_request_units",
            "a2a_response_units",
            "avg",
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
        map.serialize_entry("x", &self.x)?;
        map.serialize_entry("y", &self.y)?;
        map.serialize_entry("total_request_units", &self.total_request_units)?;
        map.serialize_entry("total_response_units", &self.total_response_units)?;
        if !self.llm_request_units.is_unset() {
            map.serialize_entry("llm_request_units", &self.llm_request_units)?;
        }
        if !self.llm_response_units.is_unset() {
            map.serialize_entry("llm_response_units", &self.llm_response_units)?;
        }
        if !self.mcp_request_units.is_unset() {
            map.serialize_entry("mcp_request_units", &self.mcp_request_units)?;
        }
        if !self.mcp_response_units.is_unset() {
            map.serialize_entry("mcp_response_units", &self.mcp_response_units)?;
        }
        if !self.a2a_request_units.is_unset() {
            map.serialize_entry("a2a_request_units", &self.a2a_request_units)?;
        }
        if !self.a2a_response_units.is_unset() {
            map.serialize_entry("a2a_response_units", &self.a2a_response_units)?;
        }
        map.serialize_entry("avg", &self.avg)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TokensChartResponseDataRecordsItem {
    pub fn builder() -> TokensChartResponseDataRecordsItemBuilder {
        TokensChartResponseDataRecordsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006731";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct TokensChartResponseDataRecordsItemBuilder {
    x: Option<String>,
    y: Option<FiniteNumber>,
    total_request_units: Option<FiniteNumber>,
    total_response_units: Option<FiniteNumber>,
    llm_request_units: Optional<FiniteNumber>,
    llm_response_units: Optional<FiniteNumber>,
    mcp_request_units: Optional<FiniteNumber>,
    mcp_response_units: Optional<FiniteNumber>,
    a2a_request_units: Optional<FiniteNumber>,
    a2a_response_units: Optional<FiniteNumber>,
    avg: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl TokensChartResponseDataRecordsItemBuilder {
    pub fn x(mut self, value: String) -> Self {
        self.x = Some(value);
        self
    }
    pub fn y(mut self, value: FiniteNumber) -> Self {
        self.y = Some(value);
        self
    }
    pub fn total_request_units(mut self, value: FiniteNumber) -> Self {
        self.total_request_units = Some(value);
        self
    }
    pub fn total_response_units(mut self, value: FiniteNumber) -> Self {
        self.total_response_units = Some(value);
        self
    }
    pub fn llm_request_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.llm_request_units = value;
        self
    }
    pub fn llm_response_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.llm_response_units = value;
        self
    }
    pub fn mcp_request_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.mcp_request_units = value;
        self
    }
    pub fn mcp_response_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.mcp_response_units = value;
        self
    }
    pub fn a2a_request_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.a2a_request_units = value;
        self
    }
    pub fn a2a_response_units(mut self, value: Optional<FiniteNumber>) -> Self {
        self.a2a_response_units = value;
        self
    }
    pub fn avg(mut self, value: FiniteNumber) -> Self {
        self.avg = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TokensChartResponseDataRecordsItem> {
        Ok(TokensChartResponseDataRecordsItem {
            x: self
                .x
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            y: self
                .y
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_request_units: self
                .total_request_units
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_response_units: self
                .total_response_units
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            llm_request_units: self.llm_request_units,
            llm_response_units: self.llm_response_units,
            mcp_request_units: self.mcp_request_units,
            mcp_response_units: self.mcp_response_units,
            a2a_request_units: self.a2a_request_units,
            a2a_response_units: self.a2a_response_units,
            avg: self
                .avg
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<TokensChartResponseDataRecordsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        TokensChartResponseDataRecordsItem::parse(value, mode)
    }
}
impl fmt::Debug for TokensChartResponseDataRecordsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokensChartResponseDataRecordsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for TokensChartResponseDataRecordsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TokensChartResponseDataRecordsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006886`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserGroupResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: UserGroupResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserGroupResponse {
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
impl UserGroupResponse {
    pub fn builder() -> UserGroupResponseBuilder {
        UserGroupResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006886";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UserGroupResponseBuilder {
    success: Option<bool>,
    data: Option<UserGroupResponseData>,
    extensions: Extensions<JsonValue>,
}
impl UserGroupResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: UserGroupResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserGroupResponse> {
        Ok(UserGroupResponse {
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
    ) -> crate::Result<UserGroupResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UserGroupResponse::parse(value, mode)
    }
}
impl fmt::Debug for UserGroupResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroupResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserGroupResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroupResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006889`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserGroupResponseData {
    #[serde(rename = "records")]
    pub records: Vec<UserGroupResponseDataRecordsItem>,
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserGroupResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["records", "total", "isQuotaExceeded"];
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
        map.serialize_entry("records", &self.records)?;
        map.serialize_entry("total", &self.total)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserGroupResponseData {
    pub fn builder() -> UserGroupResponseDataBuilder {
        UserGroupResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006889";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UserGroupResponseDataBuilder {
    records: Option<Vec<UserGroupResponseDataRecordsItem>>,
    total: Option<FiniteNumber>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl UserGroupResponseDataBuilder {
    pub fn records(mut self, value: Vec<UserGroupResponseDataRecordsItem>) -> Self {
        self.records = Some(value);
        self
    }
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn is_quota_exceeded(mut self, value: bool) -> Self {
        self.is_quota_exceeded = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserGroupResponseData> {
        Ok(UserGroupResponseData {
            records: self
                .records
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_quota_exceeded: self
                .is_quota_exceeded
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<UserGroupResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UserGroupResponseData::parse(value, mode)
    }
}
impl fmt::Debug for UserGroupResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroupResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserGroupResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroupResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006892`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserGroupResponseDataRecordsItem {
    #[serde(rename = "_user")]
    pub _user: String,
    #[serde(rename = "count")]
    pub count: FiniteNumber,
    #[serde(rename = "cost")]
    pub cost: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserGroupResponseDataRecordsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["_user", "count", "cost"];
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
        map.serialize_entry("_user", &self._user)?;
        map.serialize_entry("count", &self.count)?;
        map.serialize_entry("cost", &self.cost)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserGroupResponseDataRecordsItem {
    pub fn builder() -> UserGroupResponseDataRecordsItemBuilder {
        UserGroupResponseDataRecordsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006892";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UserGroupResponseDataRecordsItemBuilder {
    _user: Option<String>,
    count: Option<FiniteNumber>,
    cost: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl UserGroupResponseDataRecordsItemBuilder {
    pub fn _user(mut self, value: String) -> Self {
        self._user = Some(value);
        self
    }
    pub fn count(mut self, value: FiniteNumber) -> Self {
        self.count = Some(value);
        self
    }
    pub fn cost(mut self, value: FiniteNumber) -> Self {
        self.cost = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserGroupResponseDataRecordsItem> {
        Ok(UserGroupResponseDataRecordsItem {
            _user: self
                ._user
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            count: self
                .count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cost: self
                .cost
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<UserGroupResponseDataRecordsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UserGroupResponseDataRecordsItem::parse(value, mode)
    }
}
impl fmt::Debug for UserGroupResponseDataRecordsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroupResponseDataRecordsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserGroupResponseDataRecordsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroupResponseDataRecordsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006797`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserTrendsResponse {
    #[serde(rename = "success")]
    pub success: bool,
    #[serde(rename = "data")]
    pub data: UserTrendsResponseData,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserTrendsResponse {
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
impl UserTrendsResponse {
    pub fn builder() -> UserTrendsResponseBuilder {
        UserTrendsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006797";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UserTrendsResponseBuilder {
    success: Option<bool>,
    data: Option<UserTrendsResponseData>,
    extensions: Extensions<JsonValue>,
}
impl UserTrendsResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }
    pub fn data(mut self, value: UserTrendsResponseData) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserTrendsResponse> {
        Ok(UserTrendsResponse {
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
    ) -> crate::Result<UserTrendsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UserTrendsResponse::parse(value, mode)
    }
}
impl fmt::Debug for UserTrendsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserTrendsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserTrendsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserTrendsResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006800`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserTrendsResponseData {
    #[serde(rename = "summary")]
    pub summary: UserTrendsResponseDataSummary,
    #[serde(rename = "trend")]
    pub trend: Vec<GatewayChartRecord>,
    #[serde(rename = "isQuotaExceeded")]
    pub is_quota_exceeded: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserTrendsResponseData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["summary", "trend", "isQuotaExceeded"];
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
        map.serialize_entry("summary", &self.summary)?;
        map.serialize_entry("trend", &self.trend)?;
        map.serialize_entry("isQuotaExceeded", &self.is_quota_exceeded)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserTrendsResponseData {
    pub fn builder() -> UserTrendsResponseDataBuilder {
        UserTrendsResponseDataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006800";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UserTrendsResponseDataBuilder {
    summary: Option<UserTrendsResponseDataSummary>,
    trend: Option<Vec<GatewayChartRecord>>,
    is_quota_exceeded: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl UserTrendsResponseDataBuilder {
    pub fn summary(mut self, value: UserTrendsResponseDataSummary) -> Self {
        self.summary = Some(value);
        self
    }
    pub fn trend(mut self, value: Vec<GatewayChartRecord>) -> Self {
        self.trend = Some(value);
        self
    }
    pub fn is_quota_exceeded(mut self, value: bool) -> Self {
        self.is_quota_exceeded = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserTrendsResponseData> {
        Ok(UserTrendsResponseData {
            summary: self
                .summary
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            trend: self
                .trend
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_quota_exceeded: self
                .is_quota_exceeded
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<UserTrendsResponseData> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UserTrendsResponseData::parse(value, mode)
    }
}
impl fmt::Debug for UserTrendsResponseDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserTrendsResponseDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserTrendsResponseData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserTrendsResponseData([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s006802`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserTrendsResponseDataSummary {
    #[serde(rename = "total")]
    pub total: FiniteNumber,
    #[serde(rename = "unique")]
    pub unique: FiniteNumber,
    #[serde(rename = "avg")]
    pub avg: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserTrendsResponseDataSummary {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total", "unique", "avg"];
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
        map.serialize_entry("unique", &self.unique)?;
        map.serialize_entry("avg", &self.avg)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserTrendsResponseDataSummary {
    pub fn builder() -> UserTrendsResponseDataSummaryBuilder {
        UserTrendsResponseDataSummaryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s006802";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UserTrendsResponseDataSummaryBuilder {
    total: Option<FiniteNumber>,
    unique: Option<FiniteNumber>,
    avg: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl UserTrendsResponseDataSummaryBuilder {
    pub fn total(mut self, value: FiniteNumber) -> Self {
        self.total = Some(value);
        self
    }
    pub fn unique(mut self, value: FiniteNumber) -> Self {
        self.unique = Some(value);
        self
    }
    pub fn avg(mut self, value: FiniteNumber) -> Self {
        self.avg = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserTrendsResponseDataSummary> {
        Ok(UserTrendsResponseDataSummary {
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            unique: self
                .unique
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            avg: self
                .avg
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<UserTrendsResponseDataSummary> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UserTrendsResponseDataSummary::parse(value, mode)
    }
}
impl fmt::Debug for UserTrendsResponseDataSummaryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserTrendsResponseDataSummaryBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserTrendsResponseDataSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserTrendsResponseDataSummary([REDACTED])")
    }
}

/// Capability-preserving alias of the canonical native model.
pub type GatewayChatCompletion = GatewayInferenceCreateChatCompletionResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayChatCompletionChunk = GatewayInferenceCreateChatCompletionStreamResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayChatCompletionRequest = GatewayInferenceInputCreateChatCompletionRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayEmbeddingRequest = GatewayInferenceInputCreateEmbeddingRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayEmbeddingResponse = GatewayInferenceCreateEmbeddingResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayIntegrationModelsRequest = GatewayIntegrationModelsBulkUpdateRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayIntegrationWorkspacesRequest = GatewayIntegrationWorkspacesBulkUpdateRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayLogExportsClientCancelResponse = GatewayExportTaskResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayLogExportsClientDownloadResponse = GatewayDownloadLogsResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayLogExportsClientGetResponse = GatewayExportItem;

/// Capability-preserving alias of the canonical native model.
pub type GatewayLogExportsClientListResponse = GatewayExportListResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayLogExportsClientStartResponse = GatewayExportTaskResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayLogExportsClientUpdateResponse = GatewayLogExportsClientCreateResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServerTestResponse = GatewayMcpServersClientTestResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServerUserAccessBulkUpdateResponse =
    GatewayMcpServersClientUpdateUserAccessResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServerUserAccessListResponse = GatewayMcpServersClientGetUserAccessResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServersClientCreateResponse = GatewayMcpServerCreateResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServersClientDeleteConnectionsResponse =
    GatewayMcpServerConnectionDeleteResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServersClientGetCapabilitiesResponse = GatewayMcpServerCapabilitiesListResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServersClientGetConnectionsResponse = GatewayMcpServerConnectionsListResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServersClientGetResponse = GatewayMcpServer;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServersClientListResponse = GatewayMcpServerListResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayMcpServersClientUpdateCapabilitiesResponse =
    GatewayMcpServerCapabilitiesBulkUpdateResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayRateLimitsClientCreateRequest = GatewayCreateRateLimitsPolicyRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayRateLimitsClientCreateResponse = GatewayCreatePolicyResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayRateLimitsPolicyListResponse = GatewayRateLimitsClientListResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayRateLimitsPolicyResponse = GatewayRateLimitsClientGetResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayRequestBulkUpdateMcpServerCapabilities =
    GatewayMcpServersClientUpdateCapabilitiesRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayRequestBulkUpdateMcpServerUserAccess =
    GatewayMcpServersClientUpdateUserAccessRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayRequestCreateMcpServer = GatewayMcpServersClientCreateRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayRequestUpdateMcpServer = GatewayMcpServersClientUpdateRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewaySecretReferencesClientCreateRequest = GatewayCreateSecretReferenceRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewaySecretReferencesClientGetResponse = GatewaySecretReferenceDetailResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayUpdateExportResponse = GatewayLogExportsClientCreateResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayUpdateRateLimitsPolicyRequest = GatewayRateLimitsClientUpdateRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayUpdateSecretReferenceRequest = GatewaySecretReferencesClientUpdateRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayUsageLimitsClientCreateRequest = GatewayCreateUsageLimitsPolicyRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayUsageLimitsClientCreateResponse = GatewayCreatePolicyResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayUsageLimitsClientUpdateRequest = GatewayUpdateUsageLimitsPolicyRequest;

/// Capability-preserving alias of the canonical native model.
pub type GatewayUsageLimitsPolicyEntityListResponse = GatewayUsageLimitsClientListEntitiesResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayUsageLimitsPolicyListResponse = GatewayUsageLimitsClientListResponse;

/// Capability-preserving alias of the canonical native model.
pub type GatewayUsageLimitsPolicyResponse = GatewayUsageLimitsClientGetResponse;

/// Capability-preserving alias of the canonical native model.
pub type McpIntegrationCapabilitiesUpdateRequest = McpIntegrationCapabilitiesBulkUpdateRequest;

/// Capability-preserving alias of the canonical native model.
pub type McpIntegrationWorkspacesRequest = McpIntegrationWorkspacesBulkUpdateRequest;
