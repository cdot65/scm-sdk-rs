//! Offline TDD contract tests for `shared::tenancy` and `shared::subscription` (Issue #51).
#![cfg(all(feature = "tenancy", feature = "subscription"))]

use bytes::Bytes;
use futures_util::{future::BoxFuture, stream};
use http::{HeaderMap, HeaderValue, Method, StatusCode};
use scm_sdk::{
    Client, Endpoint, Error, ErrorKind, Limits, OriginPolicy, RemoteOutcome, RequestOptions,
    Result, Secret,
    auth::{AuthContext, Authentication, TokenLease, TokenProvider},
    data::{Optional, Patch},
    shared::{
        subscription::{
            AllocationType, CreateFreeInstanceRequest, DEFAULT_SUBSCRIPTION_ENDPOINT,
            InstancesClient, LicenseAllocationItem, LicensesClient, OnboardInstanceItem,
            models as sub_models,
        },
        tenancy::{
            DEFAULT_TENANCY_ENDPOINT, TenantServiceGroupCreateRequest,
            TenantServiceGroupUpdateRequest, TenantServiceGroupsClient, TsgAncestorsOptions,
            TsgChildrenOptions, TsgSortOrder, models as tenancy_models,
        },
    },
    transport::{Transport, TransportRequest, TransportResponse},
};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

const BASE_ENDPOINT: &str = "https://sase.example";

enum Reply {
    Json(Value),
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
            "unconsumed synthetic tenancy/subscription reply"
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
            let body = match reply {
                Reply::Json(v) => Bytes::from(serde_json::to_vec(&v).unwrap()),
                Reply::Failure => return Err(Error::new(ErrorKind::Transport)),
            };
            let mut headers = HeaderMap::new();
            headers.insert("content-type", HeaderValue::from_static("application/json"));
            Ok(TransportResponse::new(
                StatusCode::OK,
                headers,
                Box::pin(stream::iter([Ok(body)])),
            ))
        })
    }
}

struct Provider {
    context: AuthContext,
    calls: AtomicUsize,
}

impl Provider {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            context: AuthContext::new(
                Endpoint::parse("https://issuer.example/token").unwrap(),
                "fixture-client",
                1,
                "1234567890",
            )
            .unwrap(),
            calls: AtomicUsize::new(0),
        })
    }
}

impl TokenProvider for Provider {
    fn token<'a>(&'a self, _: &'a RequestOptions) -> BoxFuture<'a, Result<TokenLease>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            TokenLease::new(
                Secret::new("synthetic-tenancy-token").unwrap(),
                1,
                Duration::from_secs(3600),
            )
        })
    }

    fn context(&self) -> &AuthContext {
        &self.context
    }

    fn invalidate(&self, _: u64) -> bool {
        false
    }
}

fn oauth_client(wire: Arc<Wire>, provider: Arc<Provider>) -> Client {
    let ep = Endpoint::parse(BASE_ENDPOINT).unwrap();
    let mut limits = Limits::default();
    limits.max_retries = 2;
    limits.retry_base_delay = Duration::from_millis(1);
    Client::builder(ep.clone())
        .transport(wire)
        .authentication(Authentication::oauth(provider, true))
        .destination_policy(Arc::new(OriginPolicy::new(vec![ep])))
        .limits(limits)
        .build()
        .unwrap()
}

fn bearer_client(wire: Arc<Wire>) -> Client {
    let ep = Endpoint::parse(BASE_ENDPOINT).unwrap();
    let mut limits = Limits::default();
    limits.max_retries = 2;
    limits.retry_base_delay = Duration::from_millis(1);
    Client::builder(ep.clone())
        .transport(wire)
        .bearer_token(Secret::new("synthetic-bearer-token").unwrap())
        .destination_policy(Arc::new(OriginPolicy::new(vec![ep])))
        .limits(limits)
        .build()
        .unwrap()
}

#[tokio::test]
async fn tenancy_crud_hierarchy_ancestors_and_children_contracts() {
    assert_eq!(
        DEFAULT_TENANCY_ENDPOINT,
        "https://api.sase.paloaltonetworks.com"
    );

    let wire = Wire::new(vec![
        // GET /tenancy/v1/tenant_service_groups?hierarchy=true (string count + recursive children + live fields)
        Reply::Json(json!({
            "count": "2",
            "items": [{
                "id": "1374575467",
                "display_name": "Parent TSG",
                "vertical": "High Tech",
                "idp_enabled": "false",
                "inactivity_timeout": 15,
                "local_enabled": "true",
                "role_optimized_nav_experience": true,
                "scim_enabled": "false",
                "children": [{
                    "id": "1957242655",
                    "name": "Child1",
                    "parent_id": "1374575467",
                    "support_contact": "ops@example.test"
                }]
            }]
        })),
        // GET /tenancy/v1/tenant_service_groups/{tsg_id}
        Reply::Json(json!({
            "id": "1374575467",
            "display_name": "Parent TSG",
            "support_contact": "ops@example.test"
        })),
        // POST /tenancy/v1/tenant_service_groups
        Reply::Json(json!({
            "id": "1995877003",
            "display_name": "Child TSG",
            "parent_id": "1374575467",
            "vertical": "High Tech"
        })),
        // PUT /tenancy/v1/tenant_service_groups/{tsg_id}
        Reply::Json(json!({
            "id": "1995877003",
            "display_name": "Child TSG Updated",
            "support_contact": "secops@example.test"
        })),
        // POST /tenancy/v1/tenant_service_groups/{tsg_id}/operations/list_ancestors
        Reply::Json(json!({
            "count": 2,
            "items": [
                {"id": "1374575467", "display_name": "Parent TSG"},
                {"id": "1995877003", "display_name": "Child TSG Updated", "parent_id": "1374575467"}
            ]
        })),
        // POST /tenancy/v1/tenant_service_groups/{tsg_id}/operations/list_children
        Reply::Json(json!({
            "count": 1,
            "items": [
                {"id": "1995877003", "display_name": "Child TSG Updated", "parent_id": "1374575467"}
            ]
        })),
        // DELETE /tenancy/v1/tenant_service_groups/{tsg_id}
        Reply::Json(json!({
            "id": "1995877003",
            "display_name": "Child TSG Updated"
        })),
    ]);

    let provider = Provider::new();
    let tsg = TenantServiceGroupsClient::new(oauth_client(wire.clone(), provider)).unwrap();

    let listed = tsg.list(Some(true), None).await.unwrap();
    assert_eq!(listed.count, Patch::Value(2));
    assert_eq!(listed.items().len(), 1);
    let root = &listed.items()[0];
    assert_eq!(root.inactivity_timeout, Patch::Value(15));
    assert_eq!(root.role_optimized_nav_experience, Patch::Value(true));
    let children = match &root.children {
        Patch::Value(c) => c,
        _ => panic!("expected nested children"),
    };
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].name, Patch::Value("Child1".to_owned()));

    let fetched = tsg.get("1374575467", None).await.unwrap();
    assert_eq!(fetched.id, Optional::Value("1374575467".to_owned()));

    let create_req = TenantServiceGroupCreateRequest::new("Child TSG")
        .with_parent_id("1374575467")
        .with_vertical("High Tech");
    let created = tsg.create(&create_req, None).await.unwrap();
    assert_eq!(created.id, Optional::Value("1995877003".to_owned()));

    let update_req = TenantServiceGroupUpdateRequest::new()
        .with_display_name("Child TSG Updated")
        .with_support_contact("secops@example.test");
    let updated = tsg.update("1995877003", &update_req, None).await.unwrap();
    assert_eq!(
        updated.display_name,
        Patch::Value("Child TSG Updated".to_owned())
    );

    let anc_opts = TsgAncestorsOptions::new()
        .with_sort(TsgSortOrder::Asc)
        .with_include_self(true)
        .with_fields("id,display_name");
    let ancestors = tsg
        .list_ancestors("1995877003", &anc_opts, None)
        .await
        .unwrap();
    assert_eq!(ancestors.items().len(), 2);

    let child_opts = TsgChildrenOptions::new()
        .with_hierarchy(true)
        .with_include_self(false);
    let kids = tsg
        .list_children("1374575467", &child_opts, None)
        .await
        .unwrap();
    assert_eq!(kids.items().len(), 1);

    let deleted = tsg.delete("1995877003", None).await.unwrap();
    assert_eq!(deleted.id, Optional::Value("1995877003".to_owned()));

    // Redaction check.
    let dbg = format!("{listed:?} {create_req:?} {update_req:?} {tsg:?}");
    for needle in [
        "Parent TSG",
        "ops@example.test",
        "secops@example.test",
        "1374575467",
    ] {
        assert!(!dbg.contains(needle), "debug leaked {needle}: {dbg}");
    }

    let reqs = wire.requests();
    assert_eq!(reqs.len(), 7);
    assert!(reqs[0].headers.get("x-tsg-id").is_none());
    assert_eq!(reqs[0].url.path(), "/tenancy/v1/tenant_service_groups");
    assert_eq!(reqs[0].url.query(), Some("hierarchy=true"));
    assert_eq!(
        reqs[4].url.path(),
        "/tenancy/v1/tenant_service_groups/1995877003/operations/list_ancestors"
    );
    assert_eq!(
        reqs[4].url.query(),
        Some("sort=asc&include_self=true&fields=id%2Cdisplay_name")
    );
    assert_eq!(
        reqs[5].url.path(),
        "/tenancy/v1/tenant_service_groups/1374575467/operations/list_children"
    );
    assert_eq!(
        reqs[5].url.query(),
        Some("hierarchy=true&include_self=false")
    );
    wire.done();
}

#[tokio::test]
async fn subscription_instances_and_licenses_contracts_handle_live_and_spec_drifts() {
    assert_eq!(
        DEFAULT_SUBSCRIPTION_ENDPOINT,
        "https://api.sase.paloaltonetworks.com"
    );

    let wire = Wire::new(vec![
        // GET /subscription/v1/instances?with_children=true
        Reply::Json(json!([{
            "app_id": "prisma_access",
            "tenant_id": "1122334455",
            "tsg_id": "1234567890",
            "tenant_instance_name": "My Prisma Access",
            "status": "running",
            "provisioning_status": "complete",
            "region": "americas",
            "platform_region": "americas",
            "iam_controlled": true,
            "associations": [{
                "app_id": "logging_service",
                "tenant_id": "9988776655",
                "region": "americas"
            }],
            "extra": {
                "wildfire_api_key": "secret-wildfire-key-99999"
            },
            "runtime_attributes": {
                "is_scm_base": true
            }
        }])),
        // POST /subscription/v1/instances (free instance)
        Reply::Json(json!({
            "app_id": "directory_sync",
            "job_id": "8dcad25f-3629-473b-9964-51bcbed53bb1",
            "status": "initializing",
            "tenant_id": "123456789",
            "tenant_instance_name": "Cloud Identity Engine"
        })),
        // POST /subscription/v1/instances (onboard batch array)
        Reply::Json(json!({
            "job_id": "9dcad25f-3629-473b-9964-51bcbed53bb2"
        })),
        // GET /subscription/v1/licenses?license_id=lic-1 (mixes license_expiration + license_expiry + string/int sizes!)
        Reply::Json(json!([{
            "app_id": "prisma_access",
            "claim_at": "2026-01-01 00:00:00+00:00",
            "claim_by": "admin@example.test",
            "license_id": "lic-1",
            "licenses": [
                {
                    "app_id": "prisma_access_edition",
                    "license_expiration": "2027-01-01 00:00:00",
                    "license_type": "GBL-SKU",
                    "purchased_size": 1000,
                    "remaining_size": "750"
                },
                {
                    "app_id": "logging_service",
                    "license_expiry": "2027-06-01 00:00:00",
                    "license_type": "LGS-SKU",
                    "purchased_size": "500",
                    "remaining_size": 500
                }
            ]
        }])),
    ]);

    let client = bearer_client(wire.clone());
    let instances = InstancesClient::new(client.clone()).unwrap();
    let licenses = LicensesClient::new(client).unwrap();

    let list = instances.list(Some(true), None).await.unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].app_id, Optional::Value("prisma_access".to_owned()));
    assert_eq!(list[0].iam_controlled, Patch::Value(true));
    // Redaction must never print wildfire_api_key!
    assert!(!format!("{list:?}").contains("secret-wildfire-key-99999"));

    let free_req =
        CreateFreeInstanceRequest::new("directory_sync", "123456", "Acme Inc", "americas", true);
    let free_resp = instances
        .create_free_instance(&free_req, None)
        .await
        .unwrap();
    assert_eq!(
        free_resp.job_id,
        Optional::Value("8dcad25f-3629-473b-9964-51bcbed53bb1".to_owned())
    );

    let onboard_item = OnboardInstanceItem::new("prisma_access")
        .with_allocation_type(AllocationType::Shared)
        .with_license_id("lic-1")
        .with_platform_region("americas")
        .with_eula_accepted(true)
        .with_tsg_name("child-tsg")
        .with_allocation(vec![LicenseAllocationItem::new(
            "prisma_access_edition",
            "GBL-SKU",
            "1000",
        )]);
    let onboard_resp = instances
        .onboard_instances(&[onboard_item], None)
        .await
        .unwrap();
    assert_eq!(
        onboard_resp.job_id,
        Optional::Value("9dcad25f-3629-473b-9964-51bcbed53bb2".to_owned())
    );

    let claimed = licenses.list(Some("lic-1"), None).await.unwrap();
    assert_eq!(claimed.len(), 1);
    assert_eq!(
        claimed[0].app_id,
        Optional::Value("prisma_access".to_owned())
    );
    let ents = match &claimed[0].licenses {
        Patch::Value(v) => v,
        _ => panic!("expected license entitlements"),
    };
    assert_eq!(ents.len(), 2);
    assert_eq!(
        ents[0].license_expiration,
        Patch::Value("2027-01-01 00:00:00".to_owned())
    );
    assert_eq!(ents[0].purchased_size, Patch::Value(1000));
    assert_eq!(ents[0].remaining_size, Patch::Value(750));
    assert_eq!(
        ents[1].license_expiration,
        Patch::Value("2027-06-01 00:00:00".to_owned())
    );
    assert_eq!(ents[1].purchased_size, Patch::Value(500));
    assert_eq!(ents[1].remaining_size, Patch::Value(500));
    assert!(!format!("{claimed:?}").contains("admin@example.test"));

    let reqs = wire.requests();
    assert_eq!(reqs.len(), 4);
    assert_eq!(reqs[0].url.path(), "/subscription/v1/instances");
    assert_eq!(reqs[0].url.query(), Some("with_children=true"));
    assert_eq!(reqs[1].method, Method::POST);
    assert_eq!(reqs[2].method, Method::POST);
    assert!(
        serde_json::from_slice::<Value>(&reqs[2].body)
            .unwrap()
            .is_array()
    );
    assert_eq!(reqs[3].url.path(), "/subscription/v1/licenses");
    assert_eq!(reqs[3].url.query(), Some("license_id=lic-1"));
    wire.done();
}

#[tokio::test]
async fn tenancy_and_subscription_validation_auth_and_non_replayable_writes() {
    let wire = Wire::new(vec![
        Reply::Failure,
        Reply::Failure,
        Reply::Failure,
        Reply::Failure,
        Reply::Failure,
    ]);
    let client = bearer_client(wire.clone());
    let tsg = TenantServiceGroupsClient::new(client.clone()).unwrap();
    let instances = InstancesClient::new(client.clone()).unwrap();
    let licenses = LicensesClient::new(client).unwrap();

    // Validation before dispatch.
    assert_eq!(
        tsg.get("not-a-tsg", None).await.unwrap_err().kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        tsg.create(&TenantServiceGroupCreateRequest::new("   "), None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        instances
            .onboard_instances(&[], None)
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Validation
    );
    assert_eq!(
        licenses.list(Some("  "), None).await.unwrap_err().kind(),
        ErrorKind::Validation
    );
    assert_eq!(wire.count(), 0);

    // Non-replayable writes retain RemoteOutcome::Unknown (max_retries=2 -> 1 attempt each).
    let errs = vec![
        tsg.create(&TenantServiceGroupCreateRequest::new("New TSG"), None)
            .await
            .unwrap_err(),
        tsg.update("1234567890", &TenantServiceGroupUpdateRequest::new(), None)
            .await
            .unwrap_err(),
        tsg.delete("1234567890", None).await.unwrap_err(),
        instances
            .create_free_instance(
                &CreateFreeInstanceRequest::new("directory_sync", "1", "A", "americas", true),
                None,
            )
            .await
            .unwrap_err(),
        instances
            .onboard_instances(&[OnboardInstanceItem::new("prisma_access")], None)
            .await
            .unwrap_err(),
    ];
    for err in errs {
        assert_eq!(err.kind(), ErrorKind::Transport);
        assert_eq!(err.remote_outcome(), RemoteOutcome::Unknown);
    }
    assert_eq!(wire.count(), 5);
    wire.done();

    // Model-only exports compile cleanly.
    let _: tenancy_models::TenantServiceGroup = Default::default();
    let _: sub_models::SubscriptionInstance = Default::default();
    let _: sub_models::ClaimedLicense = Default::default();
}
