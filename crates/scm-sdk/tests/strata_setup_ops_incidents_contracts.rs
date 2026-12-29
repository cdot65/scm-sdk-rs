#![cfg(all(
    feature = "strata-setup",
    feature = "strata-operations",
    feature = "strata-incidents"
))]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Result, Secret, Session,
    data::Patch,
    strata::{
        Container, DEFAULT_STRATA_ENDPOINT, HEADER_PANW_REGION, HEADER_PRISMA_TENANT,
        JobPollOptions, ListOptions, StrataClient,
        incidents::IncidentSearchOptions,
        setup::models::{
            device::DeviceUpdateModel,
            folder::{FolderCreateModel, FolderUpdateModel},
            label::{LabelCreateModel, LabelUpdateModel},
            snippet::{SnippetCreateModel, SnippetUpdateModel},
            variable::{VariableCreateModel, VariableUpdateModel},
        },
    },
    transport::{Transport, TransportRequest, TransportResponse},
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};

struct MockTransport {
    requests: Mutex<Vec<TransportRequest>>,
    responses: Mutex<VecDeque<(StatusCode, Bytes, &'static str)>>,
}

impl MockTransport {
    fn new(responses: Vec<(StatusCode, &str)>) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            responses: Mutex::new(
                responses
                    .into_iter()
                    .map(|(status, body)| {
                        (status, Bytes::from(body.to_owned()), "application/json")
                    })
                    .collect(),
            ),
        })
    }

    fn with_content_types(responses: Vec<(StatusCode, Bytes, &'static str)>) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            responses: Mutex::new(responses.into_iter().collect()),
        })
    }

    fn count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

impl Transport for MockTransport {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(request);
            let (status, body, ct) = self.responses.lock().unwrap().pop_front().unwrap_or((
                StatusCode::INTERNAL_SERVER_ERROR,
                Bytes::new(),
                "application/json",
            ));
            let mut headers = HeaderMap::new();
            if !body.is_empty() {
                headers.insert("content-type", HeaderValue::from_static(ct));
            }
            Ok(TransportResponse::new(
                status,
                headers,
                Box::pin(stream::iter([Ok(body)])),
            ))
        })
    }
}

fn strata_client(transport: Arc<MockTransport>, limits: Limits) -> StrataClient {
    let strata = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let client = Client::builder(strata.clone())
        .bearer_token(Secret::new("synthetic-strata-token-30").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![strata])))
        .limits(limits)
        .build()
        .unwrap();
    StrataClient::new(client)
        .unwrap()
        .with_region("americas")
        .unwrap()
        .with_tenant_id("1234567890")
        .unwrap()
}

#[tokio::test]
async fn all_five_setup_clients_support_crud_list_fetch_and_array_envelope_quirks() {
    let transport = MockTransport::new(vec![
        // 1. Device: get (1-element array), update (1-element array), list, fetch
        (
            StatusCode::OK,
            r#"[{"id":"012345678901234","name":"fw-nyc-01","folder":"Shared","extra_hw":"v2"}]"#,
        ),
        (
            StatusCode::OK,
            r#"[{"id":"012345678901234","name":"fw-nyc-01","display_name":"NYC Core","folder":"Shared"}]"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"012345678901234","name":"fw-nyc-01","folder":"Shared"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"012345678901234","name":"fw-nyc-01","folder":"Shared"}],"limit":200,"offset":0,"total":1}"#,
        ),
        // 2. Folder: create, get, update, list, delete
        (
            StatusCode::CREATED,
            r#"{"id":"f-1","name":"Branch-East","parent":"All Firewalls"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"f-1","name":"Branch-East","parent":"All Firewalls"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"f-1","name":"Branch-East","parent":"All Firewalls","snippets":["snip-1"]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"f-1","name":"Branch-East","parent":"All Firewalls"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // 3. Label: create, get, update (1-element array), list, delete
        (StatusCode::CREATED, r#"{"id":"l-1","name":"prod"}"#),
        (StatusCode::OK, r#"{"id":"l-1","name":"prod"}"#),
        (
            StatusCode::OK,
            r#"[{"id":"l-1","name":"prod","description":"Production"}]"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"l-1","name":"prod"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // 4. Snippet: create, get, update, list, delete
        (StatusCode::CREATED, r#"{"id":"s-1","name":"base-sec"}"#),
        (StatusCode::OK, r#"{"id":"s-1","name":"base-sec"}"#),
        (
            StatusCode::OK,
            r#"{"id":"s-1","name":"base-sec","description":"Hardened"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"s-1","name":"base-sec"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // 5. Variable: create, get, update, list, fetch, delete
        (
            StatusCode::CREATED,
            r#"{"id":"v-1","name":"$dns_ip","type":"ip-netmask","value":"10.0.0.53","folder":"Shared"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"v-1","name":"$dns_ip","type":"ip-netmask","value":"10.0.0.53","folder":"Shared"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"v-1","name":"$dns_ip","type":"ip-netmask","value":"10.0.0.54","folder":"Shared"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"v-1","name":"$dns_ip","type":"ip-netmask","value":"10.0.0.54","folder":"Shared"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"v-1","name":"$dns_ip","type":"ip-netmask","value":"10.0.0.54","folder":"Shared"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
    ]);

    let strata = strata_client(transport.clone(), Limits::default());

    // 1. Devices
    let dev = strata.devices();
    let got_dev = dev.get("012345678901234", None).await.unwrap();
    assert_eq!(got_dev.id, "012345678901234");
    assert!(got_dev.extensions.get("extra_hw").is_some());
    assert!(format!("{got_dev:?}").contains("REDACTED"));
    let dev_upd = DeviceUpdateModel::builder()
        .id("012345678901234".into())
        .display_name(Patch::Value("NYC Core".into()))
        .build()
        .unwrap();
    let upd_dev = dev.update("012345678901234", &dev_upd, None).await.unwrap();
    assert_eq!(upd_dev.display_name, Patch::Value("NYC Core".into()));
    assert_eq!(
        dev.list(&ListOptions::new(), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    assert_eq!(
        dev.fetch("fw-nyc-01", None).await.unwrap().unwrap().id,
        "012345678901234"
    );

    // 2. Folders
    let folders = strata.folders();
    let f_c = FolderCreateModel::builder()
        .name("Branch-East".into())
        .parent("All Firewalls".into())
        .build()
        .unwrap();
    let _ = folders.create(&f_c, None).await.unwrap();
    let _ = folders.get("f-1", None).await.unwrap();
    let f_u = FolderUpdateModel::builder()
        .id("f-1".into())
        .name("Branch-East".into())
        .parent("All Firewalls".into())
        .snippets(Patch::Value(vec!["snip-1".into()]))
        .build()
        .unwrap();
    let _ = folders.update("f-1", &f_u, None).await.unwrap();
    assert_eq!(
        folders
            .list(&ListOptions::new(), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    folders.delete("f-1", None).await.unwrap();

    // 3. Labels
    let labels = strata.labels();
    let l_c = LabelCreateModel::builder()
        .name("prod".into())
        .build()
        .unwrap();
    let _ = labels.create(&l_c, None).await.unwrap();
    let _ = labels.get("l-1", None).await.unwrap();
    let l_u = LabelUpdateModel::builder()
        .id("l-1".into())
        .name("prod".into())
        .description(Patch::Value("Production".into()))
        .build()
        .unwrap();
    let upd_l = labels.update("l-1", &l_u, None).await.unwrap();
    assert_eq!(upd_l.description, Patch::Value("Production".into()));
    assert_eq!(
        labels
            .list(&ListOptions::new(), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    labels.delete("l-1", None).await.unwrap();

    // 4. Snippets
    let snippets = strata.snippets();
    let s_c = SnippetCreateModel::builder()
        .name("base-sec".into())
        .build()
        .unwrap();
    let _ = snippets.create(&s_c, None).await.unwrap();
    let _ = snippets.get("s-1", None).await.unwrap();
    let s_u = SnippetUpdateModel::builder()
        .id("s-1".into())
        .name("base-sec".into())
        .description(Patch::Value("Hardened".into()))
        .build()
        .unwrap();
    let _ = snippets.update("s-1", &s_u, None).await.unwrap();
    assert_eq!(
        snippets
            .list(&ListOptions::new(), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    snippets.delete("s-1", None).await.unwrap();

    // 5. Variables
    let vars = strata.variables();
    let v_c = VariableCreateModel::builder()
        .name("$dns_ip".into())
        .r#type("ip-netmask".into())
        .value("10.0.0.53".into())
        .folder(Patch::Value("Shared".into()))
        .build()
        .unwrap();
    let _ = vars.create(&v_c, None).await.unwrap();
    let _ = vars.get("v-1", None).await.unwrap();
    let v_u = VariableUpdateModel::builder()
        .id("v-1".into())
        .name("$dns_ip".into())
        .r#type("ip-netmask".into())
        .value("10.0.0.54".into())
        .build()
        .unwrap();
    let _ = vars.update("v-1", &v_u, None).await.unwrap();
    assert_eq!(
        vars.list(
            &ListOptions::new().container(Container::folder("Shared").unwrap()),
            None,
        )
        .await
        .unwrap()
        .data
        .len(),
        1
    );
    assert_eq!(
        vars.fetch("$dns_ip", &Container::folder("Shared").unwrap(), None)
            .await
            .unwrap()
            .unwrap()
            .id,
        "v-1"
    );
    vars.delete("v-1", None).await.unwrap();

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 25);
    assert_eq!(
        reqs[0].url().path(),
        "/config/setup/v1/devices/012345678901234"
    );
    let dev_put: serde_json::Value = serde_json::from_slice(reqs[1].body()).unwrap();
    assert!(dev_put.get("id").is_none());
    assert_eq!(reqs[4].url().path(), "/config/setup/v1/folders");
    assert_eq!(reqs[9].url().path(), "/config/setup/v1/labels");
    assert_eq!(reqs[14].url().path(), "/config/setup/v1/snippets");
    assert_eq!(reqs[19].url().path(), "/config/setup/v1/variables");
}

#[tokio::test]
async fn local_config_validates_serial_downloads_xml_and_enforces_response_byte_limit() {
    let xml = Bytes::from_static(b"<config version=\"11.1.0\"><devices/></config>");
    let oversized = Bytes::from(vec![b'X'; 4096]);
    let transport = MockTransport::with_content_types(vec![
        (
            StatusCode::OK,
            Bytes::from_static(
                br#"[{"id":1,"serial":"012345678901234","local_version":"100","timestamp":"2026-12-19T00:00:00Z","xfmed_version":"100"}]"#,
            ),
            "application/json",
        ),
        (StatusCode::OK, xml.clone(), "application/xml"),
        (StatusCode::OK, oversized, "application/xml"),
    ]);

    let mut limits = Limits::default();
    limits.max_response_bytes = 2048;
    let strata = strata_client(transport.clone(), limits);
    let lc = strata.local_config();

    // Invalid device serial fails locally before dispatch.
    let bad_serial = lc.list_versions("not-a-serial", None).await.unwrap_err();
    assert_eq!(bad_serial.kind(), ErrorKind::Validation);
    assert_eq!(bad_serial.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(transport.count(), 0);

    let versions = lc.list_versions("012345678901234", None).await.unwrap();
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0].local_version, "100");

    let downloaded = lc.download("012345678901234", "100", None).await.unwrap();
    assert_eq!(downloaded, xml);

    // Oversized XML download rejected by Limits::max_response_bytes.
    let too_big = lc
        .download("012345678901234", "101", None)
        .await
        .unwrap_err();
    assert_eq!(too_big.kind(), ErrorKind::Limit);

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs[0].url().path(), "/operations/v1/local-config/versions");
    assert_eq!(reqs[1].url().path(), "/operations/v1/local-config/download");
    assert!(
        reqs[1]
            .url()
            .query()
            .unwrap()
            .contains("device=012345678901234")
    );
    assert!(reqs[1].url().query().unwrap().contains("version=100"));
}

#[tokio::test]
async fn device_operations_validates_serials_dispatches_all_seven_jobs_polls_and_is_non_replayable()
{
    let running_job = r#"{"jobId":"job-rt-1","progress":50,"state":"running","request":{"command":"route-table","devices":["012345678901234"]},"results":[]}"#;
    let done_job = r#"{"jobId":"job-rt-1","progress":100,"state":"complete","request":{"command":"route-table","devices":["012345678901234"]},"results":[{"device":"012345678901234","state":"complete","created_ts":"2026-12-19T00:00:00Z","updated_ts":"2026-12-19T00:00:05Z","details":{"msg":"ok"}}]}"#;
    let transport = MockTransport::new(vec![
        // route_table_and_wait: dispatch + running + complete
        (StatusCode::ACCEPTED, r#"{"job_id":"job-rt-1"}"#),
        (StatusCode::OK, running_job),
        (StatusCode::OK, done_job),
        // remaining 6 async dispatches
        (StatusCode::ACCEPTED, r#"{"job_id":"job-2"}"#),
        (StatusCode::ACCEPTED, r#"{"job_id":"job-3"}"#),
        (StatusCode::ACCEPTED, r#"{"job_id":"job-4"}"#),
        (StatusCode::ACCEPTED, r#"{"job_id":"job-5"}"#),
        (StatusCode::ACCEPTED, r#"{"job_id":"job-6"}"#),
        (StatusCode::ACCEPTED, r#"{"job_id":"job-7"}"#),
        // non-replayable POST failure (503 with max_retries=3 -> 1 attempt)
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
        // timeout check: dispatch + perpetually running status
        (StatusCode::ACCEPTED, r#"{"job_id":"job-timeout"}"#),
        (StatusCode::OK, running_job),
        (StatusCode::OK, running_job),
    ]);

    let mut limits = Limits::default();
    limits.max_retries = 3;
    let strata = strata_client(transport.clone(), limits);
    let ops = strata.device_operations();

    // 0 devices or >5 devices or invalid serial rejected locally.
    let zero_err = ops.route_table(&[], None).await.unwrap_err();
    assert_eq!(zero_err.kind(), ErrorKind::Validation);
    assert_eq!(zero_err.remote_outcome(), RemoteOutcome::NotSent);
    let six = vec!["012345678901234".to_owned(); 6];
    assert_eq!(
        ops.route_table(&six, None).await.unwrap_err().kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        ops.route_table(&["bad-serial".into()], None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(transport.count(), 0);

    let serials = vec!["012345678901234".to_owned()];
    let poll = JobPollOptions::new()
        .poll_interval(Duration::from_millis(1))
        .timeout(Duration::from_secs(2));
    let final_status = ops
        .route_table_and_wait(&serials, &poll, None)
        .await
        .unwrap();
    assert_eq!(final_status.state, "complete");

    assert_eq!(ops.fib_table(&serials, None).await.unwrap().job_id, "job-2");
    assert_eq!(ops.dns_proxy(&serials, None).await.unwrap().job_id, "job-3");
    assert_eq!(
        ops.device_interfaces(&serials, None).await.unwrap().job_id,
        "job-4"
    );
    assert_eq!(
        ops.device_rules(&serials, None).await.unwrap().job_id,
        "job-5"
    );
    assert_eq!(
        ops.bgp_policy_export(&serials, None).await.unwrap().job_id,
        "job-6"
    );
    assert_eq!(
        ops.logging_service_status(&serials, None)
            .await
            .unwrap()
            .job_id,
        "job-7"
    );

    // Non-replayable POST check
    let before = transport.count();
    let err = ops.route_table(&serials, None).await.unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(transport.count(), before + 1);

    // Timeout check
    let short_poll = JobPollOptions::new()
        .poll_interval(Duration::from_millis(20))
        .timeout(Duration::from_millis(5));
    let timeout_err = ops
        .route_table_and_wait(&serials, &short_poll, None)
        .await
        .unwrap_err();
    assert_eq!(timeout_err.kind(), ErrorKind::Deadline);

    // Session cancellation check
    let session = Session::new();
    session.cancel();
    let ep = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let cancelled_client = Client::builder(ep.clone())
        .bearer_token(Secret::new("synthetic-cancel-token").unwrap())
        .transport(MockTransport::new(vec![]))
        .destination_policy(Arc::new(OriginPolicy::new(vec![ep])))
        .session(session)
        .build()
        .unwrap();
    let cancelled_strata = StrataClient::new(cancelled_client).unwrap();
    let cancel_err = cancelled_strata
        .device_operations()
        .wait_for_job("job-1", &poll, None)
        .await
        .unwrap_err();
    assert_eq!(cancel_err.kind(), ErrorKind::Cancelled);

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs[0].url().path(), "/operations/v1/jobs/route-table");
    assert_eq!(reqs[1].url().path(), "/operations/v1/device/jobs/job-rt-1");
    assert_eq!(reqs[3].url().path(), "/operations/v1/jobs/fib-table");
    assert_eq!(reqs[4].url().path(), "/operations/v1/jobs/dns-proxy");
    assert_eq!(
        reqs[5].url().path(),
        "/operations/v1/jobs/device-interfaces"
    );
    assert_eq!(reqs[6].url().path(), "/operations/v1/jobs/device-rules");
    assert_eq!(
        reqs[7].url().path(),
        "/operations/v1/jobs/bgp-policy-export"
    );
    assert_eq!(
        reqs[8].url().path(),
        "/operations/v1/jobs/logging-service-forwarding-status"
    );
}

#[tokio::test]
async fn incidents_client_injects_headers_searches_and_gets_details() {
    let transport = MockTransport::new(vec![
        (
            StatusCode::OK,
            r#"{"header":{"createdAt":"2026-12-19T00:00:00Z","dataCount":1},"data":[{"incident_id":"inc-001","title":"BGP flap","severity":"Critical","status":"Raised","product":"NGFW"}]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"incident_id":"inc-001","title":"BGP flap","severity":"Critical","status":"Raised","product":"NGFW","alerts":[{"alert_id":"a-1"}]}"#,
        ),
    ]);

    let strata = strata_client(transport.clone(), Limits::default())
        .with_region("europe")
        .unwrap()
        .with_tenant_id("9876543210")
        .unwrap();
    let incidents = strata.incidents();

    let bad_id = incidents.get_details("../escape", None).await.unwrap_err();
    assert_eq!(bad_id.kind(), ErrorKind::Validation);
    assert_eq!(bad_id.remote_outcome(), RemoteOutcome::NotSent);

    let opts = IncidentSearchOptions::new()
        .status(vec!["Raised".into()])
        .severity(vec!["Critical".into()])
        .product(vec!["NGFW".into()])
        .page_size(25)
        .page_number(1);
    let search_res = incidents.search(&opts, None).await.unwrap();
    assert_eq!(search_res.data.as_ref().into_option().unwrap().len(), 1);

    let detail = incidents.get_details("inc-001", None).await.unwrap();
    assert_eq!(detail.incident_id, "inc-001");
    assert_eq!(detail.title, "BGP flap");

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[0].method(), &Method::POST);
    assert_eq!(reqs[0].url().path(), "/incidents/v1/search");
    assert_eq!(reqs[0].headers().get(HEADER_PANW_REGION).unwrap(), "europe");
    assert_eq!(
        reqs[0].headers().get(HEADER_PRISMA_TENANT).unwrap(),
        "9876543210"
    );
    assert_eq!(reqs[1].method(), &Method::GET);
    assert_eq!(reqs[1].url().path(), "/incidents/v1/details/inc-001");
    assert_eq!(reqs[1].headers().get(HEADER_PANW_REGION).unwrap(), "europe");
    assert_eq!(
        reqs[1].headers().get(HEADER_PRISMA_TENANT).unwrap(),
        "9876543210"
    );
}
