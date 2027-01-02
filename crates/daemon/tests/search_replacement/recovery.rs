use super::*;
use daemon::harness_sources::{
    HARNESS_CAPTURE_RETENTION_MS, Harness, SessionIdentity, SourcePublisher, opencode_units,
};
use daemon::projection_gates::ProjectionHook;
use daemon::search_catchup::{CatchUpConsumer, EpisodeEnd, SearchCatchUp};
use daemon::search_replacement::selection::recovery::{
    RecoveryEvent, RecoveryFailure, RecoveryProgress,
};
use std::sync::atomic::{AtomicI64, Ordering};

fn home_gate(root: &Path, config: &ReplacementSpec) -> HookGate {
    let gate = HookGate::for_home(root);
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    gate
}

fn finish(
    selection: &mut SearchSelection,
    corpus: &Corpus,
    gate: &HookGate,
    config: &ReplacementSpec,
) {
    let budget = budget(Duration::from_secs(20));
    for _ in 0..2 {
        if selection
            .recover_slice(&corpus.kernel, gate, config, &budget, &mut |_| {})
            .unwrap()
            == RecoveryProgress::Current
        {
            return;
        }
    }
    panic!("scheduled slices did not reach Current");
}

fn current(root: &Path) -> daemon::projection_lifecycle::LifecycleIntent {
    match ProjectionLifecycle::open(root).unwrap().read() {
        ControlState::Current(intent) => intent,
        state => panic!("not Current: {state:?}"),
    }
}

fn consumer_progress(root: &Path, consumer: &str) -> (i64, i64) {
    Connection::open(root.join("kernel/kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT checkpoint_commit_seq,updated_at FROM outbox_consumers WHERE consumer_id=?1",
            [consumer],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap()
}

fn select_next(
    root: &Path,
    corpus: &Corpus,
    gate: &HookGate,
    selection: &mut SearchSelection,
    config: &mut ReplacementSpec,
) -> daemon::projection_lifecycle::LifecycleIntent {
    let prior = current(root);
    let mut next = request(None, &config.identity);
    next.selected_generation = prior.staged_seed_digest.unwrap();
    next.attempt_id = "next-operation".to_owned();
    next.consumer.consumer_id = "next-consumer".to_owned();
    next.consumer.generation_id = "next-generation".to_owned();
    config.generation.generation_id = next.consumer.generation_id.clone();
    ProjectionLifecycle::open(root)
        .unwrap()
        .record(gate, &next, now())
        .unwrap();
    assert_eq!(
        selection
            .recover_slice(
                &corpus.kernel,
                gate,
                config,
                &budget(Duration::from_secs(20)),
                &mut |_| {}
            )
            .unwrap(),
        RecoveryProgress::Selected
    );
    control(root)
}

#[test]
fn completed_observation_accepts_historical_deadline_without_writes_or_old_target_ack() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "unchanged source");
    let config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    let request = request(None, &config.identity);
    ProjectionLifecycle::open(root.path())
        .unwrap()
        .record(&gate, &request, now())
        .unwrap();
    let writes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = writes.clone();
    let mut selection = selector(root.path()).with_recovery_write_barrier_for_test(move |_| {
        count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    });
    let operation = budget(Duration::from_secs(20));
    for expected in [RecoveryProgress::Selected, RecoveryProgress::Current] {
        assert_eq!(
            selection
                .recover_slice(&corpus.kernel, &gate, &config, &operation, &mut |_| {})
                .unwrap(),
            expected
        );
    }
    let completed = current(root.path());
    drop(selection);
    let shift = completed.episodes.deadline - now() + 60_000;
    let control_path = root.path().join("search-lifecycle/intent.json");
    let certificate_path = root
        .path()
        .join("search-families")
        .join(completed.staged_seed_digest.as_ref().unwrap())
        .join("bootstrap.json");
    // The real completed family supplies every non-time field of this historical fixture.
    for path in [&control_path, &certificate_path] {
        let bytes = std::fs::read(path).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let shifted = text.replacen(
            &format!("\"deadline\":{}", completed.episodes.deadline),
            &format!("\"deadline\":{}", completed.episodes.deadline - shift),
            1,
        );
        let shifted = shifted.replacen(
            &format!("\"recorded_at\":{}", completed.recorded_at),
            &format!("\"recorded_at\":{}", completed.recorded_at - shift),
            1,
        );
        assert_ne!(shifted, text);
        std::fs::write(path, shifted).unwrap();
    }
    let mut expected = completed;
    expected.episodes.deadline -= shift;
    expected.recorded_at -= shift;
    let done = current(root.path());
    assert_eq!(done, expected);
    assert_eq!(done.episodes.consumed, 2);
    let bytes = std::fs::read(&control_path).unwrap();
    let written = writes.load(std::sync::atomic::Ordering::Relaxed);
    assert!(now() > done.episodes.deadline);
    let count = writes.clone();
    let mut selection = selector(root.path()).with_recovery_write_barrier_for_test(move |_| {
        count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    });
    for extend in [false, true] {
        let observation = budget(Duration::from_secs(10));
        if extend {
            let reader = selection.pin(&corpus.kernel, &gate, &observation).unwrap();
            corpus
                .kernel
                .commit(intent("legitimate-empty-extension"), |_| Ok(String::new()))
                .unwrap();
            disable::apply_prefix(&reader, corpus.tip(), Vec::new());
            corpus
                .kernel
                .acknowledge_outbox(CONSUMER, corpus.tip(), now())
                .unwrap();
            assert!(corpus.tip() > done.recovery_target.unwrap().commit_seq);
        }
        let ack = consumer_progress(root.path(), CONSUMER);
        let mut events = Vec::new();
        assert_eq!(
            selection
                .recover_slice(&corpus.kernel, &gate, &config, &observation, &mut |event| {
                    events.push(event)
                })
                .unwrap(),
            RecoveryProgress::Current
        );
        assert_eq!(events, vec![RecoveryEvent::Current]);
        assert_eq!(current(root.path()), done);
        assert_eq!(std::fs::read(&control_path).unwrap(), bytes);
        assert_eq!(writes.load(std::sync::atomic::Ordering::Relaxed), written);
        assert_eq!(consumer_progress(root.path(), CONSUMER), ack);
        assert_eq!(
            selection
                .pin(&corpus.kernel, &gate, &observation)
                .unwrap()
                .coverage(&observation)
                .unwrap()
                .checkpoint
                .checkpoint_commit_seq,
            ack.0
        );
    }
    let expired = budget(Duration::ZERO);
    assert!(
        selection
            .recover_slice(&corpus.kernel, &gate, &config, &expired, &mut |_| {})
            .is_err()
    );
    let mut stale =
        support::projection_gate::passing_evaluator(&config.identity, 0, &ProjectionHook::ALL);
    stale.evidence.identity.embedding_model = "stale".to_owned();
    gate.install(stale);
    assert!(
        selection
            .recover_slice(
                &corpus.kernel,
                &gate,
                &config,
                &budget(Duration::from_secs(10)),
                &mut |_| {}
            )
            .is_err()
    );
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    let profile = GenerationStore::open(Some(root.path()))
        .unwrap()
        .root()
        .join(host_runtime::generation::SEARCH_PROFILE_NAME);
    let mut wrong: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&profile).unwrap()).unwrap();
    wrong["current"] = serde_json::json!("0".repeat(64));
    std::fs::write(&profile, serde_json::to_vec(&wrong).unwrap()).unwrap();
    assert!(
        selection
            .recover_slice(
                &corpus.kernel,
                &gate,
                &config,
                &budget(Duration::from_secs(10)),
                &mut |_| {}
            )
            .is_err()
    );
    assert_eq!(std::fs::read(&control_path).unwrap(), bytes);
    assert_eq!(writes.load(std::sync::atomic::Ordering::Relaxed), written);
}

#[test]
fn raced_operation_cannot_debit_the_replacement_record() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "bytes");
    let config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    assert_eq!(
        selection
            .recover_slice(
                &corpus.kernel,
                &gate,
                &config,
                &budget(Duration::from_secs(20)),
                &mut |_| {}
            )
            .unwrap(),
        RecoveryProgress::Selected
    );
    let mut replacement = control(root.path());
    replacement.attempt_id = "intervening-operation".to_owned();
    replacement.episodes.consumed = 0;
    let ack = consumer_progress(root.path(), CONSUMER);
    let mut reached = false;
    let result = selection.recover_slice(
        &corpus.kernel,
        &gate,
        &config,
        &budget(Duration::from_secs(20)),
        &mut |event| {
            if event == RecoveryEvent::BeforeEpisode {
                reached = true;
                std::fs::write(
                    root.path().join("search-lifecycle/intent.json"),
                    serde_json::to_vec(&replacement).unwrap(),
                )
                .unwrap();
            }
        },
    );
    assert!(reached);
    assert!(matches!(
        result,
        Err(
            daemon::search_replacement::selection::recovery::RecoveryFailure::Blocked(
                BuildError::Intent(daemon::projection_lifecycle::IntentRefusal::Conflict { .. })
            )
        )
    ));
    assert_eq!(control(root.path()), replacement);
    assert_eq!(consumer_progress(root.path(), CONSUMER), ack);
    assert!(database(root.path()).is_file());
}

/// A completed record's target is a commit the selected family applied. A Current record whose target stands past the family's checkpoint contradicts the family, so the completed slice refuses it instead of reporting Current; the same record with its recorded target is Current.
#[test]
fn a_completed_target_past_the_family_checkpoint_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "bytes");
    let config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let done = current(root.path());
    let target = done.recovery_target.unwrap().commit_seq;
    let path = root.path().join("search-lifecycle/intent.json");
    let bytes = std::fs::read(&path).unwrap();
    let mut moved: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    moved["current"]["recovery_target"]["commit_seq"] = serde_json::json!(target + 1);
    std::fs::write(&path, serde_json::to_vec(&moved).unwrap()).unwrap();
    let refused = selection.recover_slice(
        &corpus.kernel,
        &gate,
        &config,
        &budget(Duration::from_secs(20)),
        &mut |_| {},
    );
    assert!(
        matches!(
            refused,
            Err(RecoveryFailure::Blocked(BuildError::Invalid(
                "selected operation differs"
            )))
        ),
        "{refused:?}"
    );
    std::fs::write(&path, bytes).unwrap();
    assert_eq!(
        selection
            .recover_slice(
                &corpus.kernel,
                &gate,
                &config,
                &budget(Duration::from_secs(20)),
                &mut |_| {},
            )
            .unwrap(),
        RecoveryProgress::Current
    );
}

#[test]
fn completion_decoder_rejects_ambiguous_schema_and_invalid_accounting() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    let config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let lifecycle = ProjectionLifecycle::open(root.path()).unwrap();
    let path = root.path().join("search-lifecycle/intent.json");
    let bytes = std::fs::read(&path).unwrap();
    let valid: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    for damage in [
        "active",
        "disabled",
        "unknown-schema",
        "mixed",
        "counter",
        "target",
        "time",
    ] {
        let mut invalid = valid.clone();
        match damage {
            "active" => invalid["schema"] = serde_json::json!(2),
            "disabled" => invalid["schema"] = serde_json::json!(3),
            "unknown-schema" => invalid["schema"] = serde_json::json!(999),
            "mixed" => invalid["handoff"] = invalid["current"].clone(),
            "counter" => invalid["current"]["episodes"]["consumed"] = serde_json::json!(4),
            "target" => invalid["current"]["recovery_target"]["commit_seq"] = serde_json::json!(-1),
            "time" => invalid["current"]["recorded_at"] = serde_json::json!(-1),
            _ => unreachable!(),
        }
        std::fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        assert!(
            matches!(lifecycle.read(), ControlState::Unavailable(_)),
            "{damage}"
        );
    }
    std::fs::write(path, bytes).unwrap();
    assert!(matches!(lifecycle.read(), ControlState::Current(_)));
}

#[tokio::test]
async fn immutable_binding_and_local_prefix_refuse_before_retiring_old_bytes() {
    for surface in ["recovery", "disable"] {
        for damage in ["digest", "target", "deadline", "local-prefix"] {
            if surface == "disable" && damage == "local-prefix" {
                continue;
            }
            let root = tempfile::tempdir().unwrap();
            let corpus = Corpus::open(root.path());
            corpus.seed();
            corpus.publish("base", "old bytes");
            let mut config = spec(root.path());
            let gate = home_gate(root.path(), &config);
            record(root.path(), &gate, None, &config.identity);
            let mut selection = selector(root.path());
            finish(&mut selection, &corpus, &gate, &config);
            let old_digest = current(root.path()).staged_seed_digest.unwrap();
            let expected = select_next(root.path(), &corpus, &gate, &mut selection, &mut config);
            let path = root.path().join("search-lifecycle/intent.json");
            let selected_path = selection
                .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                .unwrap()
                .projection()
                .path()
                .to_owned();
            let old_ack = consumer_progress(root.path(), CONSUMER);
            let new_ack = consumer_progress(root.path(), "next-consumer");
            if surface == "disable" {
                gate.install(disable::cleanup_evaluator(root.path()));
                selection.begin_disable(&gate, &mut |_| {}).unwrap();
            }
            if damage != "local-prefix" {
                let mut value: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
                let operation = if surface == "disable" {
                    &mut value["handoff"]
                } else {
                    &mut value
                };
                if damage == "digest" {
                    operation["staged_seed_digest"] = serde_json::json!("0".repeat(64));
                } else if damage == "deadline" {
                    operation["episodes"]["deadline"] =
                        serde_json::json!(expected.episodes.deadline + 1_000_000);
                } else {
                    operation["recovery_target"]["commit_seq"] =
                        serde_json::json!(expected.recovery_target.unwrap().commit_seq + 1);
                }
                std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
            }
            if surface == "disable" {
                assert!(
                    selection
                        .reconcile_disabled(
                            &corpus.kernel,
                            &gate,
                            &config,
                            &budget(Duration::from_secs(20)),
                            &mut |_| {}
                        )
                        .await
                        .is_err()
                );
            } else {
                let mut charged = false;
                let mut retired = false;
                assert!(selection.recover_slice(&corpus.kernel, &gate, &config, &budget(Duration::from_secs(20)), &mut |event| {
                    if event == RecoveryEvent::BeforeEpisode && damage == "local-prefix" {
                        charged = true;
                        Connection::open(&selected_path).unwrap().execute("UPDATE projection_checkpoint SET checkpoint_commit_seq=checkpoint_commit_seq+1", []).unwrap();
                    }
                    retired |= matches!(event, RecoveryEvent::Retirement(_));
                }).is_err());
                assert!(!retired);
                assert_eq!(charged, damage == "local-prefix");
                assert_eq!(
                    control(root.path()).episodes.consumed,
                    if charged { 2 } else { 1 }
                );
            }
            assert_eq!(consumer_progress(root.path(), CONSUMER), old_ack);
            assert_eq!(consumer_progress(root.path(), "next-consumer"), new_ack);
            assert!(
                root.path()
                    .join("search-families")
                    .join(&old_digest)
                    .join("search/search.sqlite")
                    .is_file()
            );
            GenerationStore::open(Some(root.path()))
                .unwrap()
                .validate(&old_digest)
                .unwrap();
            assert!(database(root.path()).is_file());
        }
    }
}

#[test]
fn cleanup_revocation_and_changed_hold_preserve_owned_files_and_capture() {
    for fault in ["revocation", "hold"] {
        let root = tempfile::tempdir().unwrap();
        let corpus = Corpus::open(root.path());
        corpus.seed();
        corpus.publish("base", "bytes");
        let config = spec(root.path());
        let gate = Arc::new(home_gate(root.path(), &config));
        record(root.path(), &gate, None, &config.identity);
        let mut selection = selector(root.path());
        assert_eq!(
            selection
                .recover_slice(
                    &corpus.kernel,
                    &gate,
                    &config,
                    &budget(Duration::from_secs(20)),
                    &mut |_| {}
                )
                .unwrap(),
            RecoveryProgress::Selected
        );
        let expected = control(root.path());
        let digest = expected.staged_seed_digest.clone().unwrap();
        let hold = expected
            .replacement_capture
            .as_ref()
            .unwrap()
            .hold_id
            .clone();
        let ack = consumer_progress(root.path(), CONSUMER);
        let saved = Arc::new(std::sync::Mutex::new(None));
        let observed = saved.clone();
        let home = root.path().to_owned();
        let revoke = gate.clone();
        selection = selection.with_recovery_write_barrier_for_test(move |event| {
            if event != daemon::projection_lifecycle::WriteBarrier::BeforeFamilyRemoval {
                return;
            }
            let mut saved = observed.lock().unwrap();
            if saved.is_some() {
                return;
            }
            let path = home.join("search-lifecycle/intent.json");
            let bytes = std::fs::read(&path).unwrap();
            *saved = Some(bytes.clone());
            if fault == "revocation" {
                revoke.close();
            } else {
                let mut record: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
                record["replacement_capture"]["hold_id"] = serde_json::json!("b".repeat(32));
                std::fs::write(path, serde_json::to_vec(&record).unwrap()).unwrap();
            }
        });
        assert!(
            selection
                .recover_slice(
                    &corpus.kernel,
                    &gate,
                    &config,
                    &budget(Duration::from_secs(20)),
                    &mut |_| {}
                )
                .is_err()
        );
        let saved = saved
            .lock()
            .unwrap()
            .clone()
            .expect("cleanup boundary fired");
        let charged: daemon::projection_lifecycle::LifecycleIntent =
            serde_json::from_slice(&saved).unwrap();
        assert_eq!(charged.episodes.consumed, 2);
        assert!(database(root.path()).is_file());
        GenerationStore::open(Some(root.path()))
            .unwrap()
            .validate(&digest)
            .unwrap();
        let released: bool = Connection::open(root.path().join("kernel/kernel.sqlite"))
            .unwrap()
            .query_row(
                "SELECT released_at IS NOT NULL FROM capture_pins WHERE capture_pin_id=?1",
                [&hold],
                |r| r.get(0),
            )
            .unwrap();
        assert!(!released);
        assert_eq!(consumer_progress(root.path(), CONSUMER).0, ack.0);
        std::fs::write(root.path().join("search-lifecycle/intent.json"), saved).unwrap();
        gate.install(support::projection_gate::passing_evaluator(
            &config.identity,
            0,
            &ProjectionHook::ALL,
        ));
        finish(&mut selection, &corpus, &gate, &config);
        assert_eq!(current(root.path()).episodes.consumed, 3);
        assert!(
            !hold_released(root.path(), &hold),
            "the selected family's checkpoint names this hold; catch-up extends it, so completion keeps it"
        );
        assert!(!database(root.path()).exists());
    }
}

fn source_at(root: &Path) -> source_fixture::Fixture {
    let kernel_root = tempfile::Builder::new()
        .prefix("kernel")
        .rand_bytes(0)
        .tempdir_in(root)
        .unwrap();
    let corpus = Corpus::open(root);
    corpus.seed();
    source_fixture::Fixture {
        root: kernel_root,
        store: corpus.kernel,
        ledger: BTreeMap::new(),
    }
}

fn populate(source: &mut source_fixture::Fixture) {
    for class in CLASSES {
        source.publish(class, class, 1, &format!("exact {class}\r\nλ"));
    }
}

#[test]
fn deletion_after_confirmed_pruning_rebuilds_all_search_state() {
    let root = tempfile::tempdir().unwrap();
    let mut source = source_at(root.path());
    populate(&mut source);
    let corpus = Corpus {
        kernel: source.store.clone(),
    };
    let config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    corpus
        .kernel
        .acknowledge_outbox(fixtures::CONSUMER, corpus.tip(), now())
        .unwrap();
    source.publish_and_prune();
    assert_eq!(source.count("SELECT count(*) FROM outbox"), 0);
    let expected = source_rows(&source);
    let old = current(root.path());
    let old_hold = selection
        .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
        .unwrap()
        .coverage(&budget(Duration::from_secs(10)))
        .unwrap()
        .checkpoint
        .hold_id;
    drop(selection);
    for entry in std::fs::read_dir(root.path()).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() == "kernel" {
            continue;
        }
        if entry.file_type().unwrap().is_dir() {
            std::fs::remove_dir_all(entry.path()).unwrap();
        } else {
            std::fs::remove_file(entry.path()).unwrap();
        }
    }
    assert!(matches!(
        ProjectionLifecycle::open(root.path()).unwrap().read(),
        ControlState::Absent
    ));
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    corpus
        .kernel
        .commit(intent("empty-after-prune"), |_| Ok(String::new()))
        .unwrap();
    let mut captured = None;
    assert_eq!(
        selection
            .recover_slice(
                &corpus.kernel,
                &gate,
                &config,
                &budget(Duration::from_secs(20)),
                &mut |event| {
                    if let RecoveryEvent::Build(BuildEvent::Captured { snapshot, hold_id }) = event
                    {
                        captured = Some((snapshot, hold_id));
                    }
                }
            )
            .unwrap(),
        RecoveryProgress::Selected
    );
    let (snapshot, hold) = captured.expect("fresh capture is required after deleting search state");
    assert_ne!(hold, old_hold);
    assert!(snapshot > old.recovery_target.unwrap().commit_seq);
    finish(&mut selection, &corpus, &gate, &config);
    assert_ne!(
        current(root.path()).staged_seed_digest,
        old.staged_seed_digest
    );
    assert_eq!(
        current(root.path()).recovery_target.unwrap().commit_seq,
        snapshot
    );
    let reader = selection
        .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
        .unwrap();
    assert_eq!(observe(&reader).rows, expected);
    assert_eq!(observe(&reader).pending, expected_pending(&expected));
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        current(root.path()).recovery_target.map(|t| t.commit_seq)
    );
}

#[test]
fn every_identity_mismatch_and_each_class_corruption_rebuilds_to_current() {
    let cases = [
        ("schema_version", Cause::SchemaMismatch),
        ("tokenizer_fingerprint", Cause::TokenizerMismatch),
        ("analysis_identity", Cause::AnalysisMismatch),
        ("embedding_model", Cause::EmbeddingModelMismatch),
        ("projection_policy_version", Cause::ProjectionPolicyMismatch),
        ("identity_contract_version", Cause::IdentityContractMismatch),
    ]
    .into_iter()
    .chain(CLASSES.map(|class| (class, Cause::Corruption)))
    .chain([("lexical", Cause::Corruption)]);
    for (damage, cause) in cases {
        let root = tempfile::tempdir().unwrap();
        let mut source = source_at(root.path());
        populate(&mut source);
        let corpus = Corpus {
            kernel: source.store.clone(),
        };
        let mut config = spec(root.path());
        let gate = home_gate(root.path(), &config);
        record(root.path(), &gate, None, &config.identity);
        let mut selection = selector(root.path());
        finish(&mut selection, &corpus, &gate, &config);
        let old = current(root.path());
        let path = selection
            .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
            .unwrap()
            .projection()
            .path()
            .to_owned();
        drop(selection);
        let raw = Connection::open(path).unwrap();
        if damage == "lexical" {
            assert_eq!(
                raw.execute(
                    "DELETE FROM lexical_others WHERE rowid=(SELECT min(rowid) FROM lexical_others)",
                    []
                )
                .unwrap(),
                1,
                "a live occurrence loses its lexical row"
            );
        } else if cause == Cause::Corruption {
            assert_eq!(raw.execute("UPDATE payloads SET bytes=zeroblob(length(bytes)) WHERE payload_id IN (SELECT payload_id FROM occurrences WHERE class=?1)", [damage]).unwrap(), 1);
        } else {
            let value = if damage == "schema_version" {
                "3"
            } else {
                "'wrong-identity'"
            };
            assert_eq!(
                raw.execute(
                    &format!("UPDATE projection_identity SET {damage}={value}"),
                    []
                )
                .unwrap(),
                1
            );
        }
        drop(raw);
        let mut selection = selector(root.path());
        assert!(
            selection
                .reopen(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                .is_err(),
            "{damage}"
        );
        config.generation.generation_id = "repaired-generation".to_owned();
        let mut next = request(None, &config.identity);
        next.selected_generation = old.staged_seed_digest.unwrap();
        next.consumer.consumer_id = "repaired-consumer".to_owned();
        next.consumer.generation_id = config.generation.generation_id.clone();
        next.attempt_id = "repair-attempt".to_owned();
        next.cause = cause;
        ProjectionLifecycle::open(root.path())
            .unwrap()
            .record(&gate, &next, now())
            .unwrap();
        finish(&mut selection, &corpus, &gate, &config);
        let reader = selection
            .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
            .unwrap();
        let expected = source_rows(&source);
        assert_eq!(observe(&reader).rows, expected, "{damage}");
        assert_eq!(observe(&reader).pending, expected_pending(&expected));
        assert_eq!(
            corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
            None
        );
        assert_eq!(current(root.path()).cause, cause);
    }
}

fn park_recovery_child(
    root: &Path,
    cut: &str,
    rows: &Rows,
    started: &daemon::projection_lifecycle::LifecycleIntent,
) -> ! {
    let value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("search-lifecycle/intent.json")).unwrap())
            .unwrap();
    let saved = value.get("current").unwrap_or(&value);
    println!(
        "WITNESS {}",
        serde_json::json!({"rows":rows, "intent":saved, "started":started})
    );
    println!("BARRIER {cut}");
    std::io::stdout().flush().unwrap();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
    panic!("parent did not kill child");
}

pub(crate) fn recovery_child(root: &Path, cut: &str) {
    let mut source = source_at(root);
    populate(&mut source);
    let corpus = Corpus {
        kernel: source.store.clone(),
    };
    let config = spec(root);
    let gate = home_gate(root, &config);
    let mut selection = selector(root);
    selection.begin_disable(&gate, &mut |_| {}).unwrap();
    let mut request = request(None, &config.identity);
    request.transition = Transition::AuthorizedRecovery;
    request.cause = Cause::DisabledRecovery;
    request.authorization_ref = Some("operator:child-recovery".to_owned());
    selection
        .begin_authorized_recovery(
            &corpus.kernel,
            &gate,
            &request,
            &budget(Duration::from_secs(20)),
        )
        .unwrap();
    let started = control(root);
    let writing_current = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let armed = writing_current.clone();
    let child_root = root.to_owned();
    let child_cut = cut.to_owned();
    let expected = source_rows(&source);
    let original = started.clone();
    selection = selection.with_recovery_write_barrier_for_test(move |event| {
        use daemon::projection_lifecycle::WriteBarrier;
        if !armed.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        let name = match event {
            WriteBarrier::BeforeRename => "recovery-current-before-rename",
            WriteBarrier::AfterRename => "recovery-current-after-rename",
            WriteBarrier::AfterDirectorySync => "recovery-current-after-sync",
            _ => return,
        };
        if name == child_cut {
            park_recovery_child(&child_root, &child_cut, &expected, &original);
        }
    });
    let grant = budget(Duration::from_secs(20));
    let mut observer = |event: RecoveryEvent| {
        if event == RecoveryEvent::BeforeCurrent {
            writing_current.store(true, std::sync::atomic::Ordering::Release);
        }
        let name = match event {
            RecoveryEvent::Build(BuildEvent::Pinned) => "recovery-pinned",
            RecoveryEvent::Selection(SelectionEvent::MetadataWritten) => "recovery-partial",
            RecoveryEvent::BeforeFinalAcknowledgement => "recovery-before-ack",
            RecoveryEvent::FinalAcknowledged => "recovery-after-ack",
            RecoveryEvent::BeforeCurrent => "recovery-before-current",
            RecoveryEvent::Current => "recovery-after-current",
            _ => return,
        };
        if name == cut {
            park_recovery_child(root, cut, &source_rows(&source), &started);
        }
    };
    for _ in 0..2 {
        selection
            .recover_slice(&corpus.kernel, &gate, &config, &grant, &mut observer)
            .unwrap();
    }
    panic!("cut not reached");
}

#[test]
fn real_process_cuts_reconcile_twice_without_renewing_authority_target_or_allowance() {
    for cut in [
        "recovery-pinned",
        "recovery-partial",
        "recovery-before-ack",
        "recovery-after-ack",
        "recovery-before-current",
        "recovery-after-current",
        "recovery-current-before-rename",
        "recovery-current-after-rename",
        "recovery-current-after-sync",
    ] {
        let root = tempfile::tempdir().unwrap();
        let observations = kill_child_at(root.path(), cut);
        let witness = &observations["WITNESS"];
        let before: daemon::projection_lifecycle::LifecycleIntent =
            serde_json::from_value(witness["intent"].clone()).unwrap();
        let expected: Rows = serde_json::from_value(witness["rows"].clone()).unwrap();
        let was_current = matches!(
            cut,
            "recovery-after-current"
                | "recovery-current-after-rename"
                | "recovery-current-after-sync"
        );
        let was_selected = !matches!(cut, "recovery-pinned" | "recovery-partial");
        assert_eq!(before.episodes.consumed, if was_selected { 2 } else { 1 });
        let pre_state = ProjectionLifecycle::open(root.path()).unwrap().read();
        assert_eq!(
            pre_state,
            if was_current {
                ControlState::Current(before.clone())
            } else {
                ControlState::Intent(before.clone())
            }
        );
        let profile = GenerationStore::open(Some(root.path()))
            .unwrap()
            .read_search_current()
            .unwrap();
        let path = match profile {
            CurrentProfile::Current(digest) => root
                .path()
                .join("search-families")
                .join(digest)
                .join("search/search.sqlite"),
            CurrentProfile::Absent => database(root.path()),
            state => panic!("{state:?}"),
        };
        let local: i64 = Connection::open(path)
            .unwrap()
            .query_row(
                "SELECT checkpoint_commit_seq FROM projection_checkpoint",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let ack: i64 = Connection::open(root.path().join("kernel/kernel.sqlite"))
            .unwrap()
            .query_row(
                "SELECT checkpoint_commit_seq FROM outbox_consumers WHERE consumer_id=?1",
                [CONSUMER],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            (local, ack),
            (
                before.recovery_target.unwrap().commit_seq,
                before.recovery_target.unwrap().commit_seq
            )
        );
        for reopen in 0..2 {
            let corpus = Corpus::open(root.path());
            let config = spec(root.path());
            let gate = home_gate(root.path(), &config);
            let mut selection = selector(root.path());
            selection
                .reopen(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                .unwrap();
            assert_eq!(
                selection
                    .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                    .is_ok(),
                was_selected || reopen == 1
            );
            let writes = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let count = writes.clone();
            selection = selection.with_recovery_write_barrier_for_test(move |_| {
                count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
            let record_bytes =
                std::fs::read(root.path().join("search-lifecycle/intent.json")).unwrap();
            let ack_before = consumer_progress(root.path(), CONSUMER);
            finish(&mut selection, &corpus, &gate, &config);
            if was_current || reopen == 1 {
                assert_eq!(writes.load(std::sync::atomic::Ordering::Relaxed), 0);
                assert_eq!(
                    std::fs::read(root.path().join("search-lifecycle/intent.json")).unwrap(),
                    record_bytes
                );
                assert_eq!(consumer_progress(root.path(), CONSUMER), ack_before);
            }
            let done = current(root.path());
            assert_eq!(done.recovery_target, before.recovery_target, "{cut}");
            assert_eq!(done.authorization_ref, before.authorization_ref);
            assert_eq!(done.attempt_id, before.attempt_id);
            assert_eq!(done.recorded_at, before.recorded_at);
            assert_eq!(done.episodes.deadline, before.episodes.deadline);
            assert_eq!(done.episodes.allowance, before.episodes.allowance);
            assert_eq!(
                done.episodes.consumed,
                if was_current { 2 } else { 3 },
                "{cut}"
            );
            let reader = selection
                .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                .unwrap();
            assert_eq!(observe(&reader).rows, expected);
            assert_eq!(observe(&reader).pending, expected_pending(&expected));
            assert_eq!(
                corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
                done.recovery_target.map(|t| t.commit_seq)
            );
            assert!(done.replacement_capture.is_none());
            assert!(!database(root.path()).exists());
        }
    }
}

#[test]
fn interrupted_export_and_same_lineage_restore_complete_from_fresh_authority() {
    for cut in [
        "before-commit",
        "after-commit",
        "before-ack",
        "after-ack",
        "before-stage",
        "after-stage",
        "down-restore",
    ] {
        let root = tempfile::tempdir().unwrap();
        let observations = kill_child_at(root.path(), cut);
        let original = control(root.path());
        let target = original.recovery_target.unwrap().commit_seq;
        let mut expected: Rows = serde_json::from_value(
            observations["WITNESS"][if cut == "down-restore" {
                "before"
            } else {
                "after"
            }]
            .clone(),
        )
        .unwrap();
        if cut == "down-restore" {
            let corpus = Corpus::open(root.path());
            let backup: std::path::PathBuf =
                serde_json::from_value(observations["BACKUP"].clone()).unwrap();
            corpus.kernel.restore(backup).unwrap();
            let object = corpus.publish("restored-only", "fresh restored bytes");
            expected.insert(
                object,
                (
                    "messages".to_owned(),
                    b"fresh restored bytes".to_vec(),
                    None,
                ),
            );
            assert!(corpus.tip() <= target);
            for n in corpus.tip()..target {
                corpus
                    .kernel
                    .commit(intent(&format!("restore-pad-{n}")), |_| Ok(String::new()))
                    .unwrap();
            }
            assert_eq!(corpus.tip(), target);
        }
        expected.retain(|_, (_, _, dead)| dead.is_none());
        for _ in 0..2 {
            let corpus = Corpus::open(root.path());
            let config = spec(root.path());
            let gate = home_gate(root.path(), &config);
            let mut selection = selector(root.path());
            finish(&mut selection, &corpus, &gate, &config);
            let reader = selection
                .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                .unwrap();
            assert_eq!(observe(&reader).rows, expected, "{cut}");
            assert_eq!(observe(&reader).pending, expected_pending(&expected));
            let done = current(root.path());
            assert_eq!(done.episodes.allowance, original.episodes.allowance);
            assert_eq!(done.episodes.deadline, original.episodes.deadline);
            assert_eq!(done.episodes.consumed, 3);
            assert_eq!(done.recovery_target, original.recovery_target);
            assert_eq!(
                reader
                    .coverage(&budget(Duration::from_secs(10)))
                    .unwrap()
                    .checkpoint
                    .snapshot_commit_seq,
                target
            );
        }
    }
}

/// A predecessor still registered behind a tip past the fixed target is retired at that tip, not at the fixed target. The completion slice moves the target forward to the tip under its own episode, catches the selected family up, and retires the predecessor at the recertified target: the row published after selection is served, both consumers stand at the tip, and the record keeps its attempt, allowance, and deadline.
#[test]
fn an_advancing_tip_recertifies_the_target_and_retires_the_predecessor_at_it() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "bytes");
    let mut config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let fixed = select_next(root.path(), &corpus, &gate, &mut selection, &mut config);
    let moved = corpus.publish("moving-tip", "reaches the selected family");
    let tip = corpus.tip();
    assert!(tip > fixed.recovery_target.unwrap().commit_seq);
    let mut events = Vec::new();
    let progress = selection
        .recover_slice(
            &corpus.kernel,
            &gate,
            &config,
            &budget(Duration::from_secs(20)),
            &mut |event| {
                // `Recertified` reports a recorded target: the record names it when the observer runs.
                if let RecoveryEvent::Recertified { target } = event {
                    assert_eq!(
                        control(root.path()).recovery_target,
                        Some(RecoveryTarget { commit_seq: target })
                    );
                }
                events.push(event);
            },
        )
        .unwrap();
    assert_eq!(progress, RecoveryProgress::Current);
    assert!(events.contains(&RecoveryEvent::Recertified { target: tip }));
    let done = current(root.path());
    assert_eq!(
        done.recovery_target,
        Some(RecoveryTarget { commit_seq: tip })
    );
    assert_eq!(done.episodes.consumed, fixed.episodes.consumed + 1);
    assert_eq!(
        (
            done.attempt_id.as_str(),
            done.episodes.allowance,
            done.episodes.deadline
        ),
        (
            fixed.attempt_id.as_str(),
            fixed.episodes.allowance,
            fixed.episodes.deadline
        )
    );
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        None
    );
    assert_eq!(
        corpus
            .kernel
            .outbox_consumer_checkpoint("next-consumer")
            .unwrap(),
        Some(tip)
    );
    let reader = selection
        .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
        .unwrap();
    let observed = observe(&reader);
    assert!(observed.rows.contains_key(&moved), "{observed:?}");
    assert_eq!(observed.checkpoint, tip);
}

/// A sweep runs at each write of the control record inside a construction, and each ends one more message of 31 days ago:
/// ahead of the snapshot, and then, while the construction's own source hold names the message, behind the snapshot and
/// ahead of the target, and behind the target. The build
/// is selected and reaches Current, the next episode catches the family up with what ended behind the target and with no
/// refusal, and a reopened selection validates it and serves no ended message as live. It rejects a sweep that takes the
/// row or the file that a construction still has to read.
#[test]
fn a_sweep_at_each_write_of_a_construction_leaves_a_whole_family() {
    // More than the construction has writes: the rest end behind it.
    const MESSAGES: i64 = 20;
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    let base = corpus.publish("base", "base bytes");
    let oldest = now() - HARNESS_CAPTURE_RETENTION_MS - fixtures::DAY_MS;
    let session = SessionIdentity {
        project_id: fixtures::PROJECT.to_owned(),
        harness: Harness::OpenCode,
        session_id: "ses-overdue".to_owned(),
    };
    let publisher = SourcePublisher {
        kernel: &corpus.kernel,
        domain_id: "domain",
        scope_id: Some(fixtures::SCOPE),
        egress: kernel::ProviderEgress::LocalOnly,
        sensitivity: kernel::Sensitivity::Normal,
    };
    let overdue: Vec<String> = (0..MESSAGES)
        .map(|nth| {
            let message = serde_json::json!({
                "info": {"id": format!("msg-{nth}"), "sessionID": "ses-overdue", "role": "user",
                         "time": {"created": 100}},
                "parts": [{"type": "text", "text": format!("overdue {nth}")}],
            });
            let unit = opencode_units(&session, &message).unwrap().remove(0);
            publisher.publish(&unit, oldest + nth).unwrap().object_id
        })
        .collect();
    let config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);

    let (sweeper, writes) = (Arc::clone(&corpus.kernel), Arc::new(AtomicI64::new(0)));
    let barriers = Arc::clone(&writes);
    let candidate = ReplacementBuilder::open(root.path(), &corpus.kernel, &gate, config.clone())
        .unwrap()
        .with_lifecycle_write_barrier_for_test(move |_| {
            let nth = writes.fetch_add(1, Ordering::SeqCst);
            let due = oldest + nth + HARNESS_CAPTURE_RETENTION_MS;
            let swept = sweeper.expire_harness_captures(due).unwrap();
            assert_eq!((swept.retired, swept.retained), (1, 0), "at write {nth}");
        })
        .build(&budget(Duration::from_secs(30)), &mut |_| {})
        .unwrap();
    let barriers = barriers.load(Ordering::SeqCst);
    let built = candidate.staged().verification.clone();
    let (_, states) = corpus.kernel.object_states(&overdue).unwrap();
    let ends = states
        .iter()
        .filter_map(|state| state.as_ref().unwrap().object.invalidated_commit_seq);
    let (within, behind): (Vec<i64>, Vec<i64>) =
        ends.partition(|end| *end <= built.checkpoint_commit_seq);
    assert!(within.iter().any(|end| *end > built.snapshot_commit_seq));
    assert!(!behind.is_empty(), "a sweep behind the target");
    // The construction's hold, which lives past each sweep's time, names every message that ended behind its snapshot.
    let capture = control(root.path()).replacement_capture.unwrap();
    let under_hold = within.iter().chain(&behind);
    let under_hold = under_hold.filter(|end| **end > built.snapshot_commit_seq);
    let named = "SELECT COUNT(*) FROM capture_pins p JOIN capture_pin_refs r USING(capture_pin_id)
                 JOIN evidence_meta e USING(evidence_id)
                 WHERE p.capture_pin_id=?1 AND p.pin_kind='source_hold' AND e.retention_class=?2
                   AND COALESCE(r.released_at,p.released_at,p.purge_degraded_at) IS NULL
                   AND p.expires_at>?3 AND e.invalidated_commit_seq>?4";
    let last_due = oldest + barriers + HARNESS_CAPTURE_RETENTION_MS;
    let of = (
        &capture.hold_id,
        kernel::HARNESS_CAPTURE_RETENTION_CLASS,
        last_due,
        built.snapshot_commit_seq,
    );
    let named = Connection::open(root.path().join("kernel/kernel.sqlite"))
        .unwrap()
        .query_row(named, of, |row| row.get::<_, i64>(0));
    assert_eq!(named, Ok(under_hold.count() as i64));
    let rest = corpus.kernel.expire_harness_captures(now()).unwrap();
    assert_eq!(
        (rest.retired as i64, rest.retained),
        (MESSAGES - barriers, 0)
    );

    let mut selection = selector(root.path());
    selection.select(candidate, &mut |_| Ok(())).unwrap();
    finish(&mut selection, &corpus, &gate, &config);
    let pin = |selection: &SearchSelection| {
        let pinned = selection.pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)));
        pinned.unwrap()
    };
    let reader = pin(&selection);
    let consumer = CatchUpConsumer {
        binding: kernel::SourceHoldBinding {
            consumer_id: CONSUMER.to_owned(),
            lease_epoch: capture.lease_epoch,
            source_policy_version: capture.source_policy_version.clone(),
        },
        hold_id: capture.hold_id.clone(),
        kernel_incarnation_id: config.identity.kernel_incarnation_id.clone(),
        generation_id: Some(config.generation.generation_id.clone()),
    };
    let episode = SearchCatchUp::new(&corpus.kernel, reader.projection())
        .run_episode(&consumer, &config.episode, now(), &mut |_| {})
        .unwrap();
    assert_eq!(episode.end, EpisodeEnd::ReachedTarget);
    assert_eq!(episode.target, corpus.tip());
    drop((reader, selection));

    let reopened = selector(root.path());
    reopened
        .reopen(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
        .unwrap();
    let observed = observe(&pin(&reopened));
    assert_eq!(observed.checkpoint, corpus.tip());
    let live = observed.rows.iter().filter(|(_, row)| row.2.is_none());
    assert_eq!(live.map(|(object, _)| object).collect::<Vec<_>>(), [&base]);
}

/// A commit that lands after the predecessor's acknowledgement is covered by the deregistering commit: `Envelope::retire_outbox_consumer` acknowledges the predecessor through the tip it finds and deregisters it in the same transaction. The slice completes with the recorded target and the receipt at the commit the selected family applied; the replacement's consumer still owes the later commit, which the Current family catches up to afterwards.
#[test]
fn a_tip_that_moves_during_retirement_completes_in_the_same_slice() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "bytes");
    let mut config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let fixed = select_next(root.path(), &corpus, &gate, &mut selection, &mut config);
    corpus.publish("first-move", "recertified");
    let first = corpus.tip();
    let mut moved_during_retirement = None;
    let mut events = Vec::new();
    let progress = selection
        .recover_slice(
            &corpus.kernel,
            &gate,
            &config,
            &budget(Duration::from_secs(20)),
            &mut |event| {
                if event
                    == RecoveryEvent::Retirement(
                        daemon::search_replacement::selection::retirement::RetirementEvent::Acknowledged,
                    )
                    && moved_during_retirement.is_none()
                {
                    moved_during_retirement =
                        Some(corpus.publish("second-move", "lands after the acknowledgement"));
                }
                events.push(event);
            },
        )
        .unwrap();
    assert_eq!(progress, RecoveryProgress::Current);
    assert!(
        events.contains(&RecoveryEvent::Recertified { target: first }),
        "{events:?}"
    );
    let second_object =
        moved_during_retirement.expect("the retirement acknowledged the predecessor");
    let second = corpus.tip();
    assert!(second > first);
    let done = current(root.path());
    assert_eq!(
        done.recovery_target,
        Some(RecoveryTarget { commit_seq: first }),
        "the recorded target stays at the commit the family applied"
    );
    assert_eq!(done.episodes.consumed, fixed.episodes.consumed + 1);
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        None,
        "the predecessor is deregistered past the commit it never read"
    );
    assert_eq!(certified_through(root.path(), CONSUMER), first);
    assert_eq!(
        corpus
            .kernel
            .outbox_consumer_checkpoint("next-consumer")
            .unwrap(),
        Some(first),
        "the replacement's consumer still owes the commit after its target"
    );
    let reader = selection
        .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
        .unwrap();
    let observed = observe(&reader);
    assert!(!observed.rows.contains_key(&second_object), "{observed:?}");
    assert_eq!(observed.checkpoint, first);
    let receipts: Vec<i64> = reader
        .read(&budget(Duration::from_secs(10)), |conn| {
            conn.prepare("SELECT through_commit_seq FROM retirement_receipts")?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()
                .map_err(retrieval::ProjectionError::from)
        })
        .unwrap();
    assert_eq!(receipts, vec![first]);
}

/// The `certified_through` the kernel's deregistration audit records for `consumer`: the commit the owner certified the consumer's disposal through, as distinct from the tip it was acknowledged at.
fn certified_through(root: &Path, consumer: &str) -> i64 {
    rusqlite::Connection::open_with_flags(
        root.join("kernel").join("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
    .query_row(
        "SELECT json_extract(CAST(payload AS TEXT), '$.audit.certified_through') FROM change_event
         WHERE change_kind='consumer_deregister' AND object_id=?1",
        [consumer],
        |row| row.get(0),
    )
    .unwrap()
}

/// A slice cancelled before its catch-up leaves the record's target at the commit the selected family applied. The next completion slice catches the family up, recertifies the tip, and completes. A disable at that point certifies the predecessor only through the recorded target, the commit the family applied; the deregistering commit acknowledges it through the tip and records that certified commit. The disabled family's own consumer, left at that commit behind the tip, keeps its deregistration pending.
#[tokio::test]
async fn an_interrupted_recertification_resumes_or_retires_only_what_the_family_applied() {
    for next in ["resume", "disable"] {
        let root = tempfile::tempdir().unwrap();
        let corpus = Corpus::open(root.path());
        corpus.seed();
        corpus.publish("base", "bytes");
        let mut config = spec(root.path());
        let gate = home_gate(root.path(), &config);
        record(root.path(), &gate, None, &config.identity);
        let mut selection = selector(root.path());
        finish(&mut selection, &corpus, &gate, &config);
        let fixed = select_next(root.path(), &corpus, &gate, &mut selection, &mut config);
        let seed_target = fixed.recovery_target.unwrap().commit_seq;
        let moved = corpus.publish("moving-tip", "ahead of the selected family");
        let tip = corpus.tip();
        let slice = budget(Duration::from_secs(20));
        let interrupted =
            selection.recover_slice(&corpus.kernel, &gate, &config, &slice, &mut |event| {
                if event == (RecoveryEvent::BeforeCatchUp { target: tip }) {
                    slice.cancel();
                }
            });
        assert!(interrupted.is_err(), "{next}: {interrupted:?}");
        assert_eq!(
            control(root.path()).recovery_target,
            fixed.recovery_target,
            "{next}: the target moves only after the family applied it"
        );
        if next == "resume" {
            let mut events = Vec::new();
            let progress = selection
                .recover_slice(
                    &corpus.kernel,
                    &gate,
                    &config,
                    &budget(Duration::from_secs(20)),
                    &mut |event| events.push(event),
                )
                .unwrap();
            assert_eq!(progress, RecoveryProgress::Current);
            assert!(
                events.contains(&RecoveryEvent::Recertified { target: tip }),
                "{events:?}"
            );
            assert_eq!(
                current(root.path()).recovery_target,
                Some(RecoveryTarget { commit_seq: tip })
            );
            assert_eq!(
                corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
                None
            );
            let reader = selection
                .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                .unwrap();
            assert!(observe(&reader).rows.contains_key(&moved));
        } else {
            gate.install(disable::cleanup_evaluator(root.path()));
            selection.begin_disable(&gate, &mut |_| {}).unwrap();
            use daemon::search_replacement::selection::disable::DisableEvent;
            use daemon::search_replacement::selection::retirement::RetirementEvent;
            let mut acknowledged_through = None;
            let mut events = Vec::new();
            let pending = selection
                .reconcile_disabled(
                    &corpus.kernel,
                    &gate,
                    &config,
                    &budget(Duration::from_secs(20)),
                    &mut |event| {
                        if event == DisableEvent::Retirement(RetirementEvent::Acknowledged) {
                            acknowledged_through =
                                Some(corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap());
                        }
                        events.push(event);
                    },
                )
                .await;
            assert_eq!(
                acknowledged_through,
                Some(Some(seed_target)),
                "the predecessor is acknowledged through the commit the family applied"
            );
            assert_eq!(
                corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
                None,
                "the predecessor's deregistration acknowledges it through the tip"
            );
            assert_eq!(
                certified_through(root.path(), CONSUMER),
                seed_target,
                "the deregistration certifies only the commit the family applied"
            );
            // The disabled family's own consumer stands at the applied commit, behind the tip, so its deregistration waits.
            assert!(
                matches!(
                    pending,
                    Err(BuildError::Kernel(kernel::KernelError::ConsumerPending))
                ),
                "{pending:?}"
            );
            assert!(
                events.contains(&DisableEvent::BeforeDeregister),
                "{events:?}"
            );
            assert!(!events.contains(&DisableEvent::Deregistered), "{events:?}");
            assert_eq!(
                corpus
                    .kernel
                    .outbox_consumer_checkpoint("next-consumer")
                    .unwrap(),
                Some(seed_target)
            );
        }
    }
}

/// A restart completes recovery interrupted at recertification when the tip stays fixed. If the selected family trails the tip at restart, its hold belongs to the earlier lease, so the slice retires the predecessor through the commit the family applied instead of catching up: the record keeps that target, the predecessor is deregistered through the tip, and the Current family is left to catch up or rebuild.
#[test]
fn a_restart_never_strands_a_recertified_target_the_family_cannot_reach() {
    for case in ["interrupted", "trailing"] {
        let root = tempfile::tempdir().unwrap();
        let corpus = Corpus::open(root.path());
        corpus.seed();
        corpus.publish("base", "bytes");
        let mut config = spec(root.path());
        let gate = home_gate(root.path(), &config);
        record(root.path(), &gate, None, &config.identity);
        let mut selection = selector(root.path());
        finish(&mut selection, &corpus, &gate, &config);
        let fixed = select_next(root.path(), &corpus, &gate, &mut selection, &mut config);
        let moved = corpus.publish("moving-tip", "published before the restart");
        let tip = corpus.tip();
        if case == "interrupted" {
            let slice = budget(Duration::from_secs(20));
            let interrupted =
                selection.recover_slice(&corpus.kernel, &gate, &config, &slice, &mut |event| {
                    if matches!(event, RecoveryEvent::Recertified { .. }) {
                        slice.cancel();
                    }
                });
            assert!(interrupted.is_err(), "{case}: {interrupted:?}");
        }
        drop(selection);
        drop(corpus);

        let corpus = Corpus::open(root.path());
        let gate = home_gate(root.path(), &config);
        let mut selection = selector(root.path());
        let mut events = Vec::new();
        let result = selection.recover_slice(
            &corpus.kernel,
            &gate,
            &config,
            &budget(Duration::from_secs(20)),
            &mut |event| events.push(event),
        );
        if case == "interrupted" {
            assert_eq!(
                result.unwrap_or_else(|error| panic!("{case}: {error:?}")),
                RecoveryProgress::Current
            );
            assert_eq!(
                current(root.path()).recovery_target,
                Some(RecoveryTarget { commit_seq: tip })
            );
            assert_eq!(
                corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
                None
            );
            let reader = selection
                .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                .unwrap();
            assert!(observe(&reader).rows.contains_key(&moved));
        } else {
            assert_eq!(
                result.unwrap_or_else(|error| panic!("{case}: {error:?}")),
                RecoveryProgress::Current
            );
            assert!(
                events.contains(&RecoveryEvent::BeforeCatchUp { target: tip }),
                "{case}: {events:?}"
            );
            assert!(
                !events
                    .iter()
                    .any(|event| matches!(event, RecoveryEvent::Recertified { .. })),
                "{case}: {events:?}"
            );
            let done = current(root.path());
            assert_eq!(
                done.recovery_target, fixed.recovery_target,
                "the record keeps the target the selected family applied"
            );
            assert_eq!(done.episodes.consumed, fixed.episodes.consumed + 1);
            assert_eq!(
                corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
                None,
                "the predecessor is deregistered through the tip"
            );
            assert_eq!(
                corpus
                    .kernel
                    .outbox_consumer_checkpoint("next-consumer")
                    .unwrap(),
                Some(fixed.recovery_target.unwrap().commit_seq),
                "the replacement's consumer still owes the commit it has not applied"
            );
            let reader = selection
                .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                .unwrap();
            assert!(!observe(&reader).rows.contains_key(&moved), "{case}");
        }
    }
}

/// A completion slice whose predecessor has retired and whose next step publishes Current, with the selected family's database path.
fn retired_before_current(
    root: &Path,
) -> (
    Corpus,
    HookGate,
    SearchSelection,
    ReplacementSpec,
    std::path::PathBuf,
) {
    let corpus = Corpus::open(root);
    corpus.seed();
    corpus.publish("base", "bytes");
    let mut config = spec(root);
    let gate = home_gate(root, &config);
    record(root, &gate, None, &config.identity);
    let mut selection = selector(root);
    finish(&mut selection, &corpus, &gate, &config);
    select_next(root, &corpus, &gate, &mut selection, &mut config);
    let path = selection
        .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
        .unwrap()
        .projection()
        .path()
        .to_owned();
    (corpus, gate, selection, config, path)
}

/// The check before Current reuses the validation made before retirement only while the receipt transaction is the family's one change since. A commit from another connection after retirement changes a row the kernel inventory names, and the slice refuses to publish it.
#[test]
fn a_family_changed_after_retirement_is_validated_again_before_current() {
    let root = tempfile::tempdir().unwrap();
    let (corpus, gate, mut selection, config, path) = retired_before_current(root.path());
    let mut retired = false;
    let result = selection.recover_slice(
        &corpus.kernel,
        &gate,
        &config,
        &budget(Duration::from_secs(20)),
        &mut |event| {
            retired |= matches!(event, RecoveryEvent::Retirement(_));
            if event == RecoveryEvent::BeforeCurrent {
                Connection::open(&path)
                    .unwrap()
                    .execute(
                        "UPDATE occurrences SET source_object_id=source_object_id||'-changed'",
                        [],
                    )
                    .unwrap();
            }
        },
    );
    assert!(retired);
    assert!(result.is_err());
    assert!(matches!(
        ProjectionLifecycle::open(root.path()).unwrap().read(),
        ControlState::Intent(_)
    ));
}

/// A pending job's episode that ends after the validation before retirement is refused before Current, as a full validation at that moment refuses it, although no commit reached the family.
#[test]
fn an_episode_deadline_passing_after_retirement_is_refused_before_current() {
    let root = tempfile::tempdir().unwrap();
    let (corpus, gate, mut selection, config, path) = retired_before_current(root.path());
    let conn = Connection::open(&path).unwrap();
    let job: String = conn
        .query_row(
            "SELECT job_id FROM embedding_jobs WHERE state='pending' LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let deadline = now() + 1_000;
    conn.execute(
        "UPDATE embedding_jobs SET episode_id=?1,episode_allowance=1,episode_deadline=?2 WHERE job_id=?3",
        rusqlite::params![retrieval::dispatch::first_episode_id(&job), deadline, job],
    )
    .unwrap();
    drop(conn);
    let result = selection.recover_slice(
        &corpus.kernel,
        &gate,
        &config,
        &budget(Duration::from_secs(20)),
        &mut |event| {
            if event == RecoveryEvent::BeforeCurrent {
                std::thread::sleep(Duration::from_millis(
                    u64::try_from(deadline + 50 - now()).unwrap_or(0),
                ));
            }
        },
    );
    assert!(
        matches!(
            &result,
            Err(RecoveryFailure::Blocked(BuildError::Projection(_)))
        ),
        "{result:?}"
    );
    assert!(matches!(
        ProjectionLifecycle::open(root.path()).unwrap().read(),
        ControlState::Intent(_)
    ));
}

/// Recertification spends the attempt's episode, so a selected family that keeps trailing a tip its slices stop short of leaves the record blocked once its allowance is spent rather than retrying without bound. Every stopped slice leaves the recorded target at the commit the family applied.
#[test]
fn recertification_stops_when_the_allowance_is_spent() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "bytes");
    let mut config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let fixed = select_next(root.path(), &corpus, &gate, &mut selection, &mut config);
    corpus.publish("outrun-0", "ahead of the selected family");
    let mut slices = 0;
    let refused = loop {
        let key = format!("outrun-{}", slices + 1);
        let slice = budget(Duration::from_secs(20));
        let result =
            selection.recover_slice(&corpus.kernel, &gate, &config, &slice, &mut |event| {
                if matches!(event, RecoveryEvent::BeforeCatchUp { .. }) {
                    corpus.publish(&key, "lands before the catch-up is stopped");
                    slice.cancel();
                }
            });
        slices += 1;
        match result {
            Err(RecoveryFailure::Blocked(BuildError::Intent(
                daemon::projection_lifecycle::IntentRefusal::AllowanceExhausted,
            ))) => break slices,
            Err(RecoveryFailure::Blocked(BuildError::Expired)) => {}
            other => panic!("slice {slices}: {other:?}"),
        }
        assert_eq!(
            control(root.path()).recovery_target,
            fixed.recovery_target,
            "slice {slices}: the target moves only after the family applied it"
        );
        assert!(slices <= 4, "the allowance did not bound recertification");
    };
    let left = fixed.episodes.allowance - fixed.episodes.consumed;
    assert_eq!(refused, usize::try_from(left).unwrap() + 1);
    let blocked = control(root.path());
    assert_eq!(blocked.episodes.consumed, blocked.episodes.allowance);
    assert_eq!(blocked.recovery_target, fixed.recovery_target);
    assert!(
        corpus
            .kernel
            .outbox_consumer_checkpoint(CONSUMER)
            .unwrap()
            .is_some()
    );
}

#[test]
fn positive_lag_five_class_ledger_requires_the_next_scheduled_slice() {
    let root = tempfile::tempdir().unwrap();
    let mut source = source_fixture::Fixture::open();
    let corpus = Corpus {
        kernel: source.store.clone(),
    };
    let incarnation = corpus
        .kernel
        .database_incarnation_id_within_budget(&budget(Duration::from_secs(10)))
        .unwrap();
    let config = spec_with_identity(identity(&incarnation));
    for class in CLASSES {
        let text = format!("  {class}\r\n\tλ\0exact ");
        if class == "raw_tool_spans" {
            let evidence = source.retain("raw", &text);
            source.publish_span(
                class,
                class,
                1,
                &text,
                Some((2, text.len() as u64 - 1)),
                evidence,
            );
        } else {
            source.publish(class, class, 1, &text);
        }
    }
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let original = control(root.path());
    let mut selection =
        SearchSelection::new(root.path(), config.identity.clone(), coverage_bounds());
    let mut snapshot = None;
    let mut target = None;
    let mut acknowledgements = Vec::new();
    let grant = budget(Duration::from_secs(20));
    assert_eq!(
        selection
            .recover_slice(&corpus.kernel, &gate, &config, &grant, &mut |event| {
                match event {
                    RecoveryEvent::Build(BuildEvent::Captured { snapshot: s, .. }) => {
                        snapshot = Some(s);
                        let object = source
                            .live_entry("canonical_claims", "canonical_claims")
                            .object_id
                            .clone();
                        source.retire(&object);
                        source.publish("messages", "messages", 2, "revised message");
                        for class in CLASSES {
                            source.publish(
                                class,
                                &format!("late-{class}"),
                                1,
                                &format!("late {class}\r\n"),
                            );
                        }
                    }
                    RecoveryEvent::Build(BuildEvent::TargetFixed(t)) => target = Some(t),
                    RecoveryEvent::Build(BuildEvent::CatchUp(EpisodeEvent::Acknowledged {
                        through,
                    })) => acknowledgements.push(through),
                    _ => {}
                }
            })
            .unwrap(),
        RecoveryProgress::Selected
    );
    assert!(target.unwrap() > snapshot.unwrap());
    assert_eq!(acknowledgements.last().copied(), target);
    assert!(matches!(
        ProjectionLifecycle::open(root.path()).unwrap().read(),
        ControlState::Intent(_)
    ));
    let withheld = control(root.path());
    selection.reopen(&corpus.kernel, &gate, &grant).unwrap();
    assert!(selection.pin(&corpus.kernel, &gate, &grant).is_ok());
    assert!(!grant.is_exhausted());
    assert_eq!(control(root.path()), withheld);
    assert_eq!(withheld.episodes.consumed, 1);
    assert!(matches!(
        ProjectionLifecycle::open(root.path()).unwrap().read(),
        ControlState::Intent(_)
    ));
    assert_eq!(
        selection
            .recover_slice(&corpus.kernel, &gate, &config, &grant, &mut |_| {})
            .unwrap(),
        RecoveryProgress::Current
    );
    let done = current(root.path());
    assert_eq!(done.recovery_target.unwrap().commit_seq, target.unwrap());
    assert_eq!(done.episodes.consumed, 2);
    assert_eq!(done.episodes.allowance, original.episodes.allowance);
    assert_eq!(done.episodes.deadline, original.episodes.deadline);
    assert!(!database(root.path()).exists());
    assert!(done.replacement_capture.is_none());
    let reader = selection.pin(&corpus.kernel, &gate, &grant).unwrap();
    let expected: Rows = source
        .ledger
        .iter()
        .map(|(object, row)| {
            (
                object.clone(),
                (
                    row.class.clone(),
                    row.selected_text().as_bytes().to_vec(),
                    row.invalidated,
                ),
            )
        })
        .collect();
    assert_eq!(observe(&reader).rows, expected);
    assert_eq!(observe(&reader).pending, expected_pending(&expected));
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        target
    );
    reader.read(&grant, |conn| {
        for row in source.ledger.values() {
            let stored = conn.query_row("SELECT revision,span_start,span_end FROM occurrences WHERE source_object_id=?1", [&row.object_id], |r|
                Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?, r.get::<_, Option<i64>>(2)?)))?;
            assert_eq!(stored, (row.revision, row.span.map(|s| s.0 as i64), row.span.map(|s| s.1 as i64)));
        }
        assert_eq!(conn.query_row("SELECT count(*) FROM occurrence_vectors", [], |r| r.get::<_, i64>(0))?, 0);
        assert_eq!(conn.query_row("SELECT generation_id FROM vector_generations", [], |r| r.get::<_, String>(0))?, config.generation.generation_id);
        assert_eq!(conn.query_row("SELECT count(*) FROM embedding_jobs WHERE state='pending' AND generation_id<>?1", [&config.generation.generation_id], |r| r.get::<_, i64>(0))?, 0);
        Ok(())
    }).unwrap();
}

#[test]
fn restart_pending_and_pinned_candidate_recover_without_resetting_the_envelope() {
    for pinned in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let corpus = Corpus::open(root.path());
        corpus.seed();
        let object = corpus.publish("base", "bytes stay exact");
        let config = spec(root.path());
        let gate = home_gate(root.path(), &config);
        record(root.path(), &gate, None, &config.identity);
        if pinned {
            let candidate =
                ReplacementBuilder::open(root.path(), &corpus.kernel, &gate, config.clone())
                    .unwrap()
                    .build(&budget(Duration::from_secs(20)), &mut |_| {})
                    .unwrap();
            drop(candidate);
        } else {
            let mut selection = selector(root.path());
            assert_eq!(
                selection
                    .recover_slice(
                        &corpus.kernel,
                        &gate,
                        &config,
                        &budget(Duration::from_secs(20)),
                        &mut |_| {}
                    )
                    .unwrap(),
                RecoveryProgress::Selected
            );
        }
        let before = control(root.path());
        drop(corpus);
        for _ in 0..2 {
            let corpus = Corpus::open(root.path());
            let gate = home_gate(root.path(), &config);
            let mut selection = selector(root.path());
            finish(&mut selection, &corpus, &gate, &config);
            let done = current(root.path());
            assert_eq!(done.recovery_target, before.recovery_target);
            assert_eq!(done.episodes.allowance, before.episodes.allowance);
            assert_eq!(done.episodes.deadline, before.episodes.deadline);
            assert_eq!(done.authorization_ref, before.authorization_ref);
            assert!(done.episodes.consumed <= done.episodes.allowance);
            let reader = selection
                .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
                .unwrap();
            assert_eq!(observe(&reader).pending, vec![object.clone()]);
            assert_eq!(observe(&reader).rows[&object].1, b"bytes stay exact");
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn current_keeps_dispatched_vectors_and_remaining_pending_across_restart() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    let first = corpus.publish("first", "first exact input");
    let second = corpus.publish("second", "second exact input");
    let config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    let grant = budget(Duration::from_secs(20));
    assert_eq!(
        selection
            .recover_slice(&corpus.kernel, &gate, &config, &grant, &mut |_| {})
            .unwrap(),
        RecoveryProgress::Selected
    );
    let reader = selection.pin(&corpus.kernel, &gate, &grant).unwrap();
    let engine = fixtures::TestEngine::new();
    let local_embeddings = fixtures::component(
        &engine,
        host_runtime::local_embeddings::LocalEmbeddingsLimits::default(),
    );
    let mut bounds = fixtures::bounds();
    bounds.max_jobs = NonZeroUsize::MIN;
    bounds.grant = fixtures::grant(3, now() + 20_000);
    let project = kernel::ProjectScope::new(fixtures::PROJECT).unwrap();
    let mut dispatcher = daemon::embedding_dispatch::EmbeddingDispatcher::new(
        &corpus.kernel,
        reader.projection(),
        &local_embeddings,
    );
    let end = dispatcher
        .run_pass(
            fixtures::eligibility(&project),
            &bounds,
            &grant,
            now(),
            &mut |_| {},
        )
        .unwrap();
    assert!(end.is_none(), "{end:?}");
    assert_eq!(engine.calls(), 1);
    drop(dispatcher);
    drop(reader);
    finish(&mut selection, &corpus, &gate, &config);
    drop(selection);
    drop(corpus);
    for _ in 0..2 {
        let corpus = Corpus::open(root.path());
        let gate = home_gate(root.path(), &config);
        let mut selection = selector(root.path());
        finish(&mut selection, &corpus, &gate, &config);
        let reader = selection.pin(&corpus.kernel, &gate, &grant).unwrap();
        let report = reader.coverage(&grant).unwrap();
        let messages = report.class(kernel::source_identity::OccurrenceClass::Messages);
        assert_eq!(
            (
                messages.lexical,
                messages.valid_vectors,
                messages.missing,
                messages.pending
            ),
            (2, 1, 1, 1)
        );
        reader.read(&grant, |conn| {
            let (object, generation, vector): (String, String, Vec<u8>) = conn.query_row("SELECT o.source_object_id,v.generation_id,v.vector FROM occurrence_vectors v JOIN occurrences o USING(occurrence_id)", [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
            let text = if object == first { "first exact input" } else { assert_eq!(object, second); "second exact input" };
            assert_eq!(generation, config.generation.generation_id);
            assert_eq!(vector, retrieval::vectors::encode(&fixtures::TestEngine::vector_for(text)));
            assert_eq!(conn.query_row("SELECT count(*) FROM embedding_jobs WHERE state='pending' AND generation_id=?1", [&generation], |r| r.get::<_,i64>(0))?, 1);
            Ok(())
        }).unwrap();
    }
}

#[tokio::test]
async fn explicit_recovery_bootstraps_deregistered_and_pending_disabled_consumers() {
    for (deregister, completed) in [(false, false), (false, true), (true, false), (true, true)] {
        let root = tempfile::tempdir().unwrap();
        let corpus = Corpus::open(root.path());
        corpus.seed();
        let object = corpus.publish("base", "canonical truth");
        let mut config = spec(root.path());
        let gate = home_gate(root.path(), &config);
        record(root.path(), &gate, None, &config.identity);
        let mut selection = selector(root.path());
        assert_eq!(
            selection
                .recover_slice(
                    &corpus.kernel,
                    &gate,
                    &config,
                    &budget(Duration::from_secs(20)),
                    &mut |_| {}
                )
                .unwrap(),
            RecoveryProgress::Selected
        );
        let old = if completed {
            finish(&mut selection, &corpus, &gate, &config);
            current(root.path())
        } else {
            control(root.path())
        };
        let capture = old.replacement_capture.clone();
        gate.install(disable::cleanup_evaluator(root.path()));
        selection.begin_disable(&gate, &mut |_| {}).unwrap();
        if deregister {
            let disabled = selection
                .reconcile_disabled(
                    &corpus.kernel,
                    &gate,
                    &config,
                    &budget(Duration::from_secs(20)),
                    &mut |_| {},
                )
                .await
                .unwrap();
            assert!(disabled.deregistered);
        } else {
            corpus.publish("late", "late canonical bytes");
            assert!(
                selection
                    .reconcile_disabled(
                        &corpus.kernel,
                        &gate,
                        &config,
                        &budget(Duration::from_secs(20)),
                        &mut |_| {}
                    )
                    .await
                    .is_err()
            );
            assert!(
                corpus
                    .kernel
                    .outbox_consumer_checkpoint(CONSUMER)
                    .unwrap()
                    .is_some()
            );
        }
        config.generation.generation_id = "recovery-generation".to_owned();
        let mut next = request(None, &config.identity);
        next.transition = Transition::AuthorizedRecovery;
        next.cause = Cause::DisabledRecovery;
        next.selected_generation = old.staged_seed_digest.unwrap();
        next.consumer.consumer_id = "recovery-consumer".to_owned();
        next.consumer.generation_id = config.generation.generation_id.clone();
        next.attempt_id = "explicit-recovery".to_owned();
        let stopped = ProjectionLifecycle::open(root.path()).unwrap().read();
        assert!(
            selection
                .begin_authorized_recovery(
                    &corpus.kernel,
                    &gate,
                    &next,
                    &budget(Duration::from_secs(20))
                )
                .is_err()
        );
        assert_eq!(
            ProjectionLifecycle::open(root.path()).unwrap().read(),
            stopped
        );
        next.authorization_ref = Some("operator:fixture-recovery".to_owned());
        let mut stale =
            support::projection_gate::passing_evaluator(&config.identity, 0, &ProjectionHook::ALL);
        stale.evidence.identity.embedding_model = "stale-model".to_owned();
        gate.install(stale);
        assert!(
            selection
                .begin_authorized_recovery(
                    &corpus.kernel,
                    &gate,
                    &next,
                    &budget(Duration::from_secs(20))
                )
                .is_err()
        );
        assert_eq!(
            ProjectionLifecycle::open(root.path()).unwrap().read(),
            stopped
        );
        gate.install(support::projection_gate::passing_evaluator(
            &config.identity,
            0,
            &ProjectionHook::ALL,
        ));
        selection
            .begin_authorized_recovery(
                &corpus.kernel,
                &gate,
                &next,
                &budget(Duration::from_secs(20)),
            )
            .unwrap();
        finish(&mut selection, &corpus, &gate, &config);
        let done = current(root.path());
        assert_eq!(done.authorization_ref, next.authorization_ref);
        assert!(done.prior_disabled.is_none());
        if let Some(capture) = capture {
            assert_hold_released(root.path(), &capture.hold_id);
        }
        assert!(!database(root.path()).exists());
        assert_eq!(done.attempt_id, next.attempt_id);
        assert_eq!(
            corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
            None
        );
        assert_eq!(
            corpus
                .kernel
                .outbox_consumer_checkpoint("recovery-consumer")
                .unwrap(),
            done.recovery_target.map(|t| t.commit_seq)
        );
        let reader = selection
            .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
            .unwrap();
        assert_eq!(observe(&reader).rows[&object].1, b"canonical truth");
        assert_eq!(observe(&reader).generation, "recovery-generation");
    }
}

#[tokio::test]
async fn explicit_recovery_replaces_a_disabled_follow_up_over_a_live_selection() {
    for registered in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let corpus = Corpus::open(root.path());
        corpus.seed();
        let object = corpus.publish("base", "canonical truth");
        let mut config = spec(root.path());
        let gate = home_gate(root.path(), &config);
        record(root.path(), &gate, None, &config.identity);
        let mut selection = selector(root.path());
        finish(&mut selection, &corpus, &gate, &config);
        let live = current(root.path());
        let live_digest = live.staged_seed_digest.clone().unwrap();
        let mut follow_up = request(None, &config.identity);
        follow_up.selected_generation = live_digest.clone();
        follow_up.attempt_id = "follow-up".to_owned();
        follow_up.consumer.consumer_id = "follow-up-consumer".to_owned();
        follow_up.consumer.generation_id = "follow-up-generation".to_owned();
        ProjectionLifecycle::open(root.path())
            .unwrap()
            .record(&gate, &follow_up, now())
            .unwrap();
        if registered {
            let mut follow_config = config.clone();
            follow_config.generation.generation_id = follow_up.consumer.generation_id.clone();
            let first = budget(Duration::from_secs(30));
            let failure =
                ReplacementBuilder::open(root.path(), &corpus.kernel, &gate, follow_config)
                    .unwrap()
                    .build(&first, &mut |event| {
                        if matches!(event, BuildEvent::Captured { .. }) {
                            first.cancel();
                        }
                    })
                    .err()
                    .unwrap();
            drop(failure);
        }
        assert_eq!(
            corpus
                .kernel
                .outbox_consumer_checkpoint("follow-up-consumer")
                .unwrap()
                .is_some(),
            registered
        );
        gate.install(disable::cleanup_evaluator(root.path()));
        selection.begin_disable(&gate, &mut |_| {}).unwrap();
        assert!(
            selection
                .reconcile_disabled(
                    &corpus.kernel,
                    &gate,
                    &config,
                    &budget(Duration::from_secs(20)),
                    &mut |_| {}
                )
                .await
                .is_err()
        );
        let stopped = ProjectionLifecycle::open(root.path()).unwrap().read();
        assert!(matches!(stopped, ControlState::Disabled(_)), "{stopped:?}");
        gate.install(support::projection_gate::passing_evaluator(
            &config.identity,
            0,
            &ProjectionHook::ALL,
        ));
        config.generation.generation_id = "recovery-generation".to_owned();
        let mut next = request(None, &config.identity);
        next.transition = Transition::AuthorizedRecovery;
        next.cause = Cause::DisabledRecovery;
        next.selected_generation = live_digest.clone();
        next.consumer.generation_id = config.generation.generation_id.clone();
        next.attempt_id = "explicit-recovery".to_owned();
        next.authorization_ref = Some("operator:fixture-recovery".to_owned());
        next.consumer.consumer_id = if registered {
            let mut other = next.clone();
            other.consumer.consumer_id = "another-consumer".to_owned();
            assert!(
                selection
                    .begin_authorized_recovery(
                        &corpus.kernel,
                        &gate,
                        &other,
                        &budget(Duration::from_secs(20))
                    )
                    .is_err()
            );
            assert_eq!(
                ProjectionLifecycle::open(root.path()).unwrap().read(),
                stopped
            );
            "follow-up-consumer".to_owned()
        } else {
            "recovery-consumer".to_owned()
        };
        selection
            .begin_authorized_recovery(
                &corpus.kernel,
                &gate,
                &next,
                &budget(Duration::from_secs(20)),
            )
            .unwrap();
        finish(&mut selection, &corpus, &gate, &config);
        let done = current(root.path());
        assert_eq!(done.attempt_id, next.attempt_id);
        assert_eq!(done.consumer, next.consumer);
        assert!(done.prior_disabled.is_none());
        assert_eq!(
            corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
            None
        );
        assert_eq!(
            corpus
                .kernel
                .outbox_consumer_checkpoint(&next.consumer.consumer_id)
                .unwrap(),
            done.recovery_target.map(|t| t.commit_seq)
        );
        let reader = selection
            .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
            .unwrap();
        assert_eq!(observe(&reader).rows[&object].1, b"canonical truth");
        assert_eq!(observe(&reader).generation, "recovery-generation");
        assert_ne!(reader.digest(), live_digest);
    }
}

#[test]
fn authorized_recovery_refusals_name_the_exhausted_allowance_or_expired_deadline() {
    use daemon::projection_lifecycle::IntentRefusal;
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "canonical truth");
    let mut config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let live_digest = current(root.path()).staged_seed_digest.unwrap();
    gate.install(disable::cleanup_evaluator(root.path()));
    selection.begin_disable(&gate, &mut |_| {}).unwrap();
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    let stopped = ProjectionLifecycle::open(root.path()).unwrap().read();
    config.generation.generation_id = "recovery-generation".to_owned();
    let mut next = request(None, &config.identity);
    next.transition = Transition::AuthorizedRecovery;
    next.cause = Cause::DisabledRecovery;
    next.selected_generation = live_digest;
    next.consumer.consumer_id = "recovery-consumer".to_owned();
    next.consumer.generation_id = config.generation.generation_id.clone();
    next.attempt_id = "explicit-recovery".to_owned();
    next.authorization_ref = Some("operator:fixture-recovery".to_owned());
    let mut expired = next.clone();
    expired.deadline = now() - 1;
    let mut exhausted = next.clone();
    exhausted.allowance = 0;
    for (invalid, refusal) in [
        (expired, IntentRefusal::DeadlineExpired),
        (exhausted, IntentRefusal::AllowanceExhausted),
    ] {
        let error = selection
            .begin_authorized_recovery(
                &corpus.kernel,
                &gate,
                &invalid,
                &budget(Duration::from_secs(20)),
            )
            .unwrap_err();
        assert!(
            matches!(&error, BuildError::Intent(found) if *found == refusal),
            "{error:?}"
        );
        assert_eq!(
            ProjectionLifecycle::open(root.path()).unwrap().read(),
            stopped
        );
    }
    selection
        .begin_authorized_recovery(
            &corpus.kernel,
            &gate,
            &next,
            &budget(Duration::from_secs(20)),
        )
        .unwrap();
    assert_eq!(control(root.path()).attempt_id, next.attempt_id);
}

#[test]
fn repeated_aborted_recoveries_keep_one_prior_handoff_and_a_fixed_record_size() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "canonical truth");
    let mut config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let live_digest = current(root.path()).staged_seed_digest.unwrap();
    let control_path = root.path().join("search-lifecycle/intent.json");
    let mut sizes = Vec::new();
    for cycle in ["a", "b", "c"] {
        gate.install(disable::cleanup_evaluator(root.path()));
        selection.begin_disable(&gate, &mut |_| {}).unwrap();
        gate.install(support::projection_gate::passing_evaluator(
            &config.identity,
            0,
            &ProjectionHook::ALL,
        ));
        config.generation.generation_id = format!("generation-{cycle}");
        let mut next = request(None, &config.identity);
        next.transition = Transition::AuthorizedRecovery;
        next.cause = Cause::DisabledRecovery;
        next.selected_generation = live_digest.clone();
        next.consumer.consumer_id = format!("consumer-{cycle}");
        next.consumer.generation_id = config.generation.generation_id.clone();
        next.attempt_id = format!("recovery-{cycle}");
        next.authorization_ref = Some("operator:fixture-recovery".to_owned());
        selection
            .begin_authorized_recovery(
                &corpus.kernel,
                &gate,
                &next,
                &budget(Duration::from_secs(20)),
            )
            .unwrap();
        let intent = control(root.path());
        assert_eq!(intent.attempt_id, next.attempt_id);
        let prior = intent.prior_disabled.as_deref().unwrap();
        let handoff = prior.handoff.as_deref().unwrap();
        assert!(
            handoff.prior_disabled.is_none(),
            "cycle {cycle} nests the previous recovery's prior handoff"
        );
        sizes.push(std::fs::read(&control_path).unwrap().len());
    }
    // Cycles b and c have identical shape: a follow-up handoff above the live selection.
    assert_eq!(sizes[1], sizes[2], "{sizes:?}");
    finish(&mut selection, &corpus, &gate, &config);
    let done = current(root.path());
    assert_eq!(done.attempt_id, "recovery-c");
    assert!(done.prior_disabled.is_none());
    assert_ne!(
        selection
            .pin(&corpus.kernel, &gate, &budget(Duration::from_secs(10)))
            .unwrap()
            .digest(),
        live_digest
    );
}

fn recovery_request(
    config: &ReplacementSpec,
    selected_generation: &str,
    consumer_id: &str,
    attempt_id: &str,
) -> LifecycleRequest {
    let mut next = request(None, &config.identity);
    next.transition = Transition::AuthorizedRecovery;
    next.cause = Cause::DisabledRecovery;
    next.selected_generation = selected_generation.to_owned();
    next.consumer.consumer_id = consumer_id.to_owned();
    next.consumer.generation_id = config.generation.generation_id.clone();
    next.attempt_id = attempt_id.to_owned();
    next.authorization_ref = Some("operator:fixture-recovery".to_owned());
    next
}

#[test]
fn an_inherited_handoff_consumer_must_have_registered_before_construction_adopts_it() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "base bytes");
    let foreign = "foreign-consumer";
    corpus
        .kernel
        .commit(intent("register-foreign"), |envelope| {
            envelope.register_outbox_consumer(foreign, now())?;
            Ok(String::new())
        })
        .unwrap();
    corpus.publish("later", "rows the foreign consumer has not processed");
    let before = corpus.kernel.outbox_consumer_checkpoint(foreign).unwrap();
    let config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    let mut first = request(None, &config.identity);
    first.consumer.consumer_id = foreign.to_owned();
    ProjectionLifecycle::open(root.path())
        .unwrap()
        .record(&gate, &first, now())
        .unwrap();
    let failure = ReplacementBuilder::open(root.path(), &corpus.kernel, &gate, config.clone())
        .unwrap()
        .build(&budget(Duration::from_secs(30)), &mut |_| {})
        .err()
        .unwrap();
    assert!(matches!(
        failure.error,
        BuildError::Kernel(kernel::KernelError::Conflict)
    ));
    drop(failure);
    let mut selection = selector(root.path());
    gate.install(disable::cleanup_evaluator(root.path()));
    selection.begin_disable(&gate, &mut |_| {}).unwrap();
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    let next = recovery_request(&config, "old-selection", foreign, "recovery-foreign");
    selection
        .begin_authorized_recovery(
            &corpus.kernel,
            &gate,
            &next,
            &budget(Duration::from_secs(20)),
        )
        .unwrap();
    let result = selection.recover_slice(
        &corpus.kernel,
        &gate,
        &config,
        &budget(Duration::from_secs(20)),
        &mut |_| {},
    );
    assert!(
        matches!(
            &result,
            Err(RecoveryFailure::Build(failure))
                if matches!(failure.error, BuildError::Kernel(kernel::KernelError::Conflict))
        ),
        "{result:?}"
    );
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(foreign).unwrap(),
        before
    );
    assert!(control(root.path()).replacement_capture.is_none());
}

#[test]
fn an_inherited_registration_does_not_recreate_a_deregistered_consumer_on_retry() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "base bytes");
    let config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let first = budget(Duration::from_secs(30));
    let failure = ReplacementBuilder::open(root.path(), &corpus.kernel, &gate, config.clone())
        .unwrap()
        .build(&first, &mut |event| {
            if matches!(event, BuildEvent::Captured { .. }) {
                first.cancel();
            }
        })
        .err()
        .unwrap();
    drop(failure);
    let mut selection = selector(root.path());
    gate.install(disable::cleanup_evaluator(root.path()));
    selection.begin_disable(&gate, &mut |_| {}).unwrap();
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    let next = recovery_request(&config, "old-selection", CONSUMER, "recovery-inherited");
    selection
        .begin_authorized_recovery(
            &corpus.kernel,
            &gate,
            &next,
            &budget(Duration::from_secs(20)),
        )
        .unwrap();
    let second = budget(Duration::from_secs(30));
    let Err(RecoveryFailure::Build(failure)) =
        selection.recover_slice(&corpus.kernel, &gate, &config, &second, &mut |event| {
            if matches!(event, RecoveryEvent::Build(BuildEvent::Captured { .. })) {
                second.cancel();
            }
        })
    else {
        panic!("construction was not cancelled at Captured");
    };
    corpus
        .kernel
        .acknowledge_outbox(CONSUMER, corpus.tip(), now())
        .unwrap();
    corpus
        .kernel
        .commit(intent("deregister"), |envelope| {
            envelope.deregister_outbox_consumer(CONSUMER, now())?;
            Ok(String::new())
        })
        .unwrap();
    let failure = failure
        .retry(&budget(Duration::from_secs(30)), &mut |_| {})
        .err()
        .unwrap();
    assert!(
        matches!(
            failure.error,
            BuildError::Hold(kernel::SourceHoldError::UnknownConsumer)
        ),
        "{failure:?}"
    );
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        None
    );
}

#[tokio::test]
async fn a_deregistered_predecessor_stays_retirable_across_an_aborted_recovery() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "canonical truth");
    let mut config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let live_digest = current(root.path()).staged_seed_digest.unwrap();
    // A is disabled and its consumer deregistered; the proof lives only in the Disabled record.
    gate.install(disable::cleanup_evaluator(root.path()));
    selection.begin_disable(&gate, &mut |_| {}).unwrap();
    let done = selection
        .reconcile_disabled(
            &corpus.kernel,
            &gate,
            &config,
            &budget(Duration::from_secs(20)),
            &mut |_| {},
        )
        .await
        .unwrap();
    assert!(done.deregistered);
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        None
    );
    for cycle in ["b", "c"] {
        gate.install(support::projection_gate::passing_evaluator(
            &config.identity,
            0,
            &ProjectionHook::ALL,
        ));
        config.generation.generation_id = format!("generation-{cycle}");
        let next = recovery_request(
            &config,
            &live_digest,
            &format!("consumer-{cycle}"),
            &format!("recovery-{cycle}"),
        );
        selection
            .begin_authorized_recovery(
                &corpus.kernel,
                &gate,
                &next,
                &budget(Duration::from_secs(20)),
            )
            .unwrap();
        if cycle == "b" {
            // B is abandoned before it selects anything.
            gate.install(disable::cleanup_evaluator(root.path()));
            selection.begin_disable(&gate, &mut |_| {}).unwrap();
        }
    }
    finish(&mut selection, &corpus, &gate, &config);
    let done = current(root.path());
    assert_eq!(done.attempt_id, "recovery-c");
    assert!(
        !root
            .path()
            .join("search-families")
            .join(&live_digest)
            .join("search/search.sqlite")
            .exists()
    );
}

#[tokio::test]
async fn authorization_waits_for_an_unrecorded_disable_deregistration() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "canonical truth");
    let mut config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let live_digest = current(root.path()).staged_seed_digest.unwrap();
    gate.install(disable::cleanup_evaluator(root.path()));
    selection.begin_disable(&gate, &mut |_| {}).unwrap();
    selection
        .reconcile_disabled(
            &corpus.kernel,
            &gate,
            &config,
            &budget(Duration::from_secs(20)),
            &mut |_| {},
        )
        .await
        .unwrap();
    // The cut after `Deregistered`: the kernel holds the receipt, the record does not.
    let path = root.path().join("search-lifecycle/intent.json");
    let mut cut: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    cut["deregistered"] = serde_json::Value::Bool(false);
    std::fs::write(&path, serde_json::to_vec(&cut).unwrap()).unwrap();
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    config.generation.generation_id = "generation-b".to_owned();
    let next = recovery_request(&config, &live_digest, "consumer-b", "recovery-b");
    let refused = selection.begin_authorized_recovery(
        &corpus.kernel,
        &gate,
        &next,
        &budget(Duration::from_secs(20)),
    );
    assert!(
        matches!(refused, Err(BuildError::Invalid(_))),
        "{refused:?}"
    );
    assert!(matches!(
        ProjectionLifecycle::open(root.path()).unwrap().read(),
        ControlState::Disabled(disabled) if !disabled.deregistered
    ));
    gate.install(disable::cleanup_evaluator(root.path()));
    assert!(
        selection
            .reconcile_disabled(
                &corpus.kernel,
                &gate,
                &config,
                &budget(Duration::from_secs(20)),
                &mut |_| {},
            )
            .await
            .unwrap()
            .deregistered
    );
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    selection
        .begin_authorized_recovery(
            &corpus.kernel,
            &gate,
            &next,
            &budget(Duration::from_secs(20)),
        )
        .unwrap();
    finish(&mut selection, &corpus, &gate, &config);
    assert_eq!(current(root.path()).attempt_id, "recovery-b");
}

#[test]
fn an_active_record_with_corrupt_prior_disabled_evidence_is_unavailable() {
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "canonical truth");
    let mut config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let live_digest = current(root.path()).staged_seed_digest.unwrap();
    gate.install(disable::cleanup_evaluator(root.path()));
    selection.begin_disable(&gate, &mut |_| {}).unwrap();
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    config.generation.generation_id = "generation-b".to_owned();
    let next = recovery_request(&config, &live_digest, "consumer-b", "recovery-b");
    selection
        .begin_authorized_recovery(
            &corpus.kernel,
            &gate,
            &next,
            &budget(Duration::from_secs(20)),
        )
        .unwrap();
    let path = root.path().join("search-lifecycle/intent.json");
    let valid: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(matches!(
        ProjectionLifecycle::open(root.path()).unwrap().read(),
        ControlState::Intent(_)
    ));
    type Damage = fn(&mut serde_json::Value);
    let damages: [(&str, Damage); 5] = [
        ("schema", |v| {
            v["prior_disabled"]["schema"] = serde_json::json!(999)
        }),
        ("deregistered without through", |v| {
            v["prior_disabled"]["deregistered"] = serde_json::json!(true);
            v["prior_disabled"]["through"] = serde_json::Value::Null;
        }),
        ("negative through", |v| {
            v["prior_disabled"]["through"] = serde_json::json!(-1)
        }),
        ("handoff schema", |v| {
            v["prior_disabled"]["handoff"]["schema"] = serde_json::json!(999)
        }),
        ("deeper nesting", |v| {
            let prior = v["prior_disabled"].clone();
            v["prior_disabled"]["handoff"]["prior_disabled"] = prior;
        }),
    ];
    for (name, damage) in damages {
        let mut damaged = valid.clone();
        damage(&mut damaged);
        std::fs::write(&path, serde_json::to_vec(&damaged).unwrap()).unwrap();
        assert!(
            matches!(
                ProjectionLifecycle::open(root.path()).unwrap().read(),
                ControlState::Unavailable(_)
            ),
            "{name}"
        );
    }
}

#[test]
fn a_stop_observed_before_authorization_does_not_close_the_recovered_gate() {
    use daemon::projection_gates::{Denial, EntryPoint};
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "canonical truth");
    let mut config = spec(root.path());
    let gate = Arc::new(home_gate(root.path(), &config));
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let live_digest = current(root.path()).staged_seed_digest.unwrap();
    gate.install(disable::cleanup_evaluator(root.path()));
    selection.begin_disable(&gate, &mut |_| {}).unwrap();
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    assert!(matches!(
        gate.admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload),
        Err(Denial::RecoveryRequired)
    ));
    // An admitter that observed the Disabled record while authorization holds the gate.
    let observer = Arc::new(std::sync::Mutex::new(None));
    let armed = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut selection = selection.with_recovery_write_barrier_for_test({
        let gate = Arc::clone(&gate);
        let observer = Arc::clone(&observer);
        let armed = Arc::clone(&armed);
        move |event| {
            if event != daemon::projection_lifecycle::WriteBarrier::BeforeRename
                || !armed.swap(false, std::sync::atomic::Ordering::AcqRel)
            {
                return;
            }
            let gate = Arc::clone(&gate);
            *observer.lock().unwrap() = Some(std::thread::spawn(move || {
                gate.admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload)
            }));
            std::thread::sleep(Duration::from_millis(300));
        }
    });
    config.generation.generation_id = "generation-b".to_owned();
    let next = recovery_request(&config, &live_digest, "consumer-b", "recovery-b");
    selection
        .begin_authorized_recovery(
            &corpus.kernel,
            &gate,
            &next,
            &budget(Duration::from_secs(20)),
        )
        .unwrap();
    // The observer probes under the gate lock, after the recovered record is persisted.
    let observed = observer.lock().unwrap().take().unwrap().join().unwrap();
    assert!(observed.is_ok(), "{observed:?}");
    assert_eq!(control(root.path()).attempt_id, "recovery-b");
    gate.admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload)
        .unwrap();
    finish(&mut selection, &corpus, &gate, &config);
    assert_eq!(current(root.path()).attempt_id, "recovery-b");
}

#[test]
fn a_matching_authorization_reconciles_a_recovered_record_whose_sync_failed() {
    use daemon::projection_gates::{Denial, EntryPoint};
    use daemon::projection_lifecycle::{IntentRefusal, WriteBarrier};
    let root = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(root.path());
    corpus.seed();
    corpus.publish("base", "canonical truth");
    let mut config = spec(root.path());
    let gate = home_gate(root.path(), &config);
    record(root.path(), &gate, None, &config.identity);
    let mut selection = selector(root.path());
    finish(&mut selection, &corpus, &gate, &config);
    let live_digest = current(root.path()).staged_seed_digest.unwrap();
    gate.install(disable::cleanup_evaluator(root.path()));
    selection.begin_disable(&gate, &mut |_| {}).unwrap();
    gate.install(support::projection_gate::passing_evaluator(
        &config.identity,
        0,
        &ProjectionHook::ALL,
    ));
    // The directory sync after the authorized record is renamed into place fails once.
    let fail = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let armed = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let mut selection = selection
        .with_recovery_write_barrier_for_test({
            let fail = Arc::clone(&fail);
            move |event| {
                if event == WriteBarrier::AfterRename
                    && armed.swap(false, std::sync::atomic::Ordering::AcqRel)
                {
                    fail.store(true, std::sync::atomic::Ordering::Release);
                }
            }
        })
        .with_recovery_directory_sync_failure_for_test(Arc::clone(&fail));
    config.generation.generation_id = "generation-b".to_owned();
    let mut next = recovery_request(&config, &live_digest, "consumer-b", "recovery-b");
    next.deadline = now() + 2_000;
    let unknown = selection.begin_authorized_recovery(
        &corpus.kernel,
        &gate,
        &next,
        &budget(Duration::from_secs(20)),
    );
    assert!(
        matches!(
            unknown,
            Err(BuildError::Intent(IntentRefusal::DurabilityUnknown(_)))
        ),
        "{unknown:?}"
    );
    assert_eq!(control(root.path()).attempt_id, "recovery-b");
    assert!(matches!(
        gate.admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload),
        Err(Denial::RecoveryRequired)
    ));
    while now() <= next.deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    // The same request reconciles the visible record and reopens admission.
    selection
        .begin_authorized_recovery(
            &corpus.kernel,
            &gate,
            &next,
            &budget(Duration::from_secs(20)),
        )
        .unwrap();
    gate.admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload)
        .unwrap();
    let reconciled = control(root.path());
    assert_eq!(reconciled.attempt_id, "recovery-b");
    assert_eq!(reconciled.authorization_ref, next.authorization_ref);
    assert!(matches!(
        selection.recover_slice(
            &corpus.kernel,
            &gate,
            &config,
            &budget(Duration::from_secs(20)),
            &mut |_| {}
        ),
        Err(RecoveryFailure::Blocked(BuildError::Expired))
    ));
}
