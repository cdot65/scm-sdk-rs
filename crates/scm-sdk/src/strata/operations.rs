//! Strata Cloud Manager commit and job status operations.

/// Typed contracts of the Strata operations domain.
#[cfg(feature = "models-strata-operations")]
pub mod models {
    pub use crate::models::strata_operations::*;
}

#[cfg(feature = "strata-operations")]
use crate::{
    Client, Error, ErrorKind, RawRequest, RequestOptions, Result,
    scm_config::{JobPollOptions, validate_object_id},
};
#[cfg(feature = "strata-operations")]
use http::Method;
#[cfg(feature = "strata-operations")]
use models::{
    candidate_push::{CandidatePushRequestModel, CandidatePushResponseModel},
    jobs::{JobListResponse, JobStatusResponse},
};

#[cfg(feature = "strata-operations")]
const CANDIDATE_PUSH_PATH: &str = "/config/operations/v1/config-versions/candidate:push";
#[cfg(feature = "strata-operations")]
const JOBS_PATH: &str = "/config/operations/v1/jobs";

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
