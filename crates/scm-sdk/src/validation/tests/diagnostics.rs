use crate::error::{DiagnosticPathSegment as Segment, DiagnosticReason, DiagnosticStage, JsonKind};
use crate::validation::{Mode, ValidationLimits, parse, parse_with_limits};
use crate::{ErrorKind, RemoteOutcome};
use serde_json::json;

const DEPLOYMENT: &str = "GatewayDeploymentUpdateRequestSchema";

#[test]
fn wrong_boolean_reports_the_schema_path_and_kinds_without_values() {
    let error = parse(
        DEPLOYMENT,
        json!({"auth_settings": {"allow_all_workspaces": 1}}),
        Mode::Request,
    )
    .unwrap_err();
    let diagnostic = error.diagnostic().unwrap();
    assert_eq!(error.kind(), ErrorKind::Validation);
    assert_eq!(error.remote_outcome(), RemoteOutcome::NotSent);
    assert_eq!(diagnostic.stage(), DiagnosticStage::RequestValidation);
    assert_eq!(diagnostic.reason(), Some(DiagnosticReason::WrongType));
    assert_eq!(diagnostic.expected(), Some(JsonKind::Boolean));
    assert_eq!(diagnostic.received(), Some(JsonKind::Number));
    assert_eq!(
        diagnostic.path(),
        [
            Segment::Field("auth_settings".into()),
            Segment::Field("allow_all_workspaces".into())
        ]
    );
    assert!(diagnostic.schema().is_some());
    assert!(!diagnostic.truncated());
}

#[test]
fn missing_type_is_distinct_from_null_and_a_wrong_type() {
    let body = json!({
        "name": "synthetic-key", "scopes": ["completions.write"],
        "organisation_id": "100", "workspace_id": "11111111-1111-4111-8111-000000000001"
    });
    for (value, reason, received) in [
        (None, DiagnosticReason::Required, JsonKind::Missing),
        (
            Some(json!(null)),
            DiagnosticReason::WrongType,
            JsonKind::Null,
        ),
        (
            Some(json!(false)),
            DiagnosticReason::WrongType,
            JsonKind::Boolean,
        ),
    ] {
        let mut body = body.clone();
        if let Some(value) = value {
            body["type"] = value;
        }
        let error = parse(
            "GatewayServiceApiKeyCreateRequestSchema",
            body,
            Mode::Request,
        )
        .unwrap_err();
        let diagnostic = error.diagnostic().unwrap();
        assert_eq!(diagnostic.path(), [Segment::Field("type".into())]);
        assert_eq!(diagnostic.reason(), Some(reason));
        assert_eq!(diagnostic.received(), Some(received));
        assert_eq!(diagnostic.expected(), Some(JsonKind::String));
    }
}

#[test]
fn unknown_field_names_and_values_are_never_retained() {
    let needle = "SYNTHETIC-PRIVATE-KEY-NAME";
    let error = parse(
        DEPLOYMENT,
        json!({"auth_settings": {(needle): "SYNTHETIC-PRIVATE-VALUE"}}),
        Mode::Request,
    )
    .unwrap_err();
    let diagnostic = error.diagnostic().unwrap();
    assert_eq!(diagnostic.path(), [Segment::Field("auth_settings".into())]);
    assert_eq!(diagnostic.reason(), Some(DiagnosticReason::UnexpectedField));
    assert!(diagnostic.schema().is_some());
    for text in [
        format!("{error:?}"),
        error.to_string(),
        format!("{diagnostic:?}"),
        format!("{:?}", diagnostic.path()),
    ] {
        assert!(!text.contains(needle));
        assert!(!text.contains("SYNTHETIC-PRIVATE-VALUE"));
    }
}

#[test]
fn arrays_retain_indices_and_records_hide_dynamic_keys() {
    let error = parse(
        DEPLOYMENT,
        json!({"auth_settings": {"workspaces_allowed": ["one", false]}}),
        Mode::Request,
    )
    .unwrap_err();
    assert_eq!(
        error.diagnostic().unwrap().path(),
        [
            Segment::Field("auth_settings".into()),
            Segment::Field("workspaces_allowed".into()),
            Segment::Index(1)
        ]
    );
    let error = parse(
        DEPLOYMENT,
        json!({"auth_settings": {"jwt_sub_workspace_mapping": {"SYNTHETIC-PRIVATE-KEY": false}}}),
        Mode::Request,
    )
    .unwrap_err();
    let diagnostic = error.diagnostic().unwrap();
    assert_eq!(
        diagnostic.path(),
        [
            Segment::Field("auth_settings".into()),
            Segment::Field("jwt_sub_workspace_mapping".into()),
            Segment::MapMember
        ]
    );
    assert!(!format!("{:?}", diagnostic.path()).contains("SYNTHETIC-PRIVATE-KEY"));
}

#[test]
fn response_validation_retains_its_stage_and_successes_are_unchanged() {
    let error = parse(
        "GatewayOrganisationInfoSchema",
        json!({}),
        Mode::ResponseWithoutDefaults,
    )
    .unwrap_err();
    assert_eq!(
        error.diagnostic().unwrap().stage(),
        DiagnosticStage::ResponseValidation
    );
    let body = json!({"auth_settings": {"allow_all_workspaces": true}});
    assert_eq!(
        parse(DEPLOYMENT, body.clone(), Mode::Request).unwrap(),
        body
    );
}

#[test]
fn diagnostic_collection_does_not_reclassify_work_limit_failures() {
    let limits = ValidationLimits {
        max_work: 1,
        ..Default::default()
    };
    let error = parse_with_limits(
        DEPLOYMENT,
        json!({"auth_settings": {"allow_all_workspaces": 1}}),
        Mode::Request,
        &limits,
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Limit);
    assert!(error.diagnostic().is_none());
}

#[test]
fn union_and_refinement_failures_do_not_report_discarded_branch_paths() {
    let error = parse(
        DEPLOYMENT,
        json!({"auth_settings": {"is_dataservice_hosted": "SYNTHETIC-PRIVATE"}}),
        Mode::Request,
    )
    .unwrap_err();
    let diagnostic = error.diagnostic().unwrap();
    assert_eq!(diagnostic.reason(), Some(DiagnosticReason::Constraint));
    assert_eq!(diagnostic.received(), Some(JsonKind::String));
    assert_eq!(
        diagnostic.path(),
        [
            Segment::Field("auth_settings".into()),
            Segment::Field("is_dataservice_hosted".into())
        ]
    );
    let error = parse(DEPLOYMENT, json!({}), Mode::Request).unwrap_err();
    assert_eq!(
        error.diagnostic().unwrap().reason(),
        Some(DiagnosticReason::Constraint)
    );
    assert!(error.diagnostic().unwrap().path().is_empty());
}

#[test]
fn the_public_typed_request_parser_retains_the_same_diagnostic() {
    let error = crate::airs::gateway::models::GatewayDeploymentUpdateRequest::parse(
        json!({"auth_settings": {"allow_all_workspaces": 1}}),
        Mode::Request,
    )
    .unwrap_err();
    let diagnostic = error.diagnostic().unwrap();
    assert_eq!(diagnostic.expected(), Some(JsonKind::Boolean));
    assert_eq!(
        diagnostic.path(),
        [
            Segment::Field("auth_settings".into()),
            Segment::Field("allow_all_workspaces".into())
        ]
    );
}

#[test]
fn speculative_alternatives_have_one_fixed_diagnostic_allowance() {
    use super::super::{Context, registry};
    let registry = registry().unwrap();
    let limits = ValidationLimits::default();
    let input = json!("SYNTHETIC-PRIVATE-\u{001b}\n");
    let mut context = Context::new(registry, &limits, Mode::Request);
    // Bind frozen IDs to their intended shapes, so regeneration cannot silently
    // turn this test into a probe of unrelated schemas.
    let union = &registry.graph.nodes["s006477"];
    assert_eq!(union["kind"], json!("ZodUnion"));
    let variants: Vec<_> = union["variants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|variant| {
            let node = &registry.graph.nodes[variant["$ref"].as_str().unwrap()];
            assert_eq!(node["kind"], json!("ZodLiteral"));
            node["value"].clone()
        })
        .collect();
    assert_eq!(variants, [json!(0), json!(1)]);
    assert_eq!(registry.graph.nodes["s000010"]["kind"], json!("ZodAny"));
    // The deployment hosted flag is a union of the numeric literals 0 and 1.
    for _ in 0..64 {
        let error = context.probe("s006477", Some(&input), 0).unwrap_err();
        assert!(error.diagnostic().is_none());
        assert_eq!(context.diagnostics_left, 1);
        assert!(context.diagnostics_enabled);
    }
    assert_eq!(
        context.probe("s000010", Some(&json!(true)), 0).unwrap(),
        Some(json!(true))
    );
    assert_eq!(context.diagnostics_left, 1);
    let error = context.walk("s006477", Some(&input), 0).unwrap_err();
    assert_eq!(context.diagnostics_left, 0);
    assert_eq!(
        error.diagnostic().unwrap().reason(),
        Some(DiagnosticReason::Constraint)
    );
    assert!(!format!("{error:?} {:?}", error.diagnostic()).contains("SYNTHETIC-PRIVATE"));
    let error = super::super::parse_one_of_with_limits(
        &[DEPLOYMENT, "GatewayServiceApiKeyCreateRequestSchema"],
        input,
        Mode::Request,
        &limits,
    )
    .unwrap_err();
    let diagnostic = error.diagnostic().unwrap();
    assert!(diagnostic.path().is_empty());
    assert!(diagnostic.schema().is_none());
    assert_eq!(diagnostic.reason(), Some(DiagnosticReason::Constraint));
}

#[test]
fn anonymous_arrays_report_the_element_and_response_unknown_fields_still_pass() {
    let error = super::super::parse_array_with_limits(
        DEPLOYMENT,
        json!([{"auth_settings": {"allow_all_workspaces": true}},
            {"auth_settings": {"allow_all_workspaces": 1}}]),
        Mode::Request,
        &ValidationLimits::default(),
    )
    .unwrap_err();
    assert_eq!(
        error.diagnostic().unwrap().path(),
        [
            Segment::Index(1),
            Segment::Field("auth_settings".into()),
            Segment::Field("allow_all_workspaces".into())
        ]
    );
    let body = json!({"auth_settings": {"SYNTHETIC-PRIVATE-\u{001b}": "SYNTHETIC-PRIVATE-VALUE"}});
    assert_eq!(
        parse(DEPLOYMENT, body.clone(), Mode::ResponseWithoutDefaults).unwrap(),
        body
    );
}

#[test]
fn real_nested_walk_keeps_the_root_prefix_when_the_path_is_truncated() {
    // This artificial trusted-schema chain exceeds the default JSON depth.
    // Give this fixture an explicit stack so the metadata-bound assertion does
    // not depend on the platform's small default test-thread stack.
    std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(check_deep_path_truncation)
        .unwrap()
        .join()
        .unwrap();
}

fn check_deep_path_truncation() {
    use super::super::{Context, Graph, Registry};
    use std::collections::BTreeMap;
    // A synthetic trusted graph exercises actual interpreter unwinding rather
    // than only the diagnostic container. No frozen graph bytes are changed.
    let mut nodes = BTreeMap::new();
    nodes.insert("leaf".into(), json!({"kind": "ZodBoolean"}));
    nodes.insert("never".into(), json!({"kind": "ZodNever"}));
    let mut input = json!(1);
    let mut child = "leaf".to_owned();
    for index in (0..70).rev() {
        let key = format!("field{index}");
        let id = format!("node{index}");
        nodes.insert(id.clone(), json!({"kind": "ZodObject", "unknownFields": "strict",
            "catchall": {"$ref": "never"}, "properties": {(key.clone()): {"schema": {"$ref": child}}}}));
        input = json!({(key): input});
        child = id;
    }
    let registry = Box::leak(Box::new(Registry {
        graph: Graph {
            roots: BTreeMap::new(),
            nodes,
        },
        semantics: BTreeMap::new(),
    }));
    let limits = ValidationLimits {
        max_depth: 128,
        ..Default::default()
    };
    let error = Context::new(registry, &limits, Mode::Request)
        .walk("node0", Some(&input), 0)
        .unwrap_err();
    let diagnostic = error.diagnostic().unwrap();
    assert!(diagnostic.truncated());
    assert_eq!(diagnostic.path().len(), 64);
    assert_eq!(diagnostic.path()[0], Segment::Field("field0".into()));
    assert_eq!(diagnostic.path()[63], Segment::Field("field63".into()));
}

#[test]
fn depth_and_size_limits_remain_limits_without_field_metadata() {
    for limits in [
        ValidationLimits {
            max_depth: 1,
            ..Default::default()
        },
        ValidationLimits {
            max_input_bytes: 1,
            ..Default::default()
        },
    ] {
        let error = parse_with_limits(
            DEPLOYMENT,
            json!({"auth_settings": {"workspaces_allowed": ["ws-one"]}}),
            Mode::Request,
            &limits,
        )
        .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Limit);
        assert!(error.diagnostic().is_none());
    }
}

#[test]
fn multipart_metadata_failures_name_only_the_trusted_schema_field() {
    let file =
        super::super::BinaryPart::new(bytes::Bytes::from_static(b"synthetic-audio")).unwrap();
    let error = super::super::parse_multipart_with_limits(
        "GatewayInferenceInputCreateTranscriptionRequestSchema",
        json!({"model": false}),
        &[("file", &file)],
        &ValidationLimits::default(),
        4096,
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Validation);
    assert_eq!(error.remote_outcome(), RemoteOutcome::NotSent);
    let diagnostic = error.diagnostic().unwrap();
    assert_eq!(diagnostic.stage(), DiagnosticStage::RequestValidation);
    assert_eq!(diagnostic.path(), [Segment::Field("model".into())]);
}

#[test]
fn multipart_unknown_metadata_identifies_the_container_without_retaining_keys() {
    let file =
        super::super::BinaryPart::new(bytes::Bytes::from_static(b"synthetic-audio")).unwrap();
    let needle = "SYNTHETIC-PRIVATE-\u{001b}";
    let error = super::super::parse_multipart_with_limits(
        "GatewayInferenceInputCreateTranscriptionRequestSchema",
        json!({"model": "whisper-1", (needle): "SYNTHETIC-PRIVATE-VALUE"}),
        &[("file", &file)],
        &ValidationLimits::default(),
        4096,
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Validation);
    assert_eq!(error.remote_outcome(), RemoteOutcome::NotSent);
    let diagnostic = error.diagnostic().unwrap();
    assert_eq!(diagnostic.stage(), DiagnosticStage::RequestValidation);
    assert_eq!(diagnostic.reason(), Some(DiagnosticReason::UnexpectedField));
    let registry = super::super::registry().unwrap();
    let root = super::super::sid(
        registry,
        "GatewayInferenceInputCreateTranscriptionRequestSchema",
    )
    .unwrap();
    let root_node = &registry.graph.nodes[root];
    assert_eq!(root_node["kind"], json!("ZodLazy"));
    let target = root_node["target"]["$ref"].as_str().unwrap();
    assert_eq!(registry.graph.nodes[target]["kind"], json!("ZodObject"));
    assert_eq!(diagnostic.schema(), Some(target));
    assert!(diagnostic.path().is_empty());
    assert_eq!(diagnostic.received(), Some(JsonKind::String));
    assert!(
        !format!("{error:?} {error} {diagnostic:?} {:?}", diagnostic.path())
            .contains("SYNTHETIC-PRIVATE")
    );
}

#[test]
fn overlong_trusted_fields_become_map_members_during_an_actual_walk() {
    use super::super::{Context, Graph, Registry};
    use std::collections::BTreeMap;
    let field = "x".repeat(129);
    let nodes = BTreeMap::from([
        (
            "root".into(),
            json!({"kind": "ZodObject", "unknownFields": "strict",
            "catchall": {"$ref": "never"}, "properties": {(field.clone()): {"schema": {"$ref": "boolean"}}}}),
        ),
        ("never".into(), json!({"kind": "ZodNever"})),
        ("boolean".into(), json!({"kind": "ZodBoolean"})),
    ]);
    let registry = Box::leak(Box::new(Registry {
        graph: Graph {
            roots: BTreeMap::new(),
            nodes,
        },
        semantics: BTreeMap::new(),
    }));
    let limits = ValidationLimits::default();
    let input = json!({(field.clone()): 1});
    let error = Context::new(registry, &limits, Mode::Request)
        .walk("root", Some(&input), 0)
        .unwrap_err();
    let diagnostic = error.diagnostic().unwrap();
    assert_eq!(diagnostic.path(), [Segment::MapMember]);
    assert!(diagnostic.truncated());
    assert_eq!(diagnostic.expected(), Some(JsonKind::Boolean));
    assert_eq!(diagnostic.received(), Some(JsonKind::Number));
    assert!(!format!("{:?}", diagnostic.path()).contains(&field));
}

#[test]
fn a_real_deployment_contract_reaches_the_default_depth_on_a_default_stack() {
    let mut nested = json!(true);
    for _ in 0..62 {
        nested = json!([nested]);
    }
    // Root -> deployment_config -> nested, then 62 arrays: the scalar is at
    // the default limit of 64. No worker-stack override is used here.
    let input = json!({"deployment_config": {"nested": nested}});
    assert_eq!(
        parse(DEPLOYMENT, input.clone(), Mode::Request).unwrap(),
        input
    );
}

#[test]
fn uncommon_committing_boundaries_preserve_the_first_issue_and_one_allowance() {
    use super::super::{Context, Graph, Registry, Semantic};
    use std::collections::BTreeMap;
    let nodes = BTreeMap::from([
        ("any".into(), json!({"kind":"ZodAny"})),
        ("boolean".into(), json!({"kind":"ZodBoolean"})),
        ("never".into(), json!({"kind":"ZodNever"})),
        ("string".into(), json!({"kind":"ZodString","checks":[]})),
        (
            "key".into(),
            json!({"kind":"ZodString","checks":[{"kind":"regex","regex":{"$regexp":"^[a-z]+$","flags":""}}]}),
        ),
        ("tag".into(), json!({"kind":"ZodLiteral","value":"known"})),
        (
            "object".into(),
            json!({"kind":"ZodObject","unknownFields":"strict","catchall":{"$ref":"never"},
            "properties":{"flag":{"schema":{"$ref":"boolean"}},"tag":{"schema":{"$ref":"tag"}}}}),
        ),
        (
            "record".into(),
            json!({"kind":"ZodRecord","key":{"$ref":"key"},"value":{"$ref":"boolean"}}),
        ),
        (
            "pipeline".into(),
            json!({"kind":"ZodPipeline","input":{"$ref":"string"},"output":{"$ref":"boolean"}}),
        ),
        (
            "intersection".into(),
            json!({"kind":"ZodIntersection","left":{"$ref":"any"},"right":{"$ref":"object"}}),
        ),
        (
            "discriminated".into(),
            json!({"kind":"ZodDiscriminatedUnion","discriminator":"tag",
            "discriminatorMapping":[{"value":"known","schema":{"$ref":"object"}}]}),
        ),
        (
            "finite".into(),
            json!({"kind":"ZodEffects","inner":{"$ref":"any"}}),
        ),
        (
            "nonblank".into(),
            json!({"kind":"ZodEffects","inner":{"$ref":"any"}}),
        ),
    ]);
    let semantics = BTreeMap::from([
        (
            "finite".into(),
            Semantic {
                binding: "finite_json_object".into(),
                default: json!(null),
            },
        ),
        (
            "nonblank".into(),
            Semantic {
                binding: "nonblank".into(),
                default: json!(null),
            },
        ),
    ]);
    let registry = Box::leak(Box::new(Registry {
        graph: Graph {
            roots: BTreeMap::new(),
            nodes,
        },
        semantics,
    }));
    let limits = ValidationLimits::default();
    for (schema, input, mode, path) in [
        (
            "record",
            json!({"SYNTHETIC-PRIVATE-42": true}),
            Mode::Request,
            vec![Segment::MapMember],
        ),
        (
            "record",
            json!({"safe": 1}),
            Mode::Request,
            vec![Segment::MapMember],
        ),
        (
            "pipeline",
            json!("SYNTHETIC-PRIVATE"),
            Mode::Request,
            vec![],
        ),
        (
            "intersection",
            json!({"flag": 1,"tag":"known"}),
            Mode::Request,
            vec![Segment::Field("flag".into())],
        ),
        (
            "discriminated",
            json!({"flag": 1,"tag":"known"}),
            Mode::Request,
            vec![Segment::Field("flag".into())],
        ),
        ("finite", json!(1), Mode::ResponseWithoutDefaults, vec![]),
        ("nonblank", json!("  "), Mode::Request, vec![]),
    ] {
        let mut context = Context::new(registry, &limits, mode);
        let error = context.walk(schema, Some(&input), 0).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Validation, "{schema}");
        assert_eq!(error.remote_outcome(), RemoteOutcome::NotSent);
        let diagnostic = error.diagnostic().unwrap();
        assert_eq!(diagnostic.stage(), mode.diagnostic_stage(), "{schema}");
        assert_eq!(diagnostic.path(), path, "{schema}");
        assert_eq!(
            context.diagnostics_left, 0,
            "exactly one final issue for {schema}"
        );
        assert!(
            !format!("{error:?} {diagnostic:?} {:?}", diagnostic.path())
                .contains("SYNTHETIC-PRIVATE")
        );
    }
}
