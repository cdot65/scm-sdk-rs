//! DLP resource families and incident APIs adopted from the pinned pan.dev
//! 5c22b41 DLP specifications.
#![cfg(feature = "dlp")]
#[path = "adoption/mod.rs"]
mod adoption;
use adoption::{ADOPTION_WIRE, Expected, Token, Wire, cases, flag, list, number, text};
use bytes::Bytes;
use http::Method;
use scm_sdk::{
    Client, Endpoint, ErrorKind, Result,
    auth::Authentication,
    data::Patch,
    dlp::{models::BinaryFile, models::api_v1, models::api_v2, *},
    pagination::CollectOptions,
    validation::{self, Mode},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::sync::Arc;

const BASE: &str = "https://api.dlp.example";

fn clients() -> (DlpClient, Arc<Wire>, Arc<Token>) {
    let wire = Arc::new(Wire::default());
    let token = Token::new();
    let client = Client::builder(Endpoint::parse(BASE).unwrap())
        .transport(wire.clone())
        .authentication(Authentication::oauth(token.clone(), true))
        .build()
        .unwrap();
    (DlpClient::new(client).unwrap(), wire, token)
}
fn typed<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).expect("fixture decodes as its typed request")
}
fn wire_value<T: Serialize>(value: Result<T>) -> Result<Value> {
    value.map(|value| serde_json::to_value(value).unwrap())
}
fn empty(value: Result<()>) -> Result<Value> {
    value.map(|()| Value::Null)
}
fn spring(query: &Value) -> SpringListParams {
    let mut params = SpringListParams::new();
    params.page = number(query, "page");
    params.size = number(query, "size").map(|v| v as u32);
    params.sort = list(query, "sort").unwrap_or_default();
    params
}
fn file(name: &str) -> BinaryFile {
    BinaryFile::new(Bytes::from_static(b"fixture file bytes"))
        .unwrap()
        .with_filename(name)
        .unwrap()
}

async fn call(client: &DlpClient, case: &Value) -> Result<Value> {
    let query = &case["query"];
    let ids = &case["pathParameters"];
    let id = |name: &str| ids[name].as_str().unwrap();
    let body = &case["body"];
    let region = text(query, "region");
    let region = region.as_deref();
    let class = case["call"]["className"].as_str().unwrap();
    let member = case["call"]["member"].as_str().unwrap();
    match (class, member) {
        ("PeripheralsClient", "list") => {
            let mut params = PeripheralListParams::default();
            params.page = number(query, "page");
            params.size = number(query, "size").map(|v| v as u32);
            params.sort = list(query, "sort").unwrap_or_default();
            params.peripheral_type = text(query, "peripheral-type");
            params.with_groups = flag(query, "with-groups");
            wire_value(client.peripherals().list(&params, None).await)
        }
        ("PeripheralsClient", "create") => {
            wire_value(client.peripherals().create(&typed(body), None).await)
        }
        ("PeripheralsClient", "get") => {
            wire_value(client.peripherals().get(id("resourceId"), None).await)
        }
        ("PeripheralsClient", "replace") => wire_value(
            client
                .peripherals()
                .replace(id("resourceId"), &typed(body), None)
                .await,
        ),
        ("PeripheralsClient", "delete") => {
            empty(client.peripherals().delete(id("resourceId"), None).await)
        }
        ("OcrEnablementClient", "get") => wire_value(
            client
                .ocr()
                .get(text(query, "target-service-name").as_deref(), None)
                .await,
        ),
        ("OcrEnablementClient", "update") => empty(client.ocr().update(&typed(body), None).await),
        ("EndpointPoliciesClient", "list") => {
            let mut params = EndpointPolicyListParams::default();
            params.page = number(query, "page");
            params.size = number(query, "size").map(|v| v as u32);
            params.sort = list(query, "sort").unwrap_or_default();
            params.enabled = flag(query, "enabled");
            wire_value(client.endpoint_policies().list(&params, None).await)
        }
        ("EndpointPoliciesClient", "create") => {
            wire_value(client.endpoint_policies().create(&typed(body), None).await)
        }
        ("EndpointPoliciesClient", "get") => {
            wire_value(client.endpoint_policies().get(id("resourceId"), None).await)
        }
        ("EndpointPoliciesClient", "replace") => wire_value(
            client
                .endpoint_policies()
                .replace(id("resourceId"), &typed(body), None)
                .await,
        ),
        ("EndpointPoliciesClient", "patch") => wire_value(
            client
                .endpoint_policies()
                .patch(id("resourceId"), &typed(body), None)
                .await,
        ),
        ("EndpointPoliciesClient", "delete") => empty(
            client
                .endpoint_policies()
                .delete(id("resourceId"), None)
                .await,
        ),
        ("DocumentTypesClient", "list") => {
            wire_value(client.document_types().list(&spring(query), None).await)
        }
        ("DocumentTypesClient", "create") => {
            let parts = &case["multipart"];
            let mut upload = DocumentTypeUpload::new(typed(&parts["json"]));
            for name in parts["fileParts"].as_array().unwrap() {
                upload = match name.as_str().unwrap() {
                    "file" => upload.file(file("ignored.bin")),
                    "positive" => upload.positive(file("positive.txt")),
                    "negative" => upload.negative(file("negative.txt")),
                    other => panic!("unknown part {other}"),
                };
            }
            wire_value(client.document_types().create(&upload, None).await)
        }
        ("DocumentTypesClient", "get") => {
            wire_value(client.document_types().get(id("resourceId"), None).await)
        }
        ("DocumentTypesClient", "replace") => wire_value(
            client
                .document_types()
                .replace(id("resourceId"), &typed(body), None)
                .await,
        ),
        ("DocumentTypesClient", "patch") => wire_value(
            client
                .document_types()
                .patch(id("resourceId"), &typed(body), None)
                .await,
        ),
        ("DocumentTypesClient", "delete") => {
            empty(client.document_types().delete(id("resourceId"), None).await)
        }
        ("EdmDatasetsClient", "list") => {
            wire_value(client.edm_datasets().list(&spring(query), None).await)
        }
        ("EdmDatasetsClient", "get") => {
            wire_value(client.edm_datasets().get(id("resourceId"), None).await)
        }
        ("EdmDatasetsClient", "delete") => {
            empty(client.edm_datasets().delete(id("resourceId"), None).await)
        }
        ("ReportsClient", "get") => wire_value(
            client
                .reports()
                .get(id("reportId"), flag(query, "fetchSnippets"), None)
                .await,
        ),
        ("IncidentsClient", "query") => wire_value(
            client
                .incidents()
                .query(
                    &typed(body),
                    text(query, "include_data_profiles").map(|v| v == "true"),
                    None,
                )
                .await,
        ),
        ("IncidentsClient", "results") => {
            let mut params = IncidentResultsParams::new(
                text(query, "token").unwrap(),
                text(query, "offset").unwrap().parse().unwrap(),
                text(query, "pageSize").unwrap().parse().unwrap(),
            );
            if let Some(value) = text(query, "include_data_profiles") {
                params = params.include_data_profiles(value == "true");
            }
            wire_value(client.incidents().results(&params, None).await)
        }
        ("IncidentsClient", "export") => {
            wire_value(client.incidents().export(&typed(body), None).await)
        }
        ("IncidentsClient", "update") => {
            wire_value(client.incidents().update(&typed(body), None).await)
        }
        ("IncidentsClient", "get") => wire_value(
            client
                .incidents()
                .get(id("id"), flag(query, "includeSnippets"), None)
                .await,
        ),
        ("LegacyIncidentsClient", "list") => {
            let mut params = LegacyIncidentListParams::default();
            params.ascending = flag(query, "ascending");
            params.channel = text(query, "channel");
            params.start_time = text(query, "start_time");
            params.end_time = text(query, "end_time");
            params.file_shas = text(query, "file_shas");
            params.page_number = number(query, "page_number").map(|v| v as u32);
            params.page_size = number(query, "page_size").map(|v| v as u32);
            params.region = text(query, "region");
            params.report_ids = list(query, "report_ids");
            params.sort_by = text(query, "sort_by");
            params.user_ids = list(query, "user_ids");
            wire_value(client.legacy_incidents().list(&params, None).await)
        }
        ("LegacyIncidentsClient", "get") => wire_value(
            client
                .legacy_incidents()
                .get(id("incidentID"), region, None)
                .await,
        ),
        ("LegacyIncidentsClient", "set_assignee") => empty(
            client
                .legacy_incidents()
                .set_assignee(id("incidentID"), body.as_str().unwrap(), region, None)
                .await,
        ),
        ("LegacyIncidentsClient", "set_notes") => empty(
            client
                .legacy_incidents()
                .set_notes(id("incidentID"), body.as_str().unwrap(), region, None)
                .await,
        ),
        ("LegacyIncidentsClient", "delete_notes") => empty(
            client
                .legacy_incidents()
                .delete_notes(id("incidentID"), region, None)
                .await,
        ),
        ("LegacyIncidentsClient", "set_resolution_status") => empty(
            client
                .legacy_incidents()
                .set_resolution_status(id("incidentID"), body.as_str().unwrap(), region, None)
                .await,
        ),
        ("LegacyIncidentsClient", "list_assignees") => {
            wire_value(client.legacy_incidents().list_assignees(None).await)
        }
        ("LegacyIncidentsClient", "save_assignee") => empty(
            client
                .legacy_incidents()
                .save_assignee(&typed(body), None)
                .await,
        ),
        ("LegacyIncidentsClient", "get_assignee") => wire_value(
            client
                .legacy_incidents()
                .get_assignee(id("assigneeId"), None)
                .await,
        ),
        key => panic!("unbound fixture call {key:?}"),
    }
}

#[tokio::test]
async fn all_37_adopted_operations_match_their_independent_wire_fixtures() {
    let mut operations = std::collections::BTreeSet::new();
    for source in ["dlp-v2", "dlp-v1"] {
        for case in cases(ADOPTION_WIRE, source) {
            let (client, wire, _) = clients();
            wire.push(Expected::from_case(BASE, &case));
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
    assert_eq!(operations.len(), 37);
}

#[tokio::test]
async fn responses_tolerate_null_and_absent_members_and_unknown_values() {
    let (client, wire, _) = clients();
    // The service serializes unset members as null; none of them is required.
    let peripheral = json!({"id":"p-1","name":null,"description":null,"type":"future_type","version":3,
        "groups":null,"audit_metadata":null,"future_member":{"kept":true}});
    wire.push(Expected::new(
        BASE,
        Method::GET,
        "/v2/api/peripherals/p-1",
        peripheral.clone(),
    ));
    let decoded = client.peripherals().get("p-1", None).await.unwrap();
    assert!(matches!(decoded.name, Patch::Null));
    assert!(matches!(decoded.vendor_id, Patch::Unset));
    assert!(matches!(&decoded.r#type, Patch::Value(value) if value.as_str() == "future_type"));
    assert_eq!(serde_json::to_value(&decoded).unwrap(), peripheral);
    // An empty object is a valid response for every current resource.
    wire.push(Expected::new(BASE, Method::GET, "/v2/api/ocr", json!({})));
    client.ocr().get(None, None).await.unwrap();
    // A page whose envelope members are null ends the walk without an error.
    wire.push(
        Expected::new(
            BASE,
            Method::GET,
            "/v2/api/edm-datasets",
            json!({"content":null,"last":null,"totalPages":null}),
        )
        .query("page", &["0"])
        .query("size", &["50"]),
    );
    let all = client
        .edm_datasets()
        .list_all(
            &EdmDatasetListParams::new(),
            CollectOptions::default(),
            None,
        )
        .await
        .unwrap();
    assert!(all.items.is_empty());
    wire.done();
}

#[tokio::test]
async fn spring_walks_follow_last_and_total_pages() {
    let (client, wire, _) = clients();
    let policy = |name: &str| json!({"id":name,"name":name});
    for (page, reply) in [
        (
            0,
            json!({"content":[policy("a"), policy("b")],"last":false,"totalPages":2}),
        ),
        (
            1,
            json!({"content":[policy("c")],"last":true,"totalPages":2}),
        ),
    ] {
        wire.push(
            Expected::new(BASE, Method::GET, "/v2/api/endpoint-policies", reply)
                .query("page", &[&page.to_string()])
                .query("size", &["2"])
                .query("enabled", &["true"]),
        );
    }
    let mut params = EndpointPolicyListParams::default();
    params.size = Some(2);
    params.enabled = Some(true);
    let all = client
        .endpoint_policies()
        .list_all(&params, CollectOptions::default(), None)
        .await
        .unwrap();
    assert_eq!(all.items.len(), 3);
    wire.done();
}

#[tokio::test]
async fn invalid_requests_are_rejected_before_authentication() {
    let (client, wire, token) = clients();
    let validation = |result: Result<Value>| {
        assert_eq!(result.unwrap_err().kind(), ErrorKind::Validation);
    };
    // A peripheral must be exactly one tagged variant with its required members.
    for invalid in [
        json!({"type":"usb"}),
        json!({"type":"printer","name":"p"}),
        json!({"type":"network_share","name":"n"}),
        json!({"type":"scanner","name":"s"}),
        json!({"name":"untyped"}),
    ] {
        let body: api_v2::PeripheralRequest = serde_json::from_value(invalid).unwrap();
        validation(wire_value(client.peripherals().create(&body, None).await));
    }
    // Enumerated request and query values stay inside the pinned vocabulary.
    let body: api_v2::OcrEnablementRequest = serde_json::from_value(
        json!({"ocr_enablement":"ENABLED","target_service_name":"not-a-service"}),
    )
    .unwrap();
    validation(empty(client.ocr().update(&body, None).await));
    validation(wire_value(
        client.ocr().get(Some("control\ncharacter"), None).await,
    ));
    let mut params = LegacyIncidentListParams::default();
    params.region = Some("moon".into());
    validation(wire_value(
        client.legacy_incidents().list(&params, None).await,
    ));
    // Sibling routes are never accepted as identifiers.
    validation(wire_value(
        client.incidents().get("download", None, None).await,
    ));
    validation(empty(
        client
            .legacy_incidents()
            .set_notes("assignee", "note", None, None)
            .await,
    ));
    validation(wire_value(
        client
            .incidents()
            .results(&IncidentResultsParams::new("", 0, 50), None)
            .await,
    ));
    validation(wire_value(
        client
            .incidents()
            .results(&IncidentResultsParams::new("token", 0, 0), None)
            .await,
    ));
    let size_zero = {
        let mut params = SpringListParams::new();
        params.size = Some(0);
        params
    };
    validation(wire_value(
        client.document_types().list(&size_zero, None).await,
    ));
    assert_eq!(wire.calls(), 0);
    assert_eq!(token.calls(), 0);
}

#[test]
fn merge_patch_requests_use_real_member_types_not_the_published_wrappers() {
    // Upstream publishes every patch member as a `{present, undefined}` object.
    // On the wire a member is the value itself, and null clears a clearable one.
    let root = "vendor:dlp-v2:5c22b41:EndpointPolicyPatchRequest";
    let valid = json!({"name":"policy","type":"data_in_motion","severity":"high","enabled":true,
        "scope":{},"response":{},"description":null,"priority":null});
    let sample: Value = serde_json::from_str::<Value>(ADOPTION_WIRE).unwrap()["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == "patchEndpointPolicy__minimal")
        .unwrap()["body"]
        .clone();
    validation::parse(root, sample.clone(), Mode::Request).unwrap();
    let mut cleared = sample.clone();
    cleared["description"] = Value::Null;
    validation::parse(root, cleared.clone(), Mode::Request).unwrap();
    let typed: api_v2::EndpointPolicyPatchRequest =
        serde_json::from_value(cleared.clone()).unwrap();
    assert!(matches!(typed.description, Patch::Null));
    assert_eq!(serde_json::to_value(&typed).unwrap(), cleared);
    // The published wrapper shape is not what the wire carries.
    let mut wrapped = valid;
    wrapped["name"] = json!({"present":true,"undefined":false});
    assert!(validation::parse(root, wrapped, Mode::Request).is_err());
}

#[test]
fn incident_models_validate_through_their_pinned_roots() {
    // The typed model's own validator and the client's body root agree.
    let request = json!({"time_range":"HOUR_24"});
    api_v1::IncidentInventoryRequest::parse(request.clone(), Mode::Request).unwrap();
    validation::parse(
        "vendor:dlp-v1:5c22b41:getIncidentInventory:body",
        request,
        Mode::Request,
    )
    .unwrap();
    for invalid in [json!({}), json!({"time_range":"since_forever"})] {
        assert!(api_v1::IncidentInventoryRequest::parse(invalid.clone(), Mode::Request).is_err());
        assert!(
            validation::parse(
                "vendor:dlp-v1:5c22b41:getIncidentInventory:body",
                invalid,
                Mode::Request
            )
            .is_err()
        );
    }
}

#[tokio::test]
async fn an_unfamiliar_detection_rule_type_no_longer_fails_a_data_profile_response() {
    let (client, wire, token) = clients();
    let known = json!({"rule_type":"expression_tree","expression_tree":{"operator_type":"and","rule_item":{"detection_technique":"regex","match_type":"include"}}});
    let future = json!({"rule_type":"future_rule","future_member":{"kept":true}});
    let profile = json!({"id":"profile-1","name":"Confidential","detection_rules":[known.clone(), future.clone()]});
    // 0.2.5 rejected the whole profile, and the whole page, on the unfamiliar rule.
    assert!(
        validation::parse("DataProfileResponseSchema", profile.clone(), Mode::Response).is_err()
    );
    wire.push(Expected::new(
        BASE,
        Method::GET,
        "/v2/api/data-profiles/profile-1",
        profile.clone(),
    ));
    let decoded = client.data_profiles().get("profile-1", None).await.unwrap();
    assert_eq!(serde_json::to_value(&decoded).unwrap(), profile);
    wire.push(
        Expected::new(
            BASE,
            Method::GET,
            "/v2/api/data-profiles",
            json!({"content":[profile.clone()],"last":true}),
        )
        .query("page", &["0"])
        .query("size", &["50"]),
    );
    let all = client
        .data_profiles()
        .list_all(
            &DataProfileListParams::new(),
            CollectOptions::default(),
            None,
        )
        .await
        .unwrap();
    assert_eq!(all.items.len(), 1);
    wire.done();
    // Requests stay closed: an unfamiliar rule type is rejected before authentication.
    let before = token.calls();
    let body =
        serde_json::from_value(json!({"name":"Confidential","detection_rules":[future]})).unwrap();
    let error = client
        .data_profiles()
        .create(&body, None)
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Validation);
    assert_eq!(token.calls(), before);
    assert_eq!(wire.calls(), 2);
}
