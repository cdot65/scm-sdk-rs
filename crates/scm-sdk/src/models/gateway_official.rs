//! Generated from the pinned official Prisma AIRS AI Gateway specification (openapi 22c32c3).
//! Regenerate with tools/generate_models.py; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::support::*;
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for vendor schema `s_gw22c32_e76f6760f0d1ef2be58d9055`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicConfiguration {
    #[serde(rename = "provider_auth_type", default)]
    pub provider_auth_type: Patch<AnthropicConfigurationProviderAuthType>,
    #[serde(rename = "anthropic_inspect_stream_for_overloaded_error", default)]
    pub anthropic_inspect_stream_for_overloaded_error: Patch<bool>,
    #[serde(rename = "oauth_token_endpoint", default)]
    pub oauth_token_endpoint: Patch<String>,
    #[serde(rename = "oauth_client_id", default)]
    pub oauth_client_id: Patch<String>,
    #[serde(rename = "oauth_client_secret", default)]
    pub oauth_client_secret: Patch<String>,
    #[serde(rename = "oauth_scope", default)]
    pub oauth_scope: Patch<String>,
    #[serde(rename = "wif_identity_source", default)]
    pub wif_identity_source: Patch<AnthropicConfigurationWifIdentitySource>,
    #[serde(rename = "oauth_audience", default)]
    pub oauth_audience: Patch<String>,
    #[serde(rename = "anthropic_federation_rule_id", default)]
    pub anthropic_federation_rule_id: Patch<String>,
    #[serde(rename = "anthropic_organization_id", default)]
    pub anthropic_organization_id: Patch<String>,
    #[serde(rename = "anthropic_service_account_id", default)]
    pub anthropic_service_account_id: Patch<String>,
    #[serde(rename = "anthropic_workspace_id", default)]
    pub anthropic_workspace_id: Patch<String>,
    #[serde(rename = "is_key_required", default)]
    pub is_key_required: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "provider_auth_type",
            "anthropic_inspect_stream_for_overloaded_error",
            "oauth_token_endpoint",
            "oauth_client_id",
            "oauth_client_secret",
            "oauth_scope",
            "wif_identity_source",
            "oauth_audience",
            "anthropic_federation_rule_id",
            "anthropic_organization_id",
            "anthropic_service_account_id",
            "anthropic_workspace_id",
            "is_key_required",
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
        if !self.provider_auth_type.is_unset() {
            map.serialize_entry("provider_auth_type", &self.provider_auth_type)?;
        }
        if !self
            .anthropic_inspect_stream_for_overloaded_error
            .is_unset()
        {
            map.serialize_entry(
                "anthropic_inspect_stream_for_overloaded_error",
                &self.anthropic_inspect_stream_for_overloaded_error,
            )?;
        }
        if !self.oauth_token_endpoint.is_unset() {
            map.serialize_entry("oauth_token_endpoint", &self.oauth_token_endpoint)?;
        }
        if !self.oauth_client_id.is_unset() {
            map.serialize_entry("oauth_client_id", &self.oauth_client_id)?;
        }
        if !self.oauth_client_secret.is_unset() {
            map.serialize_entry("oauth_client_secret", &self.oauth_client_secret)?;
        }
        if !self.oauth_scope.is_unset() {
            map.serialize_entry("oauth_scope", &self.oauth_scope)?;
        }
        if !self.wif_identity_source.is_unset() {
            map.serialize_entry("wif_identity_source", &self.wif_identity_source)?;
        }
        if !self.oauth_audience.is_unset() {
            map.serialize_entry("oauth_audience", &self.oauth_audience)?;
        }
        if !self.anthropic_federation_rule_id.is_unset() {
            map.serialize_entry(
                "anthropic_federation_rule_id",
                &self.anthropic_federation_rule_id,
            )?;
        }
        if !self.anthropic_organization_id.is_unset() {
            map.serialize_entry("anthropic_organization_id", &self.anthropic_organization_id)?;
        }
        if !self.anthropic_service_account_id.is_unset() {
            map.serialize_entry(
                "anthropic_service_account_id",
                &self.anthropic_service_account_id,
            )?;
        }
        if !self.anthropic_workspace_id.is_unset() {
            map.serialize_entry("anthropic_workspace_id", &self.anthropic_workspace_id)?;
        }
        if !self.is_key_required.is_unset() {
            map.serialize_entry("is_key_required", &self.is_key_required)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicConfiguration {
    pub fn builder() -> AnthropicConfigurationBuilder {
        AnthropicConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_e76f6760f0d1ef2be58d9055";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicConfigurationBuilder {
    provider_auth_type: Patch<AnthropicConfigurationProviderAuthType>,
    anthropic_inspect_stream_for_overloaded_error: Patch<bool>,
    oauth_token_endpoint: Patch<String>,
    oauth_client_id: Patch<String>,
    oauth_client_secret: Patch<String>,
    oauth_scope: Patch<String>,
    wif_identity_source: Patch<AnthropicConfigurationWifIdentitySource>,
    oauth_audience: Patch<String>,
    anthropic_federation_rule_id: Patch<String>,
    anthropic_organization_id: Patch<String>,
    anthropic_service_account_id: Patch<String>,
    anthropic_workspace_id: Patch<String>,
    is_key_required: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicConfigurationBuilder {
    pub fn provider_auth_type(
        mut self,
        value: Patch<AnthropicConfigurationProviderAuthType>,
    ) -> Self {
        self.provider_auth_type = value;
        self
    }
    pub fn anthropic_inspect_stream_for_overloaded_error(mut self, value: Patch<bool>) -> Self {
        self.anthropic_inspect_stream_for_overloaded_error = value;
        self
    }
    pub fn oauth_token_endpoint(mut self, value: Patch<String>) -> Self {
        self.oauth_token_endpoint = value;
        self
    }
    pub fn oauth_client_id(mut self, value: Patch<String>) -> Self {
        self.oauth_client_id = value;
        self
    }
    pub fn oauth_client_secret(mut self, value: Patch<String>) -> Self {
        self.oauth_client_secret = value;
        self
    }
    pub fn oauth_scope(mut self, value: Patch<String>) -> Self {
        self.oauth_scope = value;
        self
    }
    pub fn wif_identity_source(
        mut self,
        value: Patch<AnthropicConfigurationWifIdentitySource>,
    ) -> Self {
        self.wif_identity_source = value;
        self
    }
    pub fn oauth_audience(mut self, value: Patch<String>) -> Self {
        self.oauth_audience = value;
        self
    }
    pub fn anthropic_federation_rule_id(mut self, value: Patch<String>) -> Self {
        self.anthropic_federation_rule_id = value;
        self
    }
    pub fn anthropic_organization_id(mut self, value: Patch<String>) -> Self {
        self.anthropic_organization_id = value;
        self
    }
    pub fn anthropic_service_account_id(mut self, value: Patch<String>) -> Self {
        self.anthropic_service_account_id = value;
        self
    }
    pub fn anthropic_workspace_id(mut self, value: Patch<String>) -> Self {
        self.anthropic_workspace_id = value;
        self
    }
    pub fn is_key_required(mut self, value: Patch<bool>) -> Self {
        self.is_key_required = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicConfiguration> {
        Ok(AnthropicConfiguration {
            provider_auth_type: self.provider_auth_type,
            anthropic_inspect_stream_for_overloaded_error: self
                .anthropic_inspect_stream_for_overloaded_error,
            oauth_token_endpoint: self.oauth_token_endpoint,
            oauth_client_id: self.oauth_client_id,
            oauth_client_secret: self.oauth_client_secret,
            oauth_scope: self.oauth_scope,
            wif_identity_source: self.wif_identity_source,
            oauth_audience: self.oauth_audience,
            anthropic_federation_rule_id: self.anthropic_federation_rule_id,
            anthropic_organization_id: self.anthropic_organization_id,
            anthropic_service_account_id: self.anthropic_service_account_id,
            anthropic_workspace_id: self.anthropic_workspace_id,
            is_key_required: self.is_key_required,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicConfiguration([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_d280b84c6bdf7143ce92afc8`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicConfigurationProviderAuthType {
    ApiKey,
    Wif,
    Unknown(String),
}
impl AnthropicConfigurationProviderAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ApiKey => "apiKey",
            Self::Wif => "wif",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicConfigurationProviderAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicConfigurationProviderAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "apiKey" => Self::ApiKey,
            "wif" => Self::Wif,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicConfigurationProviderAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicConfigurationProviderAuthType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_b6b3f6edf1a0ff1412f68382`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicConfigurationWifIdentitySource {
    ConfiguredIdp,
    Unknown(String),
}
impl AnthropicConfigurationWifIdentitySource {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ConfiguredIdp => "configuredIdp",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicConfigurationWifIdentitySource {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicConfigurationWifIdentitySource {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "configuredIdp" => Self::ConfiguredIdp,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicConfigurationWifIdentitySource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicConfigurationWifIdentitySource([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_6a0bc49c130d663f67f59ea1`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AnthropicContentBlock {
    Variant1(AnthropicTextContent),
    Variant2(AnthropicImageContent),
    Variant3(AnthropicDocumentContent),
    Variant4(AnthropicToolUseContent),
    Variant5(AnthropicToolResultContent),
    Variant6(AnthropicThinkingContent),
    Variant7(AnthropicRedactedThinkingContent),
    Unknown(JsonValue),
}
impl fmt::Debug for AnthropicContentBlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicContentBlock([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_31e09fbece0451a8d62c09cb`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicDocumentContent {
    #[serde(rename = "type")]
    pub r#type: AnthropicDocumentContentType,
    #[serde(rename = "source")]
    pub source: AnthropicDocumentSource,
    #[serde(rename = "title", default)]
    pub title: Patch<String>,
    #[serde(rename = "context", default)]
    pub context: Patch<String>,
    #[serde(rename = "citations", default)]
    pub citations: Patch<AnthropicDocumentContentCitations>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicDocumentContent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "source", "title", "context", "citations"];
        if self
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
        map.serialize_entry("source", &self.source)?;
        if !self.title.is_unset() {
            map.serialize_entry("title", &self.title)?;
        }
        if !self.context.is_unset() {
            map.serialize_entry("context", &self.context)?;
        }
        if !self.citations.is_unset() {
            map.serialize_entry("citations", &self.citations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicDocumentContent {
    pub fn builder() -> AnthropicDocumentContentBuilder {
        AnthropicDocumentContentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_31e09fbece0451a8d62c09cb";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicDocumentContentBuilder {
    r#type: Option<AnthropicDocumentContentType>,
    source: Option<AnthropicDocumentSource>,
    title: Patch<String>,
    context: Patch<String>,
    citations: Patch<AnthropicDocumentContentCitations>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicDocumentContentBuilder {
    pub fn r#type(mut self, value: AnthropicDocumentContentType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn source(mut self, value: AnthropicDocumentSource) -> Self {
        self.source = Some(value);
        self
    }
    pub fn title(mut self, value: Patch<String>) -> Self {
        self.title = value;
        self
    }
    pub fn context(mut self, value: Patch<String>) -> Self {
        self.context = value;
        self
    }
    pub fn citations(mut self, value: Patch<AnthropicDocumentContentCitations>) -> Self {
        self.citations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicDocumentContent> {
        Ok(AnthropicDocumentContent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source: self
                .source
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            title: self.title,
            context: self.context,
            citations: self.citations,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicDocumentContent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicDocumentContent::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicDocumentContentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicDocumentContentBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicDocumentContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicDocumentContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_5e2282b93ee7efcf50a21754`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicDocumentContentCitations {
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicDocumentContentCitations {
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
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicDocumentContentCitations {
    pub fn builder() -> AnthropicDocumentContentCitationsBuilder {
        AnthropicDocumentContentCitationsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_5e2282b93ee7efcf50a21754";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicDocumentContentCitationsBuilder {
    enabled: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicDocumentContentCitationsBuilder {
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicDocumentContentCitations> {
        Ok(AnthropicDocumentContentCitations {
            enabled: self.enabled,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicDocumentContentCitations> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicDocumentContentCitations::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicDocumentContentCitationsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicDocumentContentCitationsBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicDocumentContentCitations {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicDocumentContentCitations([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_1d238eeb8fba03fa89acf43f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicDocumentContentType {
    Document,
    Unknown(String),
}
impl AnthropicDocumentContentType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Document => "document",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicDocumentContentType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicDocumentContentType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "document" => Self::Document,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicDocumentContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicDocumentContentType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_1295b1699f5196a1f87e76c3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicDocumentSource {
    #[serde(rename = "type")]
    pub r#type: AnthropicDocumentSourceType,
    #[serde(rename = "media_type", default)]
    pub media_type: Patch<AnthropicDocumentSourceMediaType>,
    #[serde(rename = "data", default)]
    pub data: Patch<String>,
    #[serde(rename = "url", default)]
    pub url: Patch<String>,
    #[serde(rename = "text", default)]
    pub text: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicDocumentSource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "media_type", "data", "url", "text"];
        if self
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
        if !self.media_type.is_unset() {
            map.serialize_entry("media_type", &self.media_type)?;
        }
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        if !self.text.is_unset() {
            map.serialize_entry("text", &self.text)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicDocumentSource {
    pub fn builder() -> AnthropicDocumentSourceBuilder {
        AnthropicDocumentSourceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_1295b1699f5196a1f87e76c3";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicDocumentSourceBuilder {
    r#type: Option<AnthropicDocumentSourceType>,
    media_type: Patch<AnthropicDocumentSourceMediaType>,
    data: Patch<String>,
    url: Patch<String>,
    text: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicDocumentSourceBuilder {
    pub fn r#type(mut self, value: AnthropicDocumentSourceType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn media_type(mut self, value: Patch<AnthropicDocumentSourceMediaType>) -> Self {
        self.media_type = value;
        self
    }
    pub fn data(mut self, value: Patch<String>) -> Self {
        self.data = value;
        self
    }
    pub fn url(mut self, value: Patch<String>) -> Self {
        self.url = value;
        self
    }
    pub fn text(mut self, value: Patch<String>) -> Self {
        self.text = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicDocumentSource> {
        Ok(AnthropicDocumentSource {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            media_type: self.media_type,
            data: self.data,
            url: self.url,
            text: self.text,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicDocumentSource> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicDocumentSource::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicDocumentSourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicDocumentSourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicDocumentSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicDocumentSource([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_2ea783c2cd1ba229374ce4a4`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicDocumentSourceMediaType {
    ApplicationPdf,
    TextPlain,
    Unknown(String),
}
impl AnthropicDocumentSourceMediaType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ApplicationPdf => "application/pdf",
            Self::TextPlain => "text/plain",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicDocumentSourceMediaType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicDocumentSourceMediaType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "application/pdf" => Self::ApplicationPdf,
            "text/plain" => Self::TextPlain,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicDocumentSourceMediaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicDocumentSourceMediaType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_efd967ea86d0977b2fae77a0`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicDocumentSourceType {
    Base64,
    Url,
    Text,
    Content,
    Unknown(String),
}
impl AnthropicDocumentSourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Base64 => "base64",
            Self::Url => "url",
            Self::Text => "text",
            Self::Content => "content",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicDocumentSourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicDocumentSourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "base64" => Self::Base64,
            "url" => Self::Url,
            "text" => Self::Text,
            "content" => Self::Content,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicDocumentSourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicDocumentSourceType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_11ad6914da6eacee89b4fc40`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicImageContent {
    #[serde(rename = "type")]
    pub r#type: AnthropicImageContentType,
    #[serde(rename = "source")]
    pub source: AnthropicImageSource,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicImageContent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "source"];
        if self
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
        map.serialize_entry("source", &self.source)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicImageContent {
    pub fn builder() -> AnthropicImageContentBuilder {
        AnthropicImageContentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_11ad6914da6eacee89b4fc40";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicImageContentBuilder {
    r#type: Option<AnthropicImageContentType>,
    source: Option<AnthropicImageSource>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicImageContentBuilder {
    pub fn r#type(mut self, value: AnthropicImageContentType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn source(mut self, value: AnthropicImageSource) -> Self {
        self.source = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicImageContent> {
        Ok(AnthropicImageContent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source: self
                .source
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicImageContent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicImageContent::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicImageContentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicImageContentBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicImageContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicImageContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_444343b9adebc9d331616ac0`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicImageContentType {
    Image,
    Unknown(String),
}
impl AnthropicImageContentType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Image => "image",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicImageContentType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicImageContentType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "image" => Self::Image,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicImageContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicImageContentType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_aef8c35c69c3766f1c6b0218`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicImageSource {
    #[serde(rename = "type")]
    pub r#type: AnthropicImageSourceType,
    #[serde(rename = "media_type", default)]
    pub media_type: Patch<AnthropicImageSourceMediaType>,
    #[serde(rename = "data", default)]
    pub data: Patch<String>,
    #[serde(rename = "url", default)]
    pub url: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicImageSource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "media_type", "data", "url"];
        if self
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
        if !self.media_type.is_unset() {
            map.serialize_entry("media_type", &self.media_type)?;
        }
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        if !self.url.is_unset() {
            map.serialize_entry("url", &self.url)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicImageSource {
    pub fn builder() -> AnthropicImageSourceBuilder {
        AnthropicImageSourceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_aef8c35c69c3766f1c6b0218";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicImageSourceBuilder {
    r#type: Option<AnthropicImageSourceType>,
    media_type: Patch<AnthropicImageSourceMediaType>,
    data: Patch<String>,
    url: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicImageSourceBuilder {
    pub fn r#type(mut self, value: AnthropicImageSourceType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn media_type(mut self, value: Patch<AnthropicImageSourceMediaType>) -> Self {
        self.media_type = value;
        self
    }
    pub fn data(mut self, value: Patch<String>) -> Self {
        self.data = value;
        self
    }
    pub fn url(mut self, value: Patch<String>) -> Self {
        self.url = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicImageSource> {
        Ok(AnthropicImageSource {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            media_type: self.media_type,
            data: self.data,
            url: self.url,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicImageSource> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicImageSource::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicImageSourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicImageSourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicImageSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicImageSource([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_056a5cb7be9430f38bf11367`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicImageSourceMediaType {
    ImageJpeg,
    ImagePng,
    ImageGif,
    ImageWebp,
    Unknown(String),
}
impl AnthropicImageSourceMediaType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ImageJpeg => "image/jpeg",
            Self::ImagePng => "image/png",
            Self::ImageGif => "image/gif",
            Self::ImageWebp => "image/webp",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicImageSourceMediaType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicImageSourceMediaType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "image/jpeg" => Self::ImageJpeg,
            "image/png" => Self::ImagePng,
            "image/gif" => Self::ImageGif,
            "image/webp" => Self::ImageWebp,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicImageSourceMediaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicImageSourceMediaType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_373a14529d8e85586226080b`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicImageSourceType {
    Base64,
    Url,
    Unknown(String),
}
impl AnthropicImageSourceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Base64 => "base64",
            Self::Url => "url",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicImageSourceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicImageSourceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "base64" => Self::Base64,
            "url" => Self::Url,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicImageSourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicImageSourceType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_dab2109b47fca903e9ae3a7d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicMessage {
    #[serde(rename = "role")]
    pub role: AnthropicMessageRole,
    #[serde(rename = "content")]
    pub content: AnthropicMessageContent,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicMessage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["role", "content"];
        if self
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicMessage {
    pub fn builder() -> AnthropicMessageBuilder {
        AnthropicMessageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_dab2109b47fca903e9ae3a7d";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicMessageBuilder {
    role: Option<AnthropicMessageRole>,
    content: Option<AnthropicMessageContent>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicMessageBuilder {
    pub fn role(mut self, value: AnthropicMessageRole) -> Self {
        self.role = Some(value);
        self
    }
    pub fn content(mut self, value: AnthropicMessageContent) -> Self {
        self.content = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicMessage> {
        Ok(AnthropicMessage {
            role: self
                .role
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AnthropicMessage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicMessage::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicMessageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicMessageBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicMessage([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_56faaca10b0d878ad6818a59`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AnthropicMessageContent {
    Variant1(String),
    Variant2(Vec<AnthropicContentBlock>),
    Unknown(JsonValue),
}
impl fmt::Debug for AnthropicMessageContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicMessageContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_c6ba0d23cd65e7e60351c711`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicMessageRole {
    User,
    Assistant,
    Unknown(String),
}
impl AnthropicMessageRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicMessageRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicMessageRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "user" => Self::User,
            "assistant" => Self::Assistant,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicMessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicMessageRole([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_3bc293a3574afd537f890f87`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicRedactedThinkingContent {
    #[serde(rename = "type")]
    pub r#type: AnthropicRedactedThinkingContentType,
    #[serde(rename = "data")]
    pub data: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicRedactedThinkingContent {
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
impl AnthropicRedactedThinkingContent {
    pub fn builder() -> AnthropicRedactedThinkingContentBuilder {
        AnthropicRedactedThinkingContentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_3bc293a3574afd537f890f87";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicRedactedThinkingContentBuilder {
    r#type: Option<AnthropicRedactedThinkingContentType>,
    data: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicRedactedThinkingContentBuilder {
    pub fn r#type(mut self, value: AnthropicRedactedThinkingContentType) -> Self {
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
    pub fn build(self) -> crate::Result<AnthropicRedactedThinkingContent> {
        Ok(AnthropicRedactedThinkingContent {
            r#type: self
                .r#type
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
    ) -> crate::Result<AnthropicRedactedThinkingContent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicRedactedThinkingContent::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicRedactedThinkingContentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicRedactedThinkingContentBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicRedactedThinkingContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicRedactedThinkingContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_77e700255a98da5713f87b6e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicRedactedThinkingContentType {
    RedactedThinking,
    Unknown(String),
}
impl AnthropicRedactedThinkingContentType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::RedactedThinking => "redacted_thinking",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicRedactedThinkingContentType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicRedactedThinkingContentType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "redacted_thinking" => Self::RedactedThinking,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicRedactedThinkingContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicRedactedThinkingContentType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_6199e7163302079a07d79c47`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AnthropicSystemContent {
    Variant1(String),
    Variant2(Vec<AnthropicSystemContentVariant2Item>),
    Unknown(JsonValue),
}
impl fmt::Debug for AnthropicSystemContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicSystemContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_be7b857ddaf3800b6094bca2`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicSystemContentVariant2Item {
    #[serde(rename = "type")]
    pub r#type: AnthropicSystemContentVariant2ItemType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(rename = "cache_control", default)]
    pub cache_control: Patch<AnthropicSystemContentVariant2ItemCacheControl>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicSystemContentVariant2Item {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "text", "cache_control"];
        if self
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
        if !self.cache_control.is_unset() {
            map.serialize_entry("cache_control", &self.cache_control)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicSystemContentVariant2Item {
    pub fn builder() -> AnthropicSystemContentVariant2ItemBuilder {
        AnthropicSystemContentVariant2ItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_be7b857ddaf3800b6094bca2";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicSystemContentVariant2ItemBuilder {
    r#type: Option<AnthropicSystemContentVariant2ItemType>,
    text: Option<String>,
    cache_control: Patch<AnthropicSystemContentVariant2ItemCacheControl>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicSystemContentVariant2ItemBuilder {
    pub fn r#type(mut self, value: AnthropicSystemContentVariant2ItemType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn text(mut self, value: String) -> Self {
        self.text = Some(value);
        self
    }
    pub fn cache_control(
        mut self,
        value: Patch<AnthropicSystemContentVariant2ItemCacheControl>,
    ) -> Self {
        self.cache_control = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicSystemContentVariant2Item> {
        Ok(AnthropicSystemContentVariant2Item {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            text: self
                .text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cache_control: self.cache_control,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicSystemContentVariant2Item> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicSystemContentVariant2Item::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicSystemContentVariant2ItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicSystemContentVariant2ItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicSystemContentVariant2Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicSystemContentVariant2Item([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_30b7e23a851336d4972d1a1f`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicSystemContentVariant2ItemCacheControl {
    #[serde(rename = "type", default)]
    pub r#type: Patch<AnthropicSystemContentVariant2ItemCacheControlType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicSystemContentVariant2ItemCacheControl {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicSystemContentVariant2ItemCacheControl {
    pub fn builder() -> AnthropicSystemContentVariant2ItemCacheControlBuilder {
        AnthropicSystemContentVariant2ItemCacheControlBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_30b7e23a851336d4972d1a1f";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicSystemContentVariant2ItemCacheControlBuilder {
    r#type: Patch<AnthropicSystemContentVariant2ItemCacheControlType>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicSystemContentVariant2ItemCacheControlBuilder {
    pub fn r#type(
        mut self,
        value: Patch<AnthropicSystemContentVariant2ItemCacheControlType>,
    ) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicSystemContentVariant2ItemCacheControl> {
        Ok(AnthropicSystemContentVariant2ItemCacheControl {
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicSystemContentVariant2ItemCacheControl> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicSystemContentVariant2ItemCacheControl::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicSystemContentVariant2ItemCacheControlBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicSystemContentVariant2ItemCacheControlBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicSystemContentVariant2ItemCacheControl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicSystemContentVariant2ItemCacheControl([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_9bb95ce4b6537945b0786df9`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicSystemContentVariant2ItemCacheControlType {
    Ephemeral,
    Unknown(String),
}
impl AnthropicSystemContentVariant2ItemCacheControlType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ephemeral => "ephemeral",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicSystemContentVariant2ItemCacheControlType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicSystemContentVariant2ItemCacheControlType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ephemeral" => Self::Ephemeral,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicSystemContentVariant2ItemCacheControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicSystemContentVariant2ItemCacheControlType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_82a72db87daf98cfdc035ec4`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicSystemContentVariant2ItemType {
    Text,
    Unknown(String),
}
impl AnthropicSystemContentVariant2ItemType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicSystemContentVariant2ItemType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicSystemContentVariant2ItemType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "text" => Self::Text,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicSystemContentVariant2ItemType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicSystemContentVariant2ItemType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_62a32c9235974aff5c52b5f6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicTextContent {
    #[serde(rename = "type")]
    pub r#type: AnthropicTextContentType,
    #[serde(rename = "text")]
    pub text: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicTextContent {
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
impl AnthropicTextContent {
    pub fn builder() -> AnthropicTextContentBuilder {
        AnthropicTextContentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_62a32c9235974aff5c52b5f6";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicTextContentBuilder {
    r#type: Option<AnthropicTextContentType>,
    text: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicTextContentBuilder {
    pub fn r#type(mut self, value: AnthropicTextContentType) -> Self {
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
    pub fn build(self) -> crate::Result<AnthropicTextContent> {
        Ok(AnthropicTextContent {
            r#type: self
                .r#type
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
    ) -> crate::Result<AnthropicTextContent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicTextContent::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicTextContentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicTextContentBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicTextContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicTextContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_0537bbc772ea3282adf3a708`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicTextContentType {
    Text,
    Unknown(String),
}
impl AnthropicTextContentType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicTextContentType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicTextContentType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "text" => Self::Text,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicTextContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicTextContentType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_074947a4d653bce6bfe2c22a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicThinkingConfig {
    #[serde(rename = "type")]
    pub r#type: AnthropicThinkingConfigType,
    #[serde(rename = "budget_tokens", default)]
    pub budget_tokens: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicThinkingConfig {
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
impl AnthropicThinkingConfig {
    pub fn builder() -> AnthropicThinkingConfigBuilder {
        AnthropicThinkingConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_074947a4d653bce6bfe2c22a";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicThinkingConfigBuilder {
    r#type: Option<AnthropicThinkingConfigType>,
    budget_tokens: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicThinkingConfigBuilder {
    pub fn r#type(mut self, value: AnthropicThinkingConfigType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn budget_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.budget_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicThinkingConfig> {
        Ok(AnthropicThinkingConfig {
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
    ) -> crate::Result<AnthropicThinkingConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicThinkingConfig::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicThinkingConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicThinkingConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicThinkingConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicThinkingConfig([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_cc17da335b67825c9a4eca19`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicThinkingConfigType {
    Enabled,
    Disabled,
    Adaptive,
    Unknown(String),
}
impl AnthropicThinkingConfigType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::Adaptive => "adaptive",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicThinkingConfigType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicThinkingConfigType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "enabled" => Self::Enabled,
            "disabled" => Self::Disabled,
            "adaptive" => Self::Adaptive,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicThinkingConfigType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicThinkingConfigType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_afc70e91efd1f08583d3bf02`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicThinkingContent {
    #[serde(rename = "type")]
    pub r#type: AnthropicThinkingContentType,
    #[serde(rename = "thinking")]
    pub thinking: String,
    #[serde(rename = "signature")]
    pub signature: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicThinkingContent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "thinking", "signature"];
        if self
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
        map.serialize_entry("signature", &self.signature)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicThinkingContent {
    pub fn builder() -> AnthropicThinkingContentBuilder {
        AnthropicThinkingContentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_afc70e91efd1f08583d3bf02";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicThinkingContentBuilder {
    r#type: Option<AnthropicThinkingContentType>,
    thinking: Option<String>,
    signature: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicThinkingContentBuilder {
    pub fn r#type(mut self, value: AnthropicThinkingContentType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn thinking(mut self, value: String) -> Self {
        self.thinking = Some(value);
        self
    }
    pub fn signature(mut self, value: String) -> Self {
        self.signature = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicThinkingContent> {
        Ok(AnthropicThinkingContent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            thinking: self
                .thinking
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            signature: self
                .signature
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicThinkingContent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicThinkingContent::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicThinkingContentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicThinkingContentBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicThinkingContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicThinkingContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_9eac134812df4fb4b2912203`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicThinkingContentType {
    Thinking,
    Unknown(String),
}
impl AnthropicThinkingContentType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Thinking => "thinking",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicThinkingContentType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicThinkingContentType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "thinking" => Self::Thinking,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicThinkingContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicThinkingContentType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_f7a9041e674769aa42dd7521`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicTool {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "input_schema")]
    pub input_schema: TypedMap<JsonValue>,
    #[serde(rename = "cache_control", default)]
    pub cache_control: Patch<AnthropicToolCacheControl>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicTool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "description", "input_schema", "cache_control"];
        if self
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
        map.serialize_entry("input_schema", &self.input_schema)?;
        if !self.cache_control.is_unset() {
            map.serialize_entry("cache_control", &self.cache_control)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicTool {
    pub fn builder() -> AnthropicToolBuilder {
        AnthropicToolBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_f7a9041e674769aa42dd7521";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicToolBuilder {
    name: Option<String>,
    description: Patch<String>,
    input_schema: Option<TypedMap<JsonValue>>,
    cache_control: Patch<AnthropicToolCacheControl>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicToolBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn input_schema(mut self, value: TypedMap<JsonValue>) -> Self {
        self.input_schema = Some(value);
        self
    }
    pub fn cache_control(mut self, value: Patch<AnthropicToolCacheControl>) -> Self {
        self.cache_control = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicTool> {
        Ok(AnthropicTool {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            input_schema: self
                .input_schema
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            cache_control: self.cache_control,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AnthropicTool> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicTool::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicToolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicTool([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_b565237dffd80c4d8a5ccec6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicToolCacheControl {
    #[serde(rename = "type", default)]
    pub r#type: Patch<AnthropicToolCacheControlType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicToolCacheControl {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicToolCacheControl {
    pub fn builder() -> AnthropicToolCacheControlBuilder {
        AnthropicToolCacheControlBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_b565237dffd80c4d8a5ccec6";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicToolCacheControlBuilder {
    r#type: Patch<AnthropicToolCacheControlType>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicToolCacheControlBuilder {
    pub fn r#type(mut self, value: Patch<AnthropicToolCacheControlType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicToolCacheControl> {
        Ok(AnthropicToolCacheControl {
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicToolCacheControl> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicToolCacheControl::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicToolCacheControlBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolCacheControlBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicToolCacheControl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolCacheControl([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_341d9551dccb8e4dd864e489`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicToolCacheControlType {
    Ephemeral,
    Unknown(String),
}
impl AnthropicToolCacheControlType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ephemeral => "ephemeral",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicToolCacheControlType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicToolCacheControlType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ephemeral" => Self::Ephemeral,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicToolCacheControlType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolCacheControlType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_e884fd47fae33f476a7e3c6a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicToolResultContent {
    #[serde(rename = "type")]
    pub r#type: AnthropicToolResultContentType,
    #[serde(rename = "tool_use_id")]
    pub tool_use_id: String,
    #[serde(rename = "content", default)]
    pub content: Patch<AnthropicToolResultContentContent>,
    #[serde(rename = "is_error", default)]
    pub is_error: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicToolResultContent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "tool_use_id", "content", "is_error"];
        if self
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
        map.serialize_entry("tool_use_id", &self.tool_use_id)?;
        if !self.content.is_unset() {
            map.serialize_entry("content", &self.content)?;
        }
        if !self.is_error.is_unset() {
            map.serialize_entry("is_error", &self.is_error)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicToolResultContent {
    pub fn builder() -> AnthropicToolResultContentBuilder {
        AnthropicToolResultContentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_e884fd47fae33f476a7e3c6a";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicToolResultContentBuilder {
    r#type: Option<AnthropicToolResultContentType>,
    tool_use_id: Option<String>,
    content: Patch<AnthropicToolResultContentContent>,
    is_error: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicToolResultContentBuilder {
    pub fn r#type(mut self, value: AnthropicToolResultContentType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn tool_use_id(mut self, value: String) -> Self {
        self.tool_use_id = Some(value);
        self
    }
    pub fn content(mut self, value: Patch<AnthropicToolResultContentContent>) -> Self {
        self.content = value;
        self
    }
    pub fn is_error(mut self, value: Patch<bool>) -> Self {
        self.is_error = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicToolResultContent> {
        Ok(AnthropicToolResultContent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tool_use_id: self
                .tool_use_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            content: self.content,
            is_error: self.is_error,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicToolResultContent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicToolResultContent::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicToolResultContentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolResultContentBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicToolResultContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolResultContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_b68fc05f63b7a251db619f44`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AnthropicToolResultContentContent {
    Variant1(String),
    Variant2(Vec<AnthropicToolResultContentContentVariant2Item>),
    Unknown(JsonValue),
}
impl fmt::Debug for AnthropicToolResultContentContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolResultContentContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_a52d9f3c9e996541e004a3b0`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AnthropicToolResultContentContentVariant2Item {
    Variant1(AnthropicTextContent),
    Variant2(AnthropicImageContent),
    Unknown(JsonValue),
}
impl fmt::Debug for AnthropicToolResultContentContentVariant2Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolResultContentContentVariant2Item([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_a81d2fca962d99d66c68f347`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicToolResultContentType {
    ToolResult,
    Unknown(String),
}
impl AnthropicToolResultContentType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ToolResult => "tool_result",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicToolResultContentType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicToolResultContentType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "tool_result" => Self::ToolResult,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicToolResultContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolResultContentType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_0c10b59d5e39d629e8e8e63c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicToolUseContent {
    #[serde(rename = "type")]
    pub r#type: AnthropicToolUseContentType,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "input")]
    pub input: TypedMap<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicToolUseContent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "id", "name", "input"];
        if self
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("input", &self.input)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicToolUseContent {
    pub fn builder() -> AnthropicToolUseContentBuilder {
        AnthropicToolUseContentBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_0c10b59d5e39d629e8e8e63c";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicToolUseContentBuilder {
    r#type: Option<AnthropicToolUseContentType>,
    id: Option<String>,
    name: Option<String>,
    input: Option<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicToolUseContentBuilder {
    pub fn r#type(mut self, value: AnthropicToolUseContentType) -> Self {
        self.r#type = Some(value);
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
    pub fn input(mut self, value: TypedMap<JsonValue>) -> Self {
        self.input = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicToolUseContent> {
        Ok(AnthropicToolUseContent {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            input: self
                .input
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AnthropicToolUseContent> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicToolUseContent::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicToolUseContentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolUseContentBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicToolUseContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolUseContent([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_efcd958c6ffce0fd813e25ae`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnthropicToolUseContentType {
    ToolUse,
    Unknown(String),
}
impl AnthropicToolUseContentType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ToolUse => "tool_use",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AnthropicToolUseContentType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AnthropicToolUseContentType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "tool_use" => Self::ToolUse,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AnthropicToolUseContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicToolUseContentType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_c0ec304bfc625cd458f07bcd`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AnthropicUsage {
    #[serde(rename = "input_tokens", default)]
    pub input_tokens: Patch<FiniteNumber>,
    #[serde(rename = "output_tokens", default)]
    pub output_tokens: Patch<FiniteNumber>,
    #[serde(rename = "cache_creation_input_tokens", default)]
    pub cache_creation_input_tokens: Patch<FiniteNumber>,
    #[serde(rename = "cache_read_input_tokens", default)]
    pub cache_read_input_tokens: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AnthropicUsage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "input_tokens",
            "output_tokens",
            "cache_creation_input_tokens",
            "cache_read_input_tokens",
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
        if !self.input_tokens.is_unset() {
            map.serialize_entry("input_tokens", &self.input_tokens)?;
        }
        if !self.output_tokens.is_unset() {
            map.serialize_entry("output_tokens", &self.output_tokens)?;
        }
        if !self.cache_creation_input_tokens.is_unset() {
            map.serialize_entry(
                "cache_creation_input_tokens",
                &self.cache_creation_input_tokens,
            )?;
        }
        if !self.cache_read_input_tokens.is_unset() {
            map.serialize_entry("cache_read_input_tokens", &self.cache_read_input_tokens)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AnthropicUsage {
    pub fn builder() -> AnthropicUsageBuilder {
        AnthropicUsageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_c0ec304bfc625cd458f07bcd";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AnthropicUsageBuilder {
    input_tokens: Patch<FiniteNumber>,
    output_tokens: Patch<FiniteNumber>,
    cache_creation_input_tokens: Patch<FiniteNumber>,
    cache_read_input_tokens: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AnthropicUsageBuilder {
    pub fn input_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.input_tokens = value;
        self
    }
    pub fn output_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.output_tokens = value;
        self
    }
    pub fn cache_creation_input_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_creation_input_tokens = value;
        self
    }
    pub fn cache_read_input_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.cache_read_input_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AnthropicUsage> {
        Ok(AnthropicUsage {
            input_tokens: self.input_tokens,
            output_tokens: self.output_tokens,
            cache_creation_input_tokens: self.cache_creation_input_tokens,
            cache_read_input_tokens: self.cache_read_input_tokens,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AnthropicUsage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AnthropicUsage::parse(value, mode)
    }
}
impl fmt::Debug for AnthropicUsageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicUsageBuilder([REDACTED])")
    }
}
impl fmt::Debug for AnthropicUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AnthropicUsage([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_ab16329ee34ba30103ea2861`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CountMessageTokensRequest {
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "messages")]
    pub messages: Vec<AnthropicMessage>,
    #[serde(rename = "system", default)]
    pub system: Patch<AnthropicSystemContent>,
    #[serde(rename = "tools", default)]
    pub tools: Patch<Vec<AnthropicTool>>,
    #[serde(rename = "tool_choice", default)]
    pub tool_choice: Patch<CountMessageTokensRequestToolChoice>,
    #[serde(rename = "thinking", default)]
    pub thinking: Patch<AnthropicThinkingConfig>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CountMessageTokensRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "messages",
            "system",
            "tools",
            "tool_choice",
            "thinking",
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
        map.serialize_entry("messages", &self.messages)?;
        if !self.system.is_unset() {
            map.serialize_entry("system", &self.system)?;
        }
        if !self.tools.is_unset() {
            map.serialize_entry("tools", &self.tools)?;
        }
        if !self.tool_choice.is_unset() {
            map.serialize_entry("tool_choice", &self.tool_choice)?;
        }
        if !self.thinking.is_unset() {
            map.serialize_entry("thinking", &self.thinking)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CountMessageTokensRequest {
    pub fn builder() -> CountMessageTokensRequestBuilder {
        CountMessageTokensRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_ab16329ee34ba30103ea2861";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CountMessageTokensRequestBuilder {
    model: Option<String>,
    messages: Option<Vec<AnthropicMessage>>,
    system: Patch<AnthropicSystemContent>,
    tools: Patch<Vec<AnthropicTool>>,
    tool_choice: Patch<CountMessageTokensRequestToolChoice>,
    thinking: Patch<AnthropicThinkingConfig>,
    extensions: Extensions<JsonValue>,
}
impl CountMessageTokensRequestBuilder {
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn messages(mut self, value: Vec<AnthropicMessage>) -> Self {
        self.messages = Some(value);
        self
    }
    pub fn system(mut self, value: Patch<AnthropicSystemContent>) -> Self {
        self.system = value;
        self
    }
    pub fn tools(mut self, value: Patch<Vec<AnthropicTool>>) -> Self {
        self.tools = value;
        self
    }
    pub fn tool_choice(mut self, value: Patch<CountMessageTokensRequestToolChoice>) -> Self {
        self.tool_choice = value;
        self
    }
    pub fn thinking(mut self, value: Patch<AnthropicThinkingConfig>) -> Self {
        self.thinking = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CountMessageTokensRequest> {
        Ok(CountMessageTokensRequest {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            messages: self
                .messages
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            system: self.system,
            tools: self.tools,
            tool_choice: self.tool_choice,
            thinking: self.thinking,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CountMessageTokensRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CountMessageTokensRequest::parse(value, mode)
    }
}
impl fmt::Debug for CountMessageTokensRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountMessageTokensRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CountMessageTokensRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountMessageTokensRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_abbadb0e4c5e4cdd2e00c6e3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CountMessageTokensRequestToolChoice {
    #[serde(rename = "type", default)]
    pub r#type: Patch<CountMessageTokensRequestToolChoiceType>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CountMessageTokensRequestToolChoice {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "name"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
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
impl CountMessageTokensRequestToolChoice {
    pub fn builder() -> CountMessageTokensRequestToolChoiceBuilder {
        CountMessageTokensRequestToolChoiceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_abbadb0e4c5e4cdd2e00c6e3";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CountMessageTokensRequestToolChoiceBuilder {
    r#type: Patch<CountMessageTokensRequestToolChoiceType>,
    name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CountMessageTokensRequestToolChoiceBuilder {
    pub fn r#type(mut self, value: Patch<CountMessageTokensRequestToolChoiceType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CountMessageTokensRequestToolChoice> {
        Ok(CountMessageTokensRequestToolChoice {
            r#type: self.r#type,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CountMessageTokensRequestToolChoice> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CountMessageTokensRequestToolChoice::parse(value, mode)
    }
}
impl fmt::Debug for CountMessageTokensRequestToolChoiceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountMessageTokensRequestToolChoiceBuilder([REDACTED])")
    }
}
impl fmt::Debug for CountMessageTokensRequestToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountMessageTokensRequestToolChoice([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_1bb0d16c62cc05f2a3d6a706`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CountMessageTokensRequestToolChoiceType {
    Auto,
    Any,
    Tool,
    None,
    Unknown(String),
}
impl CountMessageTokensRequestToolChoiceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Any => "any",
            Self::Tool => "tool",
            Self::None => "none",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CountMessageTokensRequestToolChoiceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CountMessageTokensRequestToolChoiceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "auto" => Self::Auto,
            "any" => Self::Any,
            "tool" => Self::Tool,
            "none" => Self::None,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CountMessageTokensRequestToolChoiceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountMessageTokensRequestToolChoiceType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_9915e405adf0c2d8435d967b`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CountMessageTokensResponse {
    #[serde(rename = "input_tokens", default)]
    pub input_tokens: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CountMessageTokensResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["input_tokens"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.input_tokens.is_unset() {
            map.serialize_entry("input_tokens", &self.input_tokens)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CountMessageTokensResponse {
    pub fn builder() -> CountMessageTokensResponseBuilder {
        CountMessageTokensResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_9915e405adf0c2d8435d967b";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CountMessageTokensResponseBuilder {
    input_tokens: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CountMessageTokensResponseBuilder {
    pub fn input_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.input_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CountMessageTokensResponse> {
        Ok(CountMessageTokensResponse {
            input_tokens: self.input_tokens,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CountMessageTokensResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CountMessageTokensResponse::parse(value, mode)
    }
}
impl fmt::Debug for CountMessageTokensResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountMessageTokensResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CountMessageTokensResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountMessageTokensResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_a56405416f11984c92b0d2ae`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateAnthropicMessageRequest {
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "messages")]
    pub messages: Vec<AnthropicMessage>,
    #[serde(rename = "max_tokens")]
    pub max_tokens: FiniteNumber,
    #[serde(rename = "system", default)]
    pub system: Patch<AnthropicSystemContent>,
    #[serde(rename = "stream", default)]
    pub stream: Patch<bool>,
    #[serde(rename = "temperature", default)]
    pub temperature: Patch<FiniteNumber>,
    #[serde(rename = "top_p", default)]
    pub top_p: Patch<FiniteNumber>,
    #[serde(rename = "top_k", default)]
    pub top_k: Patch<FiniteNumber>,
    #[serde(rename = "stop_sequences", default)]
    pub stop_sequences: Patch<Vec<String>>,
    #[serde(rename = "tools", default)]
    pub tools: Patch<Vec<AnthropicTool>>,
    #[serde(rename = "tool_choice", default)]
    pub tool_choice: Patch<CreateAnthropicMessageRequestToolChoice>,
    #[serde(rename = "thinking", default)]
    pub thinking: Patch<AnthropicThinkingConfig>,
    #[serde(rename = "metadata", default)]
    pub metadata: Patch<CreateAnthropicMessageRequestMetadata>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateAnthropicMessageRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "model",
            "messages",
            "max_tokens",
            "system",
            "stream",
            "temperature",
            "top_p",
            "top_k",
            "stop_sequences",
            "tools",
            "tool_choice",
            "thinking",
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
        map.serialize_entry("model", &self.model)?;
        map.serialize_entry("messages", &self.messages)?;
        map.serialize_entry("max_tokens", &self.max_tokens)?;
        if !self.system.is_unset() {
            map.serialize_entry("system", &self.system)?;
        }
        if !self.stream.is_unset() {
            map.serialize_entry("stream", &self.stream)?;
        }
        if !self.temperature.is_unset() {
            map.serialize_entry("temperature", &self.temperature)?;
        }
        if !self.top_p.is_unset() {
            map.serialize_entry("top_p", &self.top_p)?;
        }
        if !self.top_k.is_unset() {
            map.serialize_entry("top_k", &self.top_k)?;
        }
        if !self.stop_sequences.is_unset() {
            map.serialize_entry("stop_sequences", &self.stop_sequences)?;
        }
        if !self.tools.is_unset() {
            map.serialize_entry("tools", &self.tools)?;
        }
        if !self.tool_choice.is_unset() {
            map.serialize_entry("tool_choice", &self.tool_choice)?;
        }
        if !self.thinking.is_unset() {
            map.serialize_entry("thinking", &self.thinking)?;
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
impl CreateAnthropicMessageRequest {
    pub fn builder() -> CreateAnthropicMessageRequestBuilder {
        CreateAnthropicMessageRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_a56405416f11984c92b0d2ae";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateAnthropicMessageRequestBuilder {
    model: Option<String>,
    messages: Option<Vec<AnthropicMessage>>,
    max_tokens: Option<FiniteNumber>,
    system: Patch<AnthropicSystemContent>,
    stream: Patch<bool>,
    temperature: Patch<FiniteNumber>,
    top_p: Patch<FiniteNumber>,
    top_k: Patch<FiniteNumber>,
    stop_sequences: Patch<Vec<String>>,
    tools: Patch<Vec<AnthropicTool>>,
    tool_choice: Patch<CreateAnthropicMessageRequestToolChoice>,
    thinking: Patch<AnthropicThinkingConfig>,
    metadata: Patch<CreateAnthropicMessageRequestMetadata>,
    extensions: Extensions<JsonValue>,
}
impl CreateAnthropicMessageRequestBuilder {
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn messages(mut self, value: Vec<AnthropicMessage>) -> Self {
        self.messages = Some(value);
        self
    }
    pub fn max_tokens(mut self, value: FiniteNumber) -> Self {
        self.max_tokens = Some(value);
        self
    }
    pub fn system(mut self, value: Patch<AnthropicSystemContent>) -> Self {
        self.system = value;
        self
    }
    pub fn stream(mut self, value: Patch<bool>) -> Self {
        self.stream = value;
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
    pub fn top_k(mut self, value: Patch<FiniteNumber>) -> Self {
        self.top_k = value;
        self
    }
    pub fn stop_sequences(mut self, value: Patch<Vec<String>>) -> Self {
        self.stop_sequences = value;
        self
    }
    pub fn tools(mut self, value: Patch<Vec<AnthropicTool>>) -> Self {
        self.tools = value;
        self
    }
    pub fn tool_choice(mut self, value: Patch<CreateAnthropicMessageRequestToolChoice>) -> Self {
        self.tool_choice = value;
        self
    }
    pub fn thinking(mut self, value: Patch<AnthropicThinkingConfig>) -> Self {
        self.thinking = value;
        self
    }
    pub fn metadata(mut self, value: Patch<CreateAnthropicMessageRequestMetadata>) -> Self {
        self.metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateAnthropicMessageRequest> {
        Ok(CreateAnthropicMessageRequest {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            messages: self
                .messages
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            max_tokens: self
                .max_tokens
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            system: self.system,
            stream: self.stream,
            temperature: self.temperature,
            top_p: self.top_p,
            top_k: self.top_k,
            stop_sequences: self.stop_sequences,
            tools: self.tools,
            tool_choice: self.tool_choice,
            thinking: self.thinking,
            metadata: self.metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateAnthropicMessageRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateAnthropicMessageRequest::parse(value, mode)
    }
}
impl fmt::Debug for CreateAnthropicMessageRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateAnthropicMessageRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateAnthropicMessageRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateAnthropicMessageRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_80626d4a5082922087b87e0a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateAnthropicMessageRequestMetadata {
    #[serde(rename = "user_id", default)]
    pub user_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateAnthropicMessageRequestMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["user_id"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.user_id.is_unset() {
            map.serialize_entry("user_id", &self.user_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CreateAnthropicMessageRequestMetadata {
    pub fn builder() -> CreateAnthropicMessageRequestMetadataBuilder {
        CreateAnthropicMessageRequestMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_80626d4a5082922087b87e0a";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateAnthropicMessageRequestMetadataBuilder {
    user_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CreateAnthropicMessageRequestMetadataBuilder {
    pub fn user_id(mut self, value: Patch<String>) -> Self {
        self.user_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateAnthropicMessageRequestMetadata> {
        Ok(CreateAnthropicMessageRequestMetadata {
            user_id: self.user_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateAnthropicMessageRequestMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateAnthropicMessageRequestMetadata::parse(value, mode)
    }
}
impl fmt::Debug for CreateAnthropicMessageRequestMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateAnthropicMessageRequestMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateAnthropicMessageRequestMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateAnthropicMessageRequestMetadata([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_7e437295baf613680e874737`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateAnthropicMessageRequestToolChoice {
    #[serde(rename = "type", default)]
    pub r#type: Patch<CreateAnthropicMessageRequestToolChoiceType>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateAnthropicMessageRequestToolChoice {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "name"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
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
impl CreateAnthropicMessageRequestToolChoice {
    pub fn builder() -> CreateAnthropicMessageRequestToolChoiceBuilder {
        CreateAnthropicMessageRequestToolChoiceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_7e437295baf613680e874737";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateAnthropicMessageRequestToolChoiceBuilder {
    r#type: Patch<CreateAnthropicMessageRequestToolChoiceType>,
    name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CreateAnthropicMessageRequestToolChoiceBuilder {
    pub fn r#type(mut self, value: Patch<CreateAnthropicMessageRequestToolChoiceType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateAnthropicMessageRequestToolChoice> {
        Ok(CreateAnthropicMessageRequestToolChoice {
            r#type: self.r#type,
            name: self.name,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateAnthropicMessageRequestToolChoice> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateAnthropicMessageRequestToolChoice::parse(value, mode)
    }
}
impl fmt::Debug for CreateAnthropicMessageRequestToolChoiceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateAnthropicMessageRequestToolChoiceBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateAnthropicMessageRequestToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateAnthropicMessageRequestToolChoice([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_6a664371e0d08f4f63c7b1c9`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CreateAnthropicMessageRequestToolChoiceType {
    Auto,
    Any,
    Tool,
    None,
    Unknown(String),
}
impl CreateAnthropicMessageRequestToolChoiceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Any => "any",
            Self::Tool => "tool",
            Self::None => "none",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CreateAnthropicMessageRequestToolChoiceType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CreateAnthropicMessageRequestToolChoiceType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "auto" => Self::Auto,
            "any" => Self::Any,
            "tool" => Self::Tool,
            "none" => Self::None,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CreateAnthropicMessageRequestToolChoiceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateAnthropicMessageRequestToolChoiceType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_7473cdd7d6278610f1444586`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateDecisionsRequest {
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "state")]
    pub state: CreateDecisionsRequestState,
    #[serde(rename = "questions")]
    pub questions: TypedMap<DecisionsQuestion>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateDecisionsRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["model", "state", "questions"];
        if self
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
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("questions", &self.questions)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CreateDecisionsRequest {
    pub fn builder() -> CreateDecisionsRequestBuilder {
        CreateDecisionsRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_7473cdd7d6278610f1444586";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateDecisionsRequestBuilder {
    model: Option<String>,
    state: Option<CreateDecisionsRequestState>,
    questions: Option<TypedMap<DecisionsQuestion>>,
    extensions: Extensions<JsonValue>,
}
impl CreateDecisionsRequestBuilder {
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn state(mut self, value: CreateDecisionsRequestState) -> Self {
        self.state = Some(value);
        self
    }
    pub fn questions(mut self, value: TypedMap<DecisionsQuestion>) -> Self {
        self.questions = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateDecisionsRequest> {
        Ok(CreateDecisionsRequest {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            questions: self
                .questions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateDecisionsRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateDecisionsRequest::parse(value, mode)
    }
}
impl fmt::Debug for CreateDecisionsRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateDecisionsRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateDecisionsRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateDecisionsRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_545c0d945c67bd907b6a72d3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum CreateDecisionsRequestState {
    Variant1(String),
    Variant2(TypedMap<JsonValue>),
    Variant3(Vec<JsonValue>),
    Unknown(JsonValue),
}
impl fmt::Debug for CreateDecisionsRequestState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateDecisionsRequestState([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_917dfa2f54f27253a55bbffb`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateDecisionsResponse {
    #[serde(rename = "model")]
    pub model: String,
    #[serde(rename = "answers")]
    pub answers: TypedMap<DecisionsAnswer>,
    #[serde(rename = "usage", default)]
    pub usage: Patch<CreateDecisionsResponseUsage>,
    #[serde(rename = "provider", default)]
    pub provider: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateDecisionsResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["model", "answers", "usage", "provider"];
        if self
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
        map.serialize_entry("answers", &self.answers)?;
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
impl CreateDecisionsResponse {
    pub fn builder() -> CreateDecisionsResponseBuilder {
        CreateDecisionsResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_917dfa2f54f27253a55bbffb";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateDecisionsResponseBuilder {
    model: Option<String>,
    answers: Option<TypedMap<DecisionsAnswer>>,
    usage: Patch<CreateDecisionsResponseUsage>,
    provider: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CreateDecisionsResponseBuilder {
    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }
    pub fn answers(mut self, value: TypedMap<DecisionsAnswer>) -> Self {
        self.answers = Some(value);
        self
    }
    pub fn usage(mut self, value: Patch<CreateDecisionsResponseUsage>) -> Self {
        self.usage = value;
        self
    }
    pub fn provider(mut self, value: Patch<String>) -> Self {
        self.provider = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateDecisionsResponse> {
        Ok(CreateDecisionsResponse {
            model: self
                .model
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            answers: self
                .answers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            usage: self.usage,
            provider: self.provider,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateDecisionsResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateDecisionsResponse::parse(value, mode)
    }
}
impl fmt::Debug for CreateDecisionsResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateDecisionsResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateDecisionsResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateDecisionsResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_b9588254fcc2d915a7e0f047`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateDecisionsResponseUsage {
    #[serde(rename = "input_tokens", default)]
    pub input_tokens: Patch<FiniteNumber>,
    #[serde(rename = "output_tokens", default)]
    pub output_tokens: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateDecisionsResponseUsage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["input_tokens", "output_tokens"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.input_tokens.is_unset() {
            map.serialize_entry("input_tokens", &self.input_tokens)?;
        }
        if !self.output_tokens.is_unset() {
            map.serialize_entry("output_tokens", &self.output_tokens)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CreateDecisionsResponseUsage {
    pub fn builder() -> CreateDecisionsResponseUsageBuilder {
        CreateDecisionsResponseUsageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_b9588254fcc2d915a7e0f047";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateDecisionsResponseUsageBuilder {
    input_tokens: Patch<FiniteNumber>,
    output_tokens: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CreateDecisionsResponseUsageBuilder {
    pub fn input_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.input_tokens = value;
        self
    }
    pub fn output_tokens(mut self, value: Patch<FiniteNumber>) -> Self {
        self.output_tokens = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateDecisionsResponseUsage> {
        Ok(CreateDecisionsResponseUsage {
            input_tokens: self.input_tokens,
            output_tokens: self.output_tokens,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateDecisionsResponseUsage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateDecisionsResponseUsage::parse(value, mode)
    }
}
impl fmt::Debug for CreateDecisionsResponseUsageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateDecisionsResponseUsageBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateDecisionsResponseUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateDecisionsResponseUsage([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_b6c9881ec87bfde794ca0f39`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateEgressAllowlistEntryResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "domain", default)]
    pub domain: Patch<String>,
    #[serde(rename = "object", default)]
    pub object: Patch<CreateEgressAllowlistEntryResponseObject>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateEgressAllowlistEntryResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "domain", "object"];
        if self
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
        if !self.domain.is_unset() {
            map.serialize_entry("domain", &self.domain)?;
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
impl CreateEgressAllowlistEntryResponse {
    pub fn builder() -> CreateEgressAllowlistEntryResponseBuilder {
        CreateEgressAllowlistEntryResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_b6c9881ec87bfde794ca0f39";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateEgressAllowlistEntryResponseBuilder {
    id: Patch<String>,
    domain: Patch<String>,
    object: Patch<CreateEgressAllowlistEntryResponseObject>,
    extensions: Extensions<JsonValue>,
}
impl CreateEgressAllowlistEntryResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn domain(mut self, value: Patch<String>) -> Self {
        self.domain = value;
        self
    }
    pub fn object(mut self, value: Patch<CreateEgressAllowlistEntryResponseObject>) -> Self {
        self.object = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateEgressAllowlistEntryResponse> {
        Ok(CreateEgressAllowlistEntryResponse {
            id: self.id,
            domain: self.domain,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateEgressAllowlistEntryResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateEgressAllowlistEntryResponse::parse(value, mode)
    }
}
impl fmt::Debug for CreateEgressAllowlistEntryResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateEgressAllowlistEntryResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateEgressAllowlistEntryResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateEgressAllowlistEntryResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_9e9d2288dee22d34777a2e23`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CreateEgressAllowlistEntryResponseObject {
    EgressAllowlist,
    Unknown(String),
}
impl CreateEgressAllowlistEntryResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::EgressAllowlist => "egress-allowlist",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CreateEgressAllowlistEntryResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CreateEgressAllowlistEntryResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "egress-allowlist" => Self::EgressAllowlist,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CreateEgressAllowlistEntryResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateEgressAllowlistEntryResponseObject([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_ec78e79558cfcb884ef9385c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateEgressAllowlistRequest {
    #[serde(rename = "domain")]
    pub domain: EgressAllowlistDomain,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateEgressAllowlistRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["domain", "description"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("domain", &self.domain)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CreateEgressAllowlistRequest {
    pub fn builder() -> CreateEgressAllowlistRequestBuilder {
        CreateEgressAllowlistRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_ec78e79558cfcb884ef9385c";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateEgressAllowlistRequestBuilder {
    domain: Option<EgressAllowlistDomain>,
    description: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CreateEgressAllowlistRequestBuilder {
    pub fn domain(mut self, value: EgressAllowlistDomain) -> Self {
        self.domain = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateEgressAllowlistRequest> {
        Ok(CreateEgressAllowlistRequest {
            domain: self
                .domain
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateEgressAllowlistRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateEgressAllowlistRequest::parse(value, mode)
    }
}
impl fmt::Debug for CreateEgressAllowlistRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateEgressAllowlistRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateEgressAllowlistRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateEgressAllowlistRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_b7de809d596b7bc244351bd4`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateMessageResponse {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<CreateMessageResponseType>,
    #[serde(rename = "role", default)]
    pub role: Patch<CreateMessageResponseRole>,
    #[serde(rename = "model", default)]
    pub model: Patch<String>,
    #[serde(rename = "content", default)]
    pub content: Patch<Vec<AnthropicContentBlock>>,
    #[serde(rename = "stop_reason", default)]
    pub stop_reason: Patch<CreateMessageResponseStopReason>,
    #[serde(rename = "stop_sequence", default)]
    pub stop_sequence: Patch<String>,
    #[serde(rename = "usage", default)]
    pub usage: Patch<AnthropicUsage>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateMessageResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "type",
            "role",
            "model",
            "content",
            "stop_reason",
            "stop_sequence",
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
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.role.is_unset() {
            map.serialize_entry("role", &self.role)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.content.is_unset() {
            map.serialize_entry("content", &self.content)?;
        }
        if !self.stop_reason.is_unset() {
            map.serialize_entry("stop_reason", &self.stop_reason)?;
        }
        if !self.stop_sequence.is_unset() {
            map.serialize_entry("stop_sequence", &self.stop_sequence)?;
        }
        if !self.usage.is_unset() {
            map.serialize_entry("usage", &self.usage)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CreateMessageResponse {
    pub fn builder() -> CreateMessageResponseBuilder {
        CreateMessageResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_b7de809d596b7bc244351bd4";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateMessageResponseBuilder {
    id: Patch<String>,
    r#type: Patch<CreateMessageResponseType>,
    role: Patch<CreateMessageResponseRole>,
    model: Patch<String>,
    content: Patch<Vec<AnthropicContentBlock>>,
    stop_reason: Patch<CreateMessageResponseStopReason>,
    stop_sequence: Patch<String>,
    usage: Patch<AnthropicUsage>,
    extensions: Extensions<JsonValue>,
}
impl CreateMessageResponseBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn r#type(mut self, value: Patch<CreateMessageResponseType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn role(mut self, value: Patch<CreateMessageResponseRole>) -> Self {
        self.role = value;
        self
    }
    pub fn model(mut self, value: Patch<String>) -> Self {
        self.model = value;
        self
    }
    pub fn content(mut self, value: Patch<Vec<AnthropicContentBlock>>) -> Self {
        self.content = value;
        self
    }
    pub fn stop_reason(mut self, value: Patch<CreateMessageResponseStopReason>) -> Self {
        self.stop_reason = value;
        self
    }
    pub fn stop_sequence(mut self, value: Patch<String>) -> Self {
        self.stop_sequence = value;
        self
    }
    pub fn usage(mut self, value: Patch<AnthropicUsage>) -> Self {
        self.usage = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateMessageResponse> {
        Ok(CreateMessageResponse {
            id: self.id,
            r#type: self.r#type,
            role: self.role,
            model: self.model,
            content: self.content,
            stop_reason: self.stop_reason,
            stop_sequence: self.stop_sequence,
            usage: self.usage,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateMessageResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateMessageResponse::parse(value, mode)
    }
}
impl fmt::Debug for CreateMessageResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateMessageResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateMessageResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateMessageResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_f181c7a32f50401797064c56`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CreateMessageResponseRole {
    Assistant,
    Unknown(String),
}
impl CreateMessageResponseRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Assistant => "assistant",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CreateMessageResponseRole {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CreateMessageResponseRole {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "assistant" => Self::Assistant,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CreateMessageResponseRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateMessageResponseRole([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_95442573459fd6cb23e0d72c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CreateMessageResponseStopReason {
    EndTurn,
    MaxTokens,
    StopSequence,
    ToolUse,
    PauseTurn,
    Unknown(String),
}
impl CreateMessageResponseStopReason {
    pub fn as_str(&self) -> &str {
        match self {
            Self::EndTurn => "end_turn",
            Self::MaxTokens => "max_tokens",
            Self::StopSequence => "stop_sequence",
            Self::ToolUse => "tool_use",
            Self::PauseTurn => "pause_turn",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CreateMessageResponseStopReason {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CreateMessageResponseStopReason {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "end_turn" => Self::EndTurn,
            "max_tokens" => Self::MaxTokens,
            "stop_sequence" => Self::StopSequence,
            "tool_use" => Self::ToolUse,
            "pause_turn" => Self::PauseTurn,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CreateMessageResponseStopReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateMessageResponseStopReason([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_49895e0932b16f25b951bd29`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CreateMessageResponseType {
    Message,
    Unknown(String),
}
impl CreateMessageResponseType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Message => "message",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CreateMessageResponseType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CreateMessageResponseType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "message" => Self::Message,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CreateMessageResponseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateMessageResponseType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_269cc0c7c2669abe143dad2d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateWorkspaceRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "scope_name")]
    pub scope_name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateWorkspaceRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "description", "scope_name"];
        if self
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
        map.serialize_entry("scope_name", &self.scope_name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CreateWorkspaceRequest {
    pub fn builder() -> CreateWorkspaceRequestBuilder {
        CreateWorkspaceRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_269cc0c7c2669abe143dad2d";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateWorkspaceRequestBuilder {
    name: Option<String>,
    description: Patch<String>,
    scope_name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CreateWorkspaceRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn scope_name(mut self, value: String) -> Self {
        self.scope_name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateWorkspaceRequest> {
        Ok(CreateWorkspaceRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            scope_name: self
                .scope_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateWorkspaceRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateWorkspaceRequest::parse(value, mode)
    }
}
impl fmt::Debug for CreateWorkspaceRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateWorkspaceRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateWorkspaceRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateWorkspaceRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_cb5d7f835c1f487bffa80f5e`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DecisionsAnswer {
    Variant1(DecisionsAnswerVariant1),
    Variant2(DecisionsAnswerVariant2),
    Variant3(DecisionsAnswerVariant3),
    Unknown(JsonValue),
}
impl fmt::Debug for DecisionsAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswer([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_8f5b349771727c4f7515fd6c`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecisionsAnswerVariant1 {
    #[serde(rename = "type")]
    pub r#type: DecisionsAnswerVariant1Type,
    #[serde(rename = "noul")]
    pub noul: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecisionsAnswerVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "noul"];
        if self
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
        map.serialize_entry("noul", &self.noul)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecisionsAnswerVariant1 {
    pub fn builder() -> DecisionsAnswerVariant1Builder {
        DecisionsAnswerVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_8f5b349771727c4f7515fd6c";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DecisionsAnswerVariant1Builder {
    r#type: Option<DecisionsAnswerVariant1Type>,
    noul: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DecisionsAnswerVariant1Builder {
    pub fn r#type(mut self, value: DecisionsAnswerVariant1Type) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn noul(mut self, value: FiniteNumber) -> Self {
        self.noul = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecisionsAnswerVariant1> {
        Ok(DecisionsAnswerVariant1 {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            noul: self
                .noul
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DecisionsAnswerVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DecisionsAnswerVariant1::parse(value, mode)
    }
}
impl fmt::Debug for DecisionsAnswerVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswerVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for DecisionsAnswerVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswerVariant1([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_28ec468e584ba77640cfd2ee`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecisionsAnswerVariant1Type {
    Noul,
    Unknown(String),
}
impl DecisionsAnswerVariant1Type {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Noul => "noul",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DecisionsAnswerVariant1Type {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DecisionsAnswerVariant1Type {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "noul" => Self::Noul,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DecisionsAnswerVariant1Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswerVariant1Type([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_7836e7cc4bfd31e2db177ea0`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecisionsAnswerVariant2 {
    #[serde(rename = "type")]
    pub r#type: DecisionsAnswerVariant2Type,
    #[serde(rename = "choice")]
    pub choice: String,
    #[serde(rename = "probabilities")]
    pub probabilities: TypedMap<FiniteNumber>,
    #[serde(rename = "confidence")]
    pub confidence: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecisionsAnswerVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "choice", "probabilities", "confidence"];
        if self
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
        map.serialize_entry("choice", &self.choice)?;
        map.serialize_entry("probabilities", &self.probabilities)?;
        map.serialize_entry("confidence", &self.confidence)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecisionsAnswerVariant2 {
    pub fn builder() -> DecisionsAnswerVariant2Builder {
        DecisionsAnswerVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_7836e7cc4bfd31e2db177ea0";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DecisionsAnswerVariant2Builder {
    r#type: Option<DecisionsAnswerVariant2Type>,
    choice: Option<String>,
    probabilities: Option<TypedMap<FiniteNumber>>,
    confidence: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DecisionsAnswerVariant2Builder {
    pub fn r#type(mut self, value: DecisionsAnswerVariant2Type) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn choice(mut self, value: String) -> Self {
        self.choice = Some(value);
        self
    }
    pub fn probabilities(mut self, value: TypedMap<FiniteNumber>) -> Self {
        self.probabilities = Some(value);
        self
    }
    pub fn confidence(mut self, value: FiniteNumber) -> Self {
        self.confidence = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecisionsAnswerVariant2> {
        Ok(DecisionsAnswerVariant2 {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            choice: self
                .choice
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            probabilities: self
                .probabilities
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            confidence: self
                .confidence
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DecisionsAnswerVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DecisionsAnswerVariant2::parse(value, mode)
    }
}
impl fmt::Debug for DecisionsAnswerVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswerVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for DecisionsAnswerVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswerVariant2([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_6dcef4d6990bd1ff10552c85`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecisionsAnswerVariant2Type {
    Choice,
    Unknown(String),
}
impl DecisionsAnswerVariant2Type {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Choice => "choice",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DecisionsAnswerVariant2Type {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DecisionsAnswerVariant2Type {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "choice" => Self::Choice,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DecisionsAnswerVariant2Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswerVariant2Type([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_a92517bd099b3df7e0fc22ef`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecisionsAnswerVariant3 {
    #[serde(rename = "type")]
    pub r#type: DecisionsAnswerVariant3Type,
    #[serde(rename = "score")]
    pub score: FiniteNumber,
    #[serde(rename = "legend", default)]
    pub legend: Patch<TypedMap<String>>,
    #[serde(rename = "probabilities")]
    pub probabilities: TypedMap<FiniteNumber>,
    #[serde(rename = "confidence")]
    pub confidence: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecisionsAnswerVariant3 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "score", "legend", "probabilities", "confidence"];
        if self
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
        map.serialize_entry("score", &self.score)?;
        if !self.legend.is_unset() {
            map.serialize_entry("legend", &self.legend)?;
        }
        map.serialize_entry("probabilities", &self.probabilities)?;
        map.serialize_entry("confidence", &self.confidence)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecisionsAnswerVariant3 {
    pub fn builder() -> DecisionsAnswerVariant3Builder {
        DecisionsAnswerVariant3Builder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_a92517bd099b3df7e0fc22ef";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DecisionsAnswerVariant3Builder {
    r#type: Option<DecisionsAnswerVariant3Type>,
    score: Option<FiniteNumber>,
    legend: Patch<TypedMap<String>>,
    probabilities: Option<TypedMap<FiniteNumber>>,
    confidence: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DecisionsAnswerVariant3Builder {
    pub fn r#type(mut self, value: DecisionsAnswerVariant3Type) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn score(mut self, value: FiniteNumber) -> Self {
        self.score = Some(value);
        self
    }
    pub fn legend(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.legend = value;
        self
    }
    pub fn probabilities(mut self, value: TypedMap<FiniteNumber>) -> Self {
        self.probabilities = Some(value);
        self
    }
    pub fn confidence(mut self, value: FiniteNumber) -> Self {
        self.confidence = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecisionsAnswerVariant3> {
        Ok(DecisionsAnswerVariant3 {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            score: self
                .score
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            legend: self.legend,
            probabilities: self
                .probabilities
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            confidence: self
                .confidence
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DecisionsAnswerVariant3> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DecisionsAnswerVariant3::parse(value, mode)
    }
}
impl fmt::Debug for DecisionsAnswerVariant3Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswerVariant3Builder([REDACTED])")
    }
}
impl fmt::Debug for DecisionsAnswerVariant3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswerVariant3([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_92c7d9921c1f74583f5c50e2`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecisionsAnswerVariant3Type {
    Score,
    Unknown(String),
}
impl DecisionsAnswerVariant3Type {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Score => "score",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DecisionsAnswerVariant3Type {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DecisionsAnswerVariant3Type {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "score" => Self::Score,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DecisionsAnswerVariant3Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsAnswerVariant3Type([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_917a59109e4e5b063d83c5a9`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecisionsQuestion {
    #[serde(rename = "type")]
    pub r#type: DecisionsQuestionType,
    #[serde(rename = "instructions")]
    pub instructions: DecisionsQuestionInstructions,
    #[serde(rename = "criteria", default)]
    pub criteria: Patch<DecisionsQuestionCriteria>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecisionsQuestion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "instructions", "criteria"];
        if self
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
        map.serialize_entry("instructions", &self.instructions)?;
        if !self.criteria.is_unset() {
            map.serialize_entry("criteria", &self.criteria)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecisionsQuestion {
    pub fn builder() -> DecisionsQuestionBuilder {
        DecisionsQuestionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_917a59109e4e5b063d83c5a9";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DecisionsQuestionBuilder {
    r#type: Option<DecisionsQuestionType>,
    instructions: Option<DecisionsQuestionInstructions>,
    criteria: Patch<DecisionsQuestionCriteria>,
    extensions: Extensions<JsonValue>,
}
impl DecisionsQuestionBuilder {
    pub fn r#type(mut self, value: DecisionsQuestionType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn instructions(mut self, value: DecisionsQuestionInstructions) -> Self {
        self.instructions = Some(value);
        self
    }
    pub fn criteria(mut self, value: Patch<DecisionsQuestionCriteria>) -> Self {
        self.criteria = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecisionsQuestion> {
        Ok(DecisionsQuestion {
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            instructions: self
                .instructions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            criteria: self.criteria,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DecisionsQuestion> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DecisionsQuestion::parse(value, mode)
    }
}
impl fmt::Debug for DecisionsQuestionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsQuestionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecisionsQuestion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsQuestion([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_6e7a1ea5f74011fa2ca5ddd7`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DecisionsQuestionCriteria {
    Variant1(TypedMap<JsonValue>),
    Variant2(Vec<JsonValue>),
    Unknown(JsonValue),
}
impl fmt::Debug for DecisionsQuestionCriteria {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsQuestionCriteria([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_33f5ad717812d84a7c51cf8d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DecisionsQuestionInstructions {
    Variant1(String),
    Variant2(TypedMap<JsonValue>),
    Variant3(Vec<JsonValue>),
    Unknown(JsonValue),
}
impl fmt::Debug for DecisionsQuestionInstructions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsQuestionInstructions([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_8729fc7a962ecc2962375591`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DecisionsQuestionType {
    Noul,
    Choice,
    Score,
    Unknown(String),
}
impl DecisionsQuestionType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Noul => "noul",
            Self::Choice => "choice",
            Self::Score => "score",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DecisionsQuestionType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DecisionsQuestionType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "noul" => Self::Noul,
            "choice" => Self::Choice,
            "score" => Self::Score,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DecisionsQuestionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecisionsQuestionType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_4386752922bb38c1773b9438`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EgressAllowlistDomain(String);
impl EgressAllowlistDomain {
    pub fn new(value: String) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &String {
        &self.0
    }
    pub fn into_inner(self) -> String {
        self.0
    }
}
impl fmt::Debug for EgressAllowlistDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EgressAllowlistDomain([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_0adfc1c5aaf63dea06df09b2`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EgressAllowlistEntry {
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "organisation_id", default)]
    pub organisation_id: Patch<String>,
    #[serde(rename = "domain", default)]
    pub domain: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "status", default)]
    pub status: Patch<EgressAllowlistEntryStatus>,
    #[serde(rename = "created_by", default)]
    pub created_by: Patch<String>,
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "last_updated_at", default)]
    pub last_updated_at: Patch<String>,
    #[serde(rename = "object", default)]
    pub object: Patch<EgressAllowlistEntryObject>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EgressAllowlistEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "organisation_id",
            "domain",
            "description",
            "status",
            "created_by",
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
        if !self.organisation_id.is_unset() {
            map.serialize_entry("organisation_id", &self.organisation_id)?;
        }
        if !self.domain.is_unset() {
            map.serialize_entry("domain", &self.domain)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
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
        if !self.object.is_unset() {
            map.serialize_entry("object", &self.object)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EgressAllowlistEntry {
    pub fn builder() -> EgressAllowlistEntryBuilder {
        EgressAllowlistEntryBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_0adfc1c5aaf63dea06df09b2";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EgressAllowlistEntryBuilder {
    id: Patch<String>,
    organisation_id: Patch<String>,
    domain: Patch<String>,
    description: Patch<String>,
    status: Patch<EgressAllowlistEntryStatus>,
    created_by: Patch<String>,
    created_at: Patch<String>,
    last_updated_at: Patch<String>,
    object: Patch<EgressAllowlistEntryObject>,
    extensions: Extensions<JsonValue>,
}
impl EgressAllowlistEntryBuilder {
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn organisation_id(mut self, value: Patch<String>) -> Self {
        self.organisation_id = value;
        self
    }
    pub fn domain(mut self, value: Patch<String>) -> Self {
        self.domain = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn status(mut self, value: Patch<EgressAllowlistEntryStatus>) -> Self {
        self.status = value;
        self
    }
    pub fn created_by(mut self, value: Patch<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn last_updated_at(mut self, value: Patch<String>) -> Self {
        self.last_updated_at = value;
        self
    }
    pub fn object(mut self, value: Patch<EgressAllowlistEntryObject>) -> Self {
        self.object = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EgressAllowlistEntry> {
        Ok(EgressAllowlistEntry {
            id: self.id,
            organisation_id: self.organisation_id,
            domain: self.domain,
            description: self.description,
            status: self.status,
            created_by: self.created_by,
            created_at: self.created_at,
            last_updated_at: self.last_updated_at,
            object: self.object,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<EgressAllowlistEntry> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EgressAllowlistEntry::parse(value, mode)
    }
}
impl fmt::Debug for EgressAllowlistEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EgressAllowlistEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for EgressAllowlistEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EgressAllowlistEntry([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_e08164d16d94a9e84e3d41e9`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EgressAllowlistEntryObject {
    EgressAllowlist,
    Unknown(String),
}
impl EgressAllowlistEntryObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::EgressAllowlist => "egress-allowlist",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EgressAllowlistEntryObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EgressAllowlistEntryObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "egress-allowlist" => Self::EgressAllowlist,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EgressAllowlistEntryObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EgressAllowlistEntryObject([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_30d06566ddd3698e8592390a`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EgressAllowlistEntryStatus {
    Active,
    Unknown(String),
}
impl EgressAllowlistEntryStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for EgressAllowlistEntryStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EgressAllowlistEntryStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "active" => Self::Active,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EgressAllowlistEntryStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EgressAllowlistEntryStatus([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_90a4abf9c9a7e76ffd43c739`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListEgressAllowlistResponse {
    #[serde(rename = "object", default)]
    pub object: Patch<ListEgressAllowlistResponseObject>,
    #[serde(rename = "total", default)]
    pub total: Patch<FiniteNumber>,
    #[serde(rename = "data", default)]
    pub data: Patch<Vec<EgressAllowlistEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListEgressAllowlistResponse {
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
impl ListEgressAllowlistResponse {
    pub fn builder() -> ListEgressAllowlistResponseBuilder {
        ListEgressAllowlistResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_90a4abf9c9a7e76ffd43c739";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListEgressAllowlistResponseBuilder {
    object: Patch<ListEgressAllowlistResponseObject>,
    total: Patch<FiniteNumber>,
    data: Patch<Vec<EgressAllowlistEntry>>,
    extensions: Extensions<JsonValue>,
}
impl ListEgressAllowlistResponseBuilder {
    pub fn object(mut self, value: Patch<ListEgressAllowlistResponseObject>) -> Self {
        self.object = value;
        self
    }
    pub fn total(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn data(mut self, value: Patch<Vec<EgressAllowlistEntry>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListEgressAllowlistResponse> {
        Ok(ListEgressAllowlistResponse {
            object: self.object,
            total: self.total,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ListEgressAllowlistResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ListEgressAllowlistResponse::parse(value, mode)
    }
}
impl fmt::Debug for ListEgressAllowlistResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListEgressAllowlistResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListEgressAllowlistResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListEgressAllowlistResponse([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_0b71addc36e3b5a427c8ab67`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ListEgressAllowlistResponseObject {
    List,
    Unknown(String),
}
impl ListEgressAllowlistResponseObject {
    pub fn as_str(&self) -> &str {
        match self {
            Self::List => "list",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ListEgressAllowlistResponseObject {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ListEgressAllowlistResponseObject {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "list" => Self::List,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ListEgressAllowlistResponseObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListEgressAllowlistResponseObject([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_510e3a8e85a8357dbe1ea0a6`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListWorkspacesResponse {
    #[serde(rename = "workspaces")]
    pub workspaces: Vec<Workspace>,
    #[serde(rename = "total_count")]
    pub total_count: FiniteNumber,
    #[serde(rename = "limit")]
    pub limit: FiniteNumber,
    #[serde(rename = "offset")]
    pub offset: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListWorkspacesResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["workspaces", "total_count", "limit", "offset"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("workspaces", &self.workspaces)?;
        map.serialize_entry("total_count", &self.total_count)?;
        map.serialize_entry("limit", &self.limit)?;
        map.serialize_entry("offset", &self.offset)?;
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
    pub const SCHEMA: &'static str = "s_gw22c32_510e3a8e85a8357dbe1ea0a6";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ListWorkspacesResponseBuilder {
    workspaces: Option<Vec<Workspace>>,
    total_count: Option<FiniteNumber>,
    limit: Option<FiniteNumber>,
    offset: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ListWorkspacesResponseBuilder {
    pub fn workspaces(mut self, value: Vec<Workspace>) -> Self {
        self.workspaces = Some(value);
        self
    }
    pub fn total_count(mut self, value: FiniteNumber) -> Self {
        self.total_count = Some(value);
        self
    }
    pub fn limit(mut self, value: FiniteNumber) -> Self {
        self.limit = Some(value);
        self
    }
    pub fn offset(mut self, value: FiniteNumber) -> Self {
        self.offset = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListWorkspacesResponse> {
        Ok(ListWorkspacesResponse {
            workspaces: self
                .workspaces
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_count: self
                .total_count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            limit: self
                .limit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            offset: self
                .offset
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

/// Native typed contract for vendor schema `s_gw22c32_95826324092d6e7e6c2f4eac`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OpenAIConfiguration {
    #[serde(rename = "provider_auth_type", default)]
    pub provider_auth_type: Patch<OpenAIConfigurationProviderAuthType>,
    #[serde(rename = "openai_organization", default)]
    pub openai_organization: Patch<String>,
    #[serde(rename = "openai_project", default)]
    pub openai_project: Patch<String>,
    #[serde(rename = "oauth_token_endpoint", default)]
    pub oauth_token_endpoint: Patch<String>,
    #[serde(rename = "oauth_client_id", default)]
    pub oauth_client_id: Patch<String>,
    #[serde(rename = "oauth_client_secret", default)]
    pub oauth_client_secret: Patch<String>,
    #[serde(rename = "oauth_scope", default)]
    pub oauth_scope: Patch<String>,
    #[serde(rename = "wif_identity_source", default)]
    pub wif_identity_source: Patch<OpenAIConfigurationWifIdentitySource>,
    #[serde(rename = "oauth_audience", default)]
    pub oauth_audience: Patch<String>,
    #[serde(rename = "openai_identity_provider_id", default)]
    pub openai_identity_provider_id: Patch<String>,
    #[serde(rename = "openai_service_account_id", default)]
    pub openai_service_account_id: Patch<String>,
    #[serde(rename = "is_key_required", default)]
    pub is_key_required: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OpenAIConfiguration {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "provider_auth_type",
            "openai_organization",
            "openai_project",
            "oauth_token_endpoint",
            "oauth_client_id",
            "oauth_client_secret",
            "oauth_scope",
            "wif_identity_source",
            "oauth_audience",
            "openai_identity_provider_id",
            "openai_service_account_id",
            "is_key_required",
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
        if !self.provider_auth_type.is_unset() {
            map.serialize_entry("provider_auth_type", &self.provider_auth_type)?;
        }
        if !self.openai_organization.is_unset() {
            map.serialize_entry("openai_organization", &self.openai_organization)?;
        }
        if !self.openai_project.is_unset() {
            map.serialize_entry("openai_project", &self.openai_project)?;
        }
        if !self.oauth_token_endpoint.is_unset() {
            map.serialize_entry("oauth_token_endpoint", &self.oauth_token_endpoint)?;
        }
        if !self.oauth_client_id.is_unset() {
            map.serialize_entry("oauth_client_id", &self.oauth_client_id)?;
        }
        if !self.oauth_client_secret.is_unset() {
            map.serialize_entry("oauth_client_secret", &self.oauth_client_secret)?;
        }
        if !self.oauth_scope.is_unset() {
            map.serialize_entry("oauth_scope", &self.oauth_scope)?;
        }
        if !self.wif_identity_source.is_unset() {
            map.serialize_entry("wif_identity_source", &self.wif_identity_source)?;
        }
        if !self.oauth_audience.is_unset() {
            map.serialize_entry("oauth_audience", &self.oauth_audience)?;
        }
        if !self.openai_identity_provider_id.is_unset() {
            map.serialize_entry(
                "openai_identity_provider_id",
                &self.openai_identity_provider_id,
            )?;
        }
        if !self.openai_service_account_id.is_unset() {
            map.serialize_entry("openai_service_account_id", &self.openai_service_account_id)?;
        }
        if !self.is_key_required.is_unset() {
            map.serialize_entry("is_key_required", &self.is_key_required)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OpenAIConfiguration {
    pub fn builder() -> OpenAIConfigurationBuilder {
        OpenAIConfigurationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_95826324092d6e7e6c2f4eac";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct OpenAIConfigurationBuilder {
    provider_auth_type: Patch<OpenAIConfigurationProviderAuthType>,
    openai_organization: Patch<String>,
    openai_project: Patch<String>,
    oauth_token_endpoint: Patch<String>,
    oauth_client_id: Patch<String>,
    oauth_client_secret: Patch<String>,
    oauth_scope: Patch<String>,
    wif_identity_source: Patch<OpenAIConfigurationWifIdentitySource>,
    oauth_audience: Patch<String>,
    openai_identity_provider_id: Patch<String>,
    openai_service_account_id: Patch<String>,
    is_key_required: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl OpenAIConfigurationBuilder {
    pub fn provider_auth_type(mut self, value: Patch<OpenAIConfigurationProviderAuthType>) -> Self {
        self.provider_auth_type = value;
        self
    }
    pub fn openai_organization(mut self, value: Patch<String>) -> Self {
        self.openai_organization = value;
        self
    }
    pub fn openai_project(mut self, value: Patch<String>) -> Self {
        self.openai_project = value;
        self
    }
    pub fn oauth_token_endpoint(mut self, value: Patch<String>) -> Self {
        self.oauth_token_endpoint = value;
        self
    }
    pub fn oauth_client_id(mut self, value: Patch<String>) -> Self {
        self.oauth_client_id = value;
        self
    }
    pub fn oauth_client_secret(mut self, value: Patch<String>) -> Self {
        self.oauth_client_secret = value;
        self
    }
    pub fn oauth_scope(mut self, value: Patch<String>) -> Self {
        self.oauth_scope = value;
        self
    }
    pub fn wif_identity_source(
        mut self,
        value: Patch<OpenAIConfigurationWifIdentitySource>,
    ) -> Self {
        self.wif_identity_source = value;
        self
    }
    pub fn oauth_audience(mut self, value: Patch<String>) -> Self {
        self.oauth_audience = value;
        self
    }
    pub fn openai_identity_provider_id(mut self, value: Patch<String>) -> Self {
        self.openai_identity_provider_id = value;
        self
    }
    pub fn openai_service_account_id(mut self, value: Patch<String>) -> Self {
        self.openai_service_account_id = value;
        self
    }
    pub fn is_key_required(mut self, value: Patch<bool>) -> Self {
        self.is_key_required = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OpenAIConfiguration> {
        Ok(OpenAIConfiguration {
            provider_auth_type: self.provider_auth_type,
            openai_organization: self.openai_organization,
            openai_project: self.openai_project,
            oauth_token_endpoint: self.oauth_token_endpoint,
            oauth_client_id: self.oauth_client_id,
            oauth_client_secret: self.oauth_client_secret,
            oauth_scope: self.oauth_scope,
            wif_identity_source: self.wif_identity_source,
            oauth_audience: self.oauth_audience,
            openai_identity_provider_id: self.openai_identity_provider_id,
            openai_service_account_id: self.openai_service_account_id,
            is_key_required: self.is_key_required,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<OpenAIConfiguration> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        OpenAIConfiguration::parse(value, mode)
    }
}
impl fmt::Debug for OpenAIConfigurationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenAIConfigurationBuilder([REDACTED])")
    }
}
impl fmt::Debug for OpenAIConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenAIConfiguration([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_eae8809df5c67d2e9a75f699`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OpenAIConfigurationProviderAuthType {
    ApiKey,
    OauthClientCredentials,
    Wif,
    Unknown(String),
}
impl OpenAIConfigurationProviderAuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ApiKey => "apiKey",
            Self::OauthClientCredentials => "oauthClientCredentials",
            Self::Wif => "wif",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for OpenAIConfigurationProviderAuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for OpenAIConfigurationProviderAuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "apiKey" => Self::ApiKey,
            "oauthClientCredentials" => Self::OauthClientCredentials,
            "wif" => Self::Wif,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for OpenAIConfigurationProviderAuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenAIConfigurationProviderAuthType([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_c9588f592b4c1abc7b3ec4c3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OpenAIConfigurationWifIdentitySource {
    ConfiguredIdp,
    Unknown(String),
}
impl OpenAIConfigurationWifIdentitySource {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ConfiguredIdp => "configuredIdp",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for OpenAIConfigurationWifIdentitySource {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for OpenAIConfigurationWifIdentitySource {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "configuredIdp" => Self::ConfiguredIdp,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for OpenAIConfigurationWifIdentitySource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenAIConfigurationWifIdentitySource([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_073887cc4a7e3d73af37b621`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UpdateEgressAllowlistRequest {
    #[serde(rename = "domain", default)]
    pub domain: Patch<EgressAllowlistDomain>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UpdateEgressAllowlistRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["domain", "description"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.domain.is_unset() {
            map.serialize_entry("domain", &self.domain)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UpdateEgressAllowlistRequest {
    pub fn builder() -> UpdateEgressAllowlistRequestBuilder {
        UpdateEgressAllowlistRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_073887cc4a7e3d73af37b621";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UpdateEgressAllowlistRequestBuilder {
    domain: Patch<EgressAllowlistDomain>,
    description: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl UpdateEgressAllowlistRequestBuilder {
    pub fn domain(mut self, value: Patch<EgressAllowlistDomain>) -> Self {
        self.domain = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UpdateEgressAllowlistRequest> {
        Ok(UpdateEgressAllowlistRequest {
            domain: self.domain,
            description: self.description,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<UpdateEgressAllowlistRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UpdateEgressAllowlistRequest::parse(value, mode)
    }
}
impl fmt::Debug for UpdateEgressAllowlistRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UpdateEgressAllowlistRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for UpdateEgressAllowlistRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UpdateEgressAllowlistRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_3d8acbd0f237ec299f30b83b`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UpdateWorkspaceRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description")]
    pub description: Nullable<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UpdateWorkspaceRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "description"];
        if self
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
        map.serialize_entry("description", &self.description)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UpdateWorkspaceRequest {
    pub fn builder() -> UpdateWorkspaceRequestBuilder {
        UpdateWorkspaceRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_3d8acbd0f237ec299f30b83b";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct UpdateWorkspaceRequestBuilder {
    name: Option<String>,
    description: Option<Nullable<String>>,
    extensions: Extensions<JsonValue>,
}
impl UpdateWorkspaceRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Nullable<String>) -> Self {
        self.description = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UpdateWorkspaceRequest> {
        Ok(UpdateWorkspaceRequest {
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
    ) -> crate::Result<UpdateWorkspaceRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        UpdateWorkspaceRequest::parse(value, mode)
    }
}
impl fmt::Debug for UpdateWorkspaceRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UpdateWorkspaceRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for UpdateWorkspaceRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UpdateWorkspaceRequest([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_4df5d57aaa3a8a5840cd306d`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Workspace {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description")]
    pub description: Nullable<String>,
    #[serde(rename = "scope_name")]
    pub scope_name: String,
    #[serde(rename = "is_default")]
    pub is_default: bool,
    #[serde(rename = "status")]
    pub status: WorkspaceStatus,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: Nullable<String>,
    #[serde(rename = "created_by")]
    pub created_by: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Workspace {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "name",
            "description",
            "scope_name",
            "is_default",
            "status",
            "tsg_id",
            "created_at",
            "updated_at",
            "created_by",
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
        map.serialize_entry("scope_name", &self.scope_name)?;
        map.serialize_entry("is_default", &self.is_default)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        map.serialize_entry("created_by", &self.created_by)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Workspace {
    pub fn builder() -> WorkspaceBuilder {
        WorkspaceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s_gw22c32_4df5d57aaa3a8a5840cd306d";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct WorkspaceBuilder {
    id: Option<String>,
    name: Option<String>,
    description: Option<Nullable<String>>,
    scope_name: Option<String>,
    is_default: Option<bool>,
    status: Option<WorkspaceStatus>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<Nullable<String>>,
    created_by: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl WorkspaceBuilder {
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
    pub fn scope_name(mut self, value: String) -> Self {
        self.scope_name = Some(value);
        self
    }
    pub fn is_default(mut self, value: bool) -> Self {
        self.is_default = Some(value);
        self
    }
    pub fn status(mut self, value: WorkspaceStatus) -> Self {
        self.status = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: Nullable<String>) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn created_by(mut self, value: String) -> Self {
        self.created_by = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Workspace> {
        Ok(Workspace {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            scope_name: self
                .scope_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_default: self
                .is_default
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self
                .created_by
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Workspace> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Workspace::parse(value, mode)
    }
}
impl fmt::Debug for WorkspaceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WorkspaceBuilder([REDACTED])")
    }
}
impl fmt::Debug for Workspace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Workspace([REDACTED])")
    }
}

/// Native typed contract for vendor schema `s_gw22c32_fcda2c431e67c5b7de8029d3`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum WorkspaceStatus {
    Pending,
    Active,
    Broken,
    Failed,
    Deleting,
    Unknown(String),
}
impl WorkspaceStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Broken => "broken",
            Self::Failed => "failed",
            Self::Deleting => "deleting",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for WorkspaceStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for WorkspaceStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "pending" => Self::Pending,
            "active" => Self::Active,
            "broken" => Self::Broken,
            "failed" => Self::Failed,
            "deleting" => Self::Deleting,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for WorkspaceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WorkspaceStatus([REDACTED])")
    }
}
