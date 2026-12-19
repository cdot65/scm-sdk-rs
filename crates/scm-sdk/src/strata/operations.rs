//! Strata Cloud Manager commit and job status operations.

/// Typed contracts of the Strata operations domain.
#[cfg(feature = "models-strata-operations")]
pub mod models {
    pub use crate::models::strata_operations::*;
}

#[cfg(feature = "strata-operations")]
use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    scm_config::{JobPollOptions, send_optional_json, validate_object_id, validate_query_text},
};
#[cfg(feature = "strata-operations")]
use bytes::Bytes;
#[cfg(feature = "strata-operations")]
use http::Method;
#[cfg(feature = "strata-operations")]
use models::{
    candidate_push::{CandidatePushRequestModel, CandidatePushResponseModel},
    device_operations::{DeviceJobStatusModel, DeviceOperationsRequestModel, JobCreatedModel},
    jobs::{JobListResponse, JobStatusResponse},
    local_config::LocalConfigVersionModel,
};

#[cfg(feature = "strata-operations")]
const CANDIDATE_PUSH_PATH: &str = "/config/operations/v1/config-versions/candidate:push";
#[cfg(feature = "strata-operations")]
const JOBS_PATH: &str = "/config/operations/v1/jobs";
#[cfg(feature = "strata-operations")]
const LOCAL_CONFIG_VERSIONS_PATH: &str = "/operations/v1/local-config/versions";
#[cfg(feature = "strata-operations")]
const LOCAL_CONFIG_DOWNLOAD_PATH: &str = "/operations/v1/local-config/download";
#[cfg(feature = "strata-operations")]
const DEVICE_OPS_BASE: &str = "/operations/v1";
#[cfg(feature = "strata-operations")]
const DEVICE_OPS_JOB_STATUS_BASE: &str = "/operations/v1/device/jobs";

/// Client for Strata Cloud Manager candidate push commits and job status polling.
#[cfg(feature = "strata-operations")]
#[derive(Clone, Debug)]
pub struct OperationsClient {
    client: Client,
}

#[cfg(feature = "strata-operations")]
impl OperationsClient {
    /// Construct an operations client from a Strata-authenticated [`Client`].
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_client(client: Client) -> Self {
        Self { client }
    }

    /// Borrow the underlying [`Client`].
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Push candidate configuration changes (`POST /config/operations/v1/config-versions/candidate:push`).
    ///
    /// Validates `folders`, `admin`, and `description` locally before authentication or
    /// transport dispatch. Never automatically replayed on ambiguous failures.
    pub async fn commit(
        &self,
        body: &CandidatePushRequestModel,
        options: Option<&RequestOptions>,
    ) -> Result<CandidatePushResponseModel> {
        validate_commit_request(body)?;
        let request = RawRequest::new(Method::POST, CANDIDATE_PUSH_PATH)
            .named("strata.operations.commit")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// Push candidate configuration changes and wait for the enqueued job to finish.
    pub async fn commit_and_wait(
        &self,
        body: &CandidatePushRequestModel,
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<(CandidatePushResponseModel, Option<JobStatusResponse>)> {
        poll.validate()?;
        let response = self.commit(body, options).await?;
        if response.success && !response.job_id.trim().is_empty() {
            let final_status = self.wait_for_job(&response.job_id, poll, options).await?;
            return Ok((response, Some(final_status)));
        }
        Ok((response, None))
    }

    /// List SCM configuration jobs (`GET /config/operations/v1/jobs`).
    ///
    /// When `parent_id` is supplied, results are filtered client-side to match
    /// `pan-scm-sdk 0.15.1` behavior and `total` is updated accordingly.
    pub async fn list_jobs(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
        parent_id: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<JobListResponse> {
        let limit = limit.unwrap_or(100);
        let offset = offset.unwrap_or(0);
        if limit == 0 || limit > 5_000 {
            return Err(Error::new(ErrorKind::Validation));
        }
        if let Some(pid) = parent_id {
            validate_object_id(pid)?;
        }
        let request = RawRequest::read(JOBS_PATH)
            .query([
                ("limit".to_owned(), limit.to_string()),
                ("offset".to_owned(), offset.to_string()),
            ])
            .named("strata.operations.list_jobs");
        let mut response: JobListResponse = self.client.send_json(request, options).await?;
        if let Some(pid) = parent_id {
            response.data.retain(|job| job.parent_id == pid);
            response.total = response.data.len() as i64;
        }
        Ok(response)
    }

    /// Fetch the status of a single SCM job (`GET /config/operations/v1/jobs/{job_id}`).
    pub async fn get_job_status(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<JobStatusResponse> {
        validate_object_id(job_id)?;
        let request = RawRequest::read(JOBS_PATH)
            .segment(job_id)?
            .named("strata.operations.get_job_status");
        self.client.send_json(request, options).await
    }

    /// Poll `GET /config/operations/v1/jobs/{job_id}` until `status_str == "FIN"`.
    ///
    /// Enforces `poll.timeout` and interrupts immediately when the client's
    /// [`crate::Session`] is cancelled.
    pub async fn wait_for_job(
        &self,
        job_id: &str,
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<JobStatusResponse> {
        validate_object_id(job_id)?;
        poll.validate()?;
        let session = self.client.session();
        if session.is_cancelled() {
            return Err(Error::new(ErrorKind::Cancelled));
        }
        let deadline = tokio::time::Instant::now() + poll.timeout;
        loop {
            if session.is_cancelled() {
                return Err(Error::new(ErrorKind::Cancelled));
            }
            let status = self.get_job_status(job_id, options).await?;
            if status
                .data
                .first()
                .is_some_and(|entry| entry.status_str == "FIN")
            {
                return Ok(status);
            }
            let now = tokio::time::Instant::now();
            if now >= deadline {
                return Err(Error::new(ErrorKind::Deadline));
            }
            let sleep_for = poll
                .poll_interval
                .min(deadline.saturating_duration_since(now));
            let cancelled = session.cancelled();
            tokio::select! {
                _ = cancelled => return Err(Error::new(ErrorKind::Cancelled)),
                _ = tokio::time::sleep(sleep_for) => {}
            }
        }
    }
}

#[cfg(feature = "strata-operations")]
fn validate_commit_request(body: &CandidatePushRequestModel) -> Result<()> {
    if body.folders.is_empty()
        || body
            .folders
            .iter()
            .any(|folder| folder.trim().is_empty() || folder.chars().any(char::is_control))
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    if body.admin.is_empty()
        || body
            .admin
            .iter()
            .any(|admin| admin.trim().is_empty() || admin.chars().any(char::is_control))
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    let desc_len = body.description.chars().count();
    if body.description.trim().is_empty()
        || desc_len == 0
        || desc_len > 255
        || body.description.chars().any(char::is_control)
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

#[cfg(feature = "strata-operations")]
fn validate_device_serial(serial: &str) -> Result<()> {
    if !(14..=15).contains(&serial.len()) || !serial.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

#[cfg(feature = "strata-operations")]
fn validate_device_serial_list(devices: &[String]) -> Result<()> {
    if devices.is_empty() || devices.len() > 5 {
        return Err(Error::new(ErrorKind::Validation));
    }
    for serial in devices {
        validate_device_serial(serial)?;
    }
    Ok(())
}

/// Client for Strata Cloud Manager Local Config versions and bounded XML downloads
/// (`/operations/v1/local-config`).
#[cfg(feature = "strata-operations")]
#[derive(Clone, Debug)]
pub struct LocalConfigClient {
    client: Client,
}

#[cfg(feature = "strata-operations")]
impl LocalConfigClient {
    /// Construct directly from a Strata-authenticated [`Client`].
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_client(client: Client) -> Self {
        Self { client }
    }

    /// List local configuration versions for a device serial (14–15 ASCII digits).
    pub async fn list_versions(
        &self,
        device: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<LocalConfigVersionModel>> {
        validate_device_serial(device)?;
        let req = RawRequest::read(LOCAL_CONFIG_VERSIONS_PATH)
            .named("strata.operations.local_config.list_versions")
            .query([("device".to_owned(), device.to_owned())]);
        Ok(send_optional_json(&self.client, req, options)
            .await?
            .unwrap_or_default())
    }

    /// Download a local configuration XML snapshot as bounded [`Bytes`] respecting
    /// [`crate::Limits::max_response_bytes`].
    pub async fn download(
        &self,
        device: &str,
        version: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Bytes> {
        validate_device_serial(device)?;
        validate_query_text(version)?;
        let req = RawRequest::read(LOCAL_CONFIG_DOWNLOAD_PATH)
            .named("strata.operations.local_config.download")
            .query([
                ("device".to_owned(), device.to_owned()),
                ("version".to_owned(), version.to_owned()),
            ]);
        self.client.send_bytes(req, options).await
    }
}

/// Client for Strata Cloud Manager Device Operations jobs (`/operations/v1`).
///
/// Validates 1–5 device serial numbers (14–15 digits each) locally before dispatch,
/// never auto-replays `POST` job creation requests, and supports bounded polling with
/// timeout and session cancellation.
#[cfg(feature = "strata-operations")]
#[derive(Clone, Debug)]
pub struct DeviceOperationsClient {
    client: Client,
}

#[cfg(feature = "strata-operations")]
impl DeviceOperationsClient {
    /// Construct directly from a Strata-authenticated [`Client`].
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self { client })
    }

    pub(crate) fn from_client(client: Client) -> Self {
        Self { client }
    }

    async fn dispatch(
        &self,
        subpath: &str,
        operation: &'static str,
        devices: &[String],
        options: Option<&RequestOptions>,
    ) -> Result<JobCreatedModel> {
        validate_device_serial_list(devices)?;
        let body = DeviceOperationsRequestModel::builder()
            .devices(devices.to_vec())
            .build()?;
        let path = format!("{DEVICE_OPS_BASE}/{subpath}");
        let req = RawRequest::new(Method::POST, path)
            .named(operation)
            .json(&body, self.client.limits().max_request_bytes)?;
        self.client.send_json(req, options).await
    }

    async fn dispatch_and_wait(
        &self,
        subpath: &str,
        operation: &'static str,
        devices: &[String],
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        poll.validate()?;
        let job = self.dispatch(subpath, operation, devices, options).await?;
        self.wait_for_job(&job.job_id, poll, options).await
    }

    /// Retrieve device operations job status (`GET /operations/v1/device/jobs/{job_id}`).
    pub async fn get_job_status(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        validate_object_id(job_id)?;
        let req = RawRequest::read(DEVICE_OPS_JOB_STATUS_BASE)
            .segment(job_id)?
            .named("strata.operations.device_operations.get_job_status");
        self.client.send_json(req, options).await
    }

    /// Poll a device operations job until `state` reaches `"complete"` or `"failed"`,
    /// honoring `poll.timeout` and client session cancellation.
    pub async fn wait_for_job(
        &self,
        job_id: &str,
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        validate_object_id(job_id)?;
        poll.validate()?;
        let session = self.client.session();
        if session.is_cancelled() {
            return Err(Error::new(ErrorKind::Cancelled));
        }
        let deadline = tokio::time::Instant::now() + poll.timeout;
        loop {
            if session.is_cancelled() {
                return Err(Error::new(ErrorKind::Cancelled));
            }
            let status = self.get_job_status(job_id, options).await?;
            if matches!(status.state.as_str(), "complete" | "failed") {
                return Ok(status);
            }
            let now = tokio::time::Instant::now();
            if now >= deadline {
                return Err(Error::new(ErrorKind::Deadline));
            }
            let sleep_for = poll
                .poll_interval
                .min(deadline.saturating_duration_since(now));
            let cancelled = session.cancelled();
            tokio::select! {
                _ = cancelled => return Err(Error::new(ErrorKind::Cancelled)),
                _ = tokio::time::sleep(sleep_for) => {}
            }
        }
    }

    /// Dispatch route table query (`POST /operations/v1/jobs/route-table`).
    pub async fn route_table(
        &self,
        devices: &[String],
        options: Option<&RequestOptions>,
    ) -> Result<JobCreatedModel> {
        self.dispatch(
            "jobs/route-table",
            "strata.operations.device_operations.route_table",
            devices,
            options,
        )
        .await
    }

    /// Dispatch route table query and wait for completion.
    pub async fn route_table_and_wait(
        &self,
        devices: &[String],
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        self.dispatch_and_wait(
            "jobs/route-table",
            "strata.operations.device_operations.route_table",
            devices,
            poll,
            options,
        )
        .await
    }

    /// Dispatch FIB table query (`POST /operations/v1/jobs/fib-table`).
    pub async fn fib_table(
        &self,
        devices: &[String],
        options: Option<&RequestOptions>,
    ) -> Result<JobCreatedModel> {
        self.dispatch(
            "jobs/fib-table",
            "strata.operations.device_operations.fib_table",
            devices,
            options,
        )
        .await
    }

    /// Dispatch FIB table query and wait for completion.
    pub async fn fib_table_and_wait(
        &self,
        devices: &[String],
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        self.dispatch_and_wait(
            "jobs/fib-table",
            "strata.operations.device_operations.fib_table",
            devices,
            poll,
            options,
        )
        .await
    }

    /// Dispatch DNS proxy query (`POST /operations/v1/jobs/dns-proxy`).
    pub async fn dns_proxy(
        &self,
        devices: &[String],
        options: Option<&RequestOptions>,
    ) -> Result<JobCreatedModel> {
        self.dispatch(
            "jobs/dns-proxy",
            "strata.operations.device_operations.dns_proxy",
            devices,
            options,
        )
        .await
    }

    /// Dispatch DNS proxy query and wait for completion.
    pub async fn dns_proxy_and_wait(
        &self,
        devices: &[String],
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        self.dispatch_and_wait(
            "jobs/dns-proxy",
            "strata.operations.device_operations.dns_proxy",
            devices,
            poll,
            options,
        )
        .await
    }

    /// Dispatch device interfaces query (`POST /operations/v1/jobs/device-interfaces`).
    pub async fn device_interfaces(
        &self,
        devices: &[String],
        options: Option<&RequestOptions>,
    ) -> Result<JobCreatedModel> {
        self.dispatch(
            "jobs/device-interfaces",
            "strata.operations.device_operations.device_interfaces",
            devices,
            options,
        )
        .await
    }

    /// Dispatch device interfaces query and wait for completion.
    pub async fn device_interfaces_and_wait(
        &self,
        devices: &[String],
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        self.dispatch_and_wait(
            "jobs/device-interfaces",
            "strata.operations.device_operations.device_interfaces",
            devices,
            poll,
            options,
        )
        .await
    }

    /// Dispatch device rules query (`POST /operations/v1/jobs/device-rules`).
    pub async fn device_rules(
        &self,
        devices: &[String],
        options: Option<&RequestOptions>,
    ) -> Result<JobCreatedModel> {
        self.dispatch(
            "jobs/device-rules",
            "strata.operations.device_operations.device_rules",
            devices,
            options,
        )
        .await
    }

    /// Dispatch device rules query and wait for completion.
    pub async fn device_rules_and_wait(
        &self,
        devices: &[String],
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        self.dispatch_and_wait(
            "jobs/device-rules",
            "strata.operations.device_operations.device_rules",
            devices,
            poll,
            options,
        )
        .await
    }

    /// Dispatch BGP policy export query (`POST /operations/v1/jobs/bgp-policy-export`).
    pub async fn bgp_policy_export(
        &self,
        devices: &[String],
        options: Option<&RequestOptions>,
    ) -> Result<JobCreatedModel> {
        self.dispatch(
            "jobs/bgp-policy-export",
            "strata.operations.device_operations.bgp_policy_export",
            devices,
            options,
        )
        .await
    }

    /// Dispatch BGP policy export query and wait for completion.
    pub async fn bgp_policy_export_and_wait(
        &self,
        devices: &[String],
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        self.dispatch_and_wait(
            "jobs/bgp-policy-export",
            "strata.operations.device_operations.bgp_policy_export",
            devices,
            poll,
            options,
        )
        .await
    }

    /// Dispatch logging service forwarding status query
    /// (`POST /operations/v1/jobs/logging-service-forwarding-status`).
    pub async fn logging_service_status(
        &self,
        devices: &[String],
        options: Option<&RequestOptions>,
    ) -> Result<JobCreatedModel> {
        self.dispatch(
            "jobs/logging-service-forwarding-status",
            "strata.operations.device_operations.logging_service_status",
            devices,
            options,
        )
        .await
    }

    /// Dispatch logging service forwarding status query and wait for completion.
    pub async fn logging_service_status_and_wait(
        &self,
        devices: &[String],
        poll: &JobPollOptions,
        options: Option<&RequestOptions>,
    ) -> Result<DeviceJobStatusModel> {
        self.dispatch_and_wait(
            "jobs/logging-service-forwarding-status",
            "strata.operations.device_operations.logging_service_status",
            devices,
            poll,
            options,
        )
        .await
    }
}
