//! Offline TDD contract tests for Prisma Access ZTNA Connector v2.0 (37 endpoints)
//! and ADEM Telemetry v2 (13 endpoints) (Issue #52).
#![cfg(all(feature = "prisma-access-ztna", feature = "prisma-access-adem"))]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, Error, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Result, Secret,
    data::{JsonValue, Optional, Patch},
    prisma_access::{
        DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, PrismaAccessClient,
        adem::{AdemEndpointType, AdemQueryOptions, AdemResponseType, models as adem_models},
        ztna::{
            ZtnaApplication, ZtnaApplicationCreate, ZtnaConnector, ZtnaConnectorCreate,
            ZtnaConnectorGroup, ZtnaConnectorGroupCreate, ZtnaConnectorQuiesce,
            ZtnaConnectorScheduledUpgrade, ZtnaFilterOptions, ZtnaGroupScheduledUpgrade,
            ZtnaListOptions, ZtnaPacketCaptureCreate, ZtnaSubnet, ZtnaSubnetCreate, ZtnaWildcard,
            ZtnaWildcardCreate, models as ztna_models,
        },
    },
    transport::{Transport, TransportRequest, TransportResponse},
};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::Duration,
};

enum Reply {
    Json(Value),
    Empty(StatusCode),
    Bytes(Vec<u8>),
    Failure,
}

#[derive(Clone)]
struct RecordedRequest {
    method: Method,
    url: url::Url,
    headers: HeaderMap,
    body: Bytes,
}

struct Wire {
    requests: Mutex<Vec<RecordedRequest>>,
    replies: Mutex<VecDeque<Reply>>,
}

impl Wire {
    fn new(replies: Vec<Reply>) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            replies: Mutex::new(replies.into()),
        })
    }

    fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().unwrap().clone()
    }

    fn count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    fn done(&self) {
        assert!(
            self.replies.lock().unwrap().is_empty(),
            "unconsumed ZTNA/ADEM synthetic reply"
        );
    }
}

impl Transport for Wire {
    fn send<'a>(&'a self, request: TransportRequest) -> BoxFuture<'a, Result<TransportResponse>> {
        Box::pin(async move {
            self.requests.lock().unwrap().push(RecordedRequest {
                method: request.method().clone(),
                url: request.url().clone(),
                headers: request.headers().clone(),
                body: request.body().clone(),
            });
            let reply = self
                .replies
                .lock()
                .unwrap()
                .pop_front()
                .expect("unexpected transport call or mutation replay");
            let (status, content_type, body) = match reply {
                Reply::Json(v) => (
                    StatusCode::OK,
                    Some("application/json"),
                    Bytes::from(serde_json::to_vec(&v).unwrap()),
                ),
                Reply::Empty(code) => (code, None, Bytes::new()),
                Reply::Bytes(b) => (
                    StatusCode::OK,
                    Some("application/octet-stream"),
                    Bytes::from(b),
                ),
                Reply::Failure => return Err(Error::new(ErrorKind::Transport)),
            };
            let mut headers = HeaderMap::new();
            if let Some(ct) = content_type {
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

fn build_pa(wire: Arc<Wire>, with_sase: bool) -> PrismaAccessClient {
    let strata = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let sase = Endpoint::parse(DEFAULT_SASE_ENDPOINT).unwrap();
    let origins = if with_sase {
        vec![strata.clone(), sase.clone()]
    } else {
        vec![strata.clone()]
    };
    let mut limits = Limits::default();
    limits.max_retries = 2;
    limits.retry_base_delay = Duration::from_millis(1);
    let client = Client::builder(strata)
        .transport(wire)
        .bearer_token(Secret::new("synthetic-sase-bearer").unwrap())
        .destination_policy(Arc::new(OriginPolicy::new(origins)))
        .limits(limits)
        .build()
        .unwrap();
    let pa = PrismaAccessClient::new(client)
        .unwrap()
        .with_region("americas")
        .unwrap()
        .with_tenant_id("1234567890")
        .unwrap();
    if with_sase {
        pa.with_sase_endpoint(sase).unwrap()
    } else {
        pa
    }
}

#[tokio::test]
async fn sase_explicit_opt_in_is_enforced_for_ztna_and_adem() {
    let wire = Wire::new(vec![]);
    let pa = build_pa(wire.clone(), false);
    assert_eq!(pa.ztna().unwrap_err().kind(), ErrorKind::Configuration);
    assert_eq!(pa.adem().unwrap_err().kind(), ErrorKind::Configuration);
    let sase = Endpoint::parse(DEFAULT_SASE_ENDPOINT).unwrap();
    assert_eq!(
        pa.ztna_at(sase.clone()).unwrap_err().kind(),
        ErrorKind::Destination
    );
    assert_eq!(pa.adem_at(sase).unwrap_err().kind(), ErrorKind::Destination);
    assert_eq!(wire.count(), 0);
}

#[tokio::test]
async fn ztna_covers_all_37_endpoints_with_region_header_downloads_and_redaction() {
    let page = |items: Value| json!({"data": items, "total": 1, "limit": 20, "offset": 0});
    let wire = Wire::new(vec![
        // 1-4: tenant (license, status, start-onboarding, start-offboarding)
        Reply::Json(json!({"license_name": "ZTNA-PRO", "max_connectors": 10, "connectors": 2})),
        Reply::Json(json!({"status": "ONBOARDED"})),
        Reply::Empty(StatusCode::ACCEPTED),
        Reply::Json(json!({"status": "OFFBOARDING"})),
        // 5-19: connector-groups (list, create, get, update, delete, filters, 4 sub-lists, 4 upgrade CRUD + status)
        Reply::Json(page(
            json!([{"oid": "cg-1", "name": "corp-group", "status": {"token_secret": "ztna-secret-token-1"}}]),
        )),
        Reply::Empty(StatusCode::CREATED),
        Reply::Json(json!({"oid": "cg-1", "name": "corp-group"})),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::ACCEPTED),
        Reply::Json(json!(["corp-group"])),
        Reply::Json(json!({"group": "cg-1", "connectors": []})),
        Reply::Json(json!({"group": "cg-1", "applications": []})),
        Reply::Json(json!({"group": "cg-1", "subnets": []})),
        Reply::Json(json!({"group": "cg-1", "wildcards": []})),
        Reply::Empty(StatusCode::CREATED),
        Reply::Json(json!({"image_id": "img-1", "rolling_upgrade": true})),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::ACCEPTED),
        Reply::Json(json!({"oid": "cg-1", "upgrade_status": "IDLE"})),
        // 20-39: connectors (list, create, get, update, delete, filters, quiesce get/put, upgrade CRUD + status, pcaps list/create/stop/download, tech-support list/create/stop/download)
        Reply::Json(page(
            json!([{"oid": "cn-1", "name": "conn-1", "group": "cg-1"}]),
        )),
        Reply::Empty(StatusCode::CREATED),
        Reply::Json(json!({"oid": "cn-1", "name": "conn-1", "group": "cg-1"})),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::ACCEPTED),
        Reply::Json(json!(["conn-1"])),
        Reply::Json(json!({"mode": "ACTIVE"})),
        Reply::Empty(StatusCode::NO_CONTENT),
        Reply::Empty(StatusCode::CREATED),
        Reply::Json(json!({"image_id": "img-1"})),
        Reply::Empty(StatusCode::NO_CONTENT),
        Reply::Empty(StatusCode::ACCEPTED),
        Reply::Json(json!({"upgrade_state": "IDLE"})),
        Reply::Json(json!({"data": [{"id": "pcap-1"}]})),
        Reply::Json(json!({"id": "pcap-1", "status": "RUNNING"})),
        Reply::Json(json!({"id": "pcap-1", "status": "STOPPED"})),
        Reply::Bytes(b"PCAP-BYTES".to_vec()),
        Reply::Json(json!({"data": [{"id": "tsf-1"}]})),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::OK),
        Reply::Bytes(b"TSF-TAR-BYTES".to_vec()),
        // 40: connector-images
        Reply::Json(json!([{"image_id": "img-1", "version": "2.0.0"}])),
        // 41-46: applications
        Reply::Json(page(
            json!([{"oid": "app-1", "name": "app1", "group": "cg-1"}]),
        )),
        Reply::Empty(StatusCode::CREATED),
        Reply::Json(json!({"oid": "app-1", "name": "app1", "group": "cg-1"})),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::ACCEPTED),
        Reply::Json(json!(["app1"])),
        // 47-52: subnets
        Reply::Json(page(
            json!([{"oid": "sub-1", "name": "sub1", "group": "cg-1", "ip_subnets": ["10.0.0.0/24"]}]),
        )),
        Reply::Empty(StatusCode::CREATED),
        Reply::Json(
            json!({"oid": "sub-1", "name": "sub1", "group": "cg-1", "ip_subnets": ["10.0.0.0/24"]}),
        ),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::ACCEPTED),
        Reply::Json(json!(["sub1"])),
        // 53-58: wildcards
        Reply::Json(page(
            json!([{"id": "wc-1", "name": "wc1", "group": "cg-1", "fqdn": "*.internal.example"}]),
        )),
        Reply::Empty(StatusCode::CREATED),
        Reply::Json(
            json!({"id": "wc-1", "name": "wc1", "group": "cg-1", "fqdn": "*.internal.example"}),
        ),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::ACCEPTED),
        Reply::Json(json!(["wc1"])),
        // 59-60: discovered-applications
        Reply::Json(page(json!([{"name": "disc-1"}]))),
        Reply::Json(json!(["disc-1"])),
    ]);

    let pa = build_pa(wire.clone(), true);
    let ztna = pa.ztna().unwrap();
    let list_opts = ZtnaListOptions::new()
        .with_limit(20)
        .with_offset(0)
        .with_search("corp");
    let filter_opts = ZtnaFilterOptions::new()
        .with_field("name")
        .with_search("corp");

    // Tenant
    let lic = ztna.tenant().license(None).await.unwrap();
    assert_eq!(lic.license_name, Patch::Value("ZTNA-PRO".to_owned()));
    let st = ztna.tenant().status(None).await.unwrap();
    assert_eq!(st.status, Optional::Value("ONBOARDED".to_owned()));
    ztna.tenant().start_onboarding(None).await.unwrap();
    let _ = ztna.tenant().start_offboarding(None).await.unwrap();

    // Connector Groups
    let cg = ztna.connector_groups();
    let cg_page = cg.list(&list_opts, None).await.unwrap();
    assert_eq!(cg_page.data.len(), 1);
    assert!(!format!("{cg_page:?}").contains("ztna-secret-token-1"));
    cg.create(&ZtnaConnectorGroupCreate::new("corp-group"), None)
        .await
        .unwrap();
    let cg_item = cg.get("cg-1", None).await.unwrap();
    assert_eq!(cg_item.oid, Optional::Value("cg-1".to_owned()));
    let mut cg_upd = ZtnaConnectorGroup::default();
    cg_upd.oid = Optional::Value("cg-1".to_owned());
    cg_upd.name = Patch::Value("corp-group".to_owned());
    cg.update("cg-1", &cg_upd, None).await.unwrap();
    cg.delete("cg-1", None).await.unwrap();
    assert_eq!(cg.filters(&filter_opts, None).await.unwrap().len(), 1);
    let _ = cg.list_connectors("cg-1", &list_opts, None).await.unwrap();
    let _ = cg
        .list_applications("cg-1", &list_opts, None)
        .await
        .unwrap();
    let _ = cg.list_subnets("cg-1", &list_opts, None).await.unwrap();
    let _ = cg.list_wildcards("cg-1", &list_opts, None).await.unwrap();
    let grp_upg = ZtnaGroupScheduledUpgrade::new("img-1").with_rolling_upgrade(true);
    cg.create_scheduled_upgrade("cg-1", &grp_upg, None)
        .await
        .unwrap();
    let _ = cg.get_scheduled_upgrade("cg-1", None).await.unwrap();
    cg.update_scheduled_upgrade("cg-1", &grp_upg, None)
        .await
        .unwrap();
    cg.delete_scheduled_upgrade("cg-1", None).await.unwrap();
    let _ = cg.scheduled_upgrade_status("cg-1", None).await.unwrap();

    // Connectors
    let cn = ztna.connectors();
    assert_eq!(cn.list(&list_opts, None).await.unwrap().data.len(), 1);
    cn.create(&ZtnaConnectorCreate::new("conn-1", "cg-1"), None)
        .await
        .unwrap();
    assert_eq!(
        cn.get("cn-1", None).await.unwrap().oid,
        Optional::Value("cn-1".to_owned())
    );
    let mut cn_upd = ZtnaConnector::default();
    cn_upd.oid = Optional::Value("cn-1".to_owned());
    cn_upd.name = Optional::Value("conn-1".to_owned());
    cn_upd.group = Optional::Value("cg-1".to_owned());
    cn.update("cn-1", &cn_upd, None).await.unwrap();
    cn.delete("cn-1", None).await.unwrap();
    assert_eq!(cn.filters(&filter_opts, None).await.unwrap().len(), 1);
    assert_eq!(
        cn.get_quiesce("cn-1", None).await.unwrap().mode,
        Optional::Value("ACTIVE".to_owned())
    );
    cn.set_quiesce("cn-1", &ZtnaConnectorQuiesce::new("QUIESCE"), None)
        .await
        .unwrap();
    let cn_upg = ZtnaConnectorScheduledUpgrade::new("img-1");
    cn.create_scheduled_upgrade("cn-1", &cn_upg, None)
        .await
        .unwrap();
    let _ = cn.get_scheduled_upgrade("cn-1", None).await.unwrap();
    cn.update_scheduled_upgrade("cn-1", &cn_upg, None)
        .await
        .unwrap();
    cn.delete_scheduled_upgrade("cn-1", None).await.unwrap();
    let _ = cn.scheduled_upgrade_status("cn-1", None).await.unwrap();
    let _ = cn.list_pcaps("cn-1", None).await.unwrap();
    let pcap = cn
        .create_pcap("cn-1", &ZtnaPacketCaptureCreate::new("eth0"), None)
        .await
        .unwrap();
    assert_eq!(pcap.id, Optional::Value("pcap-1".to_owned()));
    let _ = cn.stop_pcap("cn-1", "pcap-1", None).await.unwrap();
    assert_eq!(
        cn.download_pcap("cn-1", "pcap-1", None).await.unwrap(),
        Bytes::from_static(b"PCAP-BYTES")
    );
    let _ = cn.list_tech_support_files("cn-1", None).await.unwrap();
    cn.create_tech_support_file("cn-1", None).await.unwrap();
    cn.stop_tech_support_file("cn-1", "tsf-1", None)
        .await
        .unwrap();
    assert_eq!(
        cn.download_tech_support_file("cn-1", "tsf-1", None)
            .await
            .unwrap(),
        Bytes::from_static(b"TSF-TAR-BYTES")
    );

    // Connector Images
    let _ = ztna.connector_images().list(None).await.unwrap();

    // Applications
    let apps = ztna.applications();
    assert_eq!(apps.list(&list_opts, None).await.unwrap().data.len(), 1);
    apps.create(
        &ZtnaApplicationCreate::new("app1", "cg-1", JsonValue::new(json!([]))),
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        apps.get("app-1", None).await.unwrap().oid,
        Optional::Value("app-1".to_owned())
    );
    let mut app_upd = ZtnaApplication::default();
    app_upd.oid = Optional::Value("app-1".to_owned());
    app_upd.name = Optional::Value("app1".to_owned());
    app_upd.group = Optional::Value("cg-1".to_owned());
    apps.update("app-1", &app_upd, None).await.unwrap();
    apps.delete("app-1", None).await.unwrap();
    assert_eq!(apps.filters(&filter_opts, None).await.unwrap().len(), 1);

    // Subnets
    let subs = ztna.subnets();
    assert_eq!(subs.list(&list_opts, None).await.unwrap().data.len(), 1);
    subs.create(
        &ZtnaSubnetCreate::new("sub1", "cg-1", vec!["10.0.0.0/24".to_owned()]),
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        subs.get("sub-1", None).await.unwrap().oid,
        Optional::Value("sub-1".to_owned())
    );
    let mut sub_upd = ZtnaSubnet::default();
    sub_upd.oid = Optional::Value("sub-1".to_owned());
    sub_upd.name = Optional::Value("sub1".to_owned());
    sub_upd.group = Optional::Value("cg-1".to_owned());
    sub_upd.ip_subnets = Patch::Value(vec!["10.0.0.0/24".to_owned()]);
    subs.update("sub-1", &sub_upd, None).await.unwrap();
    subs.delete("sub-1", None).await.unwrap();
    assert_eq!(subs.filters(&filter_opts, None).await.unwrap().len(), 1);

    // Wildcards
    let wcs = ztna.wildcards();
    assert_eq!(wcs.list(&list_opts, None).await.unwrap().data.len(), 1);
    wcs.create(
        &ZtnaWildcardCreate::new("wc1", "cg-1", "*.internal.example"),
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        wcs.get("wc-1", None).await.unwrap().id,
        Optional::Value("wc-1".to_owned())
    );
    let mut wc_upd = ZtnaWildcard::default();
    wc_upd.id = Optional::Value("wc-1".to_owned());
    wc_upd.name = Optional::Value("wc1".to_owned());
    wc_upd.group = Optional::Value("cg-1".to_owned());
    wc_upd.fqdn = Optional::Value("*.internal.example".to_owned());
    wcs.update("wc-1", &wc_upd, None).await.unwrap();
    wcs.delete("wc-1", None).await.unwrap();
    assert_eq!(wcs.filters(&filter_opts, None).await.unwrap().len(), 1);

    // Discovered Applications
    let disc = ztna.discovered_applications();
    assert_eq!(disc.list(&list_opts, None).await.unwrap().data.len(), 1);
    assert_eq!(disc.filters(&filter_opts, None).await.unwrap().len(), 1);

    let reqs = wire.requests();
    assert_eq!(reqs.len(), 61);
    assert_eq!(reqs[0].headers.get("x-panw-region").unwrap(), "americas");
    assert_eq!(reqs[0].url.path(), "/sse/connector/v2.0/api/license");
    assert_eq!(
        reqs[2].url.path(),
        "/sse/connector/v2.0/api/tenant:start-onboarding"
    );
    let cg_create_body: Value = serde_json::from_slice(&reqs[5].body).unwrap();
    assert_eq!(cg_create_body["name"], "corp-group");
    assert_eq!(
        reqs[34].url.path(),
        "/sse/connector/v2.0/api/connectors/cn-1/pcaps/pcap-1:stop"
    );
    assert_eq!(
        reqs[35].url.path(),
        "/sse/connector/v2.0/api/connectors/cn-1/pcaps/pcap-1:download"
    );
    assert_eq!(
        reqs[39].url.path(),
        "/sse/connector/v2.0/api/connectors/cn-1/tech-support-files/tsf-1:download"
    );
    wire.done();

    let _: ztna_models::ZtnaLicenseInfo = Default::default();
}

#[tokio::test]
async fn adem_covers_all_13_telemetry_endpoints_with_headers_and_redaction() {
    let wire = Wire::new(
        (0..13)
            .map(|i| Reply::Json(json!({"metric_idx": i, "secret_user": "alice@corp.test"})))
            .collect(),
    );

    let pa = build_pa(wire.clone(), true);
    let adem = pa.adem().unwrap().with_sub_tenant_id("9876543210").unwrap();

    let q = AdemQueryOptions::new()
        .with_timerange("last_7_days")
        .with_endpoint_type(AdemEndpointType::MuAgent)
        .with_response_type(AdemResponseType::Summary)
        .with_filter("all")
        .with_client_request_id("req-123");

    let responses = vec![
        adem.agent_properties(&q, None).await.unwrap(),
        adem.agent_metric(&q, None).await.unwrap(),
        adem.agent_score(&q, None).await.unwrap(),
        adem.application_metric(&q, None).await.unwrap(),
        adem.application_score(&q, None).await.unwrap(),
        adem.internet_metric(&q, None).await.unwrap(),
        adem.nav_traffic(&q, None).await.unwrap(),
        adem.route_hops(&q, None).await.unwrap(),
        adem.rum_metric(&q, None).await.unwrap(),
        adem.rum_score(&q, None).await.unwrap(),
        adem.zoom_participant(&q, None).await.unwrap(),
        adem.zoom_participant_score(&q, None).await.unwrap(),
        adem.zoom_qos(&q, None).await.unwrap(),
    ];

    for (idx, resp) in responses.iter().enumerate() {
        assert_eq!(resp.as_value()["metric_idx"], idx);
        assert!(!format!("{resp:?}").contains("alice@corp.test"));
    }
    assert!(!format!("{q:?} {adem:?}").contains("9876543210"));

    let expected_paths = [
        "/adem/telemetry/v2/agent/properties",
        "/adem/telemetry/v2/measure/agent/metric",
        "/adem/telemetry/v2/measure/agent/score",
        "/adem/telemetry/v2/measure/application/metric",
        "/adem/telemetry/v2/measure/application/score",
        "/adem/telemetry/v2/measure/internet/metric",
        "/adem/telemetry/v2/measure/nav/traffic",
        "/adem/telemetry/v2/measure/route/hops",
        "/adem/telemetry/v2/measure/rum/metric",
        "/adem/telemetry/v2/measure/rum/score",
        "/adem/telemetry/v2/measure/zoom/participant",
        "/adem/telemetry/v2/measure/zoom/participant-score",
        "/adem/telemetry/v2/measure/zoom/qos",
    ];
    let reqs = wire.requests();
    assert_eq!(reqs.len(), 13);
    for (req, expected) in reqs.iter().zip(expected_paths.iter()) {
        assert_eq!(req.method, Method::GET);
        assert_eq!(req.url.path(), *expected);
        assert_eq!(req.headers.get("prisma-tenant").unwrap(), "1234567890");
        assert_eq!(req.headers.get("prisma-subtenant").unwrap(), "9876543210");
        assert_eq!(
            req.headers.get("prisma-client-requestid").unwrap(),
            "req-123"
        );
    }
    wire.done();

    // Missing tenant_id fails locally before transport.
    let sase = Endpoint::parse(DEFAULT_SASE_ENDPOINT).unwrap();
    let raw = Client::builder(sase.clone())
        .transport(wire.clone())
        .bearer_token(Secret::new("synthetic-sase-bearer").unwrap())
        .destination_policy(Arc::new(OriginPolicy::new(vec![sase])))
        .build()
        .unwrap();
    let no_tenant_adem = scm_sdk::prisma_access::adem::AdemClient::new(raw).unwrap();
    assert_eq!(
        no_tenant_adem
            .agent_properties(&q, None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Configuration
    );
    assert_eq!(wire.count(), 13);

    let _: adem_models::AdemQueryOptions = Default::default();
}

#[tokio::test]
async fn ztna_mutations_never_replay_and_validate_locally() {
    let wire = Wire::new(vec![Reply::Failure, Reply::Failure]);
    let pa = build_pa(wire.clone(), true);
    let ztna = pa.ztna().unwrap();

    // Validation blocks bad OIDs and empty names before dispatch.
    assert_eq!(
        ztna.connector_groups()
            .get("../bad", None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        ztna.connector_groups()
            .create(&ZtnaConnectorGroupCreate::new("  "), None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(wire.count(), 0);

    // Non-replayable writes (max_retries=2 -> 1 attempt each).
    let e1 = ztna
        .connector_groups()
        .create(&ZtnaConnectorGroupCreate::new("ok-grp"), None)
        .await
        .unwrap_err();
    let e2 = ztna.connectors().delete("cn-1", None).await.unwrap_err();
    for err in [e1, e2] {
        assert_eq!(err.kind(), ErrorKind::Transport);
        assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    }
    assert_eq!(wire.count(), 2);
    wire.done();
}
