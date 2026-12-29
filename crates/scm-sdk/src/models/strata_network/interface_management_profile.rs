//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.interface_management_profile`).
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
pub struct InterfaceManagementProfilePermittedIp {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InterfaceManagementProfilePermittedIp {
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
impl InterfaceManagementProfilePermittedIp {
    pub fn builder() -> InterfaceManagementProfilePermittedIpBuilder {
        <InterfaceManagementProfilePermittedIpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InterfaceManagementProfilePermittedIpBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl InterfaceManagementProfilePermittedIpBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InterfaceManagementProfilePermittedIp> {
        Ok(InterfaceManagementProfilePermittedIp {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InterfaceManagementProfilePermittedIpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfilePermittedIpBuilder([REDACTED])")
    }
}
impl fmt::Debug for InterfaceManagementProfilePermittedIp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfilePermittedIp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.interface_management_profile.InterfaceManagementProfileBaseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InterfaceManagementProfileBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "http", default)]
    pub http: Patch<bool>,
    #[serde(rename = "http_ocsp", default)]
    pub http_ocsp: Patch<bool>,
    #[serde(rename = "https", default)]
    pub https: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "permitted_ip", default)]
    pub permitted_ip: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    #[serde(rename = "ping", default)]
    pub ping: Patch<bool>,
    #[serde(rename = "response_pages", default)]
    pub response_pages: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "snmp", default)]
    pub snmp: Patch<bool>,
    #[serde(rename = "ssh", default)]
    pub ssh: Patch<bool>,
    #[serde(rename = "telnet", default)]
    pub telnet: Patch<bool>,
    #[serde(rename = "userid_service", default)]
    pub userid_service: Patch<bool>,
    #[serde(rename = "userid_syslog_listener_ssl", default)]
    pub userid_syslog_listener_ssl: Patch<bool>,
    #[serde(rename = "userid_syslog_listener_udp", default)]
    pub userid_syslog_listener_udp: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InterfaceManagementProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "http",
            "http_ocsp",
            "https",
            "name",
            "permitted_ip",
            "ping",
            "response_pages",
            "snippet",
            "snmp",
            "ssh",
            "telnet",
            "userid_service",
            "userid_syslog_listener_ssl",
            "userid_syslog_listener_udp",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.http.is_unset() {
            map.serialize_entry("http", &self.http)?;
        }
        if !self.http_ocsp.is_unset() {
            map.serialize_entry("http_ocsp", &self.http_ocsp)?;
        }
        if !self.https.is_unset() {
            map.serialize_entry("https", &self.https)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.permitted_ip.is_unset() {
            map.serialize_entry("permitted_ip", &self.permitted_ip)?;
        }
        if !self.ping.is_unset() {
            map.serialize_entry("ping", &self.ping)?;
        }
        if !self.response_pages.is_unset() {
            map.serialize_entry("response_pages", &self.response_pages)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.snmp.is_unset() {
            map.serialize_entry("snmp", &self.snmp)?;
        }
        if !self.ssh.is_unset() {
            map.serialize_entry("ssh", &self.ssh)?;
        }
        if !self.telnet.is_unset() {
            map.serialize_entry("telnet", &self.telnet)?;
        }
        if !self.userid_service.is_unset() {
            map.serialize_entry("userid_service", &self.userid_service)?;
        }
        if !self.userid_syslog_listener_ssl.is_unset() {
            map.serialize_entry(
                "userid_syslog_listener_ssl",
                &self.userid_syslog_listener_ssl,
            )?;
        }
        if !self.userid_syslog_listener_udp.is_unset() {
            map.serialize_entry(
                "userid_syslog_listener_udp",
                &self.userid_syslog_listener_udp,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InterfaceManagementProfileBaseModel {
    pub fn builder() -> InterfaceManagementProfileBaseModelBuilder {
        <InterfaceManagementProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InterfaceManagementProfileBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    http: Patch<bool>,
    http_ocsp: Patch<bool>,
    https: Patch<bool>,
    name: Option<String>,
    permitted_ip: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    ping: Patch<bool>,
    response_pages: Patch<bool>,
    snippet: Patch<String>,
    snmp: Patch<bool>,
    ssh: Patch<bool>,
    telnet: Patch<bool>,
    userid_service: Patch<bool>,
    userid_syslog_listener_ssl: Patch<bool>,
    userid_syslog_listener_udp: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl InterfaceManagementProfileBaseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn http(mut self, value: Patch<bool>) -> Self {
        self.http = value;
        self
    }
    pub fn http_ocsp(mut self, value: Patch<bool>) -> Self {
        self.http_ocsp = value;
        self
    }
    pub fn https(mut self, value: Patch<bool>) -> Self {
        self.https = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn permitted_ip(
        mut self,
        value: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    ) -> Self {
        self.permitted_ip = value;
        self
    }
    pub fn ping(mut self, value: Patch<bool>) -> Self {
        self.ping = value;
        self
    }
    pub fn response_pages(mut self, value: Patch<bool>) -> Self {
        self.response_pages = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn snmp(mut self, value: Patch<bool>) -> Self {
        self.snmp = value;
        self
    }
    pub fn ssh(mut self, value: Patch<bool>) -> Self {
        self.ssh = value;
        self
    }
    pub fn telnet(mut self, value: Patch<bool>) -> Self {
        self.telnet = value;
        self
    }
    pub fn userid_service(mut self, value: Patch<bool>) -> Self {
        self.userid_service = value;
        self
    }
    pub fn userid_syslog_listener_ssl(mut self, value: Patch<bool>) -> Self {
        self.userid_syslog_listener_ssl = value;
        self
    }
    pub fn userid_syslog_listener_udp(mut self, value: Patch<bool>) -> Self {
        self.userid_syslog_listener_udp = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InterfaceManagementProfileBaseModel> {
        Ok(InterfaceManagementProfileBaseModel {
            device: self.device,
            folder: self.folder,
            http: self.http,
            http_ocsp: self.http_ocsp,
            https: self.https,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            permitted_ip: self.permitted_ip,
            ping: self.ping,
            response_pages: self.response_pages,
            snippet: self.snippet,
            snmp: self.snmp,
            ssh: self.ssh,
            telnet: self.telnet,
            userid_service: self.userid_service,
            userid_syslog_listener_ssl: self.userid_syslog_listener_ssl,
            userid_syslog_listener_udp: self.userid_syslog_listener_udp,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InterfaceManagementProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InterfaceManagementProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.interface_management_profile.InterfaceManagementProfileCreateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InterfaceManagementProfileCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "http", default)]
    pub http: Patch<bool>,
    #[serde(rename = "http_ocsp", default)]
    pub http_ocsp: Patch<bool>,
    #[serde(rename = "https", default)]
    pub https: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "permitted_ip", default)]
    pub permitted_ip: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    #[serde(rename = "ping", default)]
    pub ping: Patch<bool>,
    #[serde(rename = "response_pages", default)]
    pub response_pages: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "snmp", default)]
    pub snmp: Patch<bool>,
    #[serde(rename = "ssh", default)]
    pub ssh: Patch<bool>,
    #[serde(rename = "telnet", default)]
    pub telnet: Patch<bool>,
    #[serde(rename = "userid_service", default)]
    pub userid_service: Patch<bool>,
    #[serde(rename = "userid_syslog_listener_ssl", default)]
    pub userid_syslog_listener_ssl: Patch<bool>,
    #[serde(rename = "userid_syslog_listener_udp", default)]
    pub userid_syslog_listener_udp: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InterfaceManagementProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "http",
            "http_ocsp",
            "https",
            "name",
            "permitted_ip",
            "ping",
            "response_pages",
            "snippet",
            "snmp",
            "ssh",
            "telnet",
            "userid_service",
            "userid_syslog_listener_ssl",
            "userid_syslog_listener_udp",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.http.is_unset() {
            map.serialize_entry("http", &self.http)?;
        }
        if !self.http_ocsp.is_unset() {
            map.serialize_entry("http_ocsp", &self.http_ocsp)?;
        }
        if !self.https.is_unset() {
            map.serialize_entry("https", &self.https)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.permitted_ip.is_unset() {
            map.serialize_entry("permitted_ip", &self.permitted_ip)?;
        }
        if !self.ping.is_unset() {
            map.serialize_entry("ping", &self.ping)?;
        }
        if !self.response_pages.is_unset() {
            map.serialize_entry("response_pages", &self.response_pages)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.snmp.is_unset() {
            map.serialize_entry("snmp", &self.snmp)?;
        }
        if !self.ssh.is_unset() {
            map.serialize_entry("ssh", &self.ssh)?;
        }
        if !self.telnet.is_unset() {
            map.serialize_entry("telnet", &self.telnet)?;
        }
        if !self.userid_service.is_unset() {
            map.serialize_entry("userid_service", &self.userid_service)?;
        }
        if !self.userid_syslog_listener_ssl.is_unset() {
            map.serialize_entry(
                "userid_syslog_listener_ssl",
                &self.userid_syslog_listener_ssl,
            )?;
        }
        if !self.userid_syslog_listener_udp.is_unset() {
            map.serialize_entry(
                "userid_syslog_listener_udp",
                &self.userid_syslog_listener_udp,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InterfaceManagementProfileCreateModel {
    pub fn builder() -> InterfaceManagementProfileCreateModelBuilder {
        <InterfaceManagementProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InterfaceManagementProfileCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    http: Patch<bool>,
    http_ocsp: Patch<bool>,
    https: Patch<bool>,
    name: Option<String>,
    permitted_ip: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    ping: Patch<bool>,
    response_pages: Patch<bool>,
    snippet: Patch<String>,
    snmp: Patch<bool>,
    ssh: Patch<bool>,
    telnet: Patch<bool>,
    userid_service: Patch<bool>,
    userid_syslog_listener_ssl: Patch<bool>,
    userid_syslog_listener_udp: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl InterfaceManagementProfileCreateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn http(mut self, value: Patch<bool>) -> Self {
        self.http = value;
        self
    }
    pub fn http_ocsp(mut self, value: Patch<bool>) -> Self {
        self.http_ocsp = value;
        self
    }
    pub fn https(mut self, value: Patch<bool>) -> Self {
        self.https = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn permitted_ip(
        mut self,
        value: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    ) -> Self {
        self.permitted_ip = value;
        self
    }
    pub fn ping(mut self, value: Patch<bool>) -> Self {
        self.ping = value;
        self
    }
    pub fn response_pages(mut self, value: Patch<bool>) -> Self {
        self.response_pages = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn snmp(mut self, value: Patch<bool>) -> Self {
        self.snmp = value;
        self
    }
    pub fn ssh(mut self, value: Patch<bool>) -> Self {
        self.ssh = value;
        self
    }
    pub fn telnet(mut self, value: Patch<bool>) -> Self {
        self.telnet = value;
        self
    }
    pub fn userid_service(mut self, value: Patch<bool>) -> Self {
        self.userid_service = value;
        self
    }
    pub fn userid_syslog_listener_ssl(mut self, value: Patch<bool>) -> Self {
        self.userid_syslog_listener_ssl = value;
        self
    }
    pub fn userid_syslog_listener_udp(mut self, value: Patch<bool>) -> Self {
        self.userid_syslog_listener_udp = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InterfaceManagementProfileCreateModel> {
        Ok(InterfaceManagementProfileCreateModel {
            device: self.device,
            folder: self.folder,
            http: self.http,
            http_ocsp: self.http_ocsp,
            https: self.https,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            permitted_ip: self.permitted_ip,
            ping: self.ping,
            response_pages: self.response_pages,
            snippet: self.snippet,
            snmp: self.snmp,
            ssh: self.ssh,
            telnet: self.telnet,
            userid_service: self.userid_service,
            userid_syslog_listener_ssl: self.userid_syslog_listener_ssl,
            userid_syslog_listener_udp: self.userid_syslog_listener_udp,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InterfaceManagementProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InterfaceManagementProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.interface_management_profile.InterfaceManagementProfileResponseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InterfaceManagementProfileResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "http", default)]
    pub http: Patch<bool>,
    #[serde(rename = "http_ocsp", default)]
    pub http_ocsp: Patch<bool>,
    #[serde(rename = "https", default)]
    pub https: Patch<bool>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "permitted_ip", default)]
    pub permitted_ip: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    #[serde(rename = "ping", default)]
    pub ping: Patch<bool>,
    #[serde(rename = "response_pages", default)]
    pub response_pages: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "snmp", default)]
    pub snmp: Patch<bool>,
    #[serde(rename = "ssh", default)]
    pub ssh: Patch<bool>,
    #[serde(rename = "telnet", default)]
    pub telnet: Patch<bool>,
    #[serde(rename = "userid_service", default)]
    pub userid_service: Patch<bool>,
    #[serde(rename = "userid_syslog_listener_ssl", default)]
    pub userid_syslog_listener_ssl: Patch<bool>,
    #[serde(rename = "userid_syslog_listener_udp", default)]
    pub userid_syslog_listener_udp: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InterfaceManagementProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "http",
            "http_ocsp",
            "https",
            "id",
            "name",
            "permitted_ip",
            "ping",
            "response_pages",
            "snippet",
            "snmp",
            "ssh",
            "telnet",
            "userid_service",
            "userid_syslog_listener_ssl",
            "userid_syslog_listener_udp",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.http.is_unset() {
            map.serialize_entry("http", &self.http)?;
        }
        if !self.http_ocsp.is_unset() {
            map.serialize_entry("http_ocsp", &self.http_ocsp)?;
        }
        if !self.https.is_unset() {
            map.serialize_entry("https", &self.https)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.permitted_ip.is_unset() {
            map.serialize_entry("permitted_ip", &self.permitted_ip)?;
        }
        if !self.ping.is_unset() {
            map.serialize_entry("ping", &self.ping)?;
        }
        if !self.response_pages.is_unset() {
            map.serialize_entry("response_pages", &self.response_pages)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.snmp.is_unset() {
            map.serialize_entry("snmp", &self.snmp)?;
        }
        if !self.ssh.is_unset() {
            map.serialize_entry("ssh", &self.ssh)?;
        }
        if !self.telnet.is_unset() {
            map.serialize_entry("telnet", &self.telnet)?;
        }
        if !self.userid_service.is_unset() {
            map.serialize_entry("userid_service", &self.userid_service)?;
        }
        if !self.userid_syslog_listener_ssl.is_unset() {
            map.serialize_entry(
                "userid_syslog_listener_ssl",
                &self.userid_syslog_listener_ssl,
            )?;
        }
        if !self.userid_syslog_listener_udp.is_unset() {
            map.serialize_entry(
                "userid_syslog_listener_udp",
                &self.userid_syslog_listener_udp,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InterfaceManagementProfileResponseModel {
    pub fn builder() -> InterfaceManagementProfileResponseModelBuilder {
        <InterfaceManagementProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InterfaceManagementProfileResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    http: Patch<bool>,
    http_ocsp: Patch<bool>,
    https: Patch<bool>,
    id: Option<String>,
    name: Option<String>,
    permitted_ip: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    ping: Patch<bool>,
    response_pages: Patch<bool>,
    snippet: Patch<String>,
    snmp: Patch<bool>,
    ssh: Patch<bool>,
    telnet: Patch<bool>,
    userid_service: Patch<bool>,
    userid_syslog_listener_ssl: Patch<bool>,
    userid_syslog_listener_udp: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl InterfaceManagementProfileResponseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn http(mut self, value: Patch<bool>) -> Self {
        self.http = value;
        self
    }
    pub fn http_ocsp(mut self, value: Patch<bool>) -> Self {
        self.http_ocsp = value;
        self
    }
    pub fn https(mut self, value: Patch<bool>) -> Self {
        self.https = value;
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
    pub fn permitted_ip(
        mut self,
        value: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    ) -> Self {
        self.permitted_ip = value;
        self
    }
    pub fn ping(mut self, value: Patch<bool>) -> Self {
        self.ping = value;
        self
    }
    pub fn response_pages(mut self, value: Patch<bool>) -> Self {
        self.response_pages = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn snmp(mut self, value: Patch<bool>) -> Self {
        self.snmp = value;
        self
    }
    pub fn ssh(mut self, value: Patch<bool>) -> Self {
        self.ssh = value;
        self
    }
    pub fn telnet(mut self, value: Patch<bool>) -> Self {
        self.telnet = value;
        self
    }
    pub fn userid_service(mut self, value: Patch<bool>) -> Self {
        self.userid_service = value;
        self
    }
    pub fn userid_syslog_listener_ssl(mut self, value: Patch<bool>) -> Self {
        self.userid_syslog_listener_ssl = value;
        self
    }
    pub fn userid_syslog_listener_udp(mut self, value: Patch<bool>) -> Self {
        self.userid_syslog_listener_udp = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InterfaceManagementProfileResponseModel> {
        Ok(InterfaceManagementProfileResponseModel {
            device: self.device,
            folder: self.folder,
            http: self.http,
            http_ocsp: self.http_ocsp,
            https: self.https,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            permitted_ip: self.permitted_ip,
            ping: self.ping,
            response_pages: self.response_pages,
            snippet: self.snippet,
            snmp: self.snmp,
            ssh: self.ssh,
            telnet: self.telnet,
            userid_service: self.userid_service,
            userid_syslog_listener_ssl: self.userid_syslog_listener_ssl,
            userid_syslog_listener_udp: self.userid_syslog_listener_udp,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InterfaceManagementProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InterfaceManagementProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.interface_management_profile.InterfaceManagementProfileUpdateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InterfaceManagementProfileUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "http", default)]
    pub http: Patch<bool>,
    #[serde(rename = "http_ocsp", default)]
    pub http_ocsp: Patch<bool>,
    #[serde(rename = "https", default)]
    pub https: Patch<bool>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "permitted_ip", default)]
    pub permitted_ip: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    #[serde(rename = "ping", default)]
    pub ping: Patch<bool>,
    #[serde(rename = "response_pages", default)]
    pub response_pages: Patch<bool>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "snmp", default)]
    pub snmp: Patch<bool>,
    #[serde(rename = "ssh", default)]
    pub ssh: Patch<bool>,
    #[serde(rename = "telnet", default)]
    pub telnet: Patch<bool>,
    #[serde(rename = "userid_service", default)]
    pub userid_service: Patch<bool>,
    #[serde(rename = "userid_syslog_listener_ssl", default)]
    pub userid_syslog_listener_ssl: Patch<bool>,
    #[serde(rename = "userid_syslog_listener_udp", default)]
    pub userid_syslog_listener_udp: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InterfaceManagementProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "http",
            "http_ocsp",
            "https",
            "id",
            "name",
            "permitted_ip",
            "ping",
            "response_pages",
            "snippet",
            "snmp",
            "ssh",
            "telnet",
            "userid_service",
            "userid_syslog_listener_ssl",
            "userid_syslog_listener_udp",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.http.is_unset() {
            map.serialize_entry("http", &self.http)?;
        }
        if !self.http_ocsp.is_unset() {
            map.serialize_entry("http_ocsp", &self.http_ocsp)?;
        }
        if !self.https.is_unset() {
            map.serialize_entry("https", &self.https)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.permitted_ip.is_unset() {
            map.serialize_entry("permitted_ip", &self.permitted_ip)?;
        }
        if !self.ping.is_unset() {
            map.serialize_entry("ping", &self.ping)?;
        }
        if !self.response_pages.is_unset() {
            map.serialize_entry("response_pages", &self.response_pages)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.snmp.is_unset() {
            map.serialize_entry("snmp", &self.snmp)?;
        }
        if !self.ssh.is_unset() {
            map.serialize_entry("ssh", &self.ssh)?;
        }
        if !self.telnet.is_unset() {
            map.serialize_entry("telnet", &self.telnet)?;
        }
        if !self.userid_service.is_unset() {
            map.serialize_entry("userid_service", &self.userid_service)?;
        }
        if !self.userid_syslog_listener_ssl.is_unset() {
            map.serialize_entry(
                "userid_syslog_listener_ssl",
                &self.userid_syslog_listener_ssl,
            )?;
        }
        if !self.userid_syslog_listener_udp.is_unset() {
            map.serialize_entry(
                "userid_syslog_listener_udp",
                &self.userid_syslog_listener_udp,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InterfaceManagementProfileUpdateModel {
    pub fn builder() -> InterfaceManagementProfileUpdateModelBuilder {
        <InterfaceManagementProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InterfaceManagementProfileUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    http: Patch<bool>,
    http_ocsp: Patch<bool>,
    https: Patch<bool>,
    id: Option<String>,
    name: Option<String>,
    permitted_ip: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    ping: Patch<bool>,
    response_pages: Patch<bool>,
    snippet: Patch<String>,
    snmp: Patch<bool>,
    ssh: Patch<bool>,
    telnet: Patch<bool>,
    userid_service: Patch<bool>,
    userid_syslog_listener_ssl: Patch<bool>,
    userid_syslog_listener_udp: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl InterfaceManagementProfileUpdateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn http(mut self, value: Patch<bool>) -> Self {
        self.http = value;
        self
    }
    pub fn http_ocsp(mut self, value: Patch<bool>) -> Self {
        self.http_ocsp = value;
        self
    }
    pub fn https(mut self, value: Patch<bool>) -> Self {
        self.https = value;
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
    pub fn permitted_ip(
        mut self,
        value: Patch<Vec<InterfaceManagementProfilePermittedIp>>,
    ) -> Self {
        self.permitted_ip = value;
        self
    }
    pub fn ping(mut self, value: Patch<bool>) -> Self {
        self.ping = value;
        self
    }
    pub fn response_pages(mut self, value: Patch<bool>) -> Self {
        self.response_pages = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn snmp(mut self, value: Patch<bool>) -> Self {
        self.snmp = value;
        self
    }
    pub fn ssh(mut self, value: Patch<bool>) -> Self {
        self.ssh = value;
        self
    }
    pub fn telnet(mut self, value: Patch<bool>) -> Self {
        self.telnet = value;
        self
    }
    pub fn userid_service(mut self, value: Patch<bool>) -> Self {
        self.userid_service = value;
        self
    }
    pub fn userid_syslog_listener_ssl(mut self, value: Patch<bool>) -> Self {
        self.userid_syslog_listener_ssl = value;
        self
    }
    pub fn userid_syslog_listener_udp(mut self, value: Patch<bool>) -> Self {
        self.userid_syslog_listener_udp = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InterfaceManagementProfileUpdateModel> {
        Ok(InterfaceManagementProfileUpdateModel {
            device: self.device,
            folder: self.folder,
            http: self.http,
            http_ocsp: self.http_ocsp,
            https: self.https,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            permitted_ip: self.permitted_ip,
            ping: self.ping,
            response_pages: self.response_pages,
            snippet: self.snippet,
            snmp: self.snmp,
            ssh: self.ssh,
            telnet: self.telnet,
            userid_service: self.userid_service,
            userid_syslog_listener_ssl: self.userid_syslog_listener_ssl,
            userid_syslog_listener_udp: self.userid_syslog_listener_udp,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InterfaceManagementProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InterfaceManagementProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceManagementProfileUpdateModel([REDACTED])")
    }
}
