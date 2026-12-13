use super::{management_query, models::management::*, next_offset, oauth, uuid};
use crate::{
    Client, RawRequest, RequestOptions, Result,
    pagination::{CollectOptions, CollectionResult, Page, Pages},
    vendor_contract::Pairs,
};
use http::Method;

/// Filters for supply chain security group listing. Omitted values are not sent.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct SupplyChainGroupListOptions {
    pub skip: Option<u64>,
    pub limit: Option<u32>,
    pub sort_field: Option<String>,
    pub sort_dir: Option<String>,
    pub search_query: Option<String>,
    pub source_types: Option<Vec<String>>,
}
impl SupplyChainGroupListOptions {
    fn query(&self) -> Result<Vec<(String, String)>> {
        let mut query = Pairs::new();
        query.number("skip", self.skip)?;
        query.number("limit", self.limit.map(u64::from))?;
        query.text("sort_field", self.sort_field.as_deref())?;
        query.text("sort_dir", self.sort_dir.as_deref())?;
        query.text("search_query", self.search_query.as_deref())?;
        query.list("source_types", self.source_types.as_deref())?;
        management_query(
            "list_supply_chain_security_groups_v1_supply_chain_security_groups_get",
            query.finish(),
        )
    }
}
crate::redaction::redacted_debug!(SupplyChainGroupListOptions);

/// Filters for the rule instances of one supply chain security group.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct SupplyChainRuleInstanceListOptions {
    pub skip: Option<u64>,
    pub limit: Option<u32>,
    pub artifact_type: Option<String>,
    pub security_rule_uuid: Option<String>,
    pub state: Option<String>,
    pub is_custom: Option<bool>,
}
impl SupplyChainRuleInstanceListOptions {
    fn query(&self) -> Result<Vec<(String, String)>> {
        let mut query = Pairs::new();
        query.number("limit", self.limit.map(u64::from))?;
        query.number("skip", self.skip)?;
        query.text("artifact_type", self.artifact_type.as_deref())?;
        query.text("security_rule_uuid", self.security_rule_uuid.as_deref())?;
        query.text("state", self.state.as_deref())?;
        query.boolean("is_custom", self.is_custom)?;
        management_query(
            "list_scsg_rule_instances_v1_supply_chain_security_groups__scsg_uuid__rule_instances_get",
            query.finish(),
        )
    }
}
crate::redaction::redacted_debug!(SupplyChainRuleInstanceListOptions);

/// Supply chain security groups and their rule instances (management plane).
#[derive(Clone, Debug)]
pub struct ModelSecuritySupplyChainGroupsClient {
    pub(super) client: Client,
}
impl ModelSecuritySupplyChainGroupsClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: oauth(client)?,
        })
    }
    /// List groups (`GET /v1/supply-chain-security-groups`).
    pub async fn list(
        &self,
        query: &SupplyChainGroupListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListSupplyChainSecurityGroupsResponse> {
        self.client
            .send_contract(
                RawRequest::read("/v1/supply-chain-security-groups")
                    .named("airs.model_security.supply_chain_groups.list")
                    .query(query.query()?),
                management_root!(
                    "list_supply_chain_security_groups_v1_supply_chain_security_groups_get",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Walk groups by offset.
    pub fn pages(
        &self,
        query: SupplyChainGroupListOptions,
        max_pages: usize,
        options: Option<&RequestOptions>,
    ) -> Result<Pages<'static, SupplyChainSecurityGroupListItem, u64>> {
        query.query()?;
        let limit = query.limit.unwrap_or(50);
        let client = self.clone();
        Pages::new(
            query.skip.unwrap_or(0),
            self.client.operation_options(options)?,
            self.client.session(),
            max_pages,
            move |skip, options| {
                let client = client.clone();
                let mut query = query.clone();
                query.skip = Some(skip);
                query.limit = Some(limit);
                async move {
                    let page = client.list(&query, Some(&options)).await?;
                    let next = next_offset(
                        skip,
                        page.supply_chain_security_groups.len(),
                        limit,
                        &page.pagination.total_items,
                        false,
                    )?;
                    Ok(Page {
                        items: page.supply_chain_security_groups,
                        next,
                    })
                }
            },
        )
    }
    /// Collect groups within explicit item, byte and page bounds.
    pub async fn list_all(
        &self,
        query: SupplyChainGroupListOptions,
        collect: CollectOptions,
        options: Option<&RequestOptions>,
    ) -> CollectionResult<SupplyChainSecurityGroupListItem, u64> {
        self.pages(query, collect.max_pages, options)?
            .collect(collect)
            .await
    }
    /// Create a group (`POST /v1/supply-chain-security-groups`).
    pub async fn create(
        &self,
        body: &SupplyChainSecurityGroupCreateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<SupplyChainSecurityGroupResponse> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, "/v1/supply-chain-security-groups")
                    .named("airs.model_security.supply_chain_groups.create"),
                body,
                management_root!(
                    "create_supply_chain_security_group_v1_supply_chain_security_groups_post",
                    "body"
                ),
                management_root!(
                    "create_supply_chain_security_group_v1_supply_chain_security_groups_post",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Read one group (`GET /v1/supply-chain-security-groups/{scsg_uuid}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<SupplyChainSecurityGroupResponse> {
        uuid(id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/supply-chain-security-groups")
                    .segment(id)?
                    .named("airs.model_security.supply_chain_groups.get"),
                management_root!(
                    "get_supply_chain_security_group_v1_supply_chain_security_groups__scsg_uuid__get",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Change selected group fields (`PATCH /v1/supply-chain-security-groups/{scsg_uuid}`).
    pub async fn update(
        &self,
        id: &str,
        body: &SupplyChainSecurityGroupPatchRequest,
        options: Option<&RequestOptions>,
    ) -> Result<SupplyChainSecurityGroupResponse> {
        uuid(id)?;
        self.client
            .send_model(
                RawRequest::new(Method::PATCH, "/v1/supply-chain-security-groups")
                    .segment(id)?
                    .named("airs.model_security.supply_chain_groups.update"),
                body,
                management_root!(
                    "patch_supply_chain_security_group_v1_supply_chain_security_groups__scsg_uuid__patch",
                    "body"
                ),
                management_root!(
                    "patch_supply_chain_security_group_v1_supply_chain_security_groups__scsg_uuid__patch",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Delete one group (`DELETE /v1/supply-chain-security-groups/{scsg_uuid}`).
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        uuid(id)?;
        self.client
            .send_empty(
                RawRequest::new(Method::DELETE, "/v1/supply-chain-security-groups")
                    .segment(id)?
                    .named("airs.model_security.supply_chain_groups.delete"),
                options,
            )
            .await
    }
    /// List the rule instances of one group.
    pub async fn list_rule_instances(
        &self,
        id: &str,
        query: &SupplyChainRuleInstanceListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ScsgRuleInstanceListResponse> {
        uuid(id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/supply-chain-security-groups")
                    .segment(id)?
                    .segment("rule-instances")?
                    .named("airs.model_security.supply_chain_groups.list_rule_instances")
                    .query(query.query()?),
                management_root!(
                    "list_scsg_rule_instances_v1_supply_chain_security_groups__scsg_uuid__rule_instances_get",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Walk the rule instances of one group by offset.
    pub fn rule_instance_pages(
        &self,
        id: &str,
        query: SupplyChainRuleInstanceListOptions,
        max_pages: usize,
        options: Option<&RequestOptions>,
    ) -> Result<Pages<'static, ScsgRuleInstanceResponse, u64>> {
        uuid(id)?;
        query.query()?;
        let limit = query.limit.unwrap_or(50);
        let client = self.clone();
        let id = id.to_owned();
        Pages::new(
            query.skip.unwrap_or(0),
            self.client.operation_options(options)?,
            self.client.session(),
            max_pages,
            move |skip, options| {
                let client = client.clone();
                let id = id.clone();
                let mut query = query.clone();
                query.skip = Some(skip);
                query.limit = Some(limit);
                async move {
                    let page = client
                        .list_rule_instances(&id, &query, Some(&options))
                        .await?;
                    let next = next_offset(
                        skip,
                        page.rule_instances.len(),
                        limit,
                        &page.pagination.total_items,
                        false,
                    )?;
                    Ok(Page {
                        items: page.rule_instances,
                        next,
                    })
                }
            },
        )
    }
    /// Change several rule instances in one request, keyed by rule instance UUID.
    pub async fn update_rule_instances(
        &self,
        id: &str,
        body: &ScsgRuleInstancesBulkPatchRequest,
        options: Option<&RequestOptions>,
    ) -> Result<ScsgRuleInstancesBulkPatchResponse> {
        uuid(id)?;
        self.client
            .send_model(
                RawRequest::new(Method::PATCH, "/v1/supply-chain-security-groups")
                    .segment(id)?
                    .segment("rule-instances")?
                    .named("airs.model_security.supply_chain_groups.update_rule_instances"),
                body,
                management_root!(
                    "bulk_patch_scsg_rule_instances_v1_supply_chain_security_groups__scsg_uuid__rule_instances_patch",
                    "body"
                ),
                management_root!(
                    "bulk_patch_scsg_rule_instances_v1_supply_chain_security_groups__scsg_uuid__rule_instances_patch",
                    "response"
                ),
                options,
            )
            .await
    }
    /// Read one rule instance of one group.
    pub async fn get_rule_instance(
        &self,
        id: &str,
        rule_instance_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ScsgRuleInstanceResponse> {
        uuid(id)?;
        uuid(rule_instance_id)?;
        self.client
            .send_contract(
                RawRequest::read("/v1/supply-chain-security-groups")
                    .segment(id)?
                    .segment("rule-instances")?
                    .segment(rule_instance_id)?
                    .named("airs.model_security.supply_chain_groups.get_rule_instance"),
                management_root!(
                    "get_scsg_rule_instance_v1_supply_chain_security_groups__scsg_uuid__rule_instances__rule_instance_uuid__get",
                    "response"
                ),
                options,
            )
            .await
    }
}
