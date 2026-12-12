use super::{
    common,
    models::api_v2::{
        IncidentAssignee, IncidentAssigneeDTO, IncidentResponse, IncidentResponseDTO,
    },
};
use crate::{Client, Error, ErrorKind, RawRequest, RequestOptions, Result, vendor_contract::Pairs};
use http::Method;
const V1: &str = "/v1/api/incidents";
const V2: &str = "/v2/api/incidents";

/// Filters for the deprecated incident list. Omitted values are not sent.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct LegacyIncidentListParams {
    pub ascending: Option<bool>,
    /// `ngfw` or `prisma-access`.
    pub channel: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub file_shas: Option<String>,
    pub page_number: Option<u32>,
    pub page_size: Option<u32>,
    pub region: Option<String>,
    pub report_ids: Option<Vec<String>>,
    pub sort_by: Option<String>,
    pub user_ids: Option<Vec<String>>,
}
crate::redaction::redacted_debug!(LegacyIncidentListParams);

fn region(operation: &str, region: Option<&str>) -> Result<Vec<(String, String)>> {
    let mut query = Pairs::new();
    query.text("region", region)?;
    common::v2_query(operation, query.finish())
}
fn incident(id: &str) -> Result<()> {
    // `assignee` is a sibling collection route, never an incident identifier.
    if id == "assignee" {
        Err(Error::new(ErrorKind::Validation))
    } else {
        Ok(())
    }
}

/// The incident routes upstream publishes as "Incidents API (Deprecated)".
///
/// Prefer [`IncidentsClient`](super::IncidentsClient) for new integrations.
/// These routes remain for tenants that still depend on them.
#[derive(Clone, Debug)]
pub struct LegacyIncidentsClient {
    pub(super) client: Client,
}
impl LegacyIncidentsClient {
    /// List incidents (`GET /v2/api/incidents`).
    pub async fn list(
        &self,
        params: &LegacyIncidentListParams,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentResponse> {
        let mut query = Pairs::new();
        query.boolean("ascending", params.ascending)?;
        query.text("channel", params.channel.as_deref())?;
        query.text("end_time", params.end_time.as_deref())?;
        query.text("file_shas", params.file_shas.as_deref())?;
        query.number("page_number", params.page_number.map(u64::from))?;
        query.number("page_size", params.page_size.map(u64::from))?;
        query.text("region", params.region.as_deref())?;
        query.list("report_ids", params.report_ids.as_deref())?;
        query.text("sort_by", params.sort_by.as_deref())?;
        query.text("start_time", params.start_time.as_deref())?;
        query.list("user_ids", params.user_ids.as_deref())?;
        self.client
            .send_contract(
                RawRequest::read(V2)
                    .query(common::v2_query("getAllIncidentsV2", query.finish())?)
                    .named("dlp.legacy_incidents.list"),
                v2_root!("getAllIncidentsV2", "response"),
                options,
            )
            .await
    }
    /// Read one incident (`GET /v2/api/incidents/{incidentID}`).
    pub async fn get(
        &self,
        id: &str,
        region_name: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentResponseDTO> {
        self.client
            .send_contract(
                RawRequest::read(V2)
                    .segment(id)?
                    .query(region("getIncident", region_name)?)
                    .named("dlp.legacy_incidents.get"),
                v2_root!("getIncident", "response"),
                options,
            )
            .await
    }
    /// Assign an incident (`PUT /v1/api/incidents/{incidentID}/assignee`).
    /// The body is the assignee identifier as one JSON string.
    pub async fn set_assignee(
        &self,
        id: &str,
        assignee: &str,
        region_name: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        incident(id)?;
        common::send_model_empty(
            &self.client,
            RawRequest::new(Method::PUT, V1)
                .segment(id)?
                .segment("assignee")?
                .query(region("updateIncidentAssignee", region_name)?)
                .named("dlp.legacy_incidents.set_assignee"),
            &assignee,
            v2_root!("updateIncidentAssignee", "body"),
            options,
        )
        .await
    }
    /// Replace an incident's notes (`PUT /v1/api/incidents/{incidentID}/notes`).
    pub async fn set_notes(
        &self,
        id: &str,
        notes: &str,
        region_name: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        incident(id)?;
        common::send_model_empty(
            &self.client,
            RawRequest::new(Method::PUT, V1)
                .segment(id)?
                .segment("notes")?
                .query(region("updateIncidentNotes", region_name)?)
                .named("dlp.legacy_incidents.set_notes"),
            &notes,
            v2_root!("updateIncidentNotes", "body"),
            options,
        )
        .await
    }
    /// Remove an incident's notes (`DELETE /v1/api/incidents/{incidentID}/notes`).
    pub async fn delete_notes(
        &self,
        id: &str,
        region_name: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        incident(id)?;
        self.client
            .send_empty(
                RawRequest::new(Method::DELETE, V1)
                    .segment(id)?
                    .segment("notes")?
                    .query(region("deleteIncidentNotes", region_name)?)
                    .named("dlp.legacy_incidents.delete_notes"),
                options,
            )
            .await
    }
    /// Set an incident's resolution status
    /// (`PUT /v1/api/incidents/{incidentID}/resolution-status`).
    pub async fn set_resolution_status(
        &self,
        id: &str,
        status: &str,
        region_name: Option<&str>,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        incident(id)?;
        common::send_model_empty(
            &self.client,
            RawRequest::new(Method::PUT, V1)
                .segment(id)?
                .segment("resolution-status")?
                .query(region("updateIncidentResolutionStatus", region_name)?)
                .named("dlp.legacy_incidents.set_resolution_status"),
            &status,
            v2_root!("updateIncidentResolutionStatus", "body"),
            options,
        )
        .await
    }
    /// List incident assignees (`GET /v1/api/incidents/assignee`).
    pub async fn list_assignees(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<IncidentAssignee>> {
        self.client
            .send_contract(
                RawRequest::read(V1)
                    .segment("assignee")?
                    .named("dlp.legacy_incidents.list_assignees"),
                v2_root!("getIncidentAssignees", "response"),
                options,
            )
            .await
    }
    /// Create or update an assignee (`PUT /v1/api/incidents/assignee`).
    pub async fn save_assignee(
        &self,
        body: &IncidentAssigneeDTO,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        common::send_model_empty(
            &self.client,
            RawRequest::new(Method::PUT, V1)
                .segment("assignee")?
                .named("dlp.legacy_incidents.save_assignee"),
            body,
            v2_root!("createOrUpdateIncidentAssignees", "body"),
            options,
        )
        .await
    }
    /// Read one assignee (`GET /v1/api/incidents/assignee/{assigneeId}`).
    pub async fn get_assignee(
        &self,
        assignee_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IncidentAssignee> {
        self.client
            .send_contract(
                RawRequest::read(V1)
                    .segment("assignee")?
                    .segment(assignee_id)?
                    .named("dlp.legacy_incidents.get_assignee"),
                v2_root!("getIncidentAssigneesById", "response"),
                options,
            )
            .await
    }
}
