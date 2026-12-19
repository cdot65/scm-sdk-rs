//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.operations.device_operations`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.device_operations.DeviceJobDetailsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceJobDetailsModel {
    #[serde(rename = "msg")]
    pub msg: String,
    #[serde(rename = "result", default)]
    pub result: Optional<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceJobDetailsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["msg", "result"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("msg", &self.msg)?;
        if !self.result.is_unset() {
            map.serialize_entry("result", &self.result)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceJobDetailsModel {
    pub fn builder() -> DeviceJobDetailsModelBuilder {
        <DeviceJobDetailsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceJobDetailsModelBuilder {
    msg: Option<String>,
    result: Optional<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl DeviceJobDetailsModelBuilder {
    pub fn msg(mut self, value: String) -> Self {
        self.msg = Some(value);
        self
    }
    pub fn result(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.result = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceJobDetailsModel> {
        Ok(DeviceJobDetailsModel {
            msg: self
                .msg
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            result: self.result,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceJobDetailsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceJobDetailsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceJobDetailsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceJobDetailsModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.device_operations.DeviceJobRequestModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceJobRequestModel {
    #[serde(rename = "command")]
    pub command: String,
    #[serde(rename = "devices")]
    pub devices: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceJobRequestModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["command", "devices"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("command", &self.command)?;
        map.serialize_entry("devices", &self.devices)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceJobRequestModel {
    pub fn builder() -> DeviceJobRequestModelBuilder {
        <DeviceJobRequestModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceJobRequestModelBuilder {
    command: Option<String>,
    devices: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DeviceJobRequestModelBuilder {
    pub fn command(mut self, value: String) -> Self {
        self.command = Some(value);
        self
    }
    pub fn devices(mut self, value: Vec<String>) -> Self {
        self.devices = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceJobRequestModel> {
        Ok(DeviceJobRequestModel {
            command: self
                .command
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            devices: self
                .devices
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceJobRequestModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceJobRequestModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceJobRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceJobRequestModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.device_operations.DeviceJobResultModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceJobResultModel {
    #[serde(rename = "created_ts")]
    pub created_ts: String,
    #[serde(rename = "details")]
    pub details: DeviceJobDetailsModel,
    #[serde(rename = "device")]
    pub device: String,
    #[serde(rename = "state")]
    pub state: String,
    #[serde(rename = "updated_ts")]
    pub updated_ts: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceJobResultModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["created_ts", "details", "device", "state", "updated_ts"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("created_ts", &self.created_ts)?;
        map.serialize_entry("details", &self.details)?;
        map.serialize_entry("device", &self.device)?;
        map.serialize_entry("state", &self.state)?;
        map.serialize_entry("updated_ts", &self.updated_ts)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceJobResultModel {
    pub fn builder() -> DeviceJobResultModelBuilder {
        <DeviceJobResultModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceJobResultModelBuilder {
    created_ts: Option<String>,
    details: Option<DeviceJobDetailsModel>,
    device: Option<String>,
    state: Option<String>,
    updated_ts: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceJobResultModelBuilder {
    pub fn created_ts(mut self, value: String) -> Self {
        self.created_ts = Some(value);
        self
    }
    pub fn details(mut self, value: DeviceJobDetailsModel) -> Self {
        self.details = Some(value);
        self
    }
    pub fn device(mut self, value: String) -> Self {
        self.device = Some(value);
        self
    }
    pub fn state(mut self, value: String) -> Self {
        self.state = Some(value);
        self
    }
    pub fn updated_ts(mut self, value: String) -> Self {
        self.updated_ts = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceJobResultModel> {
        Ok(DeviceJobResultModel {
            created_ts: self
                .created_ts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            details: self
                .details
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device: self
                .device
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_ts: self
                .updated_ts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceJobResultModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceJobResultModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceJobResultModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceJobResultModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.device_operations.DeviceJobStatusModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceJobStatusModel {
    #[serde(rename = "jobId")]
    pub job_id: String,
    #[serde(rename = "progress")]
    pub progress: i64,
    #[serde(rename = "request")]
    pub request: DeviceJobRequestModel,
    #[serde(rename = "results", default)]
    pub results: Optional<Vec<DeviceJobResultModel>>,
    #[serde(rename = "state")]
    pub state: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceJobStatusModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["jobId", "progress", "request", "results", "state"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("jobId", &self.job_id)?;
        map.serialize_entry("progress", &self.progress)?;
        map.serialize_entry("request", &self.request)?;
        if !self.results.is_unset() {
            map.serialize_entry("results", &self.results)?;
        }
        map.serialize_entry("state", &self.state)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceJobStatusModel {
    pub fn builder() -> DeviceJobStatusModelBuilder {
        <DeviceJobStatusModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceJobStatusModelBuilder {
    job_id: Option<String>,
    progress: Option<i64>,
    request: Option<DeviceJobRequestModel>,
    results: Optional<Vec<DeviceJobResultModel>>,
    state: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceJobStatusModelBuilder {
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn progress(mut self, value: i64) -> Self {
        self.progress = Some(value);
        self
    }
    pub fn request(mut self, value: DeviceJobRequestModel) -> Self {
        self.request = Some(value);
        self
    }
    pub fn results(mut self, value: Optional<Vec<DeviceJobResultModel>>) -> Self {
        self.results = value;
        self
    }
    pub fn state(mut self, value: String) -> Self {
        self.state = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceJobStatusModel> {
        Ok(DeviceJobStatusModel {
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            progress: self
                .progress
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            request: self
                .request
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            results: self.results,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceJobStatusModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceJobStatusModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceJobStatusModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceJobStatusModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.device_operations.DeviceOperationsRequestModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceOperationsRequestModel {
    #[serde(rename = "devices")]
    pub devices: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceOperationsRequestModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["devices"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("devices", &self.devices)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceOperationsRequestModel {
    pub fn builder() -> DeviceOperationsRequestModelBuilder {
        <DeviceOperationsRequestModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceOperationsRequestModelBuilder {
    devices: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DeviceOperationsRequestModelBuilder {
    pub fn devices(mut self, value: Vec<String>) -> Self {
        self.devices = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceOperationsRequestModel> {
        Ok(DeviceOperationsRequestModel {
            devices: self
                .devices
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceOperationsRequestModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceOperationsRequestModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceOperationsRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceOperationsRequestModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.device_operations.JobCreatedModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobCreatedModel {
    #[serde(rename = "job_id")]
    pub job_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobCreatedModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["job_id"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("job_id", &self.job_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobCreatedModel {
    pub fn builder() -> JobCreatedModelBuilder {
        <JobCreatedModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct JobCreatedModelBuilder {
    job_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl JobCreatedModelBuilder {
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobCreatedModel> {
        Ok(JobCreatedModel {
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for JobCreatedModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreatedModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobCreatedModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreatedModel([REDACTED])")
    }
}
