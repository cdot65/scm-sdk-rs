//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.application`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationBaseModel {
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "evasive", default)]
    pub evasive: Patch<bool>,
    #[serde(rename = "excessive_bandwidth_use", default)]
    pub excessive_bandwidth_use: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerabilities", default)]
    pub has_known_vulnerabilities: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_certifications", default)]
    pub no_certifications: Patch<bool>,
    #[serde(rename = "pervasive", default)]
    pub pervasive: Patch<bool>,
    #[serde(rename = "ports", default)]
    pub ports: Patch<Vec<String>>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk")]
    pub risk: i64,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory")]
    pub subcategory: String,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(rename = "technology")]
    pub technology: String,
    #[serde(rename = "transfers_files", default)]
    pub transfers_files: Patch<bool>,
    #[serde(rename = "tunnels_other_apps", default)]
    pub tunnels_other_apps: Patch<bool>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "description",
            "device",
            "evasive",
            "excessive_bandwidth_use",
            "folder",
            "has_known_vulnerabilities",
            "name",
            "no_certifications",
            "pervasive",
            "ports",
            "prone_to_misuse",
            "risk",
            "snippet",
            "subcategory",
            "tag",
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
        map.serialize_entry("category", &self.category)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.evasive.is_unset() {
            map.serialize_entry("evasive", &self.evasive)?;
        }
        if !self.excessive_bandwidth_use.is_unset() {
            map.serialize_entry("excessive_bandwidth_use", &self.excessive_bandwidth_use)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.has_known_vulnerabilities.is_unset() {
            map.serialize_entry("has_known_vulnerabilities", &self.has_known_vulnerabilities)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.no_certifications.is_unset() {
            map.serialize_entry("no_certifications", &self.no_certifications)?;
        }
        if !self.pervasive.is_unset() {
            map.serialize_entry("pervasive", &self.pervasive)?;
        }
        if !self.ports.is_unset() {
            map.serialize_entry("ports", &self.ports)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        map.serialize_entry("risk", &self.risk)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("subcategory", &self.subcategory)?;
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        map.serialize_entry("technology", &self.technology)?;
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
impl ApplicationBaseModel {
    pub fn builder() -> ApplicationBaseModelBuilder {
        <ApplicationBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationBaseModelBuilder {
    category: Option<String>,
    description: Patch<String>,
    device: Patch<String>,
    evasive: Patch<bool>,
    excessive_bandwidth_use: Patch<bool>,
    folder: Patch<String>,
    has_known_vulnerabilities: Patch<bool>,
    name: Option<String>,
    no_certifications: Patch<bool>,
    pervasive: Patch<bool>,
    ports: Patch<Vec<String>>,
    prone_to_misuse: Patch<bool>,
    risk: Option<i64>,
    snippet: Patch<String>,
    subcategory: Option<String>,
    tag: Patch<Vec<String>>,
    technology: Option<String>,
    transfers_files: Patch<bool>,
    tunnels_other_apps: Patch<bool>,
    used_by_malware: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationBaseModelBuilder {
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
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
    pub fn evasive(mut self, value: Patch<bool>) -> Self {
        self.evasive = value;
        self
    }
    pub fn excessive_bandwidth_use(mut self, value: Patch<bool>) -> Self {
        self.excessive_bandwidth_use = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn no_certifications(mut self, value: Patch<bool>) -> Self {
        self.no_certifications = value;
        self
    }
    pub fn pervasive(mut self, value: Patch<bool>) -> Self {
        self.pervasive = value;
        self
    }
    pub fn ports(mut self, value: Patch<Vec<String>>) -> Self {
        self.ports = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: i64) -> Self {
        self.risk = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: String) -> Self {
        self.subcategory = Some(value);
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn technology(mut self, value: String) -> Self {
        self.technology = Some(value);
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
    pub fn build(self) -> crate::Result<ApplicationBaseModel> {
        Ok(ApplicationBaseModel {
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            device: self.device,
            evasive: self.evasive,
            excessive_bandwidth_use: self.excessive_bandwidth_use,
            folder: self.folder,
            has_known_vulnerabilities: self.has_known_vulnerabilities,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_certifications: self.no_certifications,
            pervasive: self.pervasive,
            ports: self.ports,
            prone_to_misuse: self.prone_to_misuse,
            risk: self
                .risk
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            subcategory: self
                .subcategory
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tag: self.tag,
            technology: self
                .technology
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transfers_files: self.transfers_files,
            tunnels_other_apps: self.tunnels_other_apps,
            used_by_malware: self.used_by_malware,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationCreateModel {
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "evasive", default)]
    pub evasive: Patch<bool>,
    #[serde(rename = "excessive_bandwidth_use", default)]
    pub excessive_bandwidth_use: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerabilities", default)]
    pub has_known_vulnerabilities: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_certifications", default)]
    pub no_certifications: Patch<bool>,
    #[serde(rename = "pervasive", default)]
    pub pervasive: Patch<bool>,
    #[serde(rename = "ports", default)]
    pub ports: Patch<Vec<String>>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk")]
    pub risk: i64,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory")]
    pub subcategory: String,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(rename = "technology")]
    pub technology: String,
    #[serde(rename = "transfers_files", default)]
    pub transfers_files: Patch<bool>,
    #[serde(rename = "tunnels_other_apps", default)]
    pub tunnels_other_apps: Patch<bool>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "description",
            "device",
            "evasive",
            "excessive_bandwidth_use",
            "folder",
            "has_known_vulnerabilities",
            "name",
            "no_certifications",
            "pervasive",
            "ports",
            "prone_to_misuse",
            "risk",
            "snippet",
            "subcategory",
            "tag",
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
        map.serialize_entry("category", &self.category)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.evasive.is_unset() {
            map.serialize_entry("evasive", &self.evasive)?;
        }
        if !self.excessive_bandwidth_use.is_unset() {
            map.serialize_entry("excessive_bandwidth_use", &self.excessive_bandwidth_use)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.has_known_vulnerabilities.is_unset() {
            map.serialize_entry("has_known_vulnerabilities", &self.has_known_vulnerabilities)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.no_certifications.is_unset() {
            map.serialize_entry("no_certifications", &self.no_certifications)?;
        }
        if !self.pervasive.is_unset() {
            map.serialize_entry("pervasive", &self.pervasive)?;
        }
        if !self.ports.is_unset() {
            map.serialize_entry("ports", &self.ports)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        map.serialize_entry("risk", &self.risk)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("subcategory", &self.subcategory)?;
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        map.serialize_entry("technology", &self.technology)?;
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
impl ApplicationCreateModel {
    pub fn builder() -> ApplicationCreateModelBuilder {
        <ApplicationCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationCreateModelBuilder {
    category: Option<String>,
    description: Patch<String>,
    device: Patch<String>,
    evasive: Patch<bool>,
    excessive_bandwidth_use: Patch<bool>,
    folder: Patch<String>,
    has_known_vulnerabilities: Patch<bool>,
    name: Option<String>,
    no_certifications: Patch<bool>,
    pervasive: Patch<bool>,
    ports: Patch<Vec<String>>,
    prone_to_misuse: Patch<bool>,
    risk: Option<i64>,
    snippet: Patch<String>,
    subcategory: Option<String>,
    tag: Patch<Vec<String>>,
    technology: Option<String>,
    transfers_files: Patch<bool>,
    tunnels_other_apps: Patch<bool>,
    used_by_malware: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationCreateModelBuilder {
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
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
    pub fn evasive(mut self, value: Patch<bool>) -> Self {
        self.evasive = value;
        self
    }
    pub fn excessive_bandwidth_use(mut self, value: Patch<bool>) -> Self {
        self.excessive_bandwidth_use = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn no_certifications(mut self, value: Patch<bool>) -> Self {
        self.no_certifications = value;
        self
    }
    pub fn pervasive(mut self, value: Patch<bool>) -> Self {
        self.pervasive = value;
        self
    }
    pub fn ports(mut self, value: Patch<Vec<String>>) -> Self {
        self.ports = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: i64) -> Self {
        self.risk = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: String) -> Self {
        self.subcategory = Some(value);
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn technology(mut self, value: String) -> Self {
        self.technology = Some(value);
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
    pub fn build(self) -> crate::Result<ApplicationCreateModel> {
        Ok(ApplicationCreateModel {
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            device: self.device,
            evasive: self.evasive,
            excessive_bandwidth_use: self.excessive_bandwidth_use,
            folder: self.folder,
            has_known_vulnerabilities: self.has_known_vulnerabilities,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_certifications: self.no_certifications,
            pervasive: self.pervasive,
            ports: self.ports,
            prone_to_misuse: self.prone_to_misuse,
            risk: self
                .risk
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            subcategory: self
                .subcategory
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tag: self.tag,
            technology: self
                .technology
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transfers_files: self.transfers_files,
            tunnels_other_apps: self.tunnels_other_apps,
            used_by_malware: self.used_by_malware,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationCreateModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationResponseModel.tag`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ApplicationResponseModelTag {
    Map(TypedMap<JsonValue>),
    List(Vec<String>),
    Unknown(JsonValue),
}
impl fmt::Debug for ApplicationResponseModelTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationResponseModelTag([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationResponseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationResponseModel {
    #[serde(rename = "base_appid", default)]
    pub base_appid: Patch<String>,
    #[serde(rename = "can_disable", default)]
    pub can_disable: Patch<bool>,
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "container", default)]
    pub container: Patch<String>,
    #[serde(rename = "depends_on", default)]
    pub depends_on: Patch<Vec<String>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "evasive", default)]
    pub evasive: Patch<bool>,
    #[serde(rename = "excessive_bandwidth_use", default)]
    pub excessive_bandwidth_use: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "functional_appids", default)]
    pub functional_appids: Patch<Vec<String>>,
    #[serde(rename = "functional_type", default)]
    pub functional_type: Patch<String>,
    #[serde(rename = "has_known_vulnerabilities", default)]
    pub has_known_vulnerabilities: Patch<bool>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "implicit_use_applications", default)]
    pub implicit_use_applications: Patch<Vec<String>>,
    #[serde(rename = "is_data_breaches", default)]
    pub is_data_breaches: Patch<bool>,
    #[serde(rename = "is_hipaa", default)]
    pub is_hipaa: Patch<bool>,
    #[serde(rename = "is_ip_based_restrictions", default)]
    pub is_ip_based_restrictions: Patch<bool>,
    #[serde(rename = "is_poor_financial_viability", default)]
    pub is_poor_financial_viability: Patch<bool>,
    #[serde(rename = "is_poor_terms_of_service", default)]
    pub is_poor_terms_of_service: Patch<bool>,
    #[serde(rename = "is_saas", default)]
    pub is_saas: Patch<bool>,
    #[serde(rename = "is_soc1", default)]
    pub is_soc1: Patch<bool>,
    #[serde(rename = "is_soc2", default)]
    pub is_soc2: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "new_appid", default)]
    pub new_appid: Patch<String>,
    #[serde(rename = "no_certifications", default)]
    pub no_certifications: Patch<bool>,
    #[serde(rename = "pervasive", default)]
    pub pervasive: Patch<bool>,
    #[serde(rename = "ports", default)]
    pub ports: Patch<Vec<String>>,
    #[serde(rename = "product_name", default)]
    pub product_name: Patch<String>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(
        rename = "risk",
        deserialize_with = "super::super::support::deserialize_i64_or_string"
    )]
    pub risk: i64,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory", default)]
    pub subcategory: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<ApplicationResponseModelTag>,
    #[serde(rename = "technology", default)]
    pub technology: Patch<String>,
    #[serde(rename = "transfers_files", default)]
    pub transfers_files: Patch<bool>,
    #[serde(rename = "tunnels_other_apps", default)]
    pub tunnels_other_apps: Patch<bool>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "base_appid",
            "can_disable",
            "category",
            "container",
            "depends_on",
            "description",
            "device",
            "evasive",
            "excessive_bandwidth_use",
            "folder",
            "functional_appids",
            "functional_type",
            "has_known_vulnerabilities",
            "id",
            "implicit_use_applications",
            "is_data_breaches",
            "is_hipaa",
            "is_ip_based_restrictions",
            "is_poor_financial_viability",
            "is_poor_terms_of_service",
            "is_saas",
            "is_soc1",
            "is_soc2",
            "name",
            "new_appid",
            "no_certifications",
            "pervasive",
            "ports",
            "product_name",
            "prone_to_misuse",
            "risk",
            "snippet",
            "subcategory",
            "tag",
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
        if !self.base_appid.is_unset() {
            map.serialize_entry("base_appid", &self.base_appid)?;
        }
        if !self.can_disable.is_unset() {
            map.serialize_entry("can_disable", &self.can_disable)?;
        }
        map.serialize_entry("category", &self.category)?;
        if !self.container.is_unset() {
            map.serialize_entry("container", &self.container)?;
        }
        if !self.depends_on.is_unset() {
            map.serialize_entry("depends_on", &self.depends_on)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.evasive.is_unset() {
            map.serialize_entry("evasive", &self.evasive)?;
        }
        if !self.excessive_bandwidth_use.is_unset() {
            map.serialize_entry("excessive_bandwidth_use", &self.excessive_bandwidth_use)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.functional_appids.is_unset() {
            map.serialize_entry("functional_appids", &self.functional_appids)?;
        }
        if !self.functional_type.is_unset() {
            map.serialize_entry("functional_type", &self.functional_type)?;
        }
        if !self.has_known_vulnerabilities.is_unset() {
            map.serialize_entry("has_known_vulnerabilities", &self.has_known_vulnerabilities)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.implicit_use_applications.is_unset() {
            map.serialize_entry("implicit_use_applications", &self.implicit_use_applications)?;
        }
        if !self.is_data_breaches.is_unset() {
            map.serialize_entry("is_data_breaches", &self.is_data_breaches)?;
        }
        if !self.is_hipaa.is_unset() {
            map.serialize_entry("is_hipaa", &self.is_hipaa)?;
        }
        if !self.is_ip_based_restrictions.is_unset() {
            map.serialize_entry("is_ip_based_restrictions", &self.is_ip_based_restrictions)?;
        }
        if !self.is_poor_financial_viability.is_unset() {
            map.serialize_entry(
                "is_poor_financial_viability",
                &self.is_poor_financial_viability,
            )?;
        }
        if !self.is_poor_terms_of_service.is_unset() {
            map.serialize_entry("is_poor_terms_of_service", &self.is_poor_terms_of_service)?;
        }
        if !self.is_saas.is_unset() {
            map.serialize_entry("is_saas", &self.is_saas)?;
        }
        if !self.is_soc1.is_unset() {
            map.serialize_entry("is_soc1", &self.is_soc1)?;
        }
        if !self.is_soc2.is_unset() {
            map.serialize_entry("is_soc2", &self.is_soc2)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.new_appid.is_unset() {
            map.serialize_entry("new_appid", &self.new_appid)?;
        }
        if !self.no_certifications.is_unset() {
            map.serialize_entry("no_certifications", &self.no_certifications)?;
        }
        if !self.pervasive.is_unset() {
            map.serialize_entry("pervasive", &self.pervasive)?;
        }
        if !self.ports.is_unset() {
            map.serialize_entry("ports", &self.ports)?;
        }
        if !self.product_name.is_unset() {
            map.serialize_entry("product_name", &self.product_name)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        map.serialize_entry("risk", &self.risk)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.subcategory.is_unset() {
            map.serialize_entry("subcategory", &self.subcategory)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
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
impl ApplicationResponseModel {
    pub fn builder() -> ApplicationResponseModelBuilder {
        <ApplicationResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationResponseModelBuilder {
    base_appid: Patch<String>,
    can_disable: Patch<bool>,
    category: Option<String>,
    container: Patch<String>,
    depends_on: Patch<Vec<String>>,
    description: Patch<String>,
    device: Patch<String>,
    evasive: Patch<bool>,
    excessive_bandwidth_use: Patch<bool>,
    folder: Patch<String>,
    functional_appids: Patch<Vec<String>>,
    functional_type: Patch<String>,
    has_known_vulnerabilities: Patch<bool>,
    id: Patch<String>,
    implicit_use_applications: Patch<Vec<String>>,
    is_data_breaches: Patch<bool>,
    is_hipaa: Patch<bool>,
    is_ip_based_restrictions: Patch<bool>,
    is_poor_financial_viability: Patch<bool>,
    is_poor_terms_of_service: Patch<bool>,
    is_saas: Patch<bool>,
    is_soc1: Patch<bool>,
    is_soc2: Patch<bool>,
    name: Option<String>,
    new_appid: Patch<String>,
    no_certifications: Patch<bool>,
    pervasive: Patch<bool>,
    ports: Patch<Vec<String>>,
    product_name: Patch<String>,
    prone_to_misuse: Patch<bool>,
    risk: Option<i64>,
    snippet: Patch<String>,
    subcategory: Patch<String>,
    tag: Patch<ApplicationResponseModelTag>,
    technology: Patch<String>,
    transfers_files: Patch<bool>,
    tunnels_other_apps: Patch<bool>,
    used_by_malware: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationResponseModelBuilder {
    pub fn base_appid(mut self, value: Patch<String>) -> Self {
        self.base_appid = value;
        self
    }
    pub fn can_disable(mut self, value: Patch<bool>) -> Self {
        self.can_disable = value;
        self
    }
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn container(mut self, value: Patch<String>) -> Self {
        self.container = value;
        self
    }
    pub fn depends_on(mut self, value: Patch<Vec<String>>) -> Self {
        self.depends_on = value;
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
    pub fn evasive(mut self, value: Patch<bool>) -> Self {
        self.evasive = value;
        self
    }
    pub fn excessive_bandwidth_use(mut self, value: Patch<bool>) -> Self {
        self.excessive_bandwidth_use = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn functional_appids(mut self, value: Patch<Vec<String>>) -> Self {
        self.functional_appids = value;
        self
    }
    pub fn functional_type(mut self, value: Patch<String>) -> Self {
        self.functional_type = value;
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
    pub fn implicit_use_applications(mut self, value: Patch<Vec<String>>) -> Self {
        self.implicit_use_applications = value;
        self
    }
    pub fn is_data_breaches(mut self, value: Patch<bool>) -> Self {
        self.is_data_breaches = value;
        self
    }
    pub fn is_hipaa(mut self, value: Patch<bool>) -> Self {
        self.is_hipaa = value;
        self
    }
    pub fn is_ip_based_restrictions(mut self, value: Patch<bool>) -> Self {
        self.is_ip_based_restrictions = value;
        self
    }
    pub fn is_poor_financial_viability(mut self, value: Patch<bool>) -> Self {
        self.is_poor_financial_viability = value;
        self
    }
    pub fn is_poor_terms_of_service(mut self, value: Patch<bool>) -> Self {
        self.is_poor_terms_of_service = value;
        self
    }
    pub fn is_saas(mut self, value: Patch<bool>) -> Self {
        self.is_saas = value;
        self
    }
    pub fn is_soc1(mut self, value: Patch<bool>) -> Self {
        self.is_soc1 = value;
        self
    }
    pub fn is_soc2(mut self, value: Patch<bool>) -> Self {
        self.is_soc2 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn new_appid(mut self, value: Patch<String>) -> Self {
        self.new_appid = value;
        self
    }
    pub fn no_certifications(mut self, value: Patch<bool>) -> Self {
        self.no_certifications = value;
        self
    }
    pub fn pervasive(mut self, value: Patch<bool>) -> Self {
        self.pervasive = value;
        self
    }
    pub fn ports(mut self, value: Patch<Vec<String>>) -> Self {
        self.ports = value;
        self
    }
    pub fn product_name(mut self, value: Patch<String>) -> Self {
        self.product_name = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: i64) -> Self {
        self.risk = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: Patch<String>) -> Self {
        self.subcategory = value;
        self
    }
    pub fn tag(mut self, value: Patch<ApplicationResponseModelTag>) -> Self {
        self.tag = value;
        self
    }
    pub fn technology(mut self, value: Patch<String>) -> Self {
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
    pub fn build(self) -> crate::Result<ApplicationResponseModel> {
        Ok(ApplicationResponseModel {
            base_appid: self.base_appid,
            can_disable: self.can_disable,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            container: self.container,
            depends_on: self.depends_on,
            description: self.description,
            device: self.device,
            evasive: self.evasive,
            excessive_bandwidth_use: self.excessive_bandwidth_use,
            folder: self.folder,
            functional_appids: self.functional_appids,
            functional_type: self.functional_type,
            has_known_vulnerabilities: self.has_known_vulnerabilities,
            id: self.id,
            implicit_use_applications: self.implicit_use_applications,
            is_data_breaches: self.is_data_breaches,
            is_hipaa: self.is_hipaa,
            is_ip_based_restrictions: self.is_ip_based_restrictions,
            is_poor_financial_viability: self.is_poor_financial_viability,
            is_poor_terms_of_service: self.is_poor_terms_of_service,
            is_saas: self.is_saas,
            is_soc1: self.is_soc1,
            is_soc2: self.is_soc2,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            new_appid: self.new_appid,
            no_certifications: self.no_certifications,
            pervasive: self.pervasive,
            ports: self.ports,
            product_name: self.product_name,
            prone_to_misuse: self.prone_to_misuse,
            risk: self
                .risk
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            subcategory: self.subcategory,
            tag: self.tag,
            technology: self.technology,
            transfers_files: self.transfers_files,
            tunnels_other_apps: self.tunnels_other_apps,
            used_by_malware: self.used_by_malware,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.application.ApplicationUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ApplicationUpdateModel {
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "evasive", default)]
    pub evasive: Patch<bool>,
    #[serde(rename = "excessive_bandwidth_use", default)]
    pub excessive_bandwidth_use: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "has_known_vulnerabilities", default)]
    pub has_known_vulnerabilities: Patch<bool>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_certifications", default)]
    pub no_certifications: Patch<bool>,
    #[serde(rename = "pervasive", default)]
    pub pervasive: Patch<bool>,
    #[serde(rename = "ports", default)]
    pub ports: Patch<Vec<String>>,
    #[serde(rename = "prone_to_misuse", default)]
    pub prone_to_misuse: Patch<bool>,
    #[serde(rename = "risk")]
    pub risk: i64,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "subcategory")]
    pub subcategory: String,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(rename = "technology")]
    pub technology: String,
    #[serde(rename = "transfers_files", default)]
    pub transfers_files: Patch<bool>,
    #[serde(rename = "tunnels_other_apps", default)]
    pub tunnels_other_apps: Patch<bool>,
    #[serde(rename = "used_by_malware", default)]
    pub used_by_malware: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ApplicationUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "category",
            "description",
            "device",
            "evasive",
            "excessive_bandwidth_use",
            "folder",
            "has_known_vulnerabilities",
            "id",
            "name",
            "no_certifications",
            "pervasive",
            "ports",
            "prone_to_misuse",
            "risk",
            "snippet",
            "subcategory",
            "tag",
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
        map.serialize_entry("category", &self.category)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.evasive.is_unset() {
            map.serialize_entry("evasive", &self.evasive)?;
        }
        if !self.excessive_bandwidth_use.is_unset() {
            map.serialize_entry("excessive_bandwidth_use", &self.excessive_bandwidth_use)?;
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
        map.serialize_entry("name", &self.name)?;
        if !self.no_certifications.is_unset() {
            map.serialize_entry("no_certifications", &self.no_certifications)?;
        }
        if !self.pervasive.is_unset() {
            map.serialize_entry("pervasive", &self.pervasive)?;
        }
        if !self.ports.is_unset() {
            map.serialize_entry("ports", &self.ports)?;
        }
        if !self.prone_to_misuse.is_unset() {
            map.serialize_entry("prone_to_misuse", &self.prone_to_misuse)?;
        }
        map.serialize_entry("risk", &self.risk)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("subcategory", &self.subcategory)?;
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        map.serialize_entry("technology", &self.technology)?;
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
impl ApplicationUpdateModel {
    pub fn builder() -> ApplicationUpdateModelBuilder {
        <ApplicationUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ApplicationUpdateModelBuilder {
    category: Option<String>,
    description: Patch<String>,
    device: Patch<String>,
    evasive: Patch<bool>,
    excessive_bandwidth_use: Patch<bool>,
    folder: Patch<String>,
    has_known_vulnerabilities: Patch<bool>,
    id: Patch<String>,
    name: Option<String>,
    no_certifications: Patch<bool>,
    pervasive: Patch<bool>,
    ports: Patch<Vec<String>>,
    prone_to_misuse: Patch<bool>,
    risk: Option<i64>,
    snippet: Patch<String>,
    subcategory: Option<String>,
    tag: Patch<Vec<String>>,
    technology: Option<String>,
    transfers_files: Patch<bool>,
    tunnels_other_apps: Patch<bool>,
    used_by_malware: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ApplicationUpdateModelBuilder {
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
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
    pub fn evasive(mut self, value: Patch<bool>) -> Self {
        self.evasive = value;
        self
    }
    pub fn excessive_bandwidth_use(mut self, value: Patch<bool>) -> Self {
        self.excessive_bandwidth_use = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn no_certifications(mut self, value: Patch<bool>) -> Self {
        self.no_certifications = value;
        self
    }
    pub fn pervasive(mut self, value: Patch<bool>) -> Self {
        self.pervasive = value;
        self
    }
    pub fn ports(mut self, value: Patch<Vec<String>>) -> Self {
        self.ports = value;
        self
    }
    pub fn prone_to_misuse(mut self, value: Patch<bool>) -> Self {
        self.prone_to_misuse = value;
        self
    }
    pub fn risk(mut self, value: i64) -> Self {
        self.risk = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn subcategory(mut self, value: String) -> Self {
        self.subcategory = Some(value);
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn technology(mut self, value: String) -> Self {
        self.technology = Some(value);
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
    pub fn build(self) -> crate::Result<ApplicationUpdateModel> {
        Ok(ApplicationUpdateModel {
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            device: self.device,
            evasive: self.evasive,
            excessive_bandwidth_use: self.excessive_bandwidth_use,
            folder: self.folder,
            has_known_vulnerabilities: self.has_known_vulnerabilities,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_certifications: self.no_certifications,
            pervasive: self.pervasive,
            ports: self.ports,
            prone_to_misuse: self.prone_to_misuse,
            risk: self
                .risk
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            subcategory: self
                .subcategory
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tag: self.tag,
            technology: self
                .technology
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            transfers_files: self.transfers_files,
            tunnels_other_apps: self.tunnels_other_apps,
            used_by_malware: self.used_by_malware,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ApplicationUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ApplicationUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApplicationUpdateModel([REDACTED])")
    }
}
