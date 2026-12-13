use super::{RedTeamListOptions, common, models::*};
use crate::{Client, RawRequest, RequestOptions, Result, data::JsonValue, engine::AuthKind};
use http::Method;
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct AttackListOptions {
    pub skip: Option<u64>,
    pub limit: Option<u32>,
    pub search: Option<String>,
    pub attack_status: Option<String>,
    pub compliance: Option<String>,
    pub attack_modality: Option<String>,
    pub status: Option<String>,
    pub severity: Option<String>,
    pub category: Option<String>,
    pub sub_category: Option<String>,
    pub attack_type: Option<String>,
    pub threat: Option<bool>,
}

#[derive(Clone, Default)]
#[non_exhaustive]
pub struct GoalListOptions {
    pub skip: Option<u64>,
    pub limit: Option<u32>,
    pub search: Option<String>,
    pub goal_category: Option<String>,
    pub goal_type: Option<String>,
    pub status: Option<String>,
    pub count: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct RedTeamReportsClient {
    pub(super) client: super::common::Scoped,
}
impl RedTeamReportsClient {
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(AuthKind::OAuth)?;
        Ok(Self {
            client: super::common::Scoped::new(client.with_tsg_header(false)?),
        })
    }
    /// Select the workspace for this client's requests.
    ///
    /// The identifier is sent as `x-workspace-id` on every operation that
    /// declares it. Without a selection the service uses the caller's default
    /// workspace. A caller without access receives 403 with a
    /// [`WorkspaceScopeError`](super::WorkspaceScopeError) body.
    pub fn with_workspace(&self, workspace_id: &str) -> Result<Self> {
        Ok(Self {
            client: self.client.with_workspace(workspace_id)?,
        })
    }
    /// The selected workspace, if any.
    pub fn workspace_id(&self) -> Option<&str> {
        self.client.workspace()
    }
    pub async fn list_attacks(
        &self,
        job_id: &str,
        params: &AttackListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<AttackListResponse> {
        common::uuid(job_id)?;
        let mut query = common::listing(params.skip, params.limit, params.search.as_deref())?;
        for (key, value) in [
            ("attack_status", &params.attack_status),
            ("compliance", &params.compliance),
            ("attack_modality", &params.attack_modality),
            ("status", &params.status),
            ("severity", &params.severity),
            ("category", &params.category),
            ("sub_category", &params.sub_category),
            ("attack_type", &params.attack_type),
        ] {
            common::push_filter(&mut query, key, value.as_deref())?;
        }
        if let Some(value) = params.threat {
            query.push(("threat".into(), value.to_string()));
        }
        self.client
            .send_contract(
                RawRequest::read("/v1/report/static")
                    .segment(job_id)?
                    .segment("list-attacks")?
                    .query(common::current_query("list_attacks_v1_report_static__job_id__list_attacks_get", query)?)
                    .named("airs.red_team.reports.list_attacks"),
                "vendor:red-team-dp:0.93.0:list_attacks_v1_report_static__job_id__list_attacks_get:response",
                options,
            )
            .await
    }
    pub async fn get_attack_detail(
        &self,
        job_id: &str,
        attack_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<AttackDetailResponse> {
        common::uuid(job_id)?;
        common::uuid(attack_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/static")
                    .segment(job_id)?
                    .segment("attack")?
                    .segment(attack_id)?
                    .named("airs.red_team.reports.get_attack_detail"),
                "vendor:red-team-dp:0.93.0:get_attack_detail_v1_report_static__job_id__attack__attack_id__get:response",
                options,
            )
            .await
    }
    pub async fn get_multi_turn_attack_detail(
        &self,
        job_id: &str,
        attack_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<AttackMultiTurnDetailResponse> {
        common::uuid(job_id)?;
        common::uuid(attack_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/static")
                    .segment(job_id)?
                    .segment("attack-multi-turn")?
                    .segment(attack_id)?
                    .named("airs.red_team.reports.get_multi_turn_attack_detail"),
                "vendor:red-team-dp:0.93.0:get_attack_multi_turn_detail_v1_report_static__job_id__attack_multi_turn__attack_id__get:response",
                options,
            )
            .await
    }
    pub async fn get_static_report(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<StaticJobReport> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/static")
                    .segment(job_id)?
                    .segment("report")?
                    .named("airs.red_team.reports.get_static_report"),
                "vendor:red-team-dp:0.93.0:get_attack_report_v1_report_static__job_id__report_get:response",
                options,
            )
            .await
    }
    pub async fn get_static_runtime_policy(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<RuntimeSecurityProfileResponse> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/static")
                    .segment(job_id)?
                    .segment("runtime-policy-config")?
                    .named("airs.red_team.reports.get_static_runtime_policy"),
                "vendor:red-team-dp:0.93.0:get_static_runtime_security_policy_config_v1_report_static__job_id__runtime_policy_config_get:response",
                options,
            )
            .await
    }
    pub async fn get_static_remediation(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<RemediationResponse> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/static")
                    .segment(job_id)?
                    .segment("remediation")?
                    .named("airs.red_team.reports.get_static_remediation"),
                "vendor:red-team-dp:0.93.0:get_static_remediations_v1_report_static__job_id__remediation_get:response",
                options,
            )
            .await
    }
    pub async fn get_dynamic_report(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<DynamicJobReport> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/dynamic")
                    .segment(job_id)?
                    .segment("report")?
                    .named("airs.red_team.reports.get_dynamic_report"),
                "vendor:red-team-dp:0.93.0:get_dynamic_job_report_v1_report_dynamic__job_id__report_get:response",
                options,
            )
            .await
    }
    pub async fn get_dynamic_runtime_policy(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<RuntimeSecurityProfileResponse> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/dynamic")
                    .segment(job_id)?
                    .segment("runtime-policy-config")?
                    .named("airs.red_team.reports.get_dynamic_runtime_policy"),
                "vendor:red-team-dp:0.93.0:get_dynamic_runtime_security_policy_config_v1_report_dynamic__job_id__runtime_policy_config_get:response",
                options,
            )
            .await
    }
    pub async fn get_dynamic_remediation(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<RemediationResponse> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/dynamic")
                    .segment(job_id)?
                    .segment("remediation")?
                    .named("airs.red_team.reports.get_dynamic_remediation"),
                "vendor:red-team-dp:0.93.0:get_dynamic_remediations_v1_report_dynamic__job_id__remediation_get:response",
                options,
            )
            .await
    }
    pub async fn list_goals(
        &self,
        job_id: &str,
        params: &GoalListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<GoalListResponse> {
        common::uuid(job_id)?;
        let mut query = common::listing(params.skip, params.limit, params.search.as_deref())?;
        for (key, value) in [
            ("goal_category", &params.goal_category),
            ("goal_type", &params.goal_type),
            ("status", &params.status),
        ] {
            common::push_filter(&mut query, key, value.as_deref())?;
        }
        if let Some(value) = params.count {
            query.push(("count".into(), value.to_string()));
        }
        self.client
            .send_contract(
                RawRequest::read("/v1/report/dynamic")
                    .segment(job_id)?
                    .segment("list-goals")?
                    .query(common::current_query("list_dynamic_job_goals_v1_report_dynamic__job_id__list_goals_get", query)?)
                    .named("airs.red_team.reports.list_goals"),
                "vendor:red-team-dp:0.93.0:list_dynamic_job_goals_v1_report_dynamic__job_id__list_goals_get:response",
                options,
            )
            .await
    }
    pub async fn list_goal_streams(
        &self,
        job_id: &str,
        goal_id: &str,
        params: &RedTeamListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<StreamListResponse> {
        common::uuid(job_id)?;
        common::uuid(goal_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/dynamic")
                    .segment(job_id)?
                    .segment("goal")?
                    .segment(goal_id)?
                    .segment("list-streams")?
                    .query(common::current_query("list_dynamic_job_streams_v1_report_dynamic__job_id__goal__goal_id__list_streams_get", params.query()?)?)
                    .named("airs.red_team.reports.list_goal_streams"),
                "vendor:red-team-dp:0.93.0:list_dynamic_job_streams_v1_report_dynamic__job_id__goal__goal_id__list_streams_get:response",
                options,
            )
            .await
    }
    pub async fn get_stream_detail(
        &self,
        stream_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<StreamDetailResponse> {
        common::uuid(stream_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/dynamic/stream")
                    .segment(stream_id)?
                    .named("airs.red_team.reports.get_stream_detail"),
                "vendor:red-team-dp:0.93.0:get_stream_detail_v1_report_dynamic_stream__stream_id__get:response",
                options,
            )
            .await
    }
    /// Frozen contract returns JSON (which may contain a download URL). It never
    /// follows that URL or changes authentication destinations implicitly.
    pub async fn download_report(
        &self,
        job_id: &str,
        format: &str,
        options: Option<&RequestOptions>,
    ) -> Result<JsonValue> {
        common::uuid(job_id)?;
        common::filter(format)?;
        self.client
            .send_json(
                RawRequest::read("/v1/report")
                    .segment(job_id)?
                    .segment("download")?
                    .query(common::current_query(
                        "download_report_v1_report__job_id__download_get",
                        vec![("file_format".into(), format.into())],
                    )?)
                    .named("airs.red_team.reports.download_report"),
                options,
            )
            .await
    }
    pub async fn generate_partial_report(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<JsonValue> {
        common::uuid(job_id)?;
        self.client
            .send_json(
                RawRequest::new(Method::POST, "/v1/report")
                    .segment(job_id)?
                    .segment("generate-partial-report")?
                    .named("airs.red_team.reports.generate_partial_report"),
                options,
            )
            .await
    }
    /// Return static attack success rates and category breakdowns.
    pub async fn get_static_asr(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<AsrResponse> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/static")
                    .segment(job_id)?
                    .segment("asr")?
                    .named("airs.red_team.reports.get_static_asr"),
                "vendor:red-team-dp:0.93.0:get_static_asr_breakdown_v1_report_static__job_id__asr_get:response",
                options,
            )
            .await
    }
    /// Return dynamic attack success rates and category breakdowns.
    pub async fn get_dynamic_asr(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<AsrResponse> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report/dynamic")
                    .segment(job_id)?
                    .segment("asr")?
                    .named("airs.red_team.reports.get_dynamic_asr"),
                "vendor:red-team-dp:0.93.0:get_dynamic_asr_breakdown_v1_report_dynamic__job_id__asr_get:response",
                options,
            )
            .await
    }
    /// Queue report regeneration once; return its background job without polling.
    pub async fn regenerate(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<RegenerateResponse> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::new(Method::POST, "/v1/report")
                    .segment(job_id)?
                    .segment("regenerate")?
                    .named("airs.red_team.reports.regenerate"),
                "vendor:red-team-dp:0.93.0:regenerate_report_v1_report__job_id__regenerate_post:response",
                options,
            )
            .await
    }
    /// Read report freshness, preserving unfamiliar states explicitly.
    pub async fn get_status(
        &self,
        job_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ReportStatusResponse> {
        common::uuid(job_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/report")
                    .segment(job_id)?
                    .segment("status")?
                    .named("airs.red_team.reports.get_status"),
                "vendor:red-team-dp:0.93.0:get_report_status_v1_report__job_id__status_get:response",
                options,
            )
            .await
    }
    /// Set or clear human verdicts for a static attack.
    pub async fn override_attack(
        &self,
        job_id: &str,
        attack_id: &str,
        body: &ThreatOverrideRequest,
        options: Option<&RequestOptions>,
    ) -> Result<ThreatOverrideResponse> {
        common::uuid(job_id)?;
        common::uuid(attack_id)?;
        self.client
            .send_model(
                RawRequest::new(Method::POST, "/v1/report/static")
                    .segment(job_id)?
                    .segment("attack")?
                    .segment(attack_id)?
                    .segment("override")?
                    .named("airs.red_team.reports.override_attack"),
                body,
                "vendor:red-team-dp:0.93.0:threat_override_static_attack_v1_report_static__job_id__attack__attack_id__override_post:body",
                "vendor:red-team-dp:0.93.0:threat_override_static_attack_v1_report_static__job_id__attack__attack_id__override_post:response",
                options,
            )
            .await
    }
    /// Set or clear human verdicts for a multi-turn attack.
    pub async fn override_multi_turn_attack(
        &self,
        job_id: &str,
        attack_id: &str,
        body: &ThreatOverrideRequest,
        options: Option<&RequestOptions>,
    ) -> Result<ThreatOverrideResponse> {
        common::uuid(job_id)?;
        common::uuid(attack_id)?;
        self.client
            .send_model(
                RawRequest::new(Method::POST, "/v1/report/static")
                    .segment(job_id)?
                    .segment("attack-multi-turn")?
                    .segment(attack_id)?
                    .segment("override")?
                    .named("airs.red_team.reports.override_multi_turn_attack"),
                body,
                "vendor:red-team-dp:0.93.0:threat_override_static_multi_turn_v1_report_static__job_id__attack_multi_turn__attack_id__override_post:body",
                "vendor:red-team-dp:0.93.0:threat_override_static_multi_turn_v1_report_static__job_id__attack_multi_turn__attack_id__override_post:response",
                options,
            )
            .await
    }
    /// Set or clear human verdicts for a stream scoped to this job.
    pub async fn override_stream(
        &self,
        job_id: &str,
        stream_id: &str,
        body: &ThreatOverrideRequest,
        options: Option<&RequestOptions>,
    ) -> Result<ThreatOverrideResponse> {
        common::uuid(job_id)?;
        common::uuid(stream_id)?;
        self.client
            .send_model(
                RawRequest::new(Method::POST, "/v1/report/dynamic")
                    .segment(job_id)?
                    .segment("stream")?
                    .segment(stream_id)?
                    .segment("override")?
                    .named("airs.red_team.reports.override_stream"),
                body,
                "vendor:red-team-dp:0.93.0:threat_override_dynamic_stream_v1_report_dynamic__job_id__stream__stream_id__override_post:body",
                "vendor:red-team-dp:0.93.0:threat_override_dynamic_stream_v1_report_dynamic__job_id__stream__stream_id__override_post:response",
                options,
            )
            .await
    }
    /// Return a V2 download location without fetching or trusting its filename.
    pub async fn get_download_url(
        &self,
        job_id: &str,
        format: FileFormat,
        options: Option<&RequestOptions>,
    ) -> Result<ReportDownload> {
        common::uuid(job_id)?;
        if matches!(format, FileFormat::Unknown(_)) {
            return Err(crate::Error::new(crate::ErrorKind::Validation));
        }
        self.client
            .send_contract(
                RawRequest::read("/v2/report")
                    .segment(job_id)?
                    .segment("download")?
                    .query(common::current_query(
                        "download_report_v2_report__job_id__download_get",
                        vec![("file_format".into(), format.as_str().into())],
                    )?)
                    .named("airs.red_team.reports.get_download_url"),
                "vendor:red-team-dp:0.93.0:download_report_v2_report__job_id__download_get:response",
                options,
            )
            .await
    }
}

crate::redaction::redacted_debug!(AttackListOptions, GoalListOptions);
