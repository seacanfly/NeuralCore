use std::collections::BTreeMap;
use std::fs;

use neuralcore::{
    CoreConfig, LifNeuron, LifParameters, SnapshotCodec, SnapshotError, SnapshotLimits,
    SnapshotSlot, SnapshotStore, SnapshotStoreError, SparseGraph,
};

fn fixture() -> (
    CoreConfig,
    SparseGraph,
    BTreeMap<neuralcore::NeuronId, LifNeuron>,
) {
    let config = CoreConfig::new("m05-002-store-test").unwrap();
    let mut graph = SparseGraph::new();
    let first = graph.add_neuron().unwrap();
    let second = graph.add_neuron().unwrap();
    graph
        .add_synapse(
            first,
            second,
            neuralcore::SynapsePolarity::Excitatory,
            0.5,
            2,
        )
        .unwrap();
    let parameters = LifParameters {
        dt_ms: 1.0,
        tau_m_ms: 10.0,
        resting_potential_mv: -65.0,
        reset_potential_mv: -65.0,
        threshold_potential_mv: -50.0,
        membrane_resistance_mohm: 100.0,
        refractory_period_ms: 2.0,
    };
    let models = BTreeMap::from([
        (first, LifNeuron::new(parameters, -65.0, 0.0).unwrap()),
        (second, LifNeuron::new(parameters, -64.0, 1.0).unwrap()),
    ]);
    (config, graph, models)
}

fn store(path: &std::path::Path) -> SnapshotStore {
    SnapshotStore::open(path, SnapshotLimits::default()).unwrap()
}

#[test]
fn first_save_load_and_alternating_generations_preserve_exact_envelopes() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let (config, graph, models) = fixture();

    assert!(store.load().unwrap().is_none());
    let first = store.save(&config, &graph, &models).unwrap();
    assert_eq!(first.generation, 1);
    assert_eq!(first.slot, SnapshotSlot::A);
    assert_eq!(
        first.durability,
        if cfg!(target_os = "linux") {
            neuralcore::DurabilityConfirmation::LinuxFileAndParentDirectorySync
        } else {
            neuralcore::DurabilityConfirmation::WindowsMoveFileExWriteThrough
        }
    );

    let loaded = store.load().unwrap().unwrap();
    assert_eq!(loaded.network.generation, 1);
    assert_eq!(loaded.slot, SnapshotSlot::A);
    assert_eq!(loaded.envelope_sha256, first.envelope_sha256);
    assert_eq!(loaded.recovery.rejected_slot, None);

    let second = store.save(&config, &graph, &models).unwrap();
    assert_eq!(second.generation, 2);
    assert_eq!(second.slot, SnapshotSlot::B);
    let loaded = store.load().unwrap().unwrap();
    assert_eq!(loaded.network.generation, 2);
    assert_eq!(loaded.slot, SnapshotSlot::B);
    assert_eq!(loaded.envelope_sha256, second.envelope_sha256);

    let third = store.save(&config, &graph, &models).unwrap();
    assert_eq!(third.generation, 3);
    assert_eq!(third.slot, SnapshotSlot::A);
    assert!(directory.path().join("snapshot.a.ncs").is_file());
    assert!(directory.path().join("snapshot.b.ncs").is_file());
    assert!(directory.path().join(".neuralcore-snapshot.lock").is_file());
}

#[test]
fn corrupt_newest_slot_falls_back_without_overwriting_the_valid_generation() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let (config, graph, models) = fixture();

    store.save(&config, &graph, &models).unwrap();
    store.save(&config, &graph, &models).unwrap();
    fs::write(directory.path().join("snapshot.b.ncs"), b"corrupt").unwrap();

    let loaded = store.load().unwrap().unwrap();
    assert_eq!(loaded.network.generation, 1);
    assert_eq!(loaded.slot, SnapshotSlot::A);
    assert_eq!(loaded.recovery.rejected_slot, Some(SnapshotSlot::B));
    assert!(loaded.recovery.rejection_reason.is_some());

    let next = store.save(&config, &graph, &models).unwrap();
    assert_eq!(next.generation, 2);
    assert_eq!(next.slot, SnapshotSlot::B);
    assert_eq!(store.load().unwrap().unwrap().network.generation, 2);
}

#[test]
fn unsupported_future_format_fails_closed_instead_of_falling_back() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let (config, graph, models) = fixture();
    let first = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();
    fs::write(directory.path().join("snapshot.a.ncs"), &first).unwrap();

    let mut future = SnapshotCodec::encode(&config, &graph, &models, 2).unwrap();
    future[10..12].copy_from_slice(&99_u16.to_le_bytes());
    fs::write(directory.path().join("snapshot.b.ncs"), future).unwrap();

    assert!(matches!(
        store.load(),
        Err(SnapshotStoreError::UnsupportedFormatVersion(99))
    ));
    assert!(matches!(
        store.save(&config, &graph, &models),
        Err(SnapshotStoreError::UnsupportedFormatVersion(99))
    ));
    assert_eq!(
        fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
        first
    );
}

#[test]
fn equal_generation_with_different_valid_envelopes_is_a_conflict() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let (config, graph, models) = fixture();
    let a = SnapshotCodec::encode(&config, &graph, &models, 7).unwrap();
    // A valid but different envelope: generation is unchanged while a distinct
    // valid configuration changes the payload and its checksum.
    let (_, other_graph, other_models) = fixture();
    let other_config = CoreConfig::new("m05-002-store-test-different").unwrap();
    let b = SnapshotCodec::encode(&other_config, &other_graph, &other_models, 7).unwrap();
    assert_ne!(a, b);
    fs::write(directory.path().join("snapshot.a.ncs"), a).unwrap();
    fs::write(directory.path().join("snapshot.b.ncs"), b).unwrap();

    assert!(matches!(
        store.load(),
        Err(SnapshotStoreError::ConflictingGeneration)
    ));
}

#[test]
fn invalid_limits_are_rejected_before_opening_the_directory() {
    let directory = tempfile::tempdir().unwrap();
    let limits = SnapshotLimits {
        max_payload_bytes: usize::MAX,
        ..SnapshotLimits::default()
    };
    assert!(matches!(
        SnapshotStore::open(directory.path(), limits),
        Err(SnapshotStoreError::InvalidLimits(
            SnapshotError::ResourceLimitExceeded("configured payload limit")
        ))
    ));
}

#[test]
fn non_regular_slot_is_rejected_without_following_it() {
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let directory = tempfile::tempdir().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        let store = store(directory.path());
        let (config, graph, models) = fixture();
        store.save(&config, &graph, &models).unwrap();
        symlink(outside.path(), directory.path().join("snapshot.b.ncs")).unwrap();

        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 1);
        assert_eq!(loaded.recovery.rejected_slot, Some(SnapshotSlot::B));
        assert_eq!(fs::read(outside.path()).unwrap(), b"");
    }
}

#[test]
fn generation_overflow_fails_without_touching_the_maximum_generation() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let (config, graph, models) = fixture();
    let maximum = SnapshotCodec::encode(&config, &graph, &models, u64::MAX).unwrap();
    fs::write(directory.path().join("snapshot.a.ncs"), &maximum).unwrap();

    assert!(matches!(
        store.save(&config, &graph, &models),
        Err(SnapshotStoreError::GenerationExhausted)
    ));
    assert_eq!(
        fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
        maximum
    );
    assert!(!directory.path().join("snapshot.b.ncs").exists());
}

#[test]
fn both_invalid_slots_fail_closed_and_are_not_repaired() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    fs::write(directory.path().join("snapshot.a.ncs"), b"bad-a").unwrap();
    fs::write(directory.path().join("snapshot.b.ncs"), b"bad-b").unwrap();
    let (config, graph, models) = fixture();

    assert!(matches!(
        store.load(),
        Err(SnapshotStoreError::NoValidSnapshot)
    ));
    assert!(matches!(
        store.save(&config, &graph, &models),
        Err(SnapshotStoreError::NoValidSnapshot)
    ));
    assert_eq!(
        fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
        b"bad-a"
    );
    assert_eq!(
        fs::read(directory.path().join("snapshot.b.ncs")).unwrap(),
        b"bad-b"
    );
}

#[test]
fn byte_identical_equal_generations_select_slot_a_deterministically() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let (config, graph, models) = fixture();
    let bytes = SnapshotCodec::encode(&config, &graph, &models, 5).unwrap();
    fs::write(directory.path().join("snapshot.a.ncs"), &bytes).unwrap();
    fs::write(directory.path().join("snapshot.b.ncs"), &bytes).unwrap();

    let loaded = store.load().unwrap().unwrap();
    assert_eq!(loaded.slot, SnapshotSlot::A);
    assert_eq!(loaded.network.generation, 5);
    let next = store.save(&config, &graph, &models).unwrap();
    assert_eq!(next.slot, SnapshotSlot::B);
    assert_eq!(next.generation, 6);
}

#[test]
fn oversized_slot_is_bounded_and_falls_back_to_the_other_slot() {
    let directory = tempfile::tempdir().unwrap();
    let limits = SnapshotLimits {
        max_payload_bytes: 4096,
        ..SnapshotLimits::default()
    };
    let store = SnapshotStore::open(directory.path(), limits).unwrap();
    let (config, graph, models) = fixture();
    store.save(&config, &graph, &models).unwrap();
    store.save(&config, &graph, &models).unwrap();
    fs::write(
        directory.path().join("snapshot.b.ncs"),
        vec![0_u8; 4096 + 65],
    )
    .unwrap();

    let loaded = store.load().unwrap().unwrap();
    assert_eq!(loaded.network.generation, 1);
    assert_eq!(loaded.slot, SnapshotSlot::A);
    assert_eq!(loaded.recovery.rejected_slot, Some(SnapshotSlot::B));
}

#[test]
fn stale_exact_prefix_temp_files_are_removed_but_unrelated_files_are_kept() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let stale = directory.path().join(".neuralcore-snapshot-stale.tmp");
    let unrelated = directory.path().join("keep-me.tmp");
    fs::write(&stale, b"stale").unwrap();
    fs::write(&unrelated, b"keep").unwrap();
    let (config, graph, models) = fixture();

    store.save(&config, &graph, &models).unwrap();
    assert!(!stale.exists());
    assert_eq!(fs::read(unrelated).unwrap(), b"keep");
}

#[test]
fn exclusive_lock_contention_returns_store_busy_without_reading_slots() {
    use std::fs::OpenOptions;

    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let lock_path = directory.path().join(".neuralcore-snapshot.lock");
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path)
        .unwrap();
    lock.try_lock().unwrap();

    assert!(matches!(store.load(), Err(SnapshotStoreError::StoreBusy)));
}

#[test]
fn shared_lock_contention_allows_another_shared_reader() {
    use std::fs::OpenOptions;

    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let lock_path = directory.path().join(".neuralcore-snapshot.lock");
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path)
        .unwrap();
    lock.try_lock_shared().unwrap();

    assert!(store.load().unwrap().is_none());
}

#[test]
fn opening_a_missing_directory_does_not_create_it() {
    let directory = tempfile::tempdir().unwrap();
    let missing = directory.path().join("not-created");
    assert!(matches!(
        SnapshotStore::open(&missing, SnapshotLimits::default()),
        Err(SnapshotStoreError::Io { .. })
    ));
    assert!(!missing.exists());
}

#[test]
fn unsupported_future_schema_fails_closed_without_downgrade() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let (config, graph, models) = fixture();
    let first = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();
    fs::write(directory.path().join("snapshot.a.ncs"), &first).unwrap();

    let mut future = SnapshotCodec::encode(&config, &graph, &models, 2).unwrap();
    future[12..14].copy_from_slice(&99_u16.to_le_bytes());
    fs::write(directory.path().join("snapshot.b.ncs"), future).unwrap();

    assert!(matches!(
        store.load(),
        Err(SnapshotStoreError::UnsupportedSchemaVersion(99))
    ));
    assert_eq!(
        fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
        first
    );
}

#[test]
fn save_returns_store_busy_while_another_writer_holds_the_exclusive_lock() {
    use std::fs::OpenOptions;

    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let (config, graph, models) = fixture();
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.path().join(".neuralcore-snapshot.lock"))
        .unwrap();
    lock.try_lock().unwrap();

    assert!(matches!(
        store.save(&config, &graph, &models),
        Err(SnapshotStoreError::StoreBusy)
    ));
    assert!(!directory.path().join("snapshot.a.ncs").exists());
    assert!(!directory.path().join("snapshot.b.ncs").exists());
}

#[test]
fn save_returns_store_busy_while_a_shared_reader_holds_the_lock() {
    use std::fs::OpenOptions;

    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path());
    let (config, graph, models) = fixture();
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(directory.path().join(".neuralcore-snapshot.lock"))
        .unwrap();
    lock.try_lock_shared().unwrap();

    assert!(matches!(
        store.save(&config, &graph, &models),
        Err(SnapshotStoreError::StoreBusy)
    ));
    assert!(!directory.path().join("snapshot.a.ncs").exists());
}

#[test]
fn symlink_without_any_valid_other_slot_fails_closed_without_following_target() {
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        let directory = tempfile::tempdir().unwrap();
        let outside = tempfile::NamedTempFile::new().unwrap();
        fs::write(outside.path(), b"untouched").unwrap();
        let store = store(directory.path());
        symlink(outside.path(), directory.path().join("snapshot.a.ncs")).unwrap();

        assert!(matches!(
            store.load(),
            Err(SnapshotStoreError::NoValidSnapshot)
        ));
        let (config, graph, models) = fixture();
        assert!(matches!(
            store.save(&config, &graph, &models),
            Err(SnapshotStoreError::NoValidSnapshot)
        ));
        assert_eq!(fs::read(outside.path()).unwrap(), b"untouched");
    }
}
