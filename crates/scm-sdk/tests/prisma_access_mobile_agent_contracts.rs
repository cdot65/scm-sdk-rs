#![cfg(feature = "prisma-access-mobile-agent")]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Result, Secret,
    data::{JsonValue, Optional, Patch},
    prisma_access::{
        Container, DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, ListOptions, PrismaAccessClient,
        mobile_agent::{
            MOBILE_USERS_FOLDER,
            models::{
                agent_profiles::{AgentProfilesCreateModel, AgentProfilesUpdateModel},
                auth_settings::{
                    AuthSettingsCreateModel, AuthSettingsMoveModel, AuthSettingsUpdateModel,
                    MovePosition,
                },
                forwarding_profile_destinations::{
                    ForwardingProfileDestinationCreateModel,
                    ForwardingProfileDestinationUpdateModel,
                },
                forwarding_profile_regional_and_custom_proxies::{
                    ForwardingProfileRegionalAndCustomProxyCreateModel,
                    ForwardingProfileRegionalAndCustomProxyUpdateModel,
                },
                forwarding_profile_source_applications::{
                    ForwardingProfileSourceApplicationCreateModel,
                    ForwardingProfileSourceApplicationUpdateModel,
                },
                forwarding_profile_user_locations::{
                    ForwardingProfileUserLocationCreateModel,
                    ForwardingProfileUserLocationUpdateModel, UserLocationChoice,
                },
                forwarding_profiles::{ForwardingProfileCreateModel, ForwardingProfileUpdateModel},
                global_settings::GlobalSettingsUpdateModel,
                infrastructure_settings::{
                    DnsServerEntry, InfrastructureSettingsCreateModel,
                    InfrastructureSettingsUpdateModel, IpPool, PortalHostname,
                },
                mobile_users_locations::{MobileUsersLocationRegion, MobileUsersLocationsModel},
                tunnel_profiles::{TunnelProfileCreateModel, TunnelProfileUpdateModel},
            },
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

fn prisma_access_client(transport: Arc<MockTransport>, max_retries: u32) -> PrismaAccessClient {
    let strata = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let mut limits = Limits::default();
    limits.max_retries = max_retries;
    let client = Client::builder(strata.clone())
        .bearer_token(Secret::new("synthetic-mobile-agent-token").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![strata])))
        .limits(limits)
        .build()
        .unwrap();
    PrismaAccessClient::new(client).unwrap()
}

#[tokio::test]
async fn agent_profiles_versions_auth_settings_global_infra_and_tunnel_profiles_contracts() {
    let transport = MockTransport::new(vec![
        // 1. AgentProfiles: create, update (empty 200 OK), list (direct JSON array), fetch, delete
        (
            StatusCode::CREATED,
            r#"{"name":"default-app","folder":"Mobile Users","extra_field":"kept"}"#,
        ),
        (StatusCode::OK, ""),
        (
            StatusCode::OK,
            r#"[{"name":"default-app","folder":"Mobile Users"}]"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"name":"default-app","folder":"Mobile Users"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // 2. AgentVersions: list, fetch
        (
            StatusCode::OK,
            r#"{"agent_versions":["6.2.1-c100","6.3.0-c200"]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"agent_versions":["6.2.1-c100","6.3.0-c200"]}"#,
        ),
        // 3. AuthSettings (name-addressed): create (folder popped from body), get, update (empty 200 OK), move_rule, list, delete
        (
            StatusCode::CREATED,
            r#"{"name":"corp-auth","authentication_profile":"okta-saml","folder":"Mobile Users"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"name":"corp-auth","authentication_profile":"okta-saml","folder":"Mobile Users"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        (StatusCode::OK, ""),
        (
            StatusCode::OK,
            r#"{"data":[{"name":"corp-auth","authentication_profile":"entra-saml","folder":"Mobile Users"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // 4. GlobalSettings: get, update (empty 200 OK)
        (StatusCode::OK, r#"{"agent_version":"6.3.0-c200"}"#),
        (StatusCode::OK, ""),
        // 5. InfrastructureSettings: create (empty 201), update (JSON), list (nested array), delete
        (StatusCode::CREATED, ""),
        (
            StatusCode::OK,
            r#"{"id":"infra-1","name":"corp-infra","dns_servers":[],"ip_pools":[],"portal_hostname":{}}"#,
        ),
        (
            StatusCode::OK,
            r#"[[{"id":"infra-1","name":"corp-infra","dns_servers":[],"ip_pools":[],"portal_hostname":{}}]]"#,
        ),
        (StatusCode::OK, ""),
        // 6. TunnelProfiles: create, update (PUT ?folder=), list, delete, plus 503 non-replayable check
        (
            StatusCode::CREATED,
            r#"{"name":"corp-tunnel","folder":"Mobile Users"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"name":"corp-tunnel","folder":"Mobile Users"}"#,
        ),
        (
            StatusCode::OK,
            r#"[{"name":"corp-tunnel","folder":"Mobile Users"}]"#,
        ),
        (StatusCode::OK, ""),
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
    ]);

    let pa = prisma_access_client(transport.clone(), 3);

    // 1. AgentProfiles
    let ap = pa.agent_profiles();
    let bad_folder = ap
        .list(
            &ListOptions::new().container(Container::folder("Shared").unwrap()),
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(bad_folder.kind(), ErrorKind::Validation);
    assert_eq!(bad_folder.remote_outcome(), RemoteOutcome::NotSent);

    let ap_create = AgentProfilesCreateModel::builder()
        .name("default-app".into())
        .folder(Patch::Value(MOBILE_USERS_FOLDER.into()))
        .build()
        .unwrap();
    let created_ap = ap.create(&ap_create, None).await.unwrap();
    assert_eq!(created_ap.name, "default-app");
    assert!(created_ap.extensions.get("extra_field").is_some());
    assert!(format!("{created_ap:?}").contains("REDACTED"));

    let ap_update = AgentProfilesUpdateModel::builder()
        .name("default-app".into())
        .folder(Patch::Value(MOBILE_USERS_FOLDER.into()))
        .build()
        .unwrap();
    assert!(ap.update(&ap_update, None).await.unwrap().is_none());

    let ap_list = ap.list(&ListOptions::new(), None).await.unwrap();
    assert_eq!(ap_list.data.len(), 1);
    let ap_fetched = ap.fetch("default-app", None).await.unwrap();
    assert_eq!(ap_fetched.unwrap().name, "default-app");
    ap.delete("default-app", None).await.unwrap();

    // 2. AgentVersions (read-only)
    let av = pa.agent_versions();
    let versions = av.list(None).await.unwrap();
    assert_eq!(versions, vec!["6.2.1-c100", "6.3.0-c200"]);
    let found_ver = av.fetch("6.3.0-C200", None).await.unwrap();
    assert_eq!(found_ver.as_deref(), Some("6.3.0-c200"));

    // 3. AuthSettings (with :move)
    let auth = pa.auth_settings();
    let bad_move = AuthSettingsMoveModel::builder()
        .name("../escape".into())
        .r#where(MovePosition::Top)
        .build()
        .unwrap();
    let bad_move_err = auth.move_rule(&bad_move, None).await.unwrap_err();
    assert_eq!(bad_move_err.kind(), ErrorKind::Validation);
    assert_eq!(bad_move_err.remote_outcome(), RemoteOutcome::NotSent);

    let missing_dest = AuthSettingsMoveModel::builder()
        .name("corp-auth".into())
        .r#where(MovePosition::Before)
        .build()
        .unwrap();
    assert_eq!(
        auth.move_rule(&missing_dest, None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );

    let auth_create = AuthSettingsCreateModel::builder()
        .name("corp-auth".into())
        .authentication_profile("okta-saml".into())
        .folder(Patch::Value(MOBILE_USERS_FOLDER.into()))
        .build()
        .unwrap();
    let auth_created = auth.create(&auth_create, None).await.unwrap();
    assert_eq!(auth_created.name, "corp-auth");
    let got_auth = auth.get("corp-auth", None).await.unwrap();
    assert_eq!(got_auth.unwrap().name, "corp-auth");

    // Name-addressed update requires non-empty `name` locally before dispatch.
    let missing_name_upd = AuthSettingsUpdateModel::builder()
        .authentication_profile(Patch::Value("entra-saml".into()))
        .build()
        .unwrap();
    let missing_name_err = auth.update(&missing_name_upd, None).await.unwrap_err();
    assert_eq!(missing_name_err.kind(), ErrorKind::Validation);
    assert_eq!(missing_name_err.remote_outcome(), RemoteOutcome::NotSent);

    // Name-addressed delete rejects empty name locally before dispatch.
    let empty_del_err = auth.delete("", None).await.unwrap_err();
    assert_eq!(empty_del_err.kind(), ErrorKind::Validation);
    assert_eq!(empty_del_err.remote_outcome(), RemoteOutcome::NotSent);

    let auth_upd = AuthSettingsUpdateModel::builder()
        .name(Patch::Value("corp-auth".into()))
        .authentication_profile(Patch::Value("entra-saml".into()))
        .folder(Patch::Value(MOBILE_USERS_FOLDER.into()))
        .build()
        .unwrap();
    assert!(auth.update(&auth_upd, None).await.unwrap().is_none());
    let move_req = AuthSettingsMoveModel::builder()
        .name("corp auth".into())
        .r#where(MovePosition::Top)
        .build()
        .unwrap();
    auth.move_rule(&move_req, None).await.unwrap();
    let auth_page = auth.list(&ListOptions::new(), None).await.unwrap();
    assert_eq!(auth_page.data.len(), 1);
    auth.delete("corp-auth", None).await.unwrap();

    // 4. GlobalSettings (singleton)
    let gs = pa.global_settings();
    let empty_gs = GlobalSettingsUpdateModel::builder().build().unwrap();
    let empty_gs_err = gs.update(&empty_gs, None).await.unwrap_err();
    assert_eq!(empty_gs_err.kind(), ErrorKind::Validation);
    assert_eq!(empty_gs_err.remote_outcome(), RemoteOutcome::NotSent);
    let cur_gs = gs.get(None).await.unwrap();
    assert_eq!(cur_gs.agent_version, Patch::Value("6.3.0-c200".into()));
    let upd_gs = GlobalSettingsUpdateModel::builder()
        .agent_version(Patch::Value("6.3.1-c10".into()))
        .build()
        .unwrap();
    assert!(gs.update(&upd_gs, None).await.unwrap().is_none());

    // 5. InfrastructureSettings (name-addressed, nested list flattening)
    let infra = pa.infrastructure_settings();
    assert_eq!(
        infra.list("", None).await.unwrap_err().kind(),
        ErrorKind::Validation
    );
    let infra_create = InfrastructureSettingsCreateModel::builder()
        .name("corp-infra".into())
        .dns_servers(vec![DnsServerEntry::builder().build().unwrap()])
        .ip_pools(vec![IpPool::builder().build().unwrap()])
        .portal_hostname(PortalHostname::builder().build().unwrap())
        .build()
        .unwrap();
    assert!(infra.create(&infra_create, None).await.unwrap().is_none());
    let infra_upd = InfrastructureSettingsUpdateModel::builder()
        .name("corp-infra".into())
        .dns_servers(vec![DnsServerEntry::builder().build().unwrap()])
        .ip_pools(vec![IpPool::builder().build().unwrap()])
        .portal_hostname(PortalHostname::builder().build().unwrap())
        .build()
        .unwrap();
    let infra_updated = infra.update(&infra_upd, None).await.unwrap();
    assert_eq!(infra_updated.unwrap().id, "infra-1");
    let infra_list = infra.list("corp-infra", None).await.unwrap();
    assert_eq!(infra_list.len(), 1);
    infra.delete("corp-infra", None).await.unwrap();

    // 6. TunnelProfiles + non-replayable POST check
    let tp = pa.tunnel_profiles();
    let tp_create = TunnelProfileCreateModel::builder()
        .name("corp-tunnel".into())
        .build()
        .unwrap();
    let tp_created = tp.create(&tp_create, None).await.unwrap();
    assert_eq!(tp_created.name, "corp-tunnel");
    let tp_upd = TunnelProfileUpdateModel::builder()
        .name("corp-tunnel".into())
        .build()
        .unwrap();
    let _ = tp.update(&tp_upd, None).await.unwrap();
    let tp_page = tp.list(&ListOptions::new(), None).await.unwrap();
    assert_eq!(tp_page.data.len(), 1);
    tp.delete("corp-tunnel", None).await.unwrap();

    let before = transport.count();
    let err = tp.create(&tp_create, None).await.unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(transport.count(), before + 1);

    // Wire assertions
    let reqs = transport.requests.lock().unwrap();
    // AgentProfiles delete uses ?name=&folder=Mobile+Users
    assert_eq!(reqs[4].method(), &Method::DELETE);
    assert_eq!(
        reqs[4].url().path(),
        "/config/mobile-agent/v1/agent-profiles"
    );
    assert!(reqs[4].url().query().unwrap().contains("name=default-app"));
    assert!(
        reqs[4]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );

    // AgentVersions GET path
    assert_eq!(
        reqs[5].url().path(),
        "/config/mobile-agent/v1/agent-versions"
    );

    // AuthSettings create pops folder from JSON body and sends folder in query
    assert_eq!(reqs[7].method(), &Method::POST);
    assert!(
        reqs[7]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );
    let auth_create_body: serde_json::Value = serde_json::from_slice(reqs[7].body()).unwrap();
    assert!(auth_create_body.get("folder").is_none());

    // AuthSettings get uses ?folder=Mobile+Users&name=corp-auth (no /{id} path)
    assert_eq!(reqs[8].method(), &Method::GET);
    assert_eq!(
        reqs[8].url().path(),
        "/config/mobile-agent/v1/authentication-settings"
    );
    assert!(reqs[8].url().query().unwrap().contains("name=corp-auth"));
    assert!(
        reqs[8]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );

    // AuthSettings update uses PUT ?folder=Mobile+Users with name in body and folder popped
    assert_eq!(reqs[9].method(), &Method::PUT);
    assert_eq!(
        reqs[9].url().path(),
        "/config/mobile-agent/v1/authentication-settings"
    );
    assert!(
        reqs[9]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );
    let auth_update_body: serde_json::Value = serde_json::from_slice(reqs[9].body()).unwrap();
    assert_eq!(auth_update_body["name"], "corp-auth");
    assert!(auth_update_body.get("folder").is_none());

    // AuthSettings move encodes {name}:move and sends ?folder=Mobile+Users
    assert_eq!(reqs[10].method(), &Method::POST);
    assert_eq!(
        reqs[10].url().path(),
        "/config/mobile-agent/v1/authentication-settings/corp%20auth:move"
    );
    assert!(
        reqs[10]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );

    // AuthSettings delete uses DELETE ?name=corp-auth&folder=Mobile+Users (no /{id} path)
    assert_eq!(reqs[12].method(), &Method::DELETE);
    assert_eq!(
        reqs[12].url().path(),
        "/config/mobile-agent/v1/authentication-settings"
    );
    assert!(reqs[12].url().query().unwrap().contains("name=corp-auth"));
    assert!(
        reqs[12]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );

    // GlobalSettings GET/PUT path
    assert_eq!(reqs[13].method(), &Method::GET);
    assert_eq!(
        reqs[13].url().path(),
        "/config/mobile-agent/v1/global-settings"
    );
    assert_eq!(reqs[14].method(), &Method::PUT);
    assert_eq!(
        reqs[14].url().path(),
        "/config/mobile-agent/v1/global-settings"
    );

    // InfrastructureSettings list requires name & folder
    assert_eq!(
        reqs[17].url().path(),
        "/config/mobile-agent/v1/infrastructure-settings"
    );
    assert!(reqs[17].url().query().unwrap().contains("name=corp-infra"));
    assert!(
        reqs[17]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );
    assert_eq!(
        reqs[reqs.len() - 1].url().path(),
        "/config/mobile-agent/v1/tunnel-profiles"
    );
}

#[tokio::test]
async fn all_five_forwarding_profile_clients_support_crud_list_and_fetch() {
    let transport = MockTransport::new(vec![
        // 1. ForwardingProfiles: create, get, update, list, delete
        (StatusCode::CREATED, r#"{"id":"fp-1","name":"fp-main"}"#),
        (StatusCode::OK, r#"{"id":"fp-1","name":"fp-main"}"#),
        (StatusCode::OK, r#"{"id":"fp-1","name":"fp-main"}"#),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"fp-1","name":"fp-main"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // 2. ForwardingProfileDestinations: create, get, update, fetch, delete
        (StatusCode::CREATED, r#"{"id":"fpd-1","name":"dest-1"}"#),
        (StatusCode::OK, r#"{"id":"fpd-1","name":"dest-1"}"#),
        (StatusCode::OK, r#"{"id":"fpd-1","name":"dest-1"}"#),
        (StatusCode::OK, r#"[{"id":"fpd-1","name":"dest-1"}]"#),
        (StatusCode::OK, ""),
        // 3. ForwardingProfileRegionalAndCustomProxies: create, get, update, list, delete
        (StatusCode::CREATED, r#"{"id":"fpr-1","name":"proxy-1"}"#),
        (StatusCode::OK, r#"{"id":"fpr-1","name":"proxy-1"}"#),
        (StatusCode::OK, r#"{"id":"fpr-1","name":"proxy-1"}"#),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"fpr-1","name":"proxy-1"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // 4. ForwardingProfileSourceApplications: create, get, update, list, delete
        (
            StatusCode::CREATED,
            r#"{"id":"fps-1","name":"apps-1","applications":["chrome"]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"fps-1","name":"apps-1","applications":["chrome"]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"fps-1","name":"apps-1","applications":["chrome","firefox"]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"fps-1","name":"apps-1","applications":["chrome","firefox"]}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
        // 5. ForwardingProfileUserLocations: create, get, update, list, delete
        (
            StatusCode::CREATED,
            r#"{"id":"fpu-1","name":"loc-1","choice":{}}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"fpu-1","name":"loc-1","choice":{}}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"fpu-1","name":"loc-1","choice":{}}"#,
        ),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"fpu-1","name":"loc-1","choice":{}}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, ""),
    ]);

    let pa = prisma_access_client(transport.clone(), 0);

    // 1. ForwardingProfiles
    let fp = pa.forwarding_profiles();
    let fp_c = ForwardingProfileCreateModel::builder()
        .name("fp-main".into())
        .build()
        .unwrap();
    let _ = fp.create(&fp_c, None).await.unwrap();
    let _ = fp.get("fp-1", None).await.unwrap();
    let fp_u = ForwardingProfileUpdateModel::builder()
        .id(Patch::Value("fp-1".into()))
        .name("fp-main".into())
        .build()
        .unwrap();
    let _ = fp.update("fp-1", &fp_u, None).await.unwrap();
    assert_eq!(
        fp.list(&ListOptions::new(), None).await.unwrap().data.len(),
        1
    );
    fp.delete("fp-1", None).await.unwrap();

    // 2. ForwardingProfileDestinations
    let fpd = pa.forwarding_profile_destinations();
    let fpd_c = ForwardingProfileDestinationCreateModel::builder()
        .name("dest-1".into())
        .build()
        .unwrap();
    let _ = fpd.create(&fpd_c, None).await.unwrap();
    let _ = fpd.get("fpd-1", None).await.unwrap();
    let fpd_u = ForwardingProfileDestinationUpdateModel::builder()
        .id(Patch::Value("fpd-1".into()))
        .name("dest-1".into())
        .build()
        .unwrap();
    let _ = fpd.update("fpd-1", &fpd_u, None).await.unwrap();
    assert_eq!(
        fpd.fetch("dest-1", None).await.unwrap().unwrap().name,
        "dest-1"
    );
    fpd.delete("fpd-1", None).await.unwrap();

    // 3. ForwardingProfileRegionalAndCustomProxies
    let fpr = pa.forwarding_profile_regional_and_custom_proxies();
    let fpr_c = ForwardingProfileRegionalAndCustomProxyCreateModel::builder()
        .name("proxy-1".into())
        .build()
        .unwrap();
    let _ = fpr.create(&fpr_c, None).await.unwrap();
    let _ = fpr.get("fpr-1", None).await.unwrap();
    let fpr_u = ForwardingProfileRegionalAndCustomProxyUpdateModel::builder()
        .id("fpr-1".into())
        .name("proxy-1".into())
        .build()
        .unwrap();
    let _ = fpr.update("fpr-1", &fpr_u, None).await.unwrap();
    assert_eq!(
        fpr.list(&ListOptions::new(), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    fpr.delete("fpr-1", None).await.unwrap();

    // 4. ForwardingProfileSourceApplications
    let fps = pa.forwarding_profile_source_applications();
    let fps_c = ForwardingProfileSourceApplicationCreateModel::builder()
        .name("apps-1".into())
        .applications(vec!["chrome".into()])
        .build()
        .unwrap();
    let _ = fps.create(&fps_c, None).await.unwrap();
    let _ = fps.get("fps-1", None).await.unwrap();
    let fps_u = ForwardingProfileSourceApplicationUpdateModel::builder()
        .id("fps-1".into())
        .name("apps-1".into())
        .applications(vec!["chrome".into(), "firefox".into()])
        .build()
        .unwrap();
    let _ = fps.update("fps-1", &fps_u, None).await.unwrap();
    assert_eq!(
        fps.list(&ListOptions::new(), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    fps.delete("fps-1", None).await.unwrap();

    // 5. ForwardingProfileUserLocations
    let fpu = pa.forwarding_profile_user_locations();
    let fpu_c = ForwardingProfileUserLocationCreateModel::builder()
        .name("loc-1".into())
        .choice(UserLocationChoice::builder().build().unwrap())
        .build()
        .unwrap();
    let _ = fpu.create(&fpu_c, None).await.unwrap();
    let _ = fpu.get("fpu-1", None).await.unwrap();
    let fpu_u = ForwardingProfileUserLocationUpdateModel::builder()
        .id("fpu-1".into())
        .name("loc-1".into())
        .choice(UserLocationChoice::builder().build().unwrap())
        .build()
        .unwrap();
    let _ = fpu.update("fpu-1", &fpu_u, None).await.unwrap();
    assert_eq!(
        fpu.list(&ListOptions::new(), None)
            .await
            .unwrap()
            .data
            .len(),
        1
    );
    fpu.delete("fpu-1", None).await.unwrap();

    // Confirm all 5 endpoints & ?folder=Mobile+Users on create + stripped id on PUT
    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 25);
    assert_eq!(
        reqs[0].url().path(),
        "/config/mobile-agent/v1/forwarding-profiles"
    );
    assert!(
        reqs[0]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );
    assert_eq!(
        reqs[5].url().path(),
        "/config/mobile-agent/v1/forwarding-profile-destinations"
    );
    assert_eq!(
        reqs[10].url().path(),
        "/config/mobile-agent/v1/forwarding-profile-regional-and-custom-proxies"
    );
    let fpr_put_body: serde_json::Value = serde_json::from_slice(reqs[12].body()).unwrap();
    assert!(fpr_put_body.get("id").is_none());
    assert_eq!(
        reqs[15].url().path(),
        "/config/mobile-agent/v1/forwarding-profile-source-applications"
    );
    assert_eq!(
        reqs[20].url().path(),
        "/config/mobile-agent/v1/forwarding-profile-user-locations"
    );
}

fn prisma_access_sase_client(
    transport: Arc<MockTransport>,
    max_retries: u32,
) -> PrismaAccessClient {
    let strata = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let sase = Endpoint::parse(DEFAULT_SASE_ENDPOINT).unwrap();
    let mut limits = Limits::default();
    limits.max_retries = max_retries;
    let client = Client::builder(strata.clone())
        .bearer_token(Secret::new("synthetic-sase-mobile-token").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![strata, sase.clone()])))
        .limits(limits)
        .build()
        .unwrap();
    PrismaAccessClient::new(client)
        .unwrap()
        .with_sase_endpoint(sase)
        .unwrap()
}

#[tokio::test]
async fn mobile_users_locations_and_enable_require_explicit_sase_opt_in() {
    let transport = MockTransport::new(vec![]);
    let pa = prisma_access_client(transport.clone(), 0);

    let loc_err = pa.mobile_users_locations().unwrap_err();
    assert_eq!(loc_err.kind(), ErrorKind::Configuration);
    assert_eq!(loc_err.remote_outcome(), RemoteOutcome::NotSent);

    let enable_err = pa.mobile_users_enable().unwrap_err();
    assert_eq!(enable_err.kind(), ErrorKind::Configuration);
    assert_eq!(enable_err.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(transport.count(), 0);
}

#[tokio::test]
async fn mobile_users_locations_get_put_variants_validation_and_non_replay() {
    let transport = MockTransport::new(vec![
        // 1. Paginated envelope response
        (
            StatusCode::OK,
            r#"{"data":[{"region":[{"name":"us-east","locations":["US East","US Northeast"]}],"extra_loc":"kept"}],"limit":200,"offset":0,"total":1}"#,
        ),
        // 2. Direct array response
        (
            StatusCode::OK,
            r#"[{"region":[{"name":"eu-central","locations":["Germany Central"]}]}]"#,
        ),
        // 3. Direct singleton object response
        (
            StatusCode::OK,
            r#"{"region":[{"name":"ap-south","locations":["India West"]}]}"#,
        ),
        // 4. PUT returning empty 200 OK
        (StatusCode::OK, ""),
        // 5. PUT returning JSON body
        (
            StatusCode::OK,
            r#"{"region":[{"name":"us-west","locations":["US West"]}]}"#,
        ),
        // 6. PUT returning 500 (must not replay)
        (StatusCode::INTERNAL_SERVER_ERROR, r#"{"error":"boom"}"#),
    ]);

    let pa = prisma_access_sase_client(transport.clone(), 2);
    let locs = pa.mobile_users_locations().unwrap();

    // Local validation rejects empty payloads and blank region/location strings.
    let empty = MobileUsersLocationsModel::builder().build().unwrap();
    let empty_err = locs.update(&empty, None).await.unwrap_err();
    assert_eq!(empty_err.kind(), ErrorKind::Validation);
    assert_eq!(empty_err.remote_outcome(), RemoteOutcome::NotSent);

    let bad_region = MobileUsersLocationsModel::builder()
        .region(Optional::Value(vec![
            MobileUsersLocationRegion::builder()
                .name(Optional::Value("  ".into()))
                .locations(Optional::Value(vec!["US East".into()]))
                .build()
                .unwrap(),
        ]))
        .build()
        .unwrap();
    assert_eq!(
        locs.update(&bad_region, None).await.unwrap_err().kind(),
        ErrorKind::Validation
    );

    let bad_location = MobileUsersLocationsModel::builder()
        .region(Optional::Value(vec![
            MobileUsersLocationRegion::builder()
                .name(Optional::Value("us-east".into()))
                .locations(Optional::Value(vec!["US East".into(), "".into()]))
                .build()
                .unwrap(),
        ]))
        .build()
        .unwrap();
    assert_eq!(
        locs.update(&bad_location, None).await.unwrap_err().kind(),
        ErrorKind::Validation
    );
    assert_eq!(transport.count(), 0);

    // GET handles envelope, array, and singleton object wire shapes.
    let page = locs.get(None).await.unwrap();
    assert_eq!(page.data.len(), 1);
    assert_eq!(page.total, Some(1));
    assert_eq!(
        page.data[0].extensions.get("extra_loc"),
        Some(&JsonValue::from(serde_json::json!("kept")))
    );
    let debug_str = format!("{:?}", page.data[0]);
    assert!(!debug_str.contains("US East"));

    let arr_page = locs.list(None).await.unwrap();
    assert_eq!(arr_page.data.len(), 1);
    assert_eq!(
        arr_page.data[0].region,
        Optional::Value(vec![
            MobileUsersLocationRegion::builder()
                .name(Optional::Value("eu-central".into()))
                .locations(Optional::Value(vec!["Germany Central".into()]))
                .build()
                .unwrap(),
        ])
    );

    let single_page = locs.get(None).await.unwrap();
    assert_eq!(single_page.data.len(), 1);

    // PUT accepts empty 200 OK and JSON body, and never replays on failure.
    let update_req = MobileUsersLocationsModel::builder()
        .region(Optional::Value(vec![
            MobileUsersLocationRegion::builder()
                .name(Optional::Value("us-west".into()))
                .locations(Optional::Value(vec!["US West".into()]))
                .build()
                .unwrap(),
        ]))
        .build()
        .unwrap();
    assert!(locs.update(&update_req, None).await.unwrap().is_none());
    let updated = locs.update(&update_req, None).await.unwrap().unwrap();
    assert_eq!(updated.region, update_req.region);

    let before = transport.count();
    let put_err = locs.update(&update_req, None).await.unwrap_err();
    assert_eq!(put_err.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(transport.count(), before + 1);

    // Verify SASE host, /sse/config/v1/mobile-agent/locations path, and ?folder=Mobile+Users.
    let reqs = transport.requests.lock().unwrap();
    assert_eq!(
        reqs[0].url().host_str(),
        Some("api.sase.paloaltonetworks.com")
    );
    assert_eq!(
        reqs[0].url().path(),
        "/sse/config/v1/mobile-agent/locations"
    );
    assert!(
        reqs[0]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );
    assert_eq!(reqs[3].method(), &Method::PUT);
    assert_eq!(
        reqs[3].url().path(),
        "/sse/config/v1/mobile-agent/locations"
    );
    assert!(
        reqs[3]
            .url()
            .query()
            .unwrap()
            .contains("folder=Mobile+Users")
    );
}

#[tokio::test]
async fn mobile_users_enable_get_post_redaction_and_non_replay() {
    let transport = MockTransport::new(vec![
        (StatusCode::OK, r#"{"enabled":false,"extra_flag":"kept"}"#),
        (StatusCode::CREATED, ""),
        (StatusCode::OK, r#"{"enabled":true}"#),
        (StatusCode::INTERNAL_SERVER_ERROR, r#"{"error":"boom"}"#),
    ]);

    let pa = prisma_access_sase_client(transport.clone(), 2);
    let enable = pa.mobile_users_enable().unwrap();

    let status = enable.get(None).await.unwrap();
    assert!(!status.enabled);
    assert_eq!(
        status.extensions.get("extra_flag"),
        Some(&JsonValue::from(serde_json::json!("kept")))
    );
    let debug_str = format!("{status:?}");
    assert!(!debug_str.contains("kept"));

    // POST handles empty 201 Created and JSON body.
    assert!(enable.enable(None).await.unwrap().is_none());
    let enabled = enable.enable(None).await.unwrap().unwrap();
    assert!(enabled.enabled);

    // Non-replayable POST sends only 1 attempt even with max_retries = 2.
    let before = transport.count();
    let err = enable.enable(None).await.unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(transport.count(), before + 1);

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs[0].method(), &Method::GET);
    assert_eq!(
        reqs[0].url().host_str(),
        Some("api.sase.paloaltonetworks.com")
    );
    assert_eq!(reqs[0].url().path(), "/sse/config/v1/mobile-agent/enable");
    assert!(reqs[0].url().query().is_none());
    assert_eq!(reqs[1].method(), &Method::POST);
    assert_eq!(reqs[1].url().path(), "/sse/config/v1/mobile-agent/enable");
    assert!(reqs[1].body().is_empty());
}
