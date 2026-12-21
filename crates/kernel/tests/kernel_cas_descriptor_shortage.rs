//! The artifact store behind a moment with no free descriptor.
//!
//! An ingest that the operating system refuses a descriptor for (`EMFILE` at the create of its temporary file) has
//! written nothing: no temporary file, no reservation, no object. The store answers it `IngestionFailClosed`,
//! which is right for that call, and the test holds the store to take the next ingest once descriptors are free.
//! At the commit that added this file the store latched there: `classify_io` reads every failure but `ENOSPC` and
//! `EDQUOT` as one that leaves the store in doubt, so every ingest after it was refused with the same word for the
//! life of the opened store, though nothing on disk differed from the store a moment before the refusal. In the
//! daemon that was every source publication until a restart.
//!
//! The shortage is the process's own soft `RLIMIT_NOFILE`, lowered to the lowest descriptor number the process
//! does not hold and raised back, so the file holds one test and nothing else runs beside it in its process.
//!
//! Found by the outside seat `outside-attack-faults` (h50) of the portable memory interface campaign.

#![cfg(all(feature = "test-support", target_os = "linux"))]
#![forbid(unsafe_code)]

use kernel::{
    ArtifactErrorKind, ArtifactIngestRequest, CommitIntent, DomainSpec, KernelStore,
    ProviderEgress, RepositoryProvenance, Sensitivity,
};
use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
use sha2::{Digest, Sha256};

fn intent(key: &str, payload: &[u8]) -> CommitIntent {
    CommitIntent {
        producer: "kernel-cas-descriptor-shortage".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(payload)),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn seed_domain(store: &KernelStore) {
    store
        .commit(intent("domain", b"domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_string(),
                object_id: "domain-object".to_string(),
                name: "fixture".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok("domain".to_string())
        })
        .expect("the domain commits");
}

fn request(key: &str) -> ArtifactIngestRequest {
    let payload = format!("the payload of {key}").into_bytes();
    ArtifactIngestRequest {
        intent: intent(key, &payload),
        payload,
        evidence_id: format!("evidence-{key}"),
        object_id: format!("evidence-object-{key}"),
        object_kind: "evidence".to_string(),
        domain_id: "domain".to_string(),
        source_kind: "repository".to_string(),
        source_id: format!("src/{key}"),
        source_revision: 1,
        media_type: "text/plain".to_string(),
        retention_class: "canonical".to_string(),
        retain_until: None,
        asserted_sensitivity: Sensitivity::Normal,
        provider_egress: ProviderEgress::RemoteAllowed,
        provenance: Some(RepositoryProvenance {
            repository_id: "repo".to_string(),
            revision: "abc123".to_string(),
        }),
    }
}

/// The lowest descriptor number this process does not hold: under a soft limit of that value every call that
/// needs a new descriptor fails with `EMFILE`, and every descriptor already held keeps working.
fn lowest_free_descriptor() -> u64 {
    (0..)
        .find(|number| !std::path::Path::new(&format!("/proc/self/fd/{number}")).exists())
        .expect("a process holds finitely many descriptors")
}

/// Runs `work` while the operating system gives this process no new descriptor, then raises the limit back.
fn with_no_free_descriptor<T>(work: impl FnOnce() -> T) -> T {
    let whole = getrlimit(Resource::Nofile);
    let short = Rlimit {
        current: Some(lowest_free_descriptor()),
        maximum: whole.maximum,
    };
    setrlimit(Resource::Nofile, short).expect("the soft limit lowers");
    let done = work();
    setrlimit(Resource::Nofile, whole).expect("the soft limit rises back");
    done
}

#[test]
fn an_ingest_refused_for_lack_of_a_descriptor_leaves_the_store_open_to_the_next() {
    let root = tempfile::tempdir().expect("a scratch directory");
    let store = KernelStore::open(root.path()).expect("the store opens");
    seed_domain(&store);
    store
        .ingest_artifact(request("before"))
        .expect("an ingest ahead of the shortage is stored");

    let during = with_no_free_descriptor(|| store.ingest_artifact(request("during")));
    let refused = during.expect_err("an ingest that gets no descriptor is refused");
    let left: Vec<_> = std::fs::read_dir(root.path().join("artifacts/tmp"))
        .expect("the temporary directory lists")
        .collect();
    assert!(
        left.is_empty(),
        "the refused ingest ({:?}) left a temporary file behind: {left:?}",
        refused.kind()
    );

    // Descriptors are free again, and the refused ingest wrote nothing, so the store is as it was before it.
    let after = store.ingest_artifact(request("after"));
    assert!(
        after.is_ok(),
        "the ingest behind the shortage was refused with {:?}: the ingest inside it was refused with {:?} and \
         latched the store, though it wrote nothing",
        after.as_ref().err().map(|error| error.kind()),
        refused.kind(),
    );
    assert_ne!(
        refused.kind(),
        ArtifactErrorKind::StorageExhausted,
        "the store's volume was never full"
    );
}
