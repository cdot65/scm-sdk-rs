//! Offline TDD contract tests covering all 79 paths / 126 operations of
//! `scm_sdk::prisma_browser` (`PrismaAccess-Browser-Management-latest.yaml`, Issue #56).
#![cfg(feature = "prisma-browser")]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, Error, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Result, Secret,
    auth::Authentication,
    data::{JsonValue, Optional},
    prisma_browser::{
        ApplicationGroupsListOptions, ApplicationTagsListOptions, ApplicationType,
        ApplicationsListOptions, BinaryFile, BrowserResource, BulkDeleteApplicationsRequest,
        ConfigurationVersion, DEFAULT_PRISMA_BROWSER_ENDPOINT, DeviceGroupsListOptions,
        DeviceIdsRequest, DevicesListOptions, EvidenceListOptions, PartialPublishDraftRequest,
        PendingChangesOptions, PolicyOverviewOptions, PrismaBrowserClient, PublishDraftRequest,
        SortOrder, TerraformExportOptions, UserGroupMembersOptions, UserGroupsListOptions,
        UserIdsRequest, UserRequestActionRequest, UserRequestsListOptions, UsersListOptions,
        models,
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
    Http(u16, Value),
    Empty(StatusCode),
    Text(String),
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
            "unconsumed Prisma Browser synthetic reply"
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
                Reply::Http(code, v) => (
                    StatusCode::from_u16(code).unwrap(),
                    Some("application/json"),
                    Bytes::from(serde_json::to_vec(&v).unwrap()),
                ),
                Reply::Empty(code) => (code, None, Bytes::new()),
                Reply::Text(text) => (StatusCode::OK, Some("text/plain"), Bytes::from(text)),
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

fn bearer_browser(wire: Arc<Wire>) -> PrismaBrowserClient {
    let ep = Endpoint::parse(DEFAULT_PRISMA_BROWSER_ENDPOINT).unwrap();
    let mut limits = Limits::default();
    limits.max_retries = 2;
    limits.retry_base_delay = Duration::from_millis(1);
    let client = Client::builder(ep.clone())
        .transport(wire)
        .bearer_token(Secret::new("synthetic-browser-bearer").unwrap())
        .destination_policy(Arc::new(OriginPolicy::new(vec![ep])))
        .limits(limits)
        .build()
        .unwrap();
    PrismaBrowserClient::new(client).unwrap()
}

fn page(items: Value) -> Value {
    json!({
        "data": items,
        "metadata": {"configurationVersion": {"id": "cfg-1", "number": 4, "status": "draft"}},
        "pageInfo": {"cursor": "next-cur", "hasNextPage": true, "totalCount": 1}
    })
}

fn res(v: Value) -> BrowserResource {
    BrowserResource::new(JsonValue::new(v))
}

#[tokio::test]
async fn identity_and_fleet_users_groups_devices_device_groups_25_ops() {
    let wire = Wire::new(vec![
        // Users (5)
        Reply::Json(page(
            json!([{"id": "u-1", "email": "alice@corp.test", "name": "Alice", "status": "active"}]),
        )),
        Reply::Json(json!({"id": "u-1", "email": "alice@corp.test", "name": "Alice"})),
        Reply::Json(json!({"results": []})),
        Reply::Json(json!({"results": []})),
        Reply::Json(json!({"results": []})),
        // User Groups (6)
        Reply::Json(page(json!([{"id": "ug-1", "name": "Engineering"}]))),
        Reply::Http(201, json!({"id": "ug-1", "name": "Engineering"})),
        Reply::Json(json!({"id": "ug-1", "name": "Engineering"})),
        Reply::Json(json!({"id": "ug-1", "name": "Engineering v2"})),
        Reply::Json(json!({"deleted": true})),
        Reply::Json(page(json!([{"id": "u-1", "email": "alice@corp.test"}]))),
        // Devices (8)
        Reply::Json(page(json!([{"id": "d-1", "hostname": "mbp-01"}]))),
        Reply::Json(json!({"id": "d-1", "hostname": "mbp-01"})),
        Reply::Json(json!({"results": []})),
        Reply::Json(json!({"results": []})),
        Reply::Json(json!({"results": []})),
        Reply::Json(json!({"results": []})),
        Reply::Json(json!({"results": []})),
        Reply::Json(json!({"results": []})),
        // Device Groups (6)
        Reply::Json(page(json!([{"id": "dg-1", "name": "macOS Fleet"}]))),
        Reply::Http(201, json!({"id": "dg-1", "name": "macOS Fleet"})),
        Reply::Json(json!({"id": "dg-1", "name": "macOS Fleet"})),
        Reply::Json(json!({"id": "dg-1", "name": "macOS Fleet v2"})),
        Reply::Json(json!({"id": "dg-1", "name": "macOS Fleet v3"})),
        Reply::Empty(StatusCode::NO_CONTENT),
    ]);

    let browser = bearer_browser(wire.clone());

    // Users (5 ops)
    let u_opts = UsersListOptions::new()
        .with_limit(10)
        .with_include_deleted(false)
        .with_user_email("alice@corp.test")
        .with_order(SortOrder::Asc);
    let u_page = browser.users().list(&u_opts, None).await.unwrap();
    assert_eq!(u_page.data.len(), 1);
    assert_eq!(u_page.data[0].id, Optional::Value("u-1".to_owned()));
    assert!(!format!("{u_page:?} {u_opts:?}").contains("alice@corp.test"));
    assert_eq!(
        browser.users().get("u-1", None).await.unwrap().id,
        Optional::Value("u-1".to_owned())
    );
    let uids = UserIdsRequest::new(vec!["u-1".to_owned()]);
    let _ = browser.users().force_reauth(&uids, None).await.unwrap();
    let _ = browser.users().resume(&uids, None).await.unwrap();
    let _ = browser.users().suspend(&uids, None).await.unwrap();

    // User Groups (6 ops)
    let ug = browser.user_groups();
    let ug_page = ug
        .list(&UserGroupsListOptions::new().with_limit(20), None)
        .await
        .unwrap();
    assert_eq!(ug_page.data.len(), 1);
    let _ = ug
        .create(&res(json!({"name": "Engineering"})), None)
        .await
        .unwrap();
    let _ = ug.get("ug-1", None).await.unwrap();
    let _ = ug
        .update("ug-1", &res(json!({"name": "Engineering v2"})), None)
        .await
        .unwrap();
    let _ = ug.delete("ug-1", None).await.unwrap();
    let members = ug
        .list_members(
            "ug-1",
            &UserGroupMembersOptions::new()
                .with_configuration_version(ConfigurationVersion::Draft)
                .with_limit(25),
            None,
        )
        .await
        .unwrap();
    assert_eq!(members.data.len(), 1);

    // Devices (8 ops)
    let d_opts = DevicesListOptions::new()
        .with_limit(10)
        .with_hostname("mbp-01");
    let d_page = browser.devices().list(&d_opts, None).await.unwrap();
    assert_eq!(d_page.data.len(), 1);
    let _ = browser.devices().get("d-1", None).await.unwrap();
    let dids = DeviceIdsRequest::new(vec!["d-1".to_owned()]);
    let _ = browser.devices().archive(&dids, None).await.unwrap();
    let _ = browser.devices().delete(&dids, None).await.unwrap();
    let _ = browser.devices().force_reauth(&dids, None).await.unwrap();
    let _ = browser.devices().restore(&dids, None).await.unwrap();
    let _ = browser.devices().resume(&dids, None).await.unwrap();
    let _ = browser.devices().suspend(&dids, None).await.unwrap();

    // Device Groups (6 ops)
    let dg = browser.device_groups();
    let dg_page = dg
        .list(
            &DeviceGroupsListOptions::new()
                .with_configuration_version(ConfigurationVersion::Active)
                .with_limit(10),
            None,
        )
        .await
        .unwrap();
    assert_eq!(dg_page.data.len(), 1);
    let _ = dg
        .create(&res(json!({"name": "macOS Fleet"})), None)
        .await
        .unwrap();
    let _ = dg
        .get("dg-1", Some(&ConfigurationVersion::Draft), None)
        .await
        .unwrap();
    let _ = dg
        .update("dg-1", &res(json!({"name": "macOS Fleet v2"})), None)
        .await
        .unwrap();
    let _ = dg
        .patch("dg-1", &res(json!({"name": "macOS Fleet v3"})), None)
        .await
        .unwrap();
    dg.delete("dg-1", None).await.unwrap();

    let reqs = wire.requests();
    assert_eq!(reqs.len(), 25);
    assert_eq!(reqs[0].url.path(), "/seb-api/v1/users");
    assert_eq!(reqs[10].url.path(), "/seb-api/v1/user-groups/ug-1/members");
    assert_eq!(
        reqs[10].headers.get("x-prisma-browser-preview").unwrap(),
        "user-group-members"
    );
    assert_eq!(reqs[13].url.path(), "/seb-api/v1/devices/archive");
    assert_eq!(reqs[22].method, Method::PUT);
    assert_eq!(reqs[23].method, Method::PATCH);
    assert_eq!(reqs[24].method, Method::DELETE);
    wire.done();
}

#[tokio::test]
async fn applications_groups_tags_and_multipart_assets_33_ops() {
    let wire = Wire::new(vec![
        // Applications (16)
        Reply::Json(page(
            json!([{"id": "0AP1", "name": "GitHub", "type": "saas"}]),
        )),
        Reply::Json(json!({"id": "0AP1", "name": "GitHub"})),
        Reply::Empty(StatusCode::NO_CONTENT),
        Reply::Json(page(
            json!([{"id": "0AP2", "name": "Internal", "type": "custom"}]),
        )),
        Reply::Empty(StatusCode::CREATED),
        Reply::Json(json!({"id": "0AP2", "name": "Internal"})),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::NO_CONTENT),
        Reply::Empty(StatusCode::CREATED),
        Reply::Empty(StatusCode::NO_CONTENT),
        Reply::Json(json!({"data": ["Collaboration", "Developer Tools"]})),
        Reply::Json(json!({"data": [{"id": "plug-1"}]})),
        Reply::Json(json!({"data": [{"id": "plug-1"}]})),
        Reply::Http(201, json!({"id": "plug-1"})),
        Reply::Json(json!({"id": "plug-1"})),
        Reply::Json(json!({"deleted": true})),
        // Application Groups (5)
        Reply::Json(page(json!([{"id": "0AG1", "name": "Core Apps"}]))),
        Reply::Empty(StatusCode::CREATED),
        Reply::Json(json!({"id": "0AG1", "name": "Core Apps"})),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::NO_CONTENT),
        // Application Tags (6)
        Reply::Json(page(json!([{"id": "tag-1", "name": "sanctioned"}]))),
        Reply::Empty(StatusCode::CREATED),
        Reply::Empty(StatusCode::NO_CONTENT),
        Reply::Json(json!({"id": "tag-1", "name": "sanctioned"})),
        Reply::Empty(StatusCode::OK),
        Reply::Empty(StatusCode::NO_CONTENT),
        // Assets (6 multipart uploads)
        Reply::Http(
            201,
            json!({"id": "asset-1", "url": "https://cdn.example/bg.png"}),
        ),
        Reply::Http(201, json!({"id": "asset-2"})),
        Reply::Http(201, json!({"id": "asset-3"})),
        Reply::Http(201, json!({"id": "asset-4"})),
        Reply::Http(201, json!({"id": "asset-5"})),
        Reply::Http(201, json!({"id": "asset-6"})),
    ]);

    let browser = bearer_browser(wire.clone());

    // Applications (16 ops)
    let apps = browser.applications();
    let app_opts = ApplicationsListOptions::new()
        .with_type(ApplicationType::Saas)
        .with_limit(10)
        .with_include_catalog_attributes(true);
    assert_eq!(apps.list(&app_opts, None).await.unwrap().data.len(), 1);
    let _ = apps
        .get("0AP1", Some(&ConfigurationVersion::Draft), None)
        .await
        .unwrap();
    apps.delete("0AP1", None).await.unwrap();
    assert_eq!(
        apps.list_by_type(&ApplicationType::Custom, &app_opts, None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    apps.create(
        &ApplicationType::Custom,
        &res(json!({"name": "Internal"})),
        None,
    )
    .await
    .unwrap();
    let _ = apps
        .get_by_type(&ApplicationType::Custom, "0AP2", None, None)
        .await
        .unwrap();
    apps.patch_by_type(
        &ApplicationType::Custom,
        "0AP2",
        &res(json!({"name": "Internal v2"})),
        None,
    )
    .await
    .unwrap();
    apps.delete_by_type(&ApplicationType::Custom, "0AP2", None)
        .await
        .unwrap();
    apps.bulk_create(
        &ApplicationType::Private,
        &res(json!({"applications": []})),
        None,
    )
    .await
    .unwrap();
    apps.bulk_delete(
        &BulkDeleteApplicationsRequest::new(vec!["0AP2".to_owned()]),
        None,
    )
    .await
    .unwrap();
    assert_eq!(apps.categories(None).await.unwrap().data.len(), 2);
    let _ = apps.list_plugins(None).await.unwrap();
    let _ = apps.get_app_plugins("0AP1", None).await.unwrap();
    let _ = apps
        .create_app_plugins("0AP1", &res(json!({"plugins": []})), None)
        .await
        .unwrap();
    let _ = apps
        .update_app_plugins("0AP1", &res(json!({"plugins": []})), None)
        .await
        .unwrap();
    let _ = apps.delete_app_plugins("0AP1", None).await.unwrap();

    // Application Groups (5 ops)
    let ag = browser.application_groups();
    assert_eq!(
        ag.list(&ApplicationGroupsListOptions::new().with_limit(5), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    ag.create(&res(json!({"name": "Core Apps"})), None)
        .await
        .unwrap();
    let _ = ag
        .get("0AG1", Some(&ConfigurationVersion::Active), None)
        .await
        .unwrap();
    ag.patch("0AG1", &res(json!({"name": "Core Apps v2"})), None)
        .await
        .unwrap();
    ag.delete("0AG1", None).await.unwrap();

    // Application Tags (6 ops — all send x-prisma-browser-preview: application-tags)
    let tags = browser.application_tags();
    assert_eq!(
        tags.list(&ApplicationTagsListOptions::new().with_limit(5), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    tags.create(&res(json!({"name": "sanctioned"})), None)
        .await
        .unwrap();
    tags.bulk_update(&res(json!({"tags": []})), None)
        .await
        .unwrap();
    let _ = tags.get("tag-1", None, None).await.unwrap();
    tags.update("tag-1", &res(json!({"name": "sanctioned-v2"})), None)
        .await
        .unwrap();
    tags.delete("tag-1", None).await.unwrap();

    // Assets (6 multipart uploads — verify endpoint-specific asset ID fields & asset_id())
    let file = BinaryFile::new(Bytes::from_static(b"PNGDATA"))
        .unwrap()
        .with_filename("logo.png")
        .unwrap()
        .with_content_type("image/png")
        .unwrap();
    let assets = browser.assets();
    assert_eq!(
        assets
            .upload_background_image(&file, None)
            .await
            .unwrap()
            .asset_id(),
        Some("asset-1")
    );
    let _ = assets.upload_browser_icon(&file, None).await.unwrap();
    let _ = assets.upload_company_logo(&file, None).await.unwrap();
    let _ = assets.upload_eula(&file, None).await.unwrap();
    let _ = assets.upload_pac_file(&file, None).await.unwrap();
    let _ = assets.upload_web_app_icon(&file, None).await.unwrap();

    let reqs = wire.requests();
    assert_eq!(reqs.len(), 33);
    // Bulk delete must serialize {"appIds": [...]} per live Prisma Browser contract.
    let bulk_delete_json: Value = serde_json::from_slice(&reqs[9].body).unwrap();
    assert_eq!(bulk_delete_json, json!({"appIds": ["0AP2"]}));
    // All 6 tag ops have preview header.
    for req in &reqs[21..27] {
        assert_eq!(
            req.headers.get("x-prisma-browser-preview").unwrap(),
            "application-tags"
        );
    }
    // Multipart uploads use multipart/form-data and EULA includes preview header.
    for req in &reqs[27..33] {
        assert!(
            req.headers
                .get("content-type")
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("multipart/form-data; boundary=")
        );
        assert!(
            String::from_utf8_lossy(&req.body).contains("name=\"file\"; filename=\"logo.png\"")
        );
    }
    assert_eq!(
        reqs[30].headers.get("x-prisma-browser-preview").unwrap(),
        "eula-upload"
    );
    wire.done();
}

#[tokio::test]
async fn policy_4_planes_48_ops_and_requests_evidence_integrations_config_20_ops() {
    let mut replies = Vec::new();
    // 4 policy planes x 12 ops = 48 replies
    for _ in 0..4 {
        replies.extend([
            Reply::Json(page(
                json!([{"id": "r-1", "name": "Baseline", "type": "rule", "position": 1}]),
            )),
            Reply::Json(json!({"positions": []})),
            Reply::Json(json!({"positions": []})),
            Reply::Http(201, json!({"id": "r-2"})),
            Reply::Json(json!({"id": "r-2"})),
            Reply::Json(json!({"id": "r-2"})),
            Reply::Empty(StatusCode::NO_CONTENT),
            Reply::Http(201, json!({"id": "s-1"})),
            Reply::Json(json!({"id": "s-1"})),
            Reply::Json(json!({"id": "s-1"})),
            Reply::Json(json!({"id": "s-1"})),
            Reply::Empty(StatusCode::NO_CONTENT),
        ]);
    }
    // User Requests (4)
    replies.extend([
        Reply::Json(page(json!([{"id": "req-1", "status": "pending"}]))),
        Reply::Json(json!({"id": "req-1", "status": "pending"})),
        Reply::Json(json!({"id": "req-1", "status": "approved"})),
        Reply::Json(json!({"id": "req-1", "status": "revoked"})),
    ]);
    // Evidences (4)
    replies.extend([
        Reply::Json(page(json!([{"sessionId": "sess-1"}]))),
        Reply::Json(json!({"downloadUrl": "https://storage.example/recording.mp4"})),
        Reply::Json(page(json!([{"eventId": "evt-1"}]))),
        Reply::Json(json!({"downloadUrl": "https://storage.example/shot.png"})),
    ]);
    // Integrations (7)
    replies.extend([
        Reply::Json(json!({"providers": [{"id": "cs-1"}]})),
        Reply::Http(201, json!({"id": "cs-1"})),
        Reply::Json(json!({"id": "cs-1"})),
        Reply::Json(json!({"id": "cs-1"})),
        Reply::Empty(StatusCode::NO_CONTENT),
        Reply::Json(json!({"providers": [{"id": "idp-1"}]})),
        Reply::Json(json!({"id": "idp-1"})),
    ]);
    // Configuration Management (5)
    replies.extend([
        Reply::Json(json!({
            "data": [],
            "draftUpdateTime": "2026-12-19T00:00:00Z",
            "pageInfo": {"hasNextPage": false, "totalCount": 0}
        })),
        Reply::Empty(StatusCode::CREATED),
        Reply::Http(201, json!({"published": true})),
        Reply::Json(json!({"discarded": true})),
        Reply::Text("resource \"prismabrowser_security_rule\" \"r\" {}".to_owned()),
    ]);

    let wire = Wire::new(replies);
    let browser = bearer_browser(wire.clone());

    let p_opts = PolicyOverviewOptions::new()
        .with_configuration_version(ConfigurationVersion::Draft)
        .with_control("clipboard")
        .with_control("screenshots")
        .with_limit(50);

    let planes = [
        browser.policy().access_and_data(),
        browser.policy().customization(),
        browser.policy().security(),
        browser.policy().sign_in(),
    ];
    for plane in &planes {
        assert_eq!(plane.overview(&p_opts, None).await.unwrap().data.len(), 1);
        let _ = plane
            .replace_positions(&res(json!({"items": []})), None)
            .await
            .unwrap();
        let _ = plane
            .patch_positions(&res(json!({"items": []})), None)
            .await
            .unwrap();
        let _ = plane
            .create_rule(&res(json!({"name": "Rule"})), None)
            .await
            .unwrap();
        let _ = plane
            .get_rule("r-2", Some(&ConfigurationVersion::Draft), None)
            .await
            .unwrap();
        let _ = plane
            .patch_rule("r-2", &res(json!({"name": "Rule v2"})), None)
            .await
            .unwrap();
        plane.delete_rule("r-2", None).await.unwrap();
        let _ = plane
            .create_section(&res(json!({"name": "Sec"})), None)
            .await
            .unwrap();
        let _ = plane
            .get_section("s-1", Some(&ConfigurationVersion::Active), None)
            .await
            .unwrap();
        let _ = plane
            .update_section("s-1", &res(json!({"name": "Sec v2"})), None)
            .await
            .unwrap();
        let _ = plane
            .patch_section("s-1", &res(json!({"name": "Sec v3"})), None)
            .await
            .unwrap();
        plane.delete_section("s-1", Some(true), None).await.unwrap();
    }

    // User Requests (4)
    let ur = browser.user_requests();
    assert_eq!(
        ur.list(&UserRequestsListOptions::new().with_limit(10), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    let _ = ur.get("req-1", None).await.unwrap();
    let _ = ur
        .action("req-1", &UserRequestActionRequest::new("approve"), None)
        .await
        .unwrap();
    let _ = ur
        .revoke("req-1", &res(json!({"reason": "done"})), None)
        .await
        .unwrap();

    // Evidences (4 — all send x-prisma-browser-preview: evidences)
    let ev = browser.evidences();
    let ev_opts = EvidenceListOptions::new("u-1", "2026-12-01T00:00:00Z", "2026-12-19T00:00:00Z")
        .with_limit(10);
    assert_eq!(
        ev.list_recordings(&ev_opts, None).await.unwrap().data.len(),
        1
    );
    let _ = ev.download_recording("sess-1", None).await.unwrap();
    assert_eq!(
        ev.list_screenshots(&ev_opts, None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    let _ = ev.download_screenshot("evt-1", None).await.unwrap();

    // Integrations (7)
    let intg = browser.integrations();
    assert_eq!(
        intg.list_cloud_storage(None).await.unwrap().providers.len(),
        1
    );
    let _ = intg
        .create_cloud_storage(&res(json!({"type": "s3"})), None)
        .await
        .unwrap();
    let _ = intg.get_cloud_storage("cs-1", None).await.unwrap();
    let _ = intg
        .update_cloud_storage("cs-1", &res(json!({"type": "s3"})), None)
        .await
        .unwrap();
    intg.delete_cloud_storage("cs-1", None).await.unwrap();
    assert_eq!(
        intg.list_idp_application_sync(None)
            .await
            .unwrap()
            .providers
            .len(),
        1
    );
    let _ = intg.get_idp_application_sync("idp-1", None).await.unwrap();

    // Configuration Management (5)
    let cfg = browser.configuration();
    let pending = cfg
        .pending_changes(&PendingChangesOptions::new().with_limit(10), None)
        .await
        .unwrap();
    assert_eq!(pending.data.len(), 0);
    cfg.publish(&PublishDraftRequest::new().with_description("deploy"), None)
        .await
        .unwrap();
    let _ = cfg
        .partial_publish(
            &PartialPublishDraftRequest::new(vec!["r-2".to_owned()]),
            None,
        )
        .await
        .unwrap();
    let _ = cfg.discard(None).await.unwrap();
    let hcl = cfg
        .export_to_terraform(
            &TerraformExportOptions::new()
                .with_resource_type("security_rule")
                .with_include_baseline_rules(true),
            None,
        )
        .await
        .unwrap();
    assert!(hcl.contains("prismabrowser_security_rule"));

    let reqs = wire.requests();
    assert_eq!(reqs.len(), 68);
    // Repeated `control` query parameter preserved cleanly.
    assert!(
        reqs[0]
            .url
            .query()
            .unwrap()
            .contains("control=clipboard&control=screenshots")
    );
    assert_eq!(reqs[11].url.query(), Some("deleteRules=true"));
    // Evidence preview headers.
    for req in &reqs[52..56] {
        assert_eq!(
            req.headers.get("x-prisma-browser-preview").unwrap(),
            "evidences"
        );
    }
    // Partial publish & discard preview headers.
    assert_eq!(
        reqs[65].headers.get("x-prisma-browser-preview").unwrap(),
        "partial-publish"
    );
    assert_eq!(
        reqs[66].headers.get("x-prisma-browser-preview").unwrap(),
        "discard-draft"
    );
    assert_eq!(
        reqs[67].url.path(),
        "/seb-api/v1/configuration-management/export-to-terraform"
    );
    wire.done();
}

#[tokio::test]
async fn validation_auth_and_non_replayable_writes_enforced() {
    let wire = Wire::new(vec![Reply::Failure, Reply::Failure]);
    let browser = bearer_browser(wire.clone());

    // Local validation blocks traversal and empty inputs before transport.
    assert_eq!(
        browser
            .users()
            .get("../bad", None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        browser
            .users()
            .suspend(&UserIdsRequest::new(vec![]), None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        browser
            .evidences()
            .list_recordings(
                &EvidenceListOptions::new("", "2026-01-01", "2026-01-02"),
                None
            )
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(wire.count(), 0);

    // Non-replayable writes retain RemoteOutcome::Unknown (max_retries=2 -> 1 attempt each).
    let e1 = browser
        .policy()
        .security()
        .create_rule(&res(json!({"name": "r"})), None)
        .await
        .unwrap_err();
    let e2 = browser.configuration().discard(None).await.unwrap_err();
    for err in [e1, e2] {
        assert_eq!(err.kind(), ErrorKind::Transport);
        assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    }
    assert_eq!(wire.count(), 2);
    wire.done();

    // Non-Strata auth rejected at construction.
    let ep = Endpoint::parse(DEFAULT_PRISMA_BROWSER_ENDPOINT).unwrap();
    let bad = Client::builder(ep)
        .transport(wire)
        .authentication(
            Authentication::runtime_key(Secret::new("synthetic-runtime-key").unwrap()).unwrap(),
        )
        .build()
        .unwrap();
    assert_eq!(
        PrismaBrowserClient::new(bad).unwrap_err().kind(),
        ErrorKind::Configuration
    );

    // Model-only exports & live-verified wire shapes compile and serialize cleanly.
    let _: models::BrowserUser = Default::default();
    let _: models::BrowserDevice = Default::default();
    let _: models::BrowserApplication = Default::default();
    let _: models::BrowserPolicyItem = Default::default();

    for (key, expected) in [
        ("backgroundImageId", "bg-1"),
        ("browserIconId", "bi-1"),
        ("companyLogoId", "cl-1"),
        ("eulaId", "eu-1"),
        ("pacFileId", "pf-1"),
        ("webAppIconId", "wa-1"),
    ] {
        let up: models::BrowserAssetUpload =
            serde_json::from_value(json!({key: expected})).unwrap();
        assert_eq!(up.asset_id(), Some(expected));
    }
    assert_eq!(
        serde_json::to_value(
            UserRequestActionRequest::new("approve")
                .with_admin_comment("approved")
                .with_admin_bypass_timeframe("24h")
        )
        .unwrap(),
        json!({"action": "approve", "adminComment": "approved", "adminBypassTimeframe": "24h"})
    );
    assert_eq!(
        serde_json::to_value(
            PublishDraftRequest::new()
                .with_description("deploy")
                .with_draft_update_time("2026-12-19T21:00:00Z")
        )
        .unwrap(),
        json!({"description": "deploy", "draftUpdateTime": "2026-12-19T21:00:00Z"})
    );
}

#[cfg(feature = "prisma-access")]
#[tokio::test]
async fn prisma_access_facade_exposes_browser_client() {
    let wire = Wire::new(vec![
        Reply::Json(page(json!([]))),
        Reply::Json(page(json!([]))),
    ]);
    let ep = Endpoint::parse(DEFAULT_PRISMA_BROWSER_ENDPOINT).unwrap();
    let raw = Client::builder(ep.clone())
        .transport(wire.clone())
        .destination_policy(Arc::new(OriginPolicy::new(vec![ep.clone()])))
        .bearer_token(Secret::new("tok").unwrap())
        .build()
        .unwrap();
    let pa = scm_sdk::prisma_access::PrismaAccessClient::new(raw).unwrap();
    assert_eq!(pa.browser().unwrap_err().kind(), ErrorKind::Configuration);
    let pa = pa.with_sase_endpoint(ep.clone()).unwrap();
    let browser = pa.browser().unwrap();
    let page1 = browser
        .users()
        .list(&UsersListOptions::default(), None)
        .await
        .unwrap();
    assert!(page1.data.is_empty());
    let browser_at = pa.browser_at(ep).unwrap();
    let page2 = browser_at
        .users()
        .list(&UsersListOptions::default(), None)
        .await
        .unwrap();
    assert!(page2.data.is_empty());
    let reqs = wire.requests();
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[0].url.path(), "/seb-api/v1/users");
    assert_eq!(reqs[1].url.path(), "/seb-api/v1/users");
    wire.done();
}
