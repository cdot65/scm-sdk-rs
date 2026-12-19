#![cfg(all(feature = "strata-security", feature = "strata-identity"))]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, ErrorKind, Limits, OriginPolicy, RemoteOutcome, Result, Secret,
    data::Patch,
    strata::{
        Container, DEFAULT_STRATA_ENDPOINT, ListOptions, RuleMoveRequest, Rulebase, StrataClient,
        identity::models::{
            authentication_profiles::{
                AuthenticationProfileCreateModel, AuthenticationProfileUpdateModel,
            },
            kerberos_server_profiles::{
                KerberosServerProfileCreateModel, KerberosServerProfileUpdateModel,
            },
            ldap_server_profiles::{LdapServerProfileCreateModel, LdapServerProfileUpdateModel},
            radius_server_profiles::{
                RadiusServerProfileCreateModel, RadiusServerProfileUpdateModel,
            },
            saml_server_profiles::{
                SamlServerProfileCreateModel, SamlServerProfileUpdateModel, SamlSsoBindings,
            },
            tacacs_server_profiles::{
                TacacsServerProfileCreateModel, TacacsServerProfileUpdateModel,
            },
        },
        security::models::{
            anti_spyware_profiles::{AntiSpywareProfileCreateModel, AntiSpywareProfileUpdateModel},
            app_override_rules::{
                AppOverrideRuleCreateModel, AppOverrideRuleProtocol, AppOverrideRuleUpdateModel,
            },
            authentication_rules::{AuthenticationRuleCreateModel, AuthenticationRuleUpdateModel},
            decryption_profiles::{DecryptionProfileCreateModel, DecryptionProfileUpdateModel},
            decryption_rules::{DecryptionRuleCreateModel, DecryptionRuleUpdateModel},
            dns_security_profiles::{DNSSecurityProfileCreateModel, DNSSecurityProfileUpdateModel},
            file_blocking_profiles::{
                FileBlockingProfileCreateModel, FileBlockingProfileUpdateModel,
            },
            security_rules::{SecurityRuleCreateModel, SecurityRuleUpdateModel},
            url_access_profiles::{URLAccessProfileCreateModel, URLAccessProfileUpdateModel},
            url_categories::{URLCategoriesCreateModel, URLCategoriesUpdateModel},
            vulnerability_protection_profiles::{
                VulnerabilityProfileCreateModel, VulnerabilityProfileUpdateModel,
            },
            wildfire_antivirus_profiles::{
                WildfireAvProfileCreateModel, WildfireAvProfileUpdateModel,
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

fn strata_client(transport: Arc<MockTransport>, max_retries: u32) -> StrataClient {
    let ep = Endpoint::parse(DEFAULT_STRATA_ENDPOINT).unwrap();
    let mut limits = Limits::default();
    limits.max_retries = max_retries;
    let client = Client::builder(ep.clone())
        .bearer_token(Secret::new("synthetic-sec-id-token").unwrap())
        .transport(transport)
        .destination_policy(Arc::new(OriginPolicy::new(vec![ep])))
        .limits(limits)
        .build()
        .unwrap();
    StrataClient::new(client).unwrap()
}

#[tokio::test]
async fn rulebase_clients_enforce_position_move_routes_and_non_replayable_writes() {
    let transport = MockTransport::new(vec![
        // SecurityRule: create(post), get, update(post), move_rule(:move), list(post), fetch(post), delete(post), 503 non-replay
        (
            StatusCode::CREATED,
            r#"{"id":"sr-1","name":"allow-web","extra":"v1"}"#,
        ),
        (StatusCode::OK, r#"{"id":"sr-1","name":"allow-web"}"#),
        (StatusCode::OK, r#"{"id":"sr-1","name":"allow-web"}"#),
        (StatusCode::OK, ""),
        (
            StatusCode::OK,
            r#"{"data":[{"id":"sr-1","name":"allow-web"}],"limit":200,"offset":0,"total":1}"#,
        ),
        (StatusCode::OK, r#"{"id":"sr-1","name":"allow-web"}"#),
        (StatusCode::OK, ""),
        (StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"transient"}"#),
        // DecryptionRule: create(pre), update(pre), move_rule
        (StatusCode::CREATED, r#"{"id":"dr-1","name":"ssl-inspect"}"#),
        (StatusCode::OK, r#"{"id":"dr-1","name":"ssl-inspect"}"#),
        (StatusCode::OK, ""),
        // AppOverrideRule: create(pre), update(pre), move_rule
        (StatusCode::CREATED, r#"{"id":"ao-1","name":"override-1"}"#),
        (StatusCode::OK, r#"{"id":"ao-1","name":"override-1"}"#),
        (StatusCode::OK, ""),
        // AuthenticationRule (/config/identity/v1/authentication-rules): create(pre), update(pre), move_rule
        (StatusCode::CREATED, r#"{"id":"ar-1","name":"auth-rule-1"}"#),
        (StatusCode::OK, r#"{"id":"ar-1","name":"auth-rule-1"}"#),
        (StatusCode::OK, ""),
    ]);

    let strata = strata_client(transport.clone(), 3);
    let shared = Container::folder("Shared").unwrap();

    let sr = strata.security_rules();
    // Invalid ID on move fails locally before dispatch.
    let bad_move = sr
        .move_rule("../escape", &RuleMoveRequest::top(), None)
        .await
        .unwrap_err();
    assert_eq!(bad_move.kind(), ErrorKind::Validation);
    assert_eq!(bad_move.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(transport.count(), 0);

    let sr_c = SecurityRuleCreateModel::builder()
        .name("allow-web".into())
        .folder(Patch::Value("Shared".into()))
        .build()
        .unwrap();
    let created = sr.create(&sr_c, Rulebase::Post, None).await.unwrap();
    assert_eq!(created.id, "sr-1");
    assert!(created.extensions.get("extra").is_some());
    assert!(format!("{created:?}").contains("REDACTED"));
    let _ = sr.get("sr-1", None).await.unwrap();
    let sr_u = SecurityRuleUpdateModel::builder()
        .id("sr-1".into())
        .name("allow-web".into())
        .build()
        .unwrap();
    let _ = sr
        .update("sr-1", &sr_u, Rulebase::Post, None)
        .await
        .unwrap();
    let move_req = RuleMoveRequest::before("sr-0")
        .unwrap()
        .with_rulebase(Rulebase::Post);
    sr.move_rule("sr-1", &move_req, None).await.unwrap();
    assert_eq!(
        sr.list(
            &ListOptions::new()
                .container(shared.clone())
                .position(Rulebase::Post),
            None,
        )
        .await
        .unwrap()
        .data
        .len(),
        1
    );
    assert_eq!(
        sr.fetch("allow-web", &shared, Rulebase::Post, None)
            .await
            .unwrap()
            .unwrap()
            .id,
        "sr-1"
    );
    sr.delete("sr-1", Rulebase::Post, None).await.unwrap();

    // Non-replayable mutation check
    let before = transport.count();
    let err = sr.create(&sr_c, Rulebase::Pre, None).await.unwrap_err();
    assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    assert_eq!(transport.count(), before + 1);

    // DecryptionRule
    let dr = strata.decryption_rules();
    let _ = dr
        .create(
            &DecryptionRuleCreateModel::builder()
                .name("ssl-inspect".into())
                .build()
                .unwrap(),
            Rulebase::Pre,
            None,
        )
        .await
        .unwrap();
    let _ = dr
        .update(
            "dr-1",
            &DecryptionRuleUpdateModel::builder()
                .id("dr-1".into())
                .name("ssl-inspect".into())
                .build()
                .unwrap(),
            Rulebase::Pre,
            None,
        )
        .await
        .unwrap();
    dr.move_rule("dr-1", &RuleMoveRequest::top(), None)
        .await
        .unwrap();

    // AppOverrideRule
    let ao = strata.app_override_rules();
    let _ = ao
        .create(
            &AppOverrideRuleCreateModel::builder()
                .name("override-1".into())
                .application("custom-app".into())
                .port("8443".into())
                .protocol(AppOverrideRuleProtocol::Tcp)
                .build()
                .unwrap(),
            Rulebase::Pre,
            None,
        )
        .await
        .unwrap();
    let _ = ao
        .update(
            "ao-1",
            &AppOverrideRuleUpdateModel::builder()
                .id("ao-1".into())
                .name("override-1".into())
                .application("custom-app".into())
                .port("8443".into())
                .protocol(AppOverrideRuleProtocol::Tcp)
                .build()
                .unwrap(),
            Rulebase::Pre,
            None,
        )
        .await
        .unwrap();
    ao.move_rule("ao-1", &RuleMoveRequest::bottom(), None)
        .await
        .unwrap();

    // AuthenticationRule
    let ar = strata.authentication_rules();
    let _ = ar
        .create(
            &AuthenticationRuleCreateModel::builder()
                .name("auth-rule-1".into())
                .build()
                .unwrap(),
            Rulebase::Pre,
            None,
        )
        .await
        .unwrap();
    let _ = ar
        .update(
            "ar-1",
            &AuthenticationRuleUpdateModel::builder()
                .id("ar-1".into())
                .name("auth-rule-1".into())
                .build()
                .unwrap(),
            Rulebase::Pre,
            None,
        )
        .await
        .unwrap();
    ar.move_rule("ar-1", &RuleMoveRequest::top(), None)
        .await
        .unwrap();

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs[0].url().path(), "/config/security/v1/security-rules");
    assert!(reqs[0].url().query().unwrap().contains("position=post"));
    assert_eq!(reqs[2].method(), &Method::PUT);
    assert!(reqs[2].url().query().unwrap().contains("position=post"));
    let sr_put: serde_json::Value = serde_json::from_slice(reqs[2].body()).unwrap();
    assert!(sr_put.get("id").is_none());
    assert_eq!(
        reqs[3].url().path(),
        "/config/security/v1/security-rules/sr-1:move"
    );
    assert_eq!(reqs[6].method(), &Method::DELETE);
    assert!(reqs[6].url().query().unwrap().contains("position=post"));
    assert_eq!(
        reqs[10].url().path(),
        "/config/security/v1/decryption-rules/dr-1:move"
    );
    assert_eq!(
        reqs[13].url().path(),
        "/config/security/v1/app-override-rules/ao-1:move"
    );
    assert_eq!(
        reqs[16].url().path(),
        "/config/identity/v1/authentication-rules/ar-1:move"
    );
}

#[tokio::test]
async fn all_eight_security_profiles_and_all_six_identity_profiles_route_exact_endpoints() {
    let responses = vec![
        // 8 Security profiles (create + update each = 16)
        (StatusCode::CREATED, r#"{"id":"as-1","name":"as-prof"}"#),
        (StatusCode::OK, r#"{"id":"as-1","name":"as-prof"}"#),
        (StatusCode::CREATED, r#"{"id":"dp-1","name":"dp-prof"}"#),
        (StatusCode::OK, r#"{"id":"dp-1","name":"dp-prof"}"#),
        (StatusCode::CREATED, r#"{"id":"ds-1","name":"ds-prof"}"#),
        (StatusCode::OK, r#"{"id":"ds-1","name":"ds-prof"}"#),
        (StatusCode::CREATED, r#"{"id":"fb-1","name":"fb-prof"}"#),
        (StatusCode::OK, r#"{"id":"fb-1","name":"fb-prof"}"#),
        (StatusCode::CREATED, r#"{"id":"ua-1","name":"ua-prof"}"#),
        (StatusCode::OK, r#"{"id":"ua-1","name":"ua-prof"}"#),
        (StatusCode::CREATED, r#"{"id":"uc-1","name":"uc-cat"}"#),
        (StatusCode::OK, r#"{"id":"uc-1","name":"uc-cat"}"#),
        (
            StatusCode::CREATED,
            r#"{"id":"vp-1","name":"vp-prof","rules":[]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"vp-1","name":"vp-prof","rules":[]}"#,
        ),
        (
            StatusCode::CREATED,
            r#"{"id":"wf-1","name":"wf-prof","rules":[]}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"wf-1","name":"wf-prof","rules":[]}"#,
        ),
        // 6 Identity profiles (create + update each = 12)
        (StatusCode::CREATED, r#"{"id":"ap-1","name":"auth-prof"}"#),
        (StatusCode::OK, r#"{"id":"ap-1","name":"auth-prof"}"#),
        (StatusCode::CREATED, r#"{"id":"kb-1","name":"krb-prof"}"#),
        (StatusCode::OK, r#"{"id":"kb-1","name":"krb-prof"}"#),
        (StatusCode::CREATED, r#"{"id":"ld-1","name":"ldap-prof"}"#),
        (StatusCode::OK, r#"{"id":"ld-1","name":"ldap-prof"}"#),
        (StatusCode::CREATED, r#"{"id":"rd-1","name":"rad-prof"}"#),
        (StatusCode::OK, r#"{"id":"rd-1","name":"rad-prof"}"#),
        (
            StatusCode::CREATED,
            r#"{"id":"sm-1","name":"saml-prof","entity_id":"https://idp.example","certificate":"idp-cert","sso_url":"https://idp.example/sso","sso_bindings":"post"}"#,
        ),
        (
            StatusCode::OK,
            r#"{"id":"sm-1","name":"saml-prof","entity_id":"https://idp.example","certificate":"idp-cert","sso_url":"https://idp.example/sso","sso_bindings":"post"}"#,
        ),
        (StatusCode::CREATED, r#"{"id":"tc-1","name":"tac-prof"}"#),
        (StatusCode::OK, r#"{"id":"tc-1","name":"tac-prof"}"#),
    ];

    let transport = MockTransport::new(responses);
    let strata = strata_client(transport.clone(), 0);

    // 8 Security profiles
    let _ = strata
        .anti_spyware_profiles()
        .create(
            &AntiSpywareProfileCreateModel::builder()
                .name("as-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .anti_spyware_profiles()
        .update(
            "as-1",
            &AntiSpywareProfileUpdateModel::builder()
                .id("as-1".into())
                .name("as-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .decryption_profiles()
        .create(
            &DecryptionProfileCreateModel::builder()
                .name("dp-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .decryption_profiles()
        .update(
            "dp-1",
            &DecryptionProfileUpdateModel::builder()
                .id("dp-1".into())
                .name("dp-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .dns_security_profiles()
        .create(
            &DNSSecurityProfileCreateModel::builder()
                .name("ds-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .dns_security_profiles()
        .update(
            "ds-1",
            &DNSSecurityProfileUpdateModel::builder()
                .id("ds-1".into())
                .name("ds-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .file_blocking_profiles()
        .create(
            &FileBlockingProfileCreateModel::builder()
                .name("fb-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .file_blocking_profiles()
        .update(
            "fb-1",
            &FileBlockingProfileUpdateModel::builder()
                .id("fb-1".into())
                .name("fb-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .url_access_profiles()
        .create(
            &URLAccessProfileCreateModel::builder()
                .name("ua-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .url_access_profiles()
        .update(
            "ua-1",
            &URLAccessProfileUpdateModel::builder()
                .id("ua-1".into())
                .name("ua-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .url_categories()
        .create(
            &URLCategoriesCreateModel::builder()
                .name("uc-cat".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .url_categories()
        .update(
            "uc-1",
            &URLCategoriesUpdateModel::builder()
                .id("uc-1".into())
                .name("uc-cat".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .vulnerability_protection_profiles()
        .create(
            &VulnerabilityProfileCreateModel::builder()
                .name("vp-prof".into())
                .rules(vec![])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .vulnerability_protection_profiles()
        .update(
            "vp-1",
            &VulnerabilityProfileUpdateModel::builder()
                .id("vp-1".into())
                .name("vp-prof".into())
                .rules(vec![])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .wildfire_antivirus_profiles()
        .create(
            &WildfireAvProfileCreateModel::builder()
                .name("wf-prof".into())
                .rules(vec![])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .wildfire_antivirus_profiles()
        .update(
            "wf-1",
            &WildfireAvProfileUpdateModel::builder()
                .id("wf-1".into())
                .name("wf-prof".into())
                .rules(vec![])
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    // 6 Identity profiles
    let _ = strata
        .authentication_profiles()
        .create(
            &AuthenticationProfileCreateModel::builder()
                .name("auth-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .authentication_profiles()
        .update(
            "ap-1",
            &AuthenticationProfileUpdateModel::builder()
                .id("ap-1".into())
                .name("auth-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .kerberos_server_profiles()
        .create(
            &KerberosServerProfileCreateModel::builder()
                .name("krb-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .kerberos_server_profiles()
        .update(
            "kb-1",
            &KerberosServerProfileUpdateModel::builder()
                .id("kb-1".into())
                .name("krb-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .ldap_server_profiles()
        .create(
            &LdapServerProfileCreateModel::builder()
                .name("ldap-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .ldap_server_profiles()
        .update(
            "ld-1",
            &LdapServerProfileUpdateModel::builder()
                .id("ld-1".into())
                .name("ldap-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .radius_server_profiles()
        .create(
            &RadiusServerProfileCreateModel::builder()
                .name("rad-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .radius_server_profiles()
        .update(
            "rd-1",
            &RadiusServerProfileUpdateModel::builder()
                .id("rd-1".into())
                .name("rad-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .saml_server_profiles()
        .create(
            &SamlServerProfileCreateModel::builder()
                .name("saml-prof".into())
                .entity_id("https://idp.example".into())
                .certificate("idp-cert".into())
                .sso_url("https://idp.example/sso".into())
                .sso_bindings(SamlSsoBindings::Post)
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .saml_server_profiles()
        .update(
            "sm-1",
            &SamlServerProfileUpdateModel::builder()
                .id("sm-1".into())
                .name("saml-prof".into())
                .entity_id("https://idp.example".into())
                .certificate("idp-cert".into())
                .sso_url("https://idp.example/sso".into())
                .sso_bindings(SamlSsoBindings::Post)
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let _ = strata
        .tacacs_server_profiles()
        .create(
            &TacacsServerProfileCreateModel::builder()
                .name("tac-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();
    let _ = strata
        .tacacs_server_profiles()
        .update(
            "tc-1",
            &TacacsServerProfileUpdateModel::builder()
                .id("tc-1".into())
                .name("tac-prof".into())
                .build()
                .unwrap(),
            None,
        )
        .await
        .unwrap();

    let reqs = transport.requests.lock().unwrap();
    assert_eq!(reqs.len(), 28);
    let paths: Vec<&str> = reqs.iter().map(|r| r.url().path()).collect();
    for expected in [
        "/config/security/v1/anti-spyware-profiles",
        "/config/security/v1/decryption-profiles",
        "/config/security/v1/dns-security-profiles",
        "/config/security/v1/file-blocking-profiles",
        "/config/security/v1/url-access-profiles",
        "/config/security/v1/url-categories",
        "/config/security/v1/vulnerability-protection-profiles",
        "/config/security/v1/wildfire-anti-virus-profiles",
        "/config/identity/v1/authentication-profiles",
        "/config/identity/v1/kerberos-server-profiles",
        "/config/identity/v1/ldap-server-profiles",
        "/config/identity/v1/radius-server-profiles",
        "/config/identity/v1/saml-server-profiles",
        "/config/identity/v1/tacacs-server-profiles",
    ] {
        assert!(
            paths.contains(&expected),
            "missing expected route {expected}"
        );
    }
}
