//! Supply Chain Security operations adopted from the pinned pan.dev 5c22b41
//! Model Security specifications, plus the compatible changes to existing models.
#![cfg(feature = "model-security")]
#[path = "adoption/mod.rs"]
mod adoption;
use adoption::{Expected, PAN_DEV_WIRE, Token, Wire, cases, flag, list, number, text};
use http::Method;
use scm_sdk::{
    Client, Endpoint, ErrorKind, OriginPolicy, Result,
    airs::model_security::{models::*, *},
    auth::Authentication,
    data::{Optional, Patch},
    pagination::CollectOptions,
    validation::{self, Mode},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::sync::Arc;

const DATA: &str = "https://model-data.example/aims/data";
const MANAGEMENT: &str = "https://model-management.example/aims/mgmt";
const ID: &str = "550e8400-e29b-41d4-a716-446655440000";
const OTHER: &str = "660e8400-e29b-41d4-a716-446655440000";

fn clients() -> (ModelSecurityClient, Arc<Wire>, Arc<Token>) {
    let data = Endpoint::parse(DATA).unwrap();
    let management = Endpoint::parse(MANAGEMENT).unwrap();
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let client = Client::builder(management.clone())
        .transport(wire.clone())
        .destination_policy(Arc::new(OriginPolicy::new([
            data.clone(),
            management.clone(),
        ])))
        .authentication(Authentication::oauth(token.clone(), true))
        .build()
        .unwrap();
    (
        ModelSecurityClient::new(client, data, management).unwrap(),
        wire,
        token,
    )
}
fn typed<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).expect("fixture decodes as its typed request")
}
fn wire_value<T: Serialize>(value: Result<T>) -> Result<Value> {
    value.map(|value| serde_json::to_value(value).unwrap())
}
fn expect(wire: &Wire, base: &str, method: Method, path: &str, reply: Value) {
    wire.push(Expected {
        base: base.into(),
        method,
        path: path.into(),
        query: Default::default(),
        body: None,
        content_type: None,
        headers: Vec::new(),
        status: 200,
        reply: Some(reply),
    });
}

async fn call(client: &ModelSecurityClient, case: &Value) -> Result<Value> {
    let query = &case["query"];
    let ids = &case["pathParameters"];
    let id = |name: &str| ids[name].as_str().unwrap();
    let class = case["call"]["className"].as_str().unwrap();
    let member = case["call"]["member"].as_str().unwrap();
    match (class, member) {
        ("ModelSecurityArtifactScansClient", "list") => {
            let mut options = ArtifactScanListOptions::default();
            options.skip = number(query, "skip");
            options.limit = number(query, "limit").map(|v| v as u32);
            options.sort_field = text(query, "sort_field");
            options.sort_order = text(query, "sort_order");
            options.parent_uuid = text(query, "parent_uuid");
            options.statuses = list(query, "statuses");
            options.artifact_types = list(query, "artifact_types");
            options.fingerprint = text(query, "fingerprint");
            options.search_query = text(query, "search_query");
            options.start_time = text(query, "start_time");
            options.end_time = text(query, "end_time");
            wire_value(client.artifact_scans().list(&options, None).await)
        }
        ("ModelSecurityArtifactScansClient", "create") => wire_value(
            client
                .artifact_scans()
                .create(&typed(&case["body"]), None)
                .await,
        ),
        ("ModelSecurityArtifactScansClient", "lookup") => wire_value(
            client
                .artifact_scans()
                .lookup(&typed(&case["body"]), None)
                .await,
        ),
        ("ModelSecurityArtifactScansClient", "create_upload_url") => {
            wire_value(client.artifact_scans().create_upload_url(None).await)
        }
        ("ModelSecurityArtifactScansClient", "get") => {
            wire_value(client.artifact_scans().get(id("scan_uuid"), None).await)
        }
        ("ModelSecurityArtifactScansClient", "list_evaluations") => {
            let mut options = ArtifactScanEvaluationListOptions::default();
            options.skip = number(query, "skip");
            options.limit = number(query, "limit").map(|v| v as u32);
            options.sort_field = text(query, "sort_field");
            options.sort_order = text(query, "sort_order");
            options.result = text(query, "result");
            options.rule_instance_uuid = text(query, "rule_instance_uuid");
            wire_value(
                client
                    .artifact_scans()
                    .list_evaluations(id("scan_uuid"), &options, None)
                    .await,
            )
        }
        ("ModelSecurityArtifactScansClient", "list_violations") => {
            let mut options = ArtifactScanViolationListOptions::default();
            options.skip = number(query, "skip");
            options.limit = number(query, "limit").map(|v| v as u32);
            wire_value(
                client
                    .artifact_scans()
                    .list_violations(id("scan_uuid"), &options, None)
                    .await,
            )
        }
        ("ModelSecurityArtifactsClient", "list") => {
            let mut options = ArtifactListOptions::new(text(query, "artifact_type").unwrap());
            options.skip = number(query, "skip");
            options.limit = number(query, "limit").map(|v| v as u32);
            options.search_query = text(query, "search_query");
            options.fingerprint = text(query, "fingerprint");
            options.latest_version_outcomes = list(query, "latest_version_outcomes");
            options.latest_version_source_types = list(query, "latest_version_source_types");
            options.latest_version_channels = list(query, "latest_version_channels");
            options.sort_field = text(query, "sort_field");
            options.sort_order = text(query, "sort_order");
            options.start_time = text(query, "start_time");
            options.end_time = text(query, "end_time");
            wire_value(client.artifacts().list(&options, None).await)
        }
        ("ModelSecurityArtifactsClient", "get") => {
            wire_value(client.artifacts().get(id("uuid"), None).await)
        }
        ("ModelSecuritySupplyChainGroupsClient", "list") => {
            let mut options = SupplyChainGroupListOptions::default();
            options.skip = number(query, "skip");
            options.limit = number(query, "limit").map(|v| v as u32);
            options.sort_field = text(query, "sort_field");
            options.sort_dir = text(query, "sort_dir");
            options.search_query = text(query, "search_query");
            options.source_types = list(query, "source_types");
            wire_value(
                client
                    .supply_chain_security_groups()
                    .list(&options, None)
                    .await,
            )
        }
        ("ModelSecuritySupplyChainGroupsClient", "create") => wire_value(
            client
                .supply_chain_security_groups()
                .create(&typed(&case["body"]), None)
                .await,
        ),
        ("ModelSecuritySupplyChainGroupsClient", "get") => wire_value(
            client
                .supply_chain_security_groups()
                .get(id("scsg_uuid"), None)
                .await,
        ),
        ("ModelSecuritySupplyChainGroupsClient", "update") => wire_value(
            client
                .supply_chain_security_groups()
                .update(id("scsg_uuid"), &typed(&case["body"]), None)
                .await,
        ),
        ("ModelSecuritySupplyChainGroupsClient", "delete") => client
            .supply_chain_security_groups()
            .delete(id("scsg_uuid"), None)
            .await
            .map(|()| Value::Null),
        ("ModelSecuritySupplyChainGroupsClient", "list_rule_instances") => {
            let mut options = SupplyChainRuleInstanceListOptions::default();
            options.skip = number(query, "skip");
            options.limit = number(query, "limit").map(|v| v as u32);
            options.artifact_type = text(query, "artifact_type");
            options.security_rule_uuid = text(query, "security_rule_uuid");
            options.state = text(query, "state");
            options.is_custom = flag(query, "is_custom");
            wire_value(
                client
                    .supply_chain_security_groups()
                    .list_rule_instances(id("scsg_uuid"), &options, None)
                    .await,
            )
        }
        ("ModelSecuritySupplyChainGroupsClient", "update_rule_instances") => wire_value(
            client
                .supply_chain_security_groups()
                .update_rule_instances(id("scsg_uuid"), &typed(&case["body"]), None)
                .await,
        ),
        ("ModelSecuritySupplyChainGroupsClient", "get_rule_instance") => wire_value(
            client
                .supply_chain_security_groups()
                .get_rule_instance(id("scsg_uuid"), id("rule_instance_uuid"), None)
                .await,
        ),
        ("ModelSecurityArtifactOverridesClient", "list") => {
            let mut options = ArtifactOverrideListOptions::default();
            options.skip = number(query, "skip");
            options.limit = number(query, "limit").map(|v| v as u32);
            options.sort_field = text(query, "sort_field");
            options.sort_dir = text(query, "sort_dir");
            options.artifact_type = text(query, "artifact_type");
            options.artifact_name = text(query, "artifact_name");
            options.fingerprint = text(query, "fingerprint");
            options.trusted_by = text(query, "trusted_by");
            options.q = text(query, "q");
            wire_value(client.artifact_overrides().list(&options, None).await)
        }
        ("ModelSecurityArtifactOverridesClient", "create") => wire_value(
            client
                .artifact_overrides()
                .create(&typed(&case["body"]), None)
                .await,
        ),
        ("ModelSecurityArtifactOverridesClient", "get") => wire_value(
            client
                .artifact_overrides()
                .get(id("override_uuid"), None)
                .await,
        ),
        ("ModelSecurityArtifactOverridesClient", "delete") => client
            .artifact_overrides()
            .delete(id("override_uuid"), None)
            .await
            .map(|()| Value::Null),
        key => panic!("unbound fixture call {key:?}"),
    }
}

#[tokio::test]
async fn all_21_adopted_operations_match_their_independent_wire_fixtures() {
    let mut operations = std::collections::BTreeSet::new();
    for (source, base) in [
        ("model-security-dp", DATA),
        ("model-security-mgmt", MANAGEMENT),
    ] {
        for case in cases(PAN_DEV_WIRE, source) {
            let (client, wire, _) = clients();
            wire.push(Expected::from_case(base, &case));
            let actual = call(&client, &case)
                .await
                .unwrap_or_else(|error| panic!("{}: {error:?}", case["name"]));
            // Typed models must return exactly the wire value they received.
            assert_eq!(
                actual,
                case.get("responseBody").cloned().unwrap_or(Value::Null),
                "{}",
                case["name"]
            );
            wire.done();
            operations.insert(case["operationId"].as_str().unwrap().to_owned());
        }
    }
    assert_eq!(operations.len(), 21);
}

#[tokio::test]
async fn invalid_identifiers_queries_and_bodies_are_rejected_before_authentication() {
    let (client, wire, token) = clients();
    let scans = client.artifact_scans();
    let groups = client.supply_chain_security_groups();
    let overrides = client.artifact_overrides();
    let validation = |result: Result<Value>| {
        assert_eq!(result.unwrap_err().kind(), ErrorKind::Validation);
    };
    validation(wire_value(scans.get("not-a-uuid", None).await));
    validation(wire_value(client.artifacts().get("../escape", None).await));
    validation(wire_value(groups.get("", None).await));
    validation(wire_value(
        groups.get_rule_instance(ID, "not-a-uuid", None).await,
    ));
    validation(
        overrides
            .delete("not-a-uuid", None)
            .await
            .map(|()| Value::Null),
    );
    // Query values outside the pinned vocabulary or bounds never leave the process.
    let mut options = ArtifactScanListOptions::default();
    options.sort_order = Some("sideways".into());
    validation(wire_value(scans.list(&options, None).await));
    let mut options = ArtifactScanListOptions::default();
    options.limit = Some(0);
    validation(wire_value(scans.list(&options, None).await));
    let mut options = ArtifactScanListOptions::default();
    options.parent_uuid = Some("not-a-uuid".into());
    validation(wire_value(scans.list(&options, None).await));
    validation(wire_value(
        client
            .artifacts()
            .list(&ArtifactListOptions::new(""), None)
            .await,
    ));
    let mut options = SupplyChainRuleInstanceListOptions::default();
    options.security_rule_uuid = Some("not-a-uuid".into());
    validation(wire_value(
        groups.list_rule_instances(ID, &options, None).await,
    ));
    // A closed request body rejects an undeclared member.
    let body: management::ScsgRuleInstancesBulkPatchRequest =
        serde_json::from_value(json!({"rule_instances":{},"unexpected":true})).unwrap();
    validation(wire_value(
        groups.update_rule_instances(ID, &body, None).await,
    ));
    assert_eq!(wire.calls(), 0);
    assert_eq!(token.calls(), 0);
}

#[tokio::test]
async fn offset_walks_stop_on_reported_totals_and_ignore_capped_counts() {
    let scan = cases(PAN_DEV_WIRE, "model-security-dp")
        .into_iter()
        .find(|case| case["name"] == "get_artifact_scan_v1_artifact_scans__scan_uuid__get__minimal")
        .unwrap()["responseBody"]
        .clone();
    let page = |total: u64, capped: bool| json!({"scans":[scan.clone(), scan.clone()],"pagination":{"total_items":total},"count_capped":capped});
    let (client, wire, _) = clients();
    for (skip, reply) in [(0, page(4, false)), (2, page(4, false))] {
        let mut expected = Expected {
            base: DATA.into(),
            method: Method::GET,
            path: "/v1/artifact-scans".into(),
            query: Default::default(),
            body: None,
            content_type: None,
            headers: Vec::new(),
            status: 200,
            reply: Some(reply),
        };
        expected.query.insert("limit".into(), vec!["2".into()]);
        expected.query.insert("skip".into(), vec![skip.to_string()]);
        wire.push(expected);
    }
    let mut options = ArtifactScanListOptions::default();
    options.limit = Some(2);
    let all = client
        .artifact_scans()
        .list_all(options.clone(), CollectOptions::default(), None)
        .await
        .unwrap();
    assert_eq!(all.items.len(), 4);
    wire.done();
    // A capped total of 2 must not end the walk after the first full page.
    for (skip, reply) in [
        (0, page(2, true)),
        (
            2,
            json!({"scans":[],"pagination":{"total_items":2},"count_capped":true}),
        ),
    ] {
        let mut expected = Expected {
            base: DATA.into(),
            method: Method::GET,
            path: "/v1/artifact-scans".into(),
            query: Default::default(),
            body: None,
            content_type: None,
            headers: Vec::new(),
            status: 200,
            reply: Some(reply),
        };
        expected.query.insert("limit".into(), vec!["2".into()]);
        expected.query.insert("skip".into(), vec![skip.to_string()]);
        wire.push(expected);
    }
    let all = client
        .artifact_scans()
        .list_all(options, CollectOptions::default(), None)
        .await
        .unwrap();
    assert_eq!(all.items.len(), 2);
    wire.done();
}

fn rule(with_fields: bool) -> Value {
    let mut rule = json!({"uuid":ID,"name":"rule","description":"description","rule_type":"FUTURE_TYPE","compatible_sources":[],"default_state":"FUTURE_STATE","remediation":{"description":"fix","steps":[],"url":"https://example.test/fix"}});
    if with_fields {
        rule["editable_fields"] = json!([]);
        rule["constant_values"] = json!({});
        rule["default_values"] = json!({});
    }
    rule
}

#[tokio::test]
async fn rule_responses_without_the_three_formerly_required_fields_decode() {
    let (client, wire, _) = clients();
    // The current service omits these three fields; 0.2.5 failed to decode such a rule.
    expect(
        &wire,
        MANAGEMENT,
        Method::GET,
        &format!("/v1/security-rules/{ID}"),
        rule(false),
    );
    let decoded = client.security_rules().get(ID, None).await.unwrap();
    assert!(decoded.editable_fields.is_empty());
    assert_eq!(decoded.constant_values.iter().count(), 0);
    assert_eq!(decoded.default_values.iter().count(), 0);
    expect(
        &wire,
        MANAGEMENT,
        Method::GET,
        "/v1/security-rules",
        json!({"pagination":{"total_items":1},"rules":[rule(false), rule(true)]}),
    );
    let listed = client
        .security_rules()
        .list(&ModelSecurityRuleListOptions::default(), None)
        .await
        .unwrap();
    assert_eq!(listed.rules.len(), 2);
    // A rule embedded in a rule instance is relaxed the same way.
    let instance = json!({"uuid":ID,"tsg_id":"123456789","security_group_uuid":OTHER,"state":"BLOCKING","rule":rule(false)});
    expect(
        &wire,
        MANAGEMENT,
        Method::GET,
        &format!("/v1/security-groups/{OTHER}/rule-instances/{ID}"),
        instance.clone(),
    );
    client
        .security_groups()
        .get_rule_instance(OTHER, ID, None)
        .await
        .unwrap();
    expect(
        &wire,
        MANAGEMENT,
        Method::GET,
        &format!("/v1/security-groups/{OTHER}/rule-instances"),
        json!({"pagination":{"total_items":1},"rule_instances":[instance]}),
    );
    client
        .security_groups()
        .list_rule_instances(
            OTHER,
            &ModelSecurityRuleInstanceListOptions::default(),
            None,
        )
        .await
        .unwrap();
    wire.done();
}

#[test]
fn presence_waiver_is_response_only_and_frozen_roots_are_unchanged() {
    // The typed model validates against the relaxed clone in every response mode.
    for mode in [Mode::Response, Mode::ResponseWithoutDefaults] {
        ModelSecurityRuleResponse::parse(rule(false), mode).unwrap();
        ModelSecurityRuleResponse::parse(rule(true), mode).unwrap();
    }
    // Request validation still requires all three fields.
    assert!(ModelSecurityRuleResponse::parse(rule(false), Mode::Request).is_err());
    ModelSecurityRuleResponse::parse(rule(true), Mode::Request).unwrap();
    // The frozen 0.34.0 root keeps its historical acceptance.
    assert!(
        validation::parse(
            "ModelSecurityRuleResponseSchema",
            rule(false),
            Mode::Response
        )
        .is_err()
    );
    validation::parse(
        "ModelSecurityRuleResponseSchema",
        rule(true),
        Mode::Response,
    )
    .unwrap();
    // Present values still round-trip exactly.
    let decoded = ModelSecurityRuleResponse::parse(rule(true), Mode::Response).unwrap();
    assert_eq!(serde_json::to_value(decoded).unwrap(), rule(true));
}

#[tokio::test]
async fn existing_models_expose_the_new_fields_as_typed_views() {
    let (client, wire, _) = clients();
    let scan = json!({"uuid":ID,"tsg_id":"123456789","created_at":"created","updated_at":"updated","model_uri":"s3://fixture/model","owner":"owner","scan_origin":"MODEL_SECURITY_SDK","security_group_uuid":OTHER,"security_group_name":"group","eval_outcome":"ALLOWED","source_type":"LOCAL",
        "channel":"CI_CD","model_uuid":OTHER,"supply_chain_security_group_uuid":ID,"supply_chain_security_group_name":"scsg"});
    expect(
        &wire,
        DATA,
        Method::GET,
        &format!("/v1/scans/{ID}"),
        scan.clone(),
    );
    let decoded = client.scans().get(ID, None).await.unwrap();
    assert!(matches!(
        &decoded.channel,
        Patch::Value(data_plane::Channel::CICD)
    ));
    assert!(matches!(&decoded.model_uuid, Patch::Value(value) if value == OTHER));
    assert!(
        matches!(&decoded.supply_chain_security_group_name, Patch::Value(value) if value == "scsg")
    );
    assert_eq!(serde_json::to_value(&decoded).unwrap(), scan);
    // An older response without the fields, an explicit null and an unfamiliar value all survive.
    for (channel, expected) in [
        (None, "unset"),
        (Some(Value::Null), "null"),
        (Some(json!("FUTURE")), "unknown"),
    ] {
        let mut value = scan.clone();
        match channel {
            None => {
                value.as_object_mut().unwrap().remove("channel");
            }
            Some(channel) => value["channel"] = channel,
        }
        expect(
            &wire,
            DATA,
            Method::GET,
            &format!("/v1/scans/{ID}"),
            value.clone(),
        );
        let decoded = client.scans().get(ID, None).await.unwrap();
        match expected {
            "unset" => assert!(matches!(decoded.channel, Patch::Unset)),
            "null" => assert!(matches!(decoded.channel, Patch::Null)),
            _ => assert!(
                matches!(&decoded.channel, Patch::Value(data_plane::Channel::Unknown(v)) if v == "FUTURE")
            ),
        }
        assert_eq!(serde_json::to_value(&decoded).unwrap(), value);
    }
    // SKIPPED is a current evaluation result; the result field stays an open string.
    let evaluation = json!({"uuid":ID,"tsg_id":"123456789","created_at":"created","updated_at":"updated","result":"SKIPPED","violation_count":0,"rule_instance_uuid":OTHER,"scan_uuid":OTHER,"rule_name":"rule","rule_description":"description","rule_instance_state":"BLOCKING","analysis_type":"dynamic"});
    expect(
        &wire,
        DATA,
        Method::GET,
        &format!("/v1/evaluations/{ID}"),
        evaluation.clone(),
    );
    let decoded = client.scans().get_evaluation(ID, None).await.unwrap();
    assert_eq!(decoded.result, "SKIPPED");
    assert!(matches!(
        &decoded.analysis_type,
        Optional::Value(data_plane::AnalysisType::Dynamic)
    ));
    assert_eq!(serde_json::to_value(&decoded).unwrap(), evaluation);
    wire.done();
}

#[tokio::test]
async fn custom_rule_create_sends_artifact_type_and_list_filters_reach_the_wire() {
    let (client, wire, token) = clients();
    let custom = json!({"uuid":ID,"tsg_id":"123456789","name":"custom","description":"description","compatible_sources":["LOCAL"],"violation_message":"violation","remediation_message":null,"is_archived":false,"created_by":null,"updated_by":null,"artifact_type":"SKILL"});
    let body = json!({"name":"custom","compatible_sources":["LOCAL"],"condition":{"type":"label","key":"env","operator":"exists"},"violation_message":"violation","artifact_type":"SKILL"});
    wire.push(Expected {
        base: MANAGEMENT.into(),
        method: Method::POST,
        path: "/v1/custom-rules".into(),
        query: Default::default(),
        body: Some(body.clone()),
        content_type: None,
        headers: Vec::new(),
        status: 201,
        reply: Some(custom.clone()),
    });
    let request: CustomRuleCreateRequest = serde_json::from_value(body).unwrap();
    assert!(matches!(
        &request.artifact_type,
        Optional::Value(management::SupplyChainArtifactType::SKILL)
    ));
    let created = client.custom_rules().create(&request, None).await.unwrap();
    assert!(matches!(
        &created.artifact_type,
        Optional::Value(management::SupplyChainArtifactType::SKILL)
    ));
    // The versioned request root stays closed and rejects an out-of-vocabulary type.
    let before = token.calls();
    for invalid in [
        json!({"name":"custom","compatible_sources":["LOCAL"],"condition":{"type":"label","key":"env","operator":"exists"},"violation_message":"violation","artifact_type":"PLUGIN"}),
        json!({"name":"custom","compatible_sources":["LOCAL"],"condition":{"type":"label","key":"env","operator":"exists"},"violation_message":"violation","unexpected":true}),
    ] {
        let request: CustomRuleCreateRequest = serde_json::from_value(invalid).unwrap();
        let error = client
            .custom_rules()
            .create(&request, None)
            .await
            .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Validation);
    }
    assert_eq!(token.calls(), before);
    for (path, base, key, reply) in [
        (
            "/v1/scans",
            DATA,
            "scans",
            json!({"pagination":{"total_items":0},"scans":[]}),
        ),
        (
            "/v1/security-rules",
            MANAGEMENT,
            "rules",
            json!({"pagination":{"total_items":0},"rules":[]}),
        ),
        (
            "/v1/custom-rules",
            MANAGEMENT,
            "custom",
            json!({"pagination":{"total_items":0},"custom_rules":[]}),
        ),
    ] {
        let mut expected = Expected {
            base: base.into(),
            method: Method::GET,
            path: path.into(),
            query: Default::default(),
            body: None,
            content_type: None,
            headers: Vec::new(),
            status: 200,
            reply: Some(reply),
        };
        if key == "scans" {
            expected.query.insert("model_uuid".into(), vec![ID.into()]);
            expected.query.insert(
                "supply_chain_security_group_uuid".into(),
                vec![OTHER.into()],
            );
        } else {
            expected
                .query
                .insert("artifact_type".into(), vec!["SKILL".into()]);
        }
        wire.push(expected);
    }
    let mut scans = ModelSecurityScanListOptions::default();
    scans.model_uuid = Some(ID.into());
    scans.supply_chain_security_group_uuid = Some(OTHER.into());
    client.scans().list(&scans, None).await.unwrap();
    let mut rules = ModelSecurityRuleListOptions::default();
    rules.artifact_type = Some("SKILL".into());
    client.security_rules().list(&rules, None).await.unwrap();
    let mut custom_rules = CustomRuleListOptions::default();
    custom_rules.artifact_type = Some("SKILL".into());
    client
        .custom_rules()
        .list(&custom_rules, None)
        .await
        .unwrap();
    wire.done();
}
