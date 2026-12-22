use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use neuralcore::{
    HARD_MAX_MIGRATION_STEPS, HARD_MAX_PAYLOAD_BYTES, ModuleStateDescriptor,
    ModuleStateMigrationTarget, ModuleStatePackage, RuntimeStateMigrationDefinition,
    RuntimeStateMigrationError, RuntimeStateMigrationLimits, RuntimeStateMigrationRegistry,
};
use serde_json::Value;

const MODULE: &str = "org.neuralcore.test.counter";
const INSTANCE: &str = "counter-instance-0001";
const CONTRACT: &str = "org.neuralcore.test.counter.api";
const SCHEMA: &str = "org.neuralcore.test.counter.state";
const V1: &[u8] = br#"{"count":7,"label":"alpha"}"#;
const V2: &[u8] = br#"{"label":"alpha","total":7}"#;
const V3: &[u8] = br#"{"label":"alpha","total":7,"status":"ready"}"#;

fn descriptor(schema_version: u16) -> ModuleStateDescriptor {
    ModuleStateDescriptor::new(
        MODULE,
        INSTANCE,
        "1.0.0",
        CONTRACT,
        1,
        0,
        SCHEMA,
        schema_version,
        42,
        7,
    )
    .unwrap()
}

#[allow(clippy::too_many_arguments)]
fn target(
    module: &str,
    instance: &str,
    implementation: &str,
    contract: &str,
    major: u16,
    minor: u16,
    schema: &str,
    schema_version: u16,
) -> ModuleStateMigrationTarget {
    ModuleStateMigrationTarget::new(
        module,
        instance,
        implementation,
        contract,
        major,
        minor,
        schema,
        schema_version,
    )
    .unwrap()
}

fn exact_object(payload: &[u8], required: &[&str]) -> Result<Value, String> {
    let value: Value = serde_json::from_slice(payload).map_err(|_| "invalid JSON".to_owned())?;
    let object = value
        .as_object()
        .ok_or_else(|| "expected object".to_owned())?;
    if object.len() != required.len() || required.iter().any(|key| !object.contains_key(*key)) {
        return Err("unexpected or missing fields".to_owned());
    }
    Ok(value)
}

fn validate_v1(payload: &[u8]) -> Result<(), String> {
    let value = exact_object(payload, &["count", "label"])?;
    if !value["count"].as_u64().is_some() || !value["label"].is_string() {
        return Err("wrong v1 field type".to_owned());
    }
    Ok(())
}

fn validate_v2(payload: &[u8]) -> Result<(), String> {
    let value = exact_object(payload, &["label", "total"])?;
    if !value["total"].as_u64().is_some() || !value["label"].is_string() {
        return Err("wrong v2 field type".to_owned());
    }
    Ok(())
}

fn validate_v3(payload: &[u8]) -> Result<(), String> {
    let value = exact_object(payload, &["label", "total", "status"])?;
    if !value["total"].as_u64().is_some()
        || !value["label"].is_string()
        || value["status"] != "ready"
    {
        return Err("wrong v3 field type or status".to_owned());
    }
    Ok(())
}

fn registry() -> RuntimeStateMigrationRegistry {
    let mut registry = RuntimeStateMigrationRegistry::new();
    registry
        .register_validator(MODULE, SCHEMA, 1, validate_v1)
        .unwrap();
    registry
        .register_validator(MODULE, SCHEMA, 2, validate_v2)
        .unwrap();
    registry
        .register_validator(MODULE, SCHEMA, 3, validate_v3)
        .unwrap();
    registry
        .register_migration(
            RuntimeStateMigrationDefinition::new(
                "counter-state-v1-to-v2",
                MODULE,
                SCHEMA,
                1,
                2,
                |bytes| {
                    let value: Value =
                        serde_json::from_slice(bytes).map_err(|_| "bad v1".to_owned())?;
                    let count = value["count"]
                        .as_u64()
                        .ok_or_else(|| "count missing".to_owned())?;
                    let label = value["label"]
                        .as_str()
                        .ok_or_else(|| "label missing".to_owned())?;
                    Ok(format!(r#"{{"label":"{label}","total":{count}}}"#).into_bytes())
                },
            )
            .unwrap(),
        )
        .unwrap();
    registry
        .register_migration(
            RuntimeStateMigrationDefinition::new(
                "counter-state-v2-to-v3",
                MODULE,
                SCHEMA,
                2,
                3,
                |bytes| {
                    let value: Value =
                        serde_json::from_slice(bytes).map_err(|_| "bad v2".to_owned())?;
                    let total = value["total"]
                        .as_u64()
                        .ok_or_else(|| "total missing".to_owned())?;
                    let label = value["label"]
                        .as_str()
                        .ok_or_else(|| "label missing".to_owned())?;
                    Ok(
                        format!(r#"{{"label":"{label}","total":{total},"status":"ready"}}"#)
                            .into_bytes(),
                    )
                },
            )
            .unwrap(),
        )
        .unwrap();
    registry
}

fn source(schema_version: u16, payload: &[u8]) -> ModuleStatePackage {
    ModuleStatePackage::new(descriptor(schema_version), payload.to_vec()).unwrap()
}

fn target_v(version: u16) -> ModuleStateMigrationTarget {
    target(MODULE, INSTANCE, "2.0.0", CONTRACT, 1, 0, SCHEMA, version)
}

fn run(source: &ModuleStatePackage, target_version: u16) -> neuralcore::MigratedModuleState {
    registry()
        .migrate(
            source,
            &target_v(target_version),
            RuntimeStateMigrationLimits::default(),
        )
        .unwrap()
}

#[test]
fn runtime_state_migration_same_schema_is_validated_byte_preserving_noop() {
    let input = source(1, V1);
    let output = run(&input, 1);
    assert_eq!(output.payload(), V1);
    assert_eq!(output.report().migration_ids, Vec::<String>::new());
    assert_eq!(output.report().source_sha256, *input.payload_sha256());
    assert_eq!(output.report().input_bytes, output.report().output_bytes);
    assert_eq!(output.descriptor().state_revision(), 42);
}

#[test]
fn runtime_state_migration_one_step_matches_frozen_golden() {
    let output = run(&source(1, V1), 2);
    assert_eq!(output.payload(), V2);
    assert_eq!(
        output.report().migration_ids,
        vec!["counter-state-v1-to-v2".to_owned()]
    );
    assert_eq!(
        output.report().output_sha256,
        hex_digest("96d42d1f97edaa1ac32edbe29ff059138367f4c4145f2fe58f1e74c7fb25c408")
    );
}

#[test]
fn runtime_state_migration_multistep_uses_ordered_validated_path() {
    let output = run(&source(1, V1), 3);
    assert_eq!(output.payload(), V3);
    assert_eq!(
        output.report().migration_ids,
        vec![
            "counter-state-v1-to-v2".to_owned(),
            "counter-state-v2-to-v3".to_owned()
        ]
    );
    assert_eq!(
        output.report().output_sha256,
        hex_digest("659a53bd4b2e55c4b6a54ce57707be722cd3a088fb88bdfa4266c4e70494c33d")
    );
}

#[test]
fn runtime_state_migration_is_deterministic_across_repeated_runs() {
    let input = source(1, V1);
    let first = run(&input, 3);
    for _ in 0..100 {
        let next = run(&input, 3);
        assert_eq!(next, first);
    }
}

#[test]
fn runtime_state_migration_rejects_module_identity_mismatches() {
    let input = source(1, V1);
    let wrong_module = target(
        "org.neuralcore.other",
        INSTANCE,
        "2.0.0",
        CONTRACT,
        1,
        0,
        SCHEMA,
        2,
    );
    assert!(matches!(
        registry().migrate(&input, &wrong_module, Default::default()),
        Err(RuntimeStateMigrationError::IdentityMismatch("module_id"))
    ));
    let wrong_instance = target(
        MODULE,
        "counter-instance-0002",
        "2.0.0",
        CONTRACT,
        1,
        0,
        SCHEMA,
        2,
    );
    assert!(matches!(
        registry().migrate(&input, &wrong_instance, Default::default()),
        Err(RuntimeStateMigrationError::IdentityMismatch(
            "module_instance_id"
        ))
    ));
}

#[test]
fn runtime_state_migration_rejects_contract_identity_and_version_mismatches() {
    let input = source(1, V1);
    let wrong_id = target(
        MODULE,
        INSTANCE,
        "2.0.0",
        "org.neuralcore.other.api",
        1,
        0,
        SCHEMA,
        2,
    );
    assert!(matches!(
        registry().migrate(&input, &wrong_id, Default::default()),
        Err(RuntimeStateMigrationError::IdentityMismatch("contract_id"))
    ));
    let wrong_major = target(MODULE, INSTANCE, "2.0.0", CONTRACT, 2, 0, SCHEMA, 2);
    assert!(matches!(
        registry().migrate(&input, &wrong_major, Default::default()),
        Err(RuntimeStateMigrationError::IdentityMismatch(
            "contract_major"
        ))
    ));
    let wrong_minor = target(MODULE, INSTANCE, "2.0.0", CONTRACT, 1, 1, SCHEMA, 2);
    assert!(matches!(
        registry().migrate(&input, &wrong_minor, Default::default()),
        Err(RuntimeStateMigrationError::IdentityMismatch(
            "contract_minor"
        ))
    ));
}

#[test]
fn runtime_state_migration_rejects_unrelated_schema_lineage() {
    let input = source(1, V1);
    let wrong_schema = target(
        MODULE,
        INSTANCE,
        "2.0.0",
        CONTRACT,
        1,
        0,
        "org.neuralcore.test.other-state",
        2,
    );
    assert!(matches!(
        registry().migrate(&input, &wrong_schema, Default::default()),
        Err(RuntimeStateMigrationError::IdentityMismatch(
            "state_schema_id"
        ))
    ));
}

#[test]
fn runtime_state_migration_fails_closed_for_missing_paths_and_unknown_versions() {
    let input = source(1, V1);
    let missing = target(MODULE, INSTANCE, "2.0.0", CONTRACT, 1, 0, SCHEMA, 4);
    assert!(matches!(
        registry().migrate(&input, &missing, Default::default()),
        Err(RuntimeStateMigrationError::MissingMigrationPath { .. })
    ));
    let unknown_source = source(4, b"opaque");
    let target = target(MODULE, INSTANCE, "2.0.0", CONTRACT, 1, 0, SCHEMA, 4);
    assert!(matches!(
        registry().migrate(&unknown_source, &target, Default::default()),
        Err(RuntimeStateMigrationError::UnknownSchemaVersion(4))
    ));
}

#[test]
fn runtime_state_migration_registry_rejects_duplicate_ids_edges_and_validators() {
    let mut duplicate_validator = RuntimeStateMigrationRegistry::new();
    duplicate_validator
        .register_validator(MODULE, SCHEMA, 1, |_| Ok(()))
        .unwrap();
    assert!(matches!(
        duplicate_validator.register_validator(MODULE, SCHEMA, 1, |_| Ok(())),
        Err(RuntimeStateMigrationError::InvalidRegistry(_))
    ));

    let mut duplicate_id = registry();
    let repeated = RuntimeStateMigrationDefinition::new(
        "counter-state-v1-to-v2",
        MODULE,
        "another.schema",
        1,
        2,
        |b| Ok(b.to_vec()),
    )
    .unwrap();
    assert!(matches!(
        duplicate_id.register_migration(repeated),
        Err(RuntimeStateMigrationError::InvalidRegistry(_))
    ));

    let mut duplicate_edge = registry();
    let repeated_edge = RuntimeStateMigrationDefinition::new(
        "counter-state-v1-to-v2-alt",
        MODULE,
        SCHEMA,
        1,
        2,
        |b| Ok(b.to_vec()),
    )
    .unwrap();
    assert!(matches!(
        duplicate_edge.register_migration(repeated_edge),
        Err(RuntimeStateMigrationError::InvalidRegistry(_))
    ));
}

#[test]
fn runtime_state_migration_registry_rejects_backward_and_skipped_edges() {
    assert!(
        RuntimeStateMigrationDefinition::new("backward", MODULE, SCHEMA, 2, 1, |_| Ok(Vec::new()))
            .is_err()
    );
    assert!(
        RuntimeStateMigrationDefinition::new("skipped", MODULE, SCHEMA, 1, 3, |_| Ok(Vec::new()))
            .is_err()
    );
    assert!(
        RuntimeStateMigrationDefinition::new("zero", MODULE, SCHEMA, 0, 1, |_| Ok(Vec::new()))
            .is_err()
    );
}

#[test]
fn runtime_state_migration_rejects_paths_longer_than_eight_steps() {
    let mut registry = RuntimeStateMigrationRegistry::new();
    for version in 1..=10 {
        registry
            .register_validator(MODULE, SCHEMA, version, |_| Ok(()))
            .unwrap();
    }
    for version in 1..=9 {
        registry
            .register_migration(
                RuntimeStateMigrationDefinition::new(
                    format!("counter-v{version}-to-v{}", version + 1),
                    MODULE,
                    SCHEMA,
                    version,
                    version + 1,
                    |bytes| Ok(bytes.to_vec()),
                )
                .unwrap(),
            )
            .unwrap();
    }
    assert!(matches!(
        registry.plan(MODULE, SCHEMA, 1, 10, HARD_MAX_MIGRATION_STEPS),
        Err(RuntimeStateMigrationError::PathTooLong { max_steps: 8 })
    ));
}

#[test]
fn runtime_state_migration_rejects_source_checksum_mismatch_before_callbacks() {
    let calls = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&calls);
    let mut registry = RuntimeStateMigrationRegistry::new();
    registry
        .register_validator(MODULE, SCHEMA, 1, move |_| {
            observed.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
        .unwrap();
    let bad = ModuleStatePackage::from_parts(descriptor(1), V1.to_vec(), [0; 32]).unwrap();
    assert_eq!(
        registry
            .migrate(&bad, &target_v(1), Default::default())
            .unwrap_err(),
        RuntimeStateMigrationError::ChecksumMismatch
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn runtime_state_migration_validates_source_before_conversion() {
    let converted = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&converted);
    let mut registry = RuntimeStateMigrationRegistry::new();
    registry
        .register_validator(MODULE, SCHEMA, 1, |_| Err("invalid v1".to_owned()))
        .unwrap();
    registry
        .register_validator(MODULE, SCHEMA, 2, |_| Ok(()))
        .unwrap();
    registry
        .register_migration(
            RuntimeStateMigrationDefinition::new(
                "counter-state-v1-to-v2",
                MODULE,
                SCHEMA,
                1,
                2,
                move |bytes| {
                    observed.fetch_add(1, Ordering::SeqCst);
                    Ok(bytes.to_vec())
                },
            )
            .unwrap(),
        )
        .unwrap();
    assert!(matches!(
        registry.migrate(&source(1, V1), &target_v(2), Default::default()),
        Err(RuntimeStateMigrationError::SourceValidationFailed { .. })
    ));
    assert_eq!(converted.load(Ordering::SeqCst), 0);
}

#[test]
fn runtime_state_migration_validates_every_output_and_preserves_source() {
    let input = source(1, V1);
    let original = input.clone();
    let mut registry = RuntimeStateMigrationRegistry::new();
    registry
        .register_validator(MODULE, SCHEMA, 1, validate_v1)
        .unwrap();
    registry
        .register_validator(MODULE, SCHEMA, 2, |_| Err("strict v2 rejection".to_owned()))
        .unwrap();
    registry
        .register_migration(
            RuntimeStateMigrationDefinition::new(
                "counter-state-v1-to-v2",
                MODULE,
                SCHEMA,
                1,
                2,
                |_| Ok(b"invalid".to_vec()),
            )
            .unwrap(),
        )
        .unwrap();
    assert!(matches!(
        registry.migrate(&input, &target_v(2), Default::default()),
        Err(RuntimeStateMigrationError::TargetValidationFailed {
            schema_version: 2,
            ..
        })
    ));
    assert_eq!(input, original);
}

#[test]
fn runtime_state_migration_propagates_step_error_without_mutating_source() {
    let input = source(1, V1);
    let original = input.clone();
    let mut registry = RuntimeStateMigrationRegistry::new();
    registry
        .register_validator(MODULE, SCHEMA, 1, validate_v1)
        .unwrap();
    registry
        .register_validator(MODULE, SCHEMA, 2, validate_v2)
        .unwrap();
    registry
        .register_migration(
            RuntimeStateMigrationDefinition::new(
                "counter-state-v1-to-v2",
                MODULE,
                SCHEMA,
                1,
                2,
                |_| Err("controlled failure".to_owned()),
            )
            .unwrap(),
        )
        .unwrap();
    assert!(matches!(
        registry.migrate(&input, &target_v(2), Default::default()),
        Err(RuntimeStateMigrationError::MigrationStepFailed { .. })
    ));
    assert_eq!(input, original);
}

#[test]
fn runtime_state_migration_enforces_input_and_intermediate_size_limits() {
    let small_limits = RuntimeStateMigrationLimits::new(8, 8).unwrap();
    assert!(matches!(
        registry().migrate(&source(1, V1), &target_v(2), small_limits),
        Err(RuntimeStateMigrationError::PayloadTooLarge {
            stage: "source",
            ..
        })
    ));

    let mut expanding = RuntimeStateMigrationRegistry::new();
    expanding
        .register_validator(MODULE, SCHEMA, 1, |_| Ok(()))
        .unwrap();
    expanding
        .register_validator(MODULE, SCHEMA, 2, |_| Ok(()))
        .unwrap();
    expanding
        .register_migration(
            RuntimeStateMigrationDefinition::new("expansion", MODULE, SCHEMA, 1, 2, |_| {
                Ok(vec![0; 17])
            })
            .unwrap(),
        )
        .unwrap();
    let limits = RuntimeStateMigrationLimits::new(16, 8).unwrap();
    assert!(matches!(
        expanding.migrate(&source(1, b"small"), &target_v(2), limits),
        Err(RuntimeStateMigrationError::PayloadTooLarge {
            stage: "intermediate output",
            ..
        })
    ));
    assert!(RuntimeStateMigrationLimits::new(HARD_MAX_PAYLOAD_BYTES + 1, 8).is_err());
    let oversized =
        ModuleStatePackage::new(descriptor(1), vec![0; HARD_MAX_PAYLOAD_BYTES + 1]).unwrap();
    assert!(matches!(
        registry().migrate(&oversized, &target_v(1), Default::default()),
        Err(RuntimeStateMigrationError::PayloadTooLarge {
            stage: "source",
            ..
        })
    ));
}

#[test]
fn runtime_state_migration_rejects_invalid_descriptors_and_limits() {
    assert!(
        ModuleStateDescriptor::new("", INSTANCE, "1", CONTRACT, 1, 0, SCHEMA, 1, 0, 1).is_err()
    );
    assert!(
        ModuleStateDescriptor::new(MODULE, INSTANCE, "1", CONTRACT, 1, 0, SCHEMA, 0, 0, 1).is_err()
    );
    assert!(
        ModuleStateDescriptor::new(MODULE, INSTANCE, "1", CONTRACT, 1, 0, SCHEMA, 1, 0, 0).is_err()
    );
    assert!(
        ModuleStateDescriptor::new(
            MODULE,
            INSTANCE,
            "has\nnewline",
            CONTRACT,
            1,
            0,
            SCHEMA,
            1,
            0,
            1
        )
        .is_err()
    );
    assert!(RuntimeStateMigrationLimits::new(0, 1).is_err());
    assert!(RuntimeStateMigrationLimits::new(1, HARD_MAX_MIGRATION_STEPS + 1).is_err());
    assert!(matches!(
        registry().plan(MODULE, SCHEMA, 1, 2, HARD_MAX_MIGRATION_STEPS + 1),
        Err(RuntimeStateMigrationError::InvalidLimits)
    ));
    let too_long_id = "a".repeat(129);
    assert!(
        ModuleStateDescriptor::new(&too_long_id, INSTANCE, "1", CONTRACT, 1, 0, SCHEMA, 1, 0, 1)
            .is_err()
    );
}

#[test]
fn runtime_state_migration_isolates_module_instances() {
    let first = source(1, V1);
    let second_descriptor = ModuleStateDescriptor::new(
        MODULE,
        "counter-instance-0002",
        "1.0.0",
        CONTRACT,
        1,
        0,
        SCHEMA,
        1,
        99,
        8,
    )
    .unwrap();
    let second =
        ModuleStatePackage::new(second_descriptor, br#"{"count":8,"label":"beta"}"#.to_vec())
            .unwrap();
    let first_result = run(&first, 2);
    let second_target = target(
        MODULE,
        "counter-instance-0002",
        "2.0.0",
        CONTRACT,
        1,
        0,
        SCHEMA,
        2,
    );
    let second_result = registry()
        .migrate(&second, &second_target, Default::default())
        .unwrap();
    assert_eq!(first_result.payload(), V2);
    assert_eq!(second_result.payload(), br#"{"label":"beta","total":8}"#);
    assert_eq!(first_result.descriptor().module_instance_id(), INSTANCE);
    assert_eq!(
        second_result.descriptor().module_instance_id(),
        "counter-instance-0002"
    );
    assert_eq!(second_result.descriptor().state_revision(), 99);
}

#[test]
fn runtime_state_migration_report_never_contains_payload() {
    let output = run(&source(1, V1), 2);
    let report = format!("{:?}", output.report());
    assert!(!report.contains("alpha"));
    assert!(!report.contains(r#"{"count":7"#));
    assert!(report.contains("source_runtime_generation: 7"));
    assert!(report.contains("counter-state-v1-to-v2"));
}

#[test]
fn runtime_state_migration_updates_only_target_implementation_metadata() {
    let output = run(&source(1, V1), 2);
    assert_eq!(output.descriptor().implementation_version(), "2.0.0");
    assert_eq!(output.descriptor().module_id(), MODULE);
    assert_eq!(output.descriptor().module_instance_id(), INSTANCE);
    assert_eq!(output.descriptor().contract_major(), 1);
    assert_eq!(output.descriptor().contract_minor(), 0);
    assert_eq!(output.descriptor().state_revision(), 42);
    assert_eq!(output.descriptor().source_runtime_generation(), 7);
}

#[test]
fn runtime_state_migration_report_preserves_source_runtime_generation_without_allocating_target_generation()
 {
    let output = run(&source(1, V1), 2);
    assert_eq!(output.report().source_runtime_generation, 7);
    assert_eq!(output.descriptor().source_runtime_generation(), 7);
    assert_eq!(output.report().state_revision, 42);
}

#[test]
fn runtime_state_migration_checks_canonical_v1_hash_and_length() {
    let input = source(1, V1);
    assert_eq!(input.payload().len(), 27);
    assert_eq!(
        input.payload_sha256(),
        &hex_digest("215ffd877263ff17aae89c71699f06f20218087a5763833103f27ff0d57615b4")
    );
}

#[test]
fn runtime_state_migration_runs_each_intermediate_validator() {
    let v2_calls = Arc::new(AtomicUsize::new(0));
    let v3_calls = Arc::new(AtomicUsize::new(0));
    let v2_observed = Arc::clone(&v2_calls);
    let v3_observed = Arc::clone(&v3_calls);
    let mut registry = RuntimeStateMigrationRegistry::new();
    registry
        .register_validator(MODULE, SCHEMA, 1, validate_v1)
        .unwrap();
    registry
        .register_validator(MODULE, SCHEMA, 2, move |bytes| {
            v2_observed.fetch_add(1, Ordering::SeqCst);
            validate_v2(bytes)
        })
        .unwrap();
    registry
        .register_validator(MODULE, SCHEMA, 3, move |bytes| {
            v3_observed.fetch_add(1, Ordering::SeqCst);
            validate_v3(bytes)
        })
        .unwrap();
    registry
        .register_migration(
            RuntimeStateMigrationDefinition::new(
                "counter-state-v1-to-v2",
                MODULE,
                SCHEMA,
                1,
                2,
                |bytes| {
                    let value: Value =
                        serde_json::from_slice(bytes).map_err(|_| "bad v1".to_owned())?;
                    Ok(format!(
                        r#"{{"label":"{}","total":{}}}"#,
                        value["label"].as_str().unwrap(),
                        value["count"].as_u64().unwrap()
                    )
                    .into_bytes())
                },
            )
            .unwrap(),
        )
        .unwrap();
    registry
        .register_migration(
            RuntimeStateMigrationDefinition::new(
                "counter-state-v2-to-v3",
                MODULE,
                SCHEMA,
                2,
                3,
                |bytes| {
                    let value: Value =
                        serde_json::from_slice(bytes).map_err(|_| "bad v2".to_owned())?;
                    Ok(format!(
                        r#"{{"label":"{}","total":{},"status":"ready"}}"#,
                        value["label"].as_str().unwrap(),
                        value["total"].as_u64().unwrap()
                    )
                    .into_bytes())
                },
            )
            .unwrap(),
        )
        .unwrap();

    let result = registry
        .migrate(&source(1, V1), &target_v(3), Default::default())
        .unwrap();
    assert_eq!(result.payload(), V3);
    assert_eq!(v2_calls.load(Ordering::SeqCst), 1);
    assert_eq!(v3_calls.load(Ordering::SeqCst), 1);
}

#[test]
fn runtime_state_migration_checksum_failure_precedes_all_callbacks() {
    let validator_calls = Arc::new(AtomicUsize::new(0));
    let converter_calls = Arc::new(AtomicUsize::new(0));
    let validator_observed = Arc::clone(&validator_calls);
    let converter_observed = Arc::clone(&converter_calls);
    let mut registry = RuntimeStateMigrationRegistry::new();
    registry
        .register_validator(MODULE, SCHEMA, 1, move |_| {
            validator_observed.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
        .unwrap();
    registry
        .register_validator(MODULE, SCHEMA, 2, |_| Ok(()))
        .unwrap();
    registry
        .register_migration(
            RuntimeStateMigrationDefinition::new(
                "counter-state-v1-to-v2",
                MODULE,
                SCHEMA,
                1,
                2,
                move |bytes| {
                    converter_observed.fetch_add(1, Ordering::SeqCst);
                    Ok(bytes.to_vec())
                },
            )
            .unwrap(),
        )
        .unwrap();

    let corrupt = ModuleStatePackage::from_parts(descriptor(1), V1.to_vec(), [0; 32]).unwrap();
    assert_eq!(
        registry
            .migrate(&corrupt, &target_v(2), Default::default())
            .unwrap_err(),
        RuntimeStateMigrationError::ChecksumMismatch
    );
    assert_eq!(validator_calls.load(Ordering::SeqCst), 0);
    assert_eq!(converter_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn runtime_state_migration_isolates_concurrent_module_instances() {
    let shared_registry = Arc::new(registry());
    let workers = (0..8)
        .map(|index| {
            let registry = Arc::clone(&shared_registry);
            std::thread::spawn(move || {
                let instance = format!("counter-instance-{index:04}");
                let payload =
                    format!(r#"{{"count":{index},"label":"instance{index}"}}"#).into_bytes();
                let descriptor = ModuleStateDescriptor::new(
                    MODULE,
                    &instance,
                    "1.0.0",
                    CONTRACT,
                    1,
                    0,
                    SCHEMA,
                    1,
                    index as u64,
                    10 + index as u64,
                )
                .unwrap();
                let package = ModuleStatePackage::new(descriptor, payload).unwrap();
                let target = target(MODULE, &instance, "2.0.0", CONTRACT, 1, 0, SCHEMA, 2);
                let result = registry
                    .migrate(&package, &target, Default::default())
                    .unwrap();
                assert_eq!(result.descriptor().module_instance_id(), instance);
                assert_eq!(result.report().source_runtime_generation, 10 + index as u64);
            })
        })
        .collect::<Vec<_>>();
    for worker in workers {
        worker.join().unwrap();
    }
}

#[test]
fn runtime_state_migration_registry_freezes_after_successful_validation() {
    let mut registry = registry();
    registry.validate().unwrap();
    assert!(matches!(
        registry.register_validator(
            "org.neuralcore.other",
            "org.neuralcore.other.state",
            1,
            |_| Ok(())
        ),
        Err(RuntimeStateMigrationError::InvalidRegistry(
            "registry is frozen"
        ))
    ));
    assert!(matches!(
        registry.register_migration(
            RuntimeStateMigrationDefinition::new(
                "late-edge",
                "org.neuralcore.other",
                "org.neuralcore.other.state",
                1,
                2,
                |bytes| Ok(bytes.to_vec()),
            )
            .unwrap()
        ),
        Err(RuntimeStateMigrationError::InvalidRegistry(
            "registry is frozen"
        ))
    ));
}

fn hex_digest(hex: &str) -> [u8; 32] {
    let mut bytes = [0; 32];
    for (index, pair) in hex.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let digit = |value: u8| match value {
            b'0'..=b'9' => value - b'0',
            b'a'..=b'f' => value - b'a' + 10,
            _ => panic!("invalid hex digit"),
        };
        bytes[index] = digit(pair[0]) * 16 + digit(pair[1]);
    }
    bytes
}
