//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.operations.jobs`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.jobs.JobDetails`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobDetails {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "errors", default)]
    pub errors: Optional<Vec<String>>,
    #[serde(rename = "info", default)]
    pub info: Optional<Vec<String>>,
    #[serde(rename = "warnings", default)]
    pub warnings: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "errors", "info", "warnings"];
        if self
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
        if !self.errors.is_unset() {
            map.serialize_entry("errors", &self.errors)?;
        }
        if !self.info.is_unset() {
            map.serialize_entry("info", &self.info)?;
        }
        if !self.warnings.is_unset() {
            map.serialize_entry("warnings", &self.warnings)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobDetails {
    pub fn builder() -> JobDetailsBuilder {
        <JobDetailsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct JobDetailsBuilder {
    description: Patch<String>,
    errors: Optional<Vec<String>>,
    info: Optional<Vec<String>>,
    warnings: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl JobDetailsBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn errors(mut self, value: Optional<Vec<String>>) -> Self {
        self.errors = value;
        self
    }
    pub fn info(mut self, value: Optional<Vec<String>>) -> Self {
        self.info = value;
        self
    }
    pub fn warnings(mut self, value: Optional<Vec<String>>) -> Self {
        self.warnings = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobDetails> {
        Ok(JobDetails {
            description: self.description,
            errors: self.errors,
            info: self.info,
            warnings: self.warnings,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for JobDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobDetails([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.jobs.JobListItem`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobListItem {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "device_name", default)]
    pub device_name: Optional<String>,
    #[serde(rename = "end_ts", default)]
    pub end_ts: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "job_result")]
    pub job_result: String,
    #[serde(rename = "job_status")]
    pub job_status: String,
    #[serde(rename = "job_type")]
    pub job_type: String,
    #[serde(rename = "parent_id")]
    pub parent_id: String,
    #[serde(rename = "percent", default)]
    pub percent: Optional<String>,
    #[serde(rename = "result_str")]
    pub result_str: String,
    #[serde(rename = "start_ts")]
    pub start_ts: String,
    #[serde(rename = "status_str")]
    pub status_str: String,
    #[serde(rename = "summary", default)]
    pub summary: Optional<String>,
    #[serde(rename = "type_str")]
    pub type_str: String,
    #[serde(rename = "uname")]
    pub uname: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device_name",
            "end_ts",
            "id",
            "job_result",
            "job_status",
            "job_type",
            "parent_id",
            "percent",
            "result_str",
            "start_ts",
            "status_str",
            "summary",
            "type_str",
            "uname",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device_name.is_unset() {
            map.serialize_entry("device_name", &self.device_name)?;
        }
        if !self.end_ts.is_unset() {
            map.serialize_entry("end_ts", &self.end_ts)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("job_result", &self.job_result)?;
        map.serialize_entry("job_status", &self.job_status)?;
        map.serialize_entry("job_type", &self.job_type)?;
        map.serialize_entry("parent_id", &self.parent_id)?;
        if !self.percent.is_unset() {
            map.serialize_entry("percent", &self.percent)?;
        }
        map.serialize_entry("result_str", &self.result_str)?;
        map.serialize_entry("start_ts", &self.start_ts)?;
        map.serialize_entry("status_str", &self.status_str)?;
        if !self.summary.is_unset() {
            map.serialize_entry("summary", &self.summary)?;
        }
        map.serialize_entry("type_str", &self.type_str)?;
        map.serialize_entry("uname", &self.uname)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobListItem {
    pub fn builder() -> JobListItemBuilder {
        <JobListItemBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct JobListItemBuilder {
    description: Optional<String>,
    device_name: Optional<String>,
    end_ts: Patch<String>,
    id: Option<String>,
    job_result: Option<String>,
    job_status: Option<String>,
    job_type: Option<String>,
    parent_id: Option<String>,
    percent: Optional<String>,
    result_str: Option<String>,
    start_ts: Option<String>,
    status_str: Option<String>,
    summary: Optional<String>,
    type_str: Option<String>,
    uname: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl JobListItemBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device_name(mut self, value: Optional<String>) -> Self {
        self.device_name = value;
        self
    }
    pub fn end_ts(mut self, value: Patch<String>) -> Self {
        self.end_ts = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn job_result(mut self, value: String) -> Self {
        self.job_result = Some(value);
        self
    }
    pub fn job_status(mut self, value: String) -> Self {
        self.job_status = Some(value);
        self
    }
    pub fn job_type(mut self, value: String) -> Self {
        self.job_type = Some(value);
        self
    }
    pub fn parent_id(mut self, value: String) -> Self {
        self.parent_id = Some(value);
        self
    }
    pub fn percent(mut self, value: Optional<String>) -> Self {
        self.percent = value;
        self
    }
    pub fn result_str(mut self, value: String) -> Self {
        self.result_str = Some(value);
        self
    }
    pub fn start_ts(mut self, value: String) -> Self {
        self.start_ts = Some(value);
        self
    }
    pub fn status_str(mut self, value: String) -> Self {
        self.status_str = Some(value);
        self
    }
    pub fn summary(mut self, value: Optional<String>) -> Self {
        self.summary = value;
        self
    }
    pub fn type_str(mut self, value: String) -> Self {
        self.type_str = Some(value);
        self
    }
    pub fn uname(mut self, value: String) -> Self {
        self.uname = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobListItem> {
        Ok(JobListItem {
            description: self.description,
            device_name: self.device_name,
            end_ts: self.end_ts,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_result: self
                .job_result
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_status: self
                .job_status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_type: self
                .job_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_id: self
                .parent_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            percent: self.percent,
            result_str: self
                .result_str
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            start_ts: self
                .start_ts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status_str: self
                .status_str
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            summary: self.summary,
            type_str: self
                .type_str
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uname: self
                .uname
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for JobListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobListItem([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.jobs.JobListResponse`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobListResponse {
    #[serde(rename = "data")]
    pub data: Vec<JobListItem>,
    #[serde(rename = "limit")]
    pub limit: i64,
    #[serde(rename = "offset")]
    pub offset: i64,
    #[serde(rename = "total")]
    pub total: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobListResponse {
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
        map.serialize_entry("limit", &self.limit)?;
        map.serialize_entry("offset", &self.offset)?;
        map.serialize_entry("total", &self.total)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobListResponse {
    pub fn builder() -> JobListResponseBuilder {
        <JobListResponseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct JobListResponseBuilder {
    data: Option<Vec<JobListItem>>,
    limit: Option<i64>,
    offset: Option<i64>,
    total: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl JobListResponseBuilder {
    pub fn data(mut self, value: Vec<JobListItem>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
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
    pub fn build(self) -> crate::Result<JobListResponse> {
        Ok(JobListResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            limit: self
                .limit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            offset: self
                .offset
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for JobListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobListResponse([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.jobs.JobStatusData`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobStatusData {
    #[serde(rename = "cfg_id", default)]
    pub cfg_id: Optional<String>,
    #[serde(rename = "details")]
    pub details: String,
    #[serde(rename = "dev_serial", default)]
    pub dev_serial: Optional<String>,
    #[serde(rename = "dev_uuid", default)]
    pub dev_uuid: Optional<String>,
    #[serde(rename = "device_name", default)]
    pub device_name: Optional<String>,
    #[serde(rename = "device_type", default)]
    pub device_type: Optional<String>,
    #[serde(rename = "end_ts", default)]
    pub end_ts: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "insert_ts")]
    pub insert_ts: String,
    #[serde(rename = "job_result")]
    pub job_result: String,
    #[serde(rename = "job_status")]
    pub job_status: String,
    #[serde(rename = "job_type")]
    pub job_type: String,
    #[serde(rename = "last_update")]
    pub last_update: String,
    #[serde(rename = "opaque_int", default)]
    pub opaque_int: Optional<String>,
    #[serde(rename = "opaque_str", default)]
    pub opaque_str: Optional<String>,
    #[serde(rename = "owner")]
    pub owner: String,
    #[serde(rename = "parent_id", default)]
    pub parent_id: Optional<String>,
    #[serde(rename = "percent")]
    pub percent: String,
    #[serde(rename = "result_i")]
    pub result_i: String,
    #[serde(rename = "result_str")]
    pub result_str: String,
    #[serde(rename = "session_id", default)]
    pub session_id: Optional<String>,
    #[serde(rename = "start_ts")]
    pub start_ts: String,
    #[serde(rename = "status_i")]
    pub status_i: String,
    #[serde(rename = "status_str")]
    pub status_str: String,
    #[serde(rename = "summary", default)]
    pub summary: Optional<String>,
    #[serde(rename = "type_i")]
    pub type_i: String,
    #[serde(rename = "type_str")]
    pub type_str: String,
    #[serde(rename = "uname")]
    pub uname: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobStatusData {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cfg_id",
            "details",
            "dev_serial",
            "dev_uuid",
            "device_name",
            "device_type",
            "end_ts",
            "id",
            "insert_ts",
            "job_result",
            "job_status",
            "job_type",
            "last_update",
            "opaque_int",
            "opaque_str",
            "owner",
            "parent_id",
            "percent",
            "result_i",
            "result_str",
            "session_id",
            "start_ts",
            "status_i",
            "status_str",
            "summary",
            "type_i",
            "type_str",
            "uname",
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
        if !self.cfg_id.is_unset() {
            map.serialize_entry("cfg_id", &self.cfg_id)?;
        }
        map.serialize_entry("details", &self.details)?;
        if !self.dev_serial.is_unset() {
            map.serialize_entry("dev_serial", &self.dev_serial)?;
        }
        if !self.dev_uuid.is_unset() {
            map.serialize_entry("dev_uuid", &self.dev_uuid)?;
        }
        if !self.device_name.is_unset() {
            map.serialize_entry("device_name", &self.device_name)?;
        }
        if !self.device_type.is_unset() {
            map.serialize_entry("device_type", &self.device_type)?;
        }
        if !self.end_ts.is_unset() {
            map.serialize_entry("end_ts", &self.end_ts)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("insert_ts", &self.insert_ts)?;
        map.serialize_entry("job_result", &self.job_result)?;
        map.serialize_entry("job_status", &self.job_status)?;
        map.serialize_entry("job_type", &self.job_type)?;
        map.serialize_entry("last_update", &self.last_update)?;
        if !self.opaque_int.is_unset() {
            map.serialize_entry("opaque_int", &self.opaque_int)?;
        }
        if !self.opaque_str.is_unset() {
            map.serialize_entry("opaque_str", &self.opaque_str)?;
        }
        map.serialize_entry("owner", &self.owner)?;
        if !self.parent_id.is_unset() {
            map.serialize_entry("parent_id", &self.parent_id)?;
        }
        map.serialize_entry("percent", &self.percent)?;
        map.serialize_entry("result_i", &self.result_i)?;
        map.serialize_entry("result_str", &self.result_str)?;
        if !self.session_id.is_unset() {
            map.serialize_entry("session_id", &self.session_id)?;
        }
        map.serialize_entry("start_ts", &self.start_ts)?;
        map.serialize_entry("status_i", &self.status_i)?;
        map.serialize_entry("status_str", &self.status_str)?;
        if !self.summary.is_unset() {
            map.serialize_entry("summary", &self.summary)?;
        }
        map.serialize_entry("type_i", &self.type_i)?;
        map.serialize_entry("type_str", &self.type_str)?;
        map.serialize_entry("uname", &self.uname)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobStatusData {
    pub fn builder() -> JobStatusDataBuilder {
        <JobStatusDataBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct JobStatusDataBuilder {
    cfg_id: Optional<String>,
    details: Option<String>,
    dev_serial: Optional<String>,
    dev_uuid: Optional<String>,
    device_name: Optional<String>,
    device_type: Optional<String>,
    end_ts: Patch<String>,
    id: Option<String>,
    insert_ts: Option<String>,
    job_result: Option<String>,
    job_status: Option<String>,
    job_type: Option<String>,
    last_update: Option<String>,
    opaque_int: Optional<String>,
    opaque_str: Optional<String>,
    owner: Option<String>,
    parent_id: Optional<String>,
    percent: Option<String>,
    result_i: Option<String>,
    result_str: Option<String>,
    session_id: Optional<String>,
    start_ts: Option<String>,
    status_i: Option<String>,
    status_str: Option<String>,
    summary: Optional<String>,
    type_i: Option<String>,
    type_str: Option<String>,
    uname: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl JobStatusDataBuilder {
    pub fn cfg_id(mut self, value: Optional<String>) -> Self {
        self.cfg_id = value;
        self
    }
    pub fn details(mut self, value: String) -> Self {
        self.details = Some(value);
        self
    }
    pub fn dev_serial(mut self, value: Optional<String>) -> Self {
        self.dev_serial = value;
        self
    }
    pub fn dev_uuid(mut self, value: Optional<String>) -> Self {
        self.dev_uuid = value;
        self
    }
    pub fn device_name(mut self, value: Optional<String>) -> Self {
        self.device_name = value;
        self
    }
    pub fn device_type(mut self, value: Optional<String>) -> Self {
        self.device_type = value;
        self
    }
    pub fn end_ts(mut self, value: Patch<String>) -> Self {
        self.end_ts = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn insert_ts(mut self, value: String) -> Self {
        self.insert_ts = Some(value);
        self
    }
    pub fn job_result(mut self, value: String) -> Self {
        self.job_result = Some(value);
        self
    }
    pub fn job_status(mut self, value: String) -> Self {
        self.job_status = Some(value);
        self
    }
    pub fn job_type(mut self, value: String) -> Self {
        self.job_type = Some(value);
        self
    }
    pub fn last_update(mut self, value: String) -> Self {
        self.last_update = Some(value);
        self
    }
    pub fn opaque_int(mut self, value: Optional<String>) -> Self {
        self.opaque_int = value;
        self
    }
    pub fn opaque_str(mut self, value: Optional<String>) -> Self {
        self.opaque_str = value;
        self
    }
    pub fn owner(mut self, value: String) -> Self {
        self.owner = Some(value);
        self
    }
    pub fn parent_id(mut self, value: Optional<String>) -> Self {
        self.parent_id = value;
        self
    }
    pub fn percent(mut self, value: String) -> Self {
        self.percent = Some(value);
        self
    }
    pub fn result_i(mut self, value: String) -> Self {
        self.result_i = Some(value);
        self
    }
    pub fn result_str(mut self, value: String) -> Self {
        self.result_str = Some(value);
        self
    }
    pub fn session_id(mut self, value: Optional<String>) -> Self {
        self.session_id = value;
        self
    }
    pub fn start_ts(mut self, value: String) -> Self {
        self.start_ts = Some(value);
        self
    }
    pub fn status_i(mut self, value: String) -> Self {
        self.status_i = Some(value);
        self
    }
    pub fn status_str(mut self, value: String) -> Self {
        self.status_str = Some(value);
        self
    }
    pub fn summary(mut self, value: Optional<String>) -> Self {
        self.summary = value;
        self
    }
    pub fn type_i(mut self, value: String) -> Self {
        self.type_i = Some(value);
        self
    }
    pub fn type_str(mut self, value: String) -> Self {
        self.type_str = Some(value);
        self
    }
    pub fn uname(mut self, value: String) -> Self {
        self.uname = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobStatusData> {
        Ok(JobStatusData {
            cfg_id: self.cfg_id,
            details: self
                .details
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            dev_serial: self.dev_serial,
            dev_uuid: self.dev_uuid,
            device_name: self.device_name,
            device_type: self.device_type,
            end_ts: self.end_ts,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            insert_ts: self
                .insert_ts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_result: self
                .job_result
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_status: self
                .job_status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_type: self
                .job_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            last_update: self
                .last_update
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            opaque_int: self.opaque_int,
            opaque_str: self.opaque_str,
            owner: self
                .owner
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_id: self.parent_id,
            percent: self
                .percent
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            result_i: self
                .result_i
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            result_str: self
                .result_str
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            session_id: self.session_id,
            start_ts: self
                .start_ts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status_i: self
                .status_i
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status_str: self
                .status_str
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            summary: self.summary,
            type_i: self
                .type_i
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            type_str: self
                .type_str
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            uname: self
                .uname
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for JobStatusDataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobStatusDataBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobStatusData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobStatusData([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.jobs.JobStatusResponse`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobStatusResponse {
    #[serde(rename = "data")]
    pub data: Vec<JobStatusData>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobStatusResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data"];
        if self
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobStatusResponse {
    pub fn builder() -> JobStatusResponseBuilder {
        <JobStatusResponseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct JobStatusResponseBuilder {
    data: Option<Vec<JobStatusData>>,
    extensions: Extensions<JsonValue>,
}
impl JobStatusResponseBuilder {
    pub fn data(mut self, value: Vec<JobStatusData>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobStatusResponse> {
        Ok(JobStatusResponse {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for JobStatusResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobStatusResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobStatusResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobStatusResponse([REDACTED])")
    }
}
