//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.application_filters`).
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
pub struct ApplicationFiltersTagging {
    #[serde(rename = "no_tag", default)]
    pub no_tag: Patch<bool>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationFiltersTagging {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["no_tag", "tag"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.no_tag.is_unset() {
            map.serialize_entry("no_tag", &self.no_tag)?;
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
impl ApplicationFiltersTagging {
    pub fn builder() -> ApplicationFiltersTaggingBuilder {
        <ApplicationFiltersTaggingBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationFiltersTaggingBuilder {
    no_tag: Patch<bool>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationFiltersTaggingBuilder {
    pub fn no_tag(mut self, value: Patch<bool>) -> Self {
        self.no_tag = value;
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
    pub fn build(self) -> crate::Result<ApplicationFiltersTagging> {
        Ok(ApplicationFiltersTagging {
            no_tag: self.no_tag,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationFiltersTaggingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersTaggingBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationFiltersTagging {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersTagging([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application_filters.ApplicationFiltersBaseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationFiltersBaseModel {
    #[serde(rename = "category", default)]
    pub category: Patch<Vec<String>>,
    #[serde(rename = "evasive", default)]
    pub evasive: Patch<bool>,
    #[serde(rename = "excessive_bandwidth_use", default)]
    pub excessive_bandwidth_use: Patch<bool>,
    #[serde(rename = "exclude", default)]
    pub exclude: Patch<Vec<String>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerabilities", default)]
    pub has_known_vulnerabilities: Patch<bool>,
    #[serde(rename = "is_saas", default)]
    pub is_saas: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "new_appid", default)]
    pub new_appid: Patch<bool>,
    #[serde(rename = "pervasive", default)]
    pub pervasive: Patch<bool>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk", default)]
    pub risk: Patch<Vec<i64>>,
    #[serde(rename = "saas_certifications", default)]
    pub saas_certifications: Patch<Vec<String>>,
    #[serde(rename = "saas_risk", default)]
    pub saas_risk: Patch<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory", default)]
    pub subcategory: Patch<Vec<String>>,
    #[serde(rename = "tagging", default)]
    pub tagging: Patch<ApplicationFiltersTagging>,
    #[serde(rename = "technology", default)]
    pub technology: Patch<Vec<String>>,
    #[serde(rename = "transfers_files", default)]
    pub transfers_files: Patch<bool>,
    #[serde(rename = "tunnels_other_apps", default)]
    pub tunnels_other_apps: Patch<bool>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationFiltersBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "evasive",
            "excessive_bandwidth_use",
            "exclude",
            "folder",
            "has_known_vulnerabilities",
            "is_saas",
            "name",
            "new_appid",
            "pervasive",
            "prone_to_misuse",
            "risk",
            "saas_certifications",
            "saas_risk",
            "snippet",
            "subcategory",
            "tagging",
            "technology",
            "transfers_files",
            "tunnels_other_apps",
            "used_by_malware",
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
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.evasive.is_unset() {
            map.serialize_entry("evasive", &self.evasive)?;
        }
        if !self.excessive_bandwidth_use.is_unset() {
            map.serialize_entry("excessive_bandwidth_use", &self.excessive_bandwidth_use)?;
        }
        if !self.exclude.is_unset() {
            map.serialize_entry("exclude", &self.exclude)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.has_known_vulnerabilities.is_unset() {
            map.serialize_entry("has_known_vulnerabilities", &self.has_known_vulnerabilities)?;
        }
        if !self.is_saas.is_unset() {
            map.serialize_entry("is_saas", &self.is_saas)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.new_appid.is_unset() {
            map.serialize_entry("new_appid", &self.new_appid)?;
        }
        if !self.pervasive.is_unset() {
            map.serialize_entry("pervasive", &self.pervasive)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        if !self.risk.is_unset() {
            map.serialize_entry("risk", &self.risk)?;
        }
        if !self.saas_certifications.is_unset() {
            map.serialize_entry("saas_certifications", &self.saas_certifications)?;
        }
        if !self.saas_risk.is_unset() {
            map.serialize_entry("saas_risk", &self.saas_risk)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.subcategory.is_unset() {
            map.serialize_entry("subcategory", &self.subcategory)?;
        }
        if !self.tagging.is_unset() {
            map.serialize_entry("tagging", &self.tagging)?;
        }
        if !self.technology.is_unset() {
            map.serialize_entry("technology", &self.technology)?;
        }
        if !self.transfers_files.is_unset() {
            map.serialize_entry("transfers_files", &self.transfers_files)?;
        }
        if !self.tunnels_other_apps.is_unset() {
            map.serialize_entry("tunnels_other_apps", &self.tunnels_other_apps)?;
        }
        if !self.used_by_malware.is_unset() {
            map.serialize_entry("used_by_malware", &self.used_by_malware)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationFiltersBaseModel {
    pub fn builder() -> ApplicationFiltersBaseModelBuilder {
        <ApplicationFiltersBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationFiltersBaseModelBuilder {
    category: Patch<Vec<String>>,
    evasive: Patch<bool>,
    excessive_bandwidth_use: Patch<bool>,
    exclude: Patch<Vec<String>>,
    folder: Patch<String>,
    has_known_vulnerabilities: Patch<bool>,
    is_saas: Patch<bool>,
    name: Option<String>,
    new_appid: Patch<bool>,
    pervasive: Patch<bool>,
    prone_to_misuse: Patch<bool>,
    risk: Patch<Vec<i64>>,
    saas_certifications: Patch<Vec<String>>,
    saas_risk: Patch<Vec<String>>,
    snippet: Patch<String>,
    subcategory: Patch<Vec<String>>,
    tagging: Patch<ApplicationFiltersTagging>,
    technology: Patch<Vec<String>>,
    transfers_files: Patch<bool>,
    tunnels_other_apps: Patch<bool>,
    used_by_malware: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationFiltersBaseModelBuilder {
    pub fn category(mut self, value: Patch<Vec<String>>) -> Self {
        self.category = value;
        self
    }
    pub fn evasive(mut self, value: Patch<bool>) -> Self {
        self.evasive = value;
        self
    }
    pub fn excessive_bandwidth_use(mut self, value: Patch<bool>) -> Self {
        self.excessive_bandwidth_use = value;
        self
    }
    pub fn exclude(mut self, value: Patch<Vec<String>>) -> Self {
        self.exclude = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn has_known_vulnerabilities(mut self, value: Patch<bool>) -> Self {
        self.has_known_vulnerabilities = value;
        self
    }
    pub fn is_saas(mut self, value: Patch<bool>) -> Self {
        self.is_saas = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn new_appid(mut self, value: Patch<bool>) -> Self {
        self.new_appid = value;
        self
    }
    pub fn pervasive(mut self, value: Patch<bool>) -> Self {
        self.pervasive = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: Patch<Vec<i64>>) -> Self {
        self.risk = value;
        self
    }
    pub fn saas_certifications(mut self, value: Patch<Vec<String>>) -> Self {
        self.saas_certifications = value;
        self
    }
    pub fn saas_risk(mut self, value: Patch<Vec<String>>) -> Self {
        self.saas_risk = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: Patch<Vec<String>>) -> Self {
        self.subcategory = value;
        self
    }
    pub fn tagging(mut self, value: Patch<ApplicationFiltersTagging>) -> Self {
        self.tagging = value;
        self
    }
    pub fn technology(mut self, value: Patch<Vec<String>>) -> Self {
        self.technology = value;
        self
    }
    pub fn transfers_files(mut self, value: Patch<bool>) -> Self {
        self.transfers_files = value;
        self
    }
    pub fn tunnels_other_apps(mut self, value: Patch<bool>) -> Self {
        self.tunnels_other_apps = value;
        self
    }
    pub fn used_by_malware(mut self, value: Patch<bool>) -> Self {
        self.used_by_malware = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationFiltersBaseModel> {
        Ok(ApplicationFiltersBaseModel {
            category: self.category,
            evasive: self.evasive,
            excessive_bandwidth_use: self.excessive_bandwidth_use,
            exclude: self.exclude,
            folder: self.folder,
            has_known_vulnerabilities: self.has_known_vulnerabilities,
            is_saas: self.is_saas,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            new_appid: self.new_appid,
            pervasive: self.pervasive,
            prone_to_misuse: self.prone_to_misuse,
            risk: self.risk,
            saas_certifications: self.saas_certifications,
            saas_risk: self.saas_risk,
            snippet: self.snippet,
            subcategory: self.subcategory,
            tagging: self.tagging,
            technology: self.technology,
            transfers_files: self.transfers_files,
            tunnels_other_apps: self.tunnels_other_apps,
            used_by_malware: self.used_by_malware,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationFiltersBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationFiltersBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application_filters.ApplicationFiltersCreateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationFiltersCreateModel {
    #[serde(rename = "category", default)]
    pub category: Patch<Vec<String>>,
    #[serde(rename = "evasive", default)]
    pub evasive: Patch<bool>,
    #[serde(rename = "excessive_bandwidth_use", default)]
    pub excessive_bandwidth_use: Patch<bool>,
    #[serde(rename = "exclude", default)]
    pub exclude: Patch<Vec<String>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerabilities", default)]
    pub has_known_vulnerabilities: Patch<bool>,
    #[serde(rename = "is_saas", default)]
    pub is_saas: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "new_appid", default)]
    pub new_appid: Patch<bool>,
    #[serde(rename = "pervasive", default)]
    pub pervasive: Patch<bool>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk", default)]
    pub risk: Patch<Vec<i64>>,
    #[serde(rename = "saas_certifications", default)]
    pub saas_certifications: Patch<Vec<String>>,
    #[serde(rename = "saas_risk", default)]
    pub saas_risk: Patch<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory", default)]
    pub subcategory: Patch<Vec<String>>,
    #[serde(rename = "tagging", default)]
    pub tagging: Patch<ApplicationFiltersTagging>,
    #[serde(rename = "technology", default)]
    pub technology: Patch<Vec<String>>,
    #[serde(rename = "transfers_files", default)]
    pub transfers_files: Patch<bool>,
    #[serde(rename = "tunnels_other_apps", default)]
    pub tunnels_other_apps: Patch<bool>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationFiltersCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "evasive",
            "excessive_bandwidth_use",
            "exclude",
            "folder",
            "has_known_vulnerabilities",
            "is_saas",
            "name",
            "new_appid",
            "pervasive",
            "prone_to_misuse",
            "risk",
            "saas_certifications",
            "saas_risk",
            "snippet",
            "subcategory",
            "tagging",
            "technology",
            "transfers_files",
            "tunnels_other_apps",
            "used_by_malware",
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
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.evasive.is_unset() {
            map.serialize_entry("evasive", &self.evasive)?;
        }
        if !self.excessive_bandwidth_use.is_unset() {
            map.serialize_entry("excessive_bandwidth_use", &self.excessive_bandwidth_use)?;
        }
        if !self.exclude.is_unset() {
            map.serialize_entry("exclude", &self.exclude)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.has_known_vulnerabilities.is_unset() {
            map.serialize_entry("has_known_vulnerabilities", &self.has_known_vulnerabilities)?;
        }
        if !self.is_saas.is_unset() {
            map.serialize_entry("is_saas", &self.is_saas)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.new_appid.is_unset() {
            map.serialize_entry("new_appid", &self.new_appid)?;
        }
        if !self.pervasive.is_unset() {
            map.serialize_entry("pervasive", &self.pervasive)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        if !self.risk.is_unset() {
            map.serialize_entry("risk", &self.risk)?;
        }
        if !self.saas_certifications.is_unset() {
            map.serialize_entry("saas_certifications", &self.saas_certifications)?;
        }
        if !self.saas_risk.is_unset() {
            map.serialize_entry("saas_risk", &self.saas_risk)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.subcategory.is_unset() {
            map.serialize_entry("subcategory", &self.subcategory)?;
        }
        if !self.tagging.is_unset() {
            map.serialize_entry("tagging", &self.tagging)?;
        }
        if !self.technology.is_unset() {
            map.serialize_entry("technology", &self.technology)?;
        }
        if !self.transfers_files.is_unset() {
            map.serialize_entry("transfers_files", &self.transfers_files)?;
        }
        if !self.tunnels_other_apps.is_unset() {
            map.serialize_entry("tunnels_other_apps", &self.tunnels_other_apps)?;
        }
        if !self.used_by_malware.is_unset() {
            map.serialize_entry("used_by_malware", &self.used_by_malware)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationFiltersCreateModel {
    pub fn builder() -> ApplicationFiltersCreateModelBuilder {
        <ApplicationFiltersCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationFiltersCreateModelBuilder {
    category: Patch<Vec<String>>,
    evasive: Patch<bool>,
    excessive_bandwidth_use: Patch<bool>,
    exclude: Patch<Vec<String>>,
    folder: Patch<String>,
    has_known_vulnerabilities: Patch<bool>,
    is_saas: Patch<bool>,
    name: Option<String>,
    new_appid: Patch<bool>,
    pervasive: Patch<bool>,
    prone_to_misuse: Patch<bool>,
    risk: Patch<Vec<i64>>,
    saas_certifications: Patch<Vec<String>>,
    saas_risk: Patch<Vec<String>>,
    snippet: Patch<String>,
    subcategory: Patch<Vec<String>>,
    tagging: Patch<ApplicationFiltersTagging>,
    technology: Patch<Vec<String>>,
    transfers_files: Patch<bool>,
    tunnels_other_apps: Patch<bool>,
    used_by_malware: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationFiltersCreateModelBuilder {
    pub fn category(mut self, value: Patch<Vec<String>>) -> Self {
        self.category = value;
        self
    }
    pub fn evasive(mut self, value: Patch<bool>) -> Self {
        self.evasive = value;
        self
    }
    pub fn excessive_bandwidth_use(mut self, value: Patch<bool>) -> Self {
        self.excessive_bandwidth_use = value;
        self
    }
    pub fn exclude(mut self, value: Patch<Vec<String>>) -> Self {
        self.exclude = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn has_known_vulnerabilities(mut self, value: Patch<bool>) -> Self {
        self.has_known_vulnerabilities = value;
        self
    }
    pub fn is_saas(mut self, value: Patch<bool>) -> Self {
        self.is_saas = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn new_appid(mut self, value: Patch<bool>) -> Self {
        self.new_appid = value;
        self
    }
    pub fn pervasive(mut self, value: Patch<bool>) -> Self {
        self.pervasive = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: Patch<Vec<i64>>) -> Self {
        self.risk = value;
        self
    }
    pub fn saas_certifications(mut self, value: Patch<Vec<String>>) -> Self {
        self.saas_certifications = value;
        self
    }
    pub fn saas_risk(mut self, value: Patch<Vec<String>>) -> Self {
        self.saas_risk = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: Patch<Vec<String>>) -> Self {
        self.subcategory = value;
        self
    }
    pub fn tagging(mut self, value: Patch<ApplicationFiltersTagging>) -> Self {
        self.tagging = value;
        self
    }
    pub fn technology(mut self, value: Patch<Vec<String>>) -> Self {
        self.technology = value;
        self
    }
    pub fn transfers_files(mut self, value: Patch<bool>) -> Self {
        self.transfers_files = value;
        self
    }
    pub fn tunnels_other_apps(mut self, value: Patch<bool>) -> Self {
        self.tunnels_other_apps = value;
        self
    }
    pub fn used_by_malware(mut self, value: Patch<bool>) -> Self {
        self.used_by_malware = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationFiltersCreateModel> {
        Ok(ApplicationFiltersCreateModel {
            category: self.category,
            evasive: self.evasive,
            excessive_bandwidth_use: self.excessive_bandwidth_use,
            exclude: self.exclude,
            folder: self.folder,
            has_known_vulnerabilities: self.has_known_vulnerabilities,
            is_saas: self.is_saas,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            new_appid: self.new_appid,
            pervasive: self.pervasive,
            prone_to_misuse: self.prone_to_misuse,
            risk: self.risk,
            saas_certifications: self.saas_certifications,
            saas_risk: self.saas_risk,
            snippet: self.snippet,
            subcategory: self.subcategory,
            tagging: self.tagging,
            technology: self.technology,
            transfers_files: self.transfers_files,
            tunnels_other_apps: self.tunnels_other_apps,
            used_by_malware: self.used_by_malware,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationFiltersCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationFiltersCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application_filters.ApplicationFiltersResponseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationFiltersResponseModel {
    #[serde(rename = "category", default)]
    pub category: Patch<Vec<String>>,
    #[serde(rename = "evasive", default)]
    pub evasive: Patch<bool>,
    #[serde(rename = "excessive_bandwidth_use", default)]
    pub excessive_bandwidth_use: Patch<bool>,
    #[serde(rename = "exclude", default)]
    pub exclude: Patch<Vec<String>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerabilities", default)]
    pub has_known_vulnerabilities: Patch<bool>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "is_saas", default)]
    pub is_saas: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "new_appid", default)]
    pub new_appid: Patch<bool>,
    #[serde(rename = "pervasive", default)]
    pub pervasive: Patch<bool>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk", default)]
    pub risk: Patch<Vec<i64>>,
    #[serde(rename = "saas_certifications", default)]
    pub saas_certifications: Patch<Vec<String>>,
    #[serde(rename = "saas_risk", default)]
    pub saas_risk: Patch<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory", default)]
    pub subcategory: Patch<Vec<String>>,
    #[serde(rename = "tagging", default)]
    pub tagging: Patch<ApplicationFiltersTagging>,
    #[serde(rename = "technology", default)]
    pub technology: Patch<Vec<String>>,
    #[serde(rename = "transfers_files", default)]
    pub transfers_files: Patch<bool>,
    #[serde(rename = "tunnels_other_apps", default)]
    pub tunnels_other_apps: Patch<bool>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationFiltersResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "evasive",
            "excessive_bandwidth_use",
            "exclude",
            "folder",
            "has_known_vulnerabilities",
            "id",
            "is_saas",
            "name",
            "new_appid",
            "pervasive",
            "prone_to_misuse",
            "risk",
            "saas_certifications",
            "saas_risk",
            "snippet",
            "subcategory",
            "tagging",
            "technology",
            "transfers_files",
            "tunnels_other_apps",
            "used_by_malware",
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
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.evasive.is_unset() {
            map.serialize_entry("evasive", &self.evasive)?;
        }
        if !self.excessive_bandwidth_use.is_unset() {
            map.serialize_entry("excessive_bandwidth_use", &self.excessive_bandwidth_use)?;
        }
        if !self.exclude.is_unset() {
            map.serialize_entry("exclude", &self.exclude)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.has_known_vulnerabilities.is_unset() {
            map.serialize_entry("has_known_vulnerabilities", &self.has_known_vulnerabilities)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.is_saas.is_unset() {
            map.serialize_entry("is_saas", &self.is_saas)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.new_appid.is_unset() {
            map.serialize_entry("new_appid", &self.new_appid)?;
        }
        if !self.pervasive.is_unset() {
            map.serialize_entry("pervasive", &self.pervasive)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        if !self.risk.is_unset() {
            map.serialize_entry("risk", &self.risk)?;
        }
        if !self.saas_certifications.is_unset() {
            map.serialize_entry("saas_certifications", &self.saas_certifications)?;
        }
        if !self.saas_risk.is_unset() {
            map.serialize_entry("saas_risk", &self.saas_risk)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.subcategory.is_unset() {
            map.serialize_entry("subcategory", &self.subcategory)?;
        }
        if !self.tagging.is_unset() {
            map.serialize_entry("tagging", &self.tagging)?;
        }
        if !self.technology.is_unset() {
            map.serialize_entry("technology", &self.technology)?;
        }
        if !self.transfers_files.is_unset() {
            map.serialize_entry("transfers_files", &self.transfers_files)?;
        }
        if !self.tunnels_other_apps.is_unset() {
            map.serialize_entry("tunnels_other_apps", &self.tunnels_other_apps)?;
        }
        if !self.used_by_malware.is_unset() {
            map.serialize_entry("used_by_malware", &self.used_by_malware)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationFiltersResponseModel {
    pub fn builder() -> ApplicationFiltersResponseModelBuilder {
        <ApplicationFiltersResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationFiltersResponseModelBuilder {
    category: Patch<Vec<String>>,
    evasive: Patch<bool>,
    excessive_bandwidth_use: Patch<bool>,
    exclude: Patch<Vec<String>>,
    folder: Patch<String>,
    has_known_vulnerabilities: Patch<bool>,
    id: Patch<String>,
    is_saas: Patch<bool>,
    name: Option<String>,
    new_appid: Patch<bool>,
    pervasive: Patch<bool>,
    prone_to_misuse: Patch<bool>,
    risk: Patch<Vec<i64>>,
    saas_certifications: Patch<Vec<String>>,
    saas_risk: Patch<Vec<String>>,
    snippet: Patch<String>,
    subcategory: Patch<Vec<String>>,
    tagging: Patch<ApplicationFiltersTagging>,
    technology: Patch<Vec<String>>,
    transfers_files: Patch<bool>,
    tunnels_other_apps: Patch<bool>,
    used_by_malware: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationFiltersResponseModelBuilder {
    pub fn category(mut self, value: Patch<Vec<String>>) -> Self {
        self.category = value;
        self
    }
    pub fn evasive(mut self, value: Patch<bool>) -> Self {
        self.evasive = value;
        self
    }
    pub fn excessive_bandwidth_use(mut self, value: Patch<bool>) -> Self {
        self.excessive_bandwidth_use = value;
        self
    }
    pub fn exclude(mut self, value: Patch<Vec<String>>) -> Self {
        self.exclude = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn has_known_vulnerabilities(mut self, value: Patch<bool>) -> Self {
        self.has_known_vulnerabilities = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn is_saas(mut self, value: Patch<bool>) -> Self {
        self.is_saas = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn new_appid(mut self, value: Patch<bool>) -> Self {
        self.new_appid = value;
        self
    }
    pub fn pervasive(mut self, value: Patch<bool>) -> Self {
        self.pervasive = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: Patch<Vec<i64>>) -> Self {
        self.risk = value;
        self
    }
    pub fn saas_certifications(mut self, value: Patch<Vec<String>>) -> Self {
        self.saas_certifications = value;
        self
    }
    pub fn saas_risk(mut self, value: Patch<Vec<String>>) -> Self {
        self.saas_risk = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: Patch<Vec<String>>) -> Self {
        self.subcategory = value;
        self
    }
    pub fn tagging(mut self, value: Patch<ApplicationFiltersTagging>) -> Self {
        self.tagging = value;
        self
    }
    pub fn technology(mut self, value: Patch<Vec<String>>) -> Self {
        self.technology = value;
        self
    }
    pub fn transfers_files(mut self, value: Patch<bool>) -> Self {
        self.transfers_files = value;
        self
    }
    pub fn tunnels_other_apps(mut self, value: Patch<bool>) -> Self {
        self.tunnels_other_apps = value;
        self
    }
    pub fn used_by_malware(mut self, value: Patch<bool>) -> Self {
        self.used_by_malware = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationFiltersResponseModel> {
        Ok(ApplicationFiltersResponseModel {
            category: self.category,
            evasive: self.evasive,
            excessive_bandwidth_use: self.excessive_bandwidth_use,
            exclude: self.exclude,
            folder: self.folder,
            has_known_vulnerabilities: self.has_known_vulnerabilities,
            id: self.id,
            is_saas: self.is_saas,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            new_appid: self.new_appid,
            pervasive: self.pervasive,
            prone_to_misuse: self.prone_to_misuse,
            risk: self.risk,
            saas_certifications: self.saas_certifications,
            saas_risk: self.saas_risk,
            snippet: self.snippet,
            subcategory: self.subcategory,
            tagging: self.tagging,
            technology: self.technology,
            transfers_files: self.transfers_files,
            tunnels_other_apps: self.tunnels_other_apps,
            used_by_malware: self.used_by_malware,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationFiltersResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationFiltersResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application_filters.ApplicationFiltersUpdateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationFiltersUpdateModel {
    #[serde(rename = "category", default)]
    pub category: Patch<Vec<String>>,
    #[serde(rename = "evasive", default)]
    pub evasive: Patch<bool>,
    #[serde(rename = "excessive_bandwidth_use", default)]
    pub excessive_bandwidth_use: Patch<bool>,
    #[serde(rename = "exclude", default)]
    pub exclude: Patch<Vec<String>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerabilities", default)]
    pub has_known_vulnerabilities: Patch<bool>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "is_saas", default)]
    pub is_saas: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "new_appid", default)]
    pub new_appid: Patch<bool>,
    #[serde(rename = "pervasive", default)]
    pub pervasive: Patch<bool>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk", default)]
    pub risk: Patch<Vec<i64>>,
    #[serde(rename = "saas_certifications", default)]
    pub saas_certifications: Patch<Vec<String>>,
    #[serde(rename = "saas_risk", default)]
    pub saas_risk: Patch<Vec<String>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory", default)]
    pub subcategory: Patch<Vec<String>>,
    #[serde(rename = "tagging", default)]
    pub tagging: Patch<ApplicationFiltersTagging>,
    #[serde(rename = "technology", default)]
    pub technology: Patch<Vec<String>>,
    #[serde(rename = "transfers_files", default)]
    pub transfers_files: Patch<bool>,
    #[serde(rename = "tunnels_other_apps", default)]
    pub tunnels_other_apps: Patch<bool>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationFiltersUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "evasive",
            "excessive_bandwidth_use",
            "exclude",
            "folder",
            "has_known_vulnerabilities",
            "id",
            "is_saas",
            "name",
            "new_appid",
            "pervasive",
            "prone_to_misuse",
            "risk",
            "saas_certifications",
            "saas_risk",
            "snippet",
            "subcategory",
            "tagging",
            "technology",
            "transfers_files",
            "tunnels_other_apps",
            "used_by_malware",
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
        if !self.category.is_unset() {
            map.serialize_entry("category", &self.category)?;
        }
        if !self.evasive.is_unset() {
            map.serialize_entry("evasive", &self.evasive)?;
        }
        if !self.excessive_bandwidth_use.is_unset() {
            map.serialize_entry("excessive_bandwidth_use", &self.excessive_bandwidth_use)?;
        }
        if !self.exclude.is_unset() {
            map.serialize_entry("exclude", &self.exclude)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.has_known_vulnerabilities.is_unset() {
            map.serialize_entry("has_known_vulnerabilities", &self.has_known_vulnerabilities)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.is_saas.is_unset() {
            map.serialize_entry("is_saas", &self.is_saas)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.new_appid.is_unset() {
            map.serialize_entry("new_appid", &self.new_appid)?;
        }
        if !self.pervasive.is_unset() {
            map.serialize_entry("pervasive", &self.pervasive)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        if !self.risk.is_unset() {
            map.serialize_entry("risk", &self.risk)?;
        }
        if !self.saas_certifications.is_unset() {
            map.serialize_entry("saas_certifications", &self.saas_certifications)?;
        }
        if !self.saas_risk.is_unset() {
            map.serialize_entry("saas_risk", &self.saas_risk)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.subcategory.is_unset() {
            map.serialize_entry("subcategory", &self.subcategory)?;
        }
        if !self.tagging.is_unset() {
            map.serialize_entry("tagging", &self.tagging)?;
        }
        if !self.technology.is_unset() {
            map.serialize_entry("technology", &self.technology)?;
        }
        if !self.transfers_files.is_unset() {
            map.serialize_entry("transfers_files", &self.transfers_files)?;
        }
        if !self.tunnels_other_apps.is_unset() {
            map.serialize_entry("tunnels_other_apps", &self.tunnels_other_apps)?;
        }
        if !self.used_by_malware.is_unset() {
            map.serialize_entry("used_by_malware", &self.used_by_malware)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ApplicationFiltersUpdateModel {
    pub fn builder() -> ApplicationFiltersUpdateModelBuilder {
        <ApplicationFiltersUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationFiltersUpdateModelBuilder {
    category: Patch<Vec<String>>,
    evasive: Patch<bool>,
    excessive_bandwidth_use: Patch<bool>,
    exclude: Patch<Vec<String>>,
    folder: Patch<String>,
    has_known_vulnerabilities: Patch<bool>,
    id: Patch<String>,
    is_saas: Patch<bool>,
    name: Option<String>,
    new_appid: Patch<bool>,
    pervasive: Patch<bool>,
    prone_to_misuse: Patch<bool>,
    risk: Patch<Vec<i64>>,
    saas_certifications: Patch<Vec<String>>,
    saas_risk: Patch<Vec<String>>,
    snippet: Patch<String>,
    subcategory: Patch<Vec<String>>,
    tagging: Patch<ApplicationFiltersTagging>,
    technology: Patch<Vec<String>>,
    transfers_files: Patch<bool>,
    tunnels_other_apps: Patch<bool>,
    used_by_malware: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationFiltersUpdateModelBuilder {
    pub fn category(mut self, value: Patch<Vec<String>>) -> Self {
        self.category = value;
        self
    }
    pub fn evasive(mut self, value: Patch<bool>) -> Self {
        self.evasive = value;
        self
    }
    pub fn excessive_bandwidth_use(mut self, value: Patch<bool>) -> Self {
        self.excessive_bandwidth_use = value;
        self
    }
    pub fn exclude(mut self, value: Patch<Vec<String>>) -> Self {
        self.exclude = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn has_known_vulnerabilities(mut self, value: Patch<bool>) -> Self {
        self.has_known_vulnerabilities = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn is_saas(mut self, value: Patch<bool>) -> Self {
        self.is_saas = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn new_appid(mut self, value: Patch<bool>) -> Self {
        self.new_appid = value;
        self
    }
    pub fn pervasive(mut self, value: Patch<bool>) -> Self {
        self.pervasive = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: Patch<Vec<i64>>) -> Self {
        self.risk = value;
        self
    }
    pub fn saas_certifications(mut self, value: Patch<Vec<String>>) -> Self {
        self.saas_certifications = value;
        self
    }
    pub fn saas_risk(mut self, value: Patch<Vec<String>>) -> Self {
        self.saas_risk = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: Patch<Vec<String>>) -> Self {
        self.subcategory = value;
        self
    }
    pub fn tagging(mut self, value: Patch<ApplicationFiltersTagging>) -> Self {
        self.tagging = value;
        self
    }
    pub fn technology(mut self, value: Patch<Vec<String>>) -> Self {
        self.technology = value;
        self
    }
    pub fn transfers_files(mut self, value: Patch<bool>) -> Self {
        self.transfers_files = value;
        self
    }
    pub fn tunnels_other_apps(mut self, value: Patch<bool>) -> Self {
        self.tunnels_other_apps = value;
        self
    }
    pub fn used_by_malware(mut self, value: Patch<bool>) -> Self {
        self.used_by_malware = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ApplicationFiltersUpdateModel> {
        Ok(ApplicationFiltersUpdateModel {
            category: self.category,
            evasive: self.evasive,
            excessive_bandwidth_use: self.excessive_bandwidth_use,
            exclude: self.exclude,
            folder: self.folder,
            has_known_vulnerabilities: self.has_known_vulnerabilities,
            id: self.id,
            is_saas: self.is_saas,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            new_appid: self.new_appid,
            pervasive: self.pervasive,
            prone_to_misuse: self.prone_to_misuse,
            risk: self.risk,
            saas_certifications: self.saas_certifications,
            saas_risk: self.saas_risk,
            snippet: self.snippet,
            subcategory: self.subcategory,
            tagging: self.tagging,
            technology: self.technology,
            transfers_files: self.transfers_files,
            tunnels_other_apps: self.tunnels_other_apps,
            used_by_malware: self.used_by_malware,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationFiltersUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationFiltersUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationFiltersUpdateModel([REDACTED])")
    }
}
