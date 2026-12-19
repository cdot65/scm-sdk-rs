#![cfg(feature = "strata-objects")]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Result, Secret,
    data::{Nullable, Patch},
    strata::{
        Container, DEFAULT_STRATA_ENDPOINT, ListOptions, StrataClient,
        objects::models::{
            address::{AddressCreateModel, AddressUpdateModel},
            address_group::{AddressGroupCreateModel, AddressGroupUpdateModel},
            application::{ApplicationCreateModel, ApplicationUpdateModel},
            application_filters::{ApplicationFiltersCreateModel, ApplicationFiltersUpdateModel},
            application_group::{ApplicationGroupCreateModel, ApplicationGroupUpdateModel},
            auto_tag_actions::{AutoTagActionCreateModel, AutoTagActionUpdateModel},
            dynamic_user_group::{DynamicUserGroupCreateModel, DynamicUserGroupUpdateModel},
            external_dynamic_lists::{
                ExternalDynamicListsCreateModel, ExternalDynamicListsUpdateModel,
            },
            hip_object::{HIPObjectCreateModel, HIPObjectUpdateModel},
            hip_profile::{HIPProfileCreateModel, HIPProfileUpdateModel},
            http_server_profiles::{HTTPServerProfileCreateModel, HTTPServerProfileUpdateModel},
            log_forwarding_profile::{
                LogForwardingProfileCreateModel, LogForwardingProfileUpdateModel,
            },
            quarantined_devices::QuarantinedDevicesCreateModel,
            regions::{RegionCreateModel, RegionUpdateModel},
            schedules::{ScheduleCreateModel, ScheduleTypeModel, ScheduleUpdateModel},
            service::{Protocol, ServiceCreateModel, ServiceUpdateModel},
            service_group::{ServiceGroupCreateModel, ServiceGroupUpdateModel},
            syslog_server_profiles::{
                SyslogServerProfileCreateModel, SyslogServerProfileUpdateModel,
            },
            tag::{TagCreateModel, TagUpdateModel},
        },
    },
    transport::{Transport, TransportRequest, TransportResponse},
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

struct MockTransport {
    requests: Mutex<Vec<TransportRequest>>,
    responses: Mutex<VecDeque<(StatusCode, Bytes)>>,
}

impl MockTransport {
    fn new(responses: Vec<(StatusCode, &str)>) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            responses: Mutex::new(
                responses
                    .into_iter()
                    .map(|(status, body)| (status, Bytes::from(body.to_owned())))
                    .collect(),
            ),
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
            let (status, body) = self
                .responses
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or((StatusCode::INTERNAL_SERVER_ERROR, Bytes::new()));
            let mut headers = HeaderMap::new();
            if !body.is_empty() {
                headers.insert("content-type", HeaderValue::from_static("application/json"));
            }
            Ok(TransportResponse::new(
                status,
                headers,
                Box::pin(stream::iter([Ok(body)])),
            ))
        })
    }
}

fn strata_client(transport: Arc<MockTransport>, max_retries: u32) -> StrataClient {
    let ep = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let mut limits = Limits::default();
    limits.max_retries = max_retries;
    let client = Client::builder(ep.clone())
        .bearer_token(Secret::new("synthetic-objects-token").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![ep])))
        .limits(limits)
        .build()
        .unwrap();
    StrataClient::new(client).unwrap()
}

#[tokio::test]
async fn objects_core_quirks_container_policies_hip_update_quarantined_and_non_replay() {
    let transport = MockTransport::new(vec![
        // Address CRUD + list + fetch + delete + 503 non-replay check
        (
            StatusCode::CREATED,
            r#"{"id":"addr-1","name":"web-1","ip_netmask":"10.1.0.1/32","folder":"Shared","extra_meta":42}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"addr-1","name":"web-1","ip_netmask":"10.1.0.1/32","folder":"Shared"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"addr-1","name":"web-1","ip_netmask":"10.1.0.2/32","folder":"Shared"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"addr-1","name":"web-1","ip_netmask":"10.1.0.2/32","folder":"Shared"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"addr-1","name":"web-1","ip_netmask":"10.1.0.2/32","folder":"Shared"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
        // HipObject update moves folder from body to query param
        (
            StatusCode::OK,
            r#"{"id":"hip-1","name":"corp-hip","folder":"Shared"}"#,
        ),
        // QuarantinedDevices: create, list (direct JSON array), delete (?host_id=)
        (
            StatusCode::CREATED,
            r#"{"host_id":"host-abc","serial_number":"012345678901234"}"#,
        ),
        (
            StatusCode::OK,
            r#"[{"host_id":"host-abc","serial_number":"012345678901234"}]"#,
        ),
        (StatusCode::OK, ""),
    ]);

    let strata = strata_client(transport.clone(), 3);
    let shared = Container::folder("Shared").unwrap();
    let dev = Container::device("fw-01").unwrap();

    // Application & ApplicationFilters reject device container locally.
    let app_err = strata
        .applications()
        .list(&ListOptions::new().container(dev.clone()), None)
        .await
        .unwrap_err();
    assert_eq!(app_err.kind(), ErrorKind::Validation);
    assert_eq!(app_err.remote_outcome(), RemoteOutcome::NotSent);

    let filter_err = strata
        .application_filters()
        .fetch("web", &dev, None)
        .await
        .unwrap_err();
    assert_eq!(filter_err.kind(), ErrorKind::Validation);
    assert_eq!(filter_err.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(transport.count(), 0);

    // Address full lifecycle + unknown field + redaction + stripped PUT id + non-replayable POST.
    let addresses = strata.addresses();
    let addr_c = AddressCreateModel::builder()
        .name("web-1".into())
        .ip_netmask(Patch::Value("10.1.0.1/32".into()))
        .folder(Patch::Value("Shared".into()))
        .build()
        .unwrap();
    let created = addresses.create(&addr_c, None).await.unwrap();
    assert_eq!(created.id, "addr-1");
    assert!(created.extensions.get("extra_meta").is_some());
    assert!(format!("{created:?}").contains("REDACTED"));
    let _ = addresses.get("addr-1", None).await.unwrap();
    let addr_u = AddressUpdateModel::builder()
        .id("addr-1".into())
        .name("web-1".into())
        .ip_netmask(Patch::Value("10.1.0.2/32".into()))
        .build()
        .unwrap();
    let _ = addresses.update("addr-1", &addr_u, None).await.unwrap();
    assert_eq!(
        addresses
            .list(&ListOptions::new().container(shared.clone()), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    assert_eq!(
        addresses
            .fetch("web-1", &shared, None)
            .await
            .unwrap()
            .unwrap()
            .id,
        "addr-1"
    );
    addresses.delete("addr-1", None).await.unwrap();

    let before = transport.count();
    let err = addresses.create(&addr_c, None).await.unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(transport.count(), before + 1);

    // HipObject update moves folder to query param and strips both id and folder from body.
    let hip_u = HIPObjectUpdateModel::builder()
        .name("corp-hip".into())
        .folder(Patch::Value("Shared".into()))
        .build()
        .unwrap();
    let _ = strata
        .hip_objects()
        .update("hip-1", &hip_u, None)
        .await
        .unwrap();

    // QuarantinedDevices
    let qd = strata.quarantined_devices();
    let bad_del = qd.delete("", None).await.unwrap_err();
    assert_eq!(bad_del.kind(), ErrorKind::Validation);
    assert_eq!(bad_del.remote_outcome(), RemoteOutcome::NotSent);
    let qd_c = QuarantinedDevicesCreateModel::builder()
        .host_id("host-abc".into())
        .serial_number(Patch::Value("012345678901234".into()))
        .build()
        .unwrap();
    let created_qd = qd.create(&qd_c, None).await.unwrap();
    assert_eq!(created_qd.host_id, "host-abc");
    let listed_qd = qd
        .list(Some("host-abc"), Some("012345678901234"), None)
        .await
        .unwrap();
    assert_eq!(listed_qd.len(), 1);
    qd.delete("host-abc", None).await.unwrap();

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs[0].url().path(), "/config/objects/v1/addresses");
    let addr_put: serde_json::Value = serde_json::from_slice(reqs[2].body()).unwrap();
    assert!(addr_put.get("id").is_none());

    let hip_req = &reqs[7];
    assert_eq!(hip_req.method(), &Method::PUT);
    assert_eq!(hip_req.url().path(), "/config/objects/v1/hip-objects/hip-1");
    assert!(hip_req.url().query().unwrap().contains("folder=Shared"));
    let hip_body: serde_json::Value = serde_json::from_slice(hip_req.body()).unwrap();
    assert!(hip_body.get("folder").is_none());
    assert!(hip_body.get("id").is_none());

    assert_eq!(
        reqs[9].url().path(),
        "/config/objects/v1/quarantined-devices"
    );
    assert!(reqs[9].url().query().unwrap().contains("host_id=host-abc"));
    assert_eq!(reqs[10].method(), &Method::DELETE);
    assert!(reqs[10].url().query().unwrap().contains("host_id=host-abc"));
}

#[tokio::test]
async fn remaining_sixteen_objects_clients_route_exact_endpoints() {
    let responses = vec![
        // 1. AddressGroup: create, update
        (StatusCode::CREATED, r#"{"id":"ag-1","name":"ag"}"#),
        (StatusCode::OK, r#"{"id":"ag-1","name":"ag"}"#),
        // 2. Application: create, update
        (
            StatusCode::CREATED,
            r#"{"id":"app-1","name":"custom-app","category":"general","risk":3}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"app-1","name":"custom-app","category":"general","risk":3}"#,
        ),
        // 3. ApplicationFilters: create, update
        (StatusCode::CREATED, r#"{"id":"af-1","name":"web-apps"}"#),
        (StatusCode::OK, r#"{"id":"af-1","name":"web-apps"}"#),
        // 4. ApplicationGroup: create, update
        (
            StatusCode::CREATED,
            r#"{"id":"apg-1","name":"grp","members":["ssl"]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"apg-1","name":"grp","members":["ssl"]}"#,
        ),
        // 5. AutoTagActions: create, update
        (StatusCode::CREATED, r#"{"id":"ata-1","name":"tag-act"}"#),
        (StatusCode::OK, r#"{"id":"ata-1","name":"tag-act"}"#),
        // 6. DynamicUserGroup: create, update
        (
            StatusCode::CREATED,
            r#"{"id":"dug-1","name":"dug","filter":"'eng'"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"dug-1","name":"dug","filter":"'eng'"}"#,
        ),
        // 7. ExternalDynamicLists: create, update
        (StatusCode::CREATED, r#"{"id":"edl-1","name":"blocklist"}"#),
        (StatusCode::OK, r#"{"id":"edl-1","name":"blocklist"}"#),
        // 8. HipObject: create
        (StatusCode::CREATED, r#"{"id":"hip-1","name":"hip-obj"}"#),
        // 9. HipProfile: create, update
        (
            StatusCode::CREATED,
            r#"{"id":"hp-1","name":"hip-prof","match":"'hip-obj'"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"hp-1","name":"hip-prof","match":"'hip-obj'"}"#,
        ),
        // 10. HttpServerProfile: create, update
        (
            StatusCode::CREATED,
            r#"{"id":"hsp-1","name":"siem-http","server":[]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"hsp-1","name":"siem-http","server":[]}"#,
        ),
        // 11. LogForwardingProfile: create, update
        (StatusCode::CREATED, r#"{"id":"lfp-1","name":"siem-log"}"#),
        (StatusCode::OK, r#"{"id":"lfp-1","name":"siem-log"}"#),
        // 12. Region: create, update
        (StatusCode::CREATED, r#"{"id":"reg-1","name":"us-region"}"#),
        (StatusCode::OK, r#"{"id":"reg-1","name":"us-region"}"#),
        // 13. Schedule: create, update
        (
            StatusCode::CREATED,
            r#"{"id":"sch-1","name":"work-hours","schedule_type":{}}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"sch-1","name":"work-hours","schedule_type":{}}"#,
        ),
        // 14. Service: create, update
        (
            StatusCode::CREATED,
            r#"{"id":"svc-1","name":"tcp-8443","protocol":{}}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"svc-1","name":"tcp-8443","protocol":{}}"#,
        ),
        // 15. ServiceGroup: create, update
        (
            StatusCode::CREATED,
            r#"{"id":"sg-1","name":"web-svcs","members":["tcp-8443"]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"sg-1","name":"web-svcs","members":["tcp-8443"]}"#,
        ),
        // 16. SyslogServerProfile: create, update
        (
            StatusCode::CREATED,
            r#"{"id":"ssp-1","name":"syslog-1","server":[]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"ssp-1","name":"syslog-1","server":[]}"#,
        ),
        // 17. Tag: create, update
        (StatusCode::CREATED, r#"{"id":"tag-1","name":"prod"}"#),
        (StatusCode::OK, r#"{"id":"tag-1","name":"prod"}"#),
    ];

    let transport = MockTransport::new(responses);
    let strata = strata_client(transport.clone(), 0);

    let _ = strata
        .address_groups()
        .create(
            &AddressGroupCreateModel::builder()
                .name("ag".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .address_groups()
        .update(
            "ag-1",
            &AddressGroupUpdateModel::builder()
                .id(Nullable::Value("ag-1".into()))
                .name("ag".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .applications()
        .create(
            &ApplicationCreateModel::builder()
                .name("custom-app".into())
                .category("general".into())
                .subcategory("internet".into())
                .technology("browser-based".into())
                .risk(3)
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .applications()
        .update(
            "app-1",
            &ApplicationUpdateModel::builder()
                .name("custom-app".into())
                .category("general".into())
                .subcategory("internet".into())
                .technology("browser-based".into())
                .risk(3)
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .application_filters()
        .create(
            &ApplicationFiltersCreateModel::builder()
                .name("web-apps".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .application_filters()
        .update(
            "af-1",
            &ApplicationFiltersUpdateModel::builder()
                .name("web-apps".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .application_groups()
        .create(
            &ApplicationGroupCreateModel::builder()
                .name("grp".into())
                .members(vec!["ssl".into()])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .application_groups()
        .update(
            "apg-1",
            &ApplicationGroupUpdateModel::builder()
                .id(Nullable::Value("apg-1".into()))
                .name("grp".into())
                .members(vec!["ssl".into()])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .auto_tag_actions()
        .create(
            &AutoTagActionCreateModel::builder()
                .name("tag-act".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .auto_tag_actions()
        .update(
            "ata-1",
            &AutoTagActionUpdateModel::builder()
                .name("tag-act".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .dynamic_user_groups()
        .create(
            &DynamicUserGroupCreateModel::builder()
                .name("dug".into())
                .filter("'eng'".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .dynamic_user_groups()
        .update(
            "dug-1",
            &DynamicUserGroupUpdateModel::builder()
                .name("dug".into())
                .filter("'eng'".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .external_dynamic_lists()
        .create(
            &ExternalDynamicListsCreateModel::builder()
                .name("blocklist".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .external_dynamic_lists()
        .update(
            "edl-1",
            &ExternalDynamicListsUpdateModel::builder()
                .name("blocklist".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .hip_objects()
        .create(
            &HIPObjectCreateModel::builder()
                .name("hip-obj".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .hip_profiles()
        .create(
            &HIPProfileCreateModel::builder()
                .name("hip-prof".into())
                .r#match("'hip-obj'".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .hip_profiles()
        .update(
            "hp-1",
            &HIPProfileUpdateModel::builder()
                .name("hip-prof".into())
                .r#match("'hip-obj'".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .http_server_profiles()
        .create(
            &HTTPServerProfileCreateModel::builder()
                .name("siem-http".into())
                .server(vec![])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .http_server_profiles()
        .update(
            "hsp-1",
            &HTTPServerProfileUpdateModel::builder()
                .id("hsp-1".into())
                .name("siem-http".into())
                .server(vec![])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .log_forwarding_profiles()
        .create(
            &LogForwardingProfileCreateModel::builder()
                .name("siem-log".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .log_forwarding_profiles()
        .update(
            "lfp-1",
            &LogForwardingProfileUpdateModel::builder()
                .id("lfp-1".into())
                .name("siem-log".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .regions()
        .create(
            &RegionCreateModel::builder()
                .name("us-region".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .regions()
        .update(
            "reg-1",
            &RegionUpdateModel::builder()
                .id("reg-1".into())
                .name("us-region".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .schedules()
        .create(
            &ScheduleCreateModel::builder()
                .name("work-hours".into())
                .schedule_type(ScheduleTypeModel::builder().build().unwrap())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .schedules()
        .update(
            "sch-1",
            &ScheduleUpdateModel::builder()
                .id("sch-1".into())
                .name("work-hours".into())
                .schedule_type(ScheduleTypeModel::builder().build().unwrap())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .services()
        .create(
            &ServiceCreateModel::builder()
                .name("tcp-8443".into())
                .protocol(Protocol::builder().build().unwrap())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .services()
        .update(
            "svc-1",
            &ServiceUpdateModel::builder()
                .id(Nullable::Value("svc-1".into()))
                .name("tcp-8443".into())
                .protocol(Protocol::builder().build().unwrap())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .service_groups()
        .create(
            &ServiceGroupCreateModel::builder()
                .name("web-svcs".into())
                .members(vec!["tcp-8443".into()])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .service_groups()
        .update(
            "sg-1",
            &ServiceGroupUpdateModel::builder()
                .name("web-svcs".into())
                .members(vec!["tcp-8443".into()])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .syslog_server_profiles()
        .create(
            &SyslogServerProfileCreateModel::builder()
                .name("syslog-1".into())
                .server(vec![])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .syslog_server_profiles()
        .update(
            "ssp-1",
            &SyslogServerProfileUpdateModel::builder()
                .id("ssp-1".into())
                .name("syslog-1".into())
                .server(vec![])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .tags()
        .create(
            &TagCreateModel::builder()
                .name("prod".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .tags()
        .update(
            "tag-1",
            &TagUpdateModel::builder()
                .name("prod".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 33);
    let paths: Vec<&str> = reqs.iter().map(|r| r.url().path()).collect();
    for expected in [
        "/config/objects/v1/address-groups",
        "/config/objects/v1/applications",
        "/config/objects/v1/application-filters",
        "/config/objects/v1/application-groups",
        "/config/objects/v1/auto-tag-actions",
        "/config/objects/v1/dynamic-user-groups",
        "/config/objects/v1/external-dynamic-lists",
        "/config/objects/v1/hip-objects",
        "/config/objects/v1/hip-profiles",
        "/config/objects/v1/http-server-profiles",
        "/config/objects/v1/log-forwarding-profiles",
        "/config/objects/v1/regions",
        "/config/objects/v1/schedules",
        "/config/objects/v1/services",
        "/config/objects/v1/service-groups",
        "/config/objects/v1/syslog-server-profiles",
        "/config/objects/v1/tags",
    ] {
        assert!(
            paths.contains(&expected),
            "missing expected route {expected}"
        );
    }
}

#[tokio::test]
async fn applications_list_decodes_predefined_string_risk_and_custom_integer_risk() {
    let transport = MockTransport::new(vec![(
        StatusCode::OK,
        r#"{
            "data": [
                {
                    "name": "predefined-app",
                    "category": "general-internet",
                    "subcategory": "internet-utility",
                    "technology": "browser-based",
                    "risk": "4",
                    "folder": "Shared",
                    "evasive": false
                },
                {
                    "id": "app-custom-1",
                    "name": "custom-app",
                    "category": "business-systems",
                    "risk": 2,
                    "folder": "Shared"
                }
            ],
            "limit": 200,
            "offset": 0,
            "total": 2
        }"#,
    )]);
    let strata = strata_client(transport, 0);
    let page = strata
        .applications()
        .list(
            &ListOptions::new().container(Container::folder("Shared").unwrap()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(page.data.len(), 2);
    assert_eq!(page.data[0].name, "predefined-app");
    assert_eq!(page.data[0].risk, 4);
    assert!(page.data[0].id.is_unset());
    assert_eq!(page.data[1].name, "custom-app");
    assert_eq!(page.data[1].risk, 2);
    assert_eq!(page.data[1].id, Patch::Value("app-custom-1".to_owned()));
}
