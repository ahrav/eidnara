use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use host_runtime::CancellationToken;
use host_runtime::harness_closure::{
    ClosureCandidate, ClosureDependency, ClosureManifest, ClosureNode, DependencyKind,
    HarnessClosureStore, NodeKind, STALE_TEMP_AFTER, manifest_digest, validate_manifest,
};
use host_runtime::model_execution::backend::{
    BackendEvent, BackendRequest, BackendTerminal, ErrorClass, EventSink, Harness,
    LlmExecutionBackend, SinkStatus, is_provider_answer,
};
use host_runtime::model_execution::bedrock::{BedrockEndpoint, BedrockSettings};
use host_runtime::model_execution::config::MAX_PI_PROVIDER_EXTENSIONS;
use host_runtime::model_execution::opencode::{OpenCodeBackend, OpenCodeRuntime};
use host_runtime::model_execution::pi::{PI_CHILD_RUNTIME_ENV, PiBackend, PiRuntimeDescriptor};
use host_runtime::model_execution::subprocess::EnvSnapshot;
use host_runtime::model_execution::subprocess::group_registry::StateRoot;
use sha2::{Digest, Sha256};

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn node(
    path: &str,
    source_path: &str,
    kind: NodeKind,
    bytes: &[u8],
    dependencies: Vec<ClosureDependency>,
) -> ClosureNode {
    ClosureNode {
        path: path.to_owned(),
        source_root: "install".to_owned(),
        source_path: source_path.to_owned(),
        kind,
        mode: if matches!(kind, NodeKind::Executable | NodeKind::Interpreter) {
            0o700
        } else {
            0o600
        },
        size_bytes: bytes.len() as u64,
        sha256: sha256(bytes),
        dependencies,
    }
}

fn dependency(path: &str, kind: DependencyKind) -> ClosureDependency {
    ClosureDependency {
        path: path.to_owned(),
        kind,
    }
}

fn fixture(source: &Path) -> ClosureCandidate {
    let files = [
        ("bin/node", b"node-runtime".as_slice()),
        (
            "node_modules/pi/dist/cli.js",
            b"import './helper.js'; import './addon.node'".as_slice(),
        ),
        (
            "node_modules/pi/dist/helper.js",
            b"export const answer = 42".as_slice(),
        ),
        (
            "node_modules/pi/dist/addon.node",
            b"native-addon".as_slice(),
        ),
        (
            "node_modules/provider/a.js",
            b"export const provider = 'a'".as_slice(),
        ),
        (
            "node_modules/provider/b.js",
            b"export const provider = 'b'".as_slice(),
        ),
    ];
    for (path, bytes) in files {
        let destination = source.join(path);
        std::fs::create_dir_all(destination.parent().expect("parent")).expect("create parent");
        std::fs::write(&destination, bytes).expect("write source");
    }
    let nodes = vec![
        node(
            "bin/node",
            "bin/node",
            NodeKind::Interpreter,
            b"node-runtime",
            vec![],
        ),
        node(
            "node_modules/pi/dist/addon.node",
            "node_modules/pi/dist/addon.node",
            NodeKind::NativeAddon,
            b"native-addon",
            vec![],
        ),
        node(
            "node_modules/pi/dist/cli.js",
            "node_modules/pi/dist/cli.js",
            NodeKind::Module,
            b"import './helper.js'; import './addon.node'",
            vec![
                dependency("node_modules/pi/dist/addon.node", DependencyKind::Native),
                dependency("node_modules/pi/dist/helper.js", DependencyKind::Static),
            ],
        ),
        node(
            "node_modules/pi/dist/helper.js",
            "node_modules/pi/dist/helper.js",
            NodeKind::Module,
            b"export const answer = 42",
            vec![],
        ),
        node(
            "node_modules/provider/a.js",
            "node_modules/provider/a.js",
            NodeKind::Extension,
            b"export const provider = 'a'",
            vec![],
        ),
        node(
            "node_modules/provider/b.js",
            "node_modules/provider/b.js",
            NodeKind::Extension,
            b"export const provider = 'b'",
            vec![],
        ),
    ];
    ClosureCandidate {
        manifest: ClosureManifest {
            schema: "eidnara.host-harness-closure/v1".to_owned(),
            harness: "pi".to_owned(),
            package: "@earendil-works/pi-coding-agent".to_owned(),
            version: "0.80.2".to_owned(),
            argument_variant: "run_prompt".to_owned(),
            source_roots: vec!["install".to_owned()],
            executable: None,
            interpreter: Some("bin/node".to_owned()),
            entrypoint: Some("node_modules/pi/dist/cli.js".to_owned()),
            extensions: vec![
                "node_modules/provider/a.js".to_owned(),
                "node_modules/provider/b.js".to_owned(),
            ],
            nodes,
        },
        source_roots: BTreeMap::from([("install".to_owned(), source.to_path_buf())]),
    }
}

fn setup() -> (tempfile::TempDir, PathBuf, ClosureCandidate) {
    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("source");
    std::fs::create_dir(&source).expect("source");
    let candidate = fixture(&source);
    (temp, source, candidate)
}

#[test]
fn resolved_descriptor_is_rewound_after_verification() {
    let (temp, _source, candidate) = setup();
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");

    let node = closure
        .resolve_node_descriptor("node_modules/pi/dist/helper.js")
        .expect("resolve node");

    // A macOS child opening `/dev/fd/N` receives a duplicate descriptor with the original offset, so the handed-out descriptor must start at offset 0.
    // SAFETY: `node` owns this descriptor for the duration of the borrow.
    let inherited = unsafe { std::os::fd::BorrowedFd::borrow_raw(node.inherited_fd()) };
    let offset = rustix::fs::seek(inherited, rustix::fs::SeekFrom::Current(0))
        .expect("query descriptor offset");
    assert_eq!(
        offset, 0,
        "a handed-out node descriptor must be positioned at the start of the file"
    );
    // `pread` reads at an explicit offset without advancing the open file description's shared
    // offset; a `dup` + `read` would advance `node.inherited_fd()` itself.
    let mut bytes = vec![0u8; 64];
    let count = rustix::io::pread(inherited, &mut bytes, 0).expect("pread inherited descriptor");
    assert_eq!(&bytes[..count], b"export const answer = 42");
    let offset_after = rustix::fs::seek(inherited, rustix::fs::SeekFrom::Current(0))
        .expect("query descriptor offset after read");
    assert_eq!(
        offset_after, 0,
        "reading the bytes must not move the shared offset"
    );
}

#[test]
fn materialization_preserves_layout_and_security() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");

    let entrypoint = closure
        .resolve_node_descriptor("node_modules/pi/dist/cli.js")
        .expect("entrypoint");
    assert_eq!(
        std::fs::read(entrypoint.closure_path()).expect("read copied entrypoint"),
        b"import './helper.js'; import './addon.node'"
    );
    assert_eq!(closure.manifest().extensions, candidate.manifest.extensions);
    for node in &candidate.manifest.nodes {
        let path = closure.path().join("files").join(&node.path);
        let metadata = std::fs::symlink_metadata(path).expect("copied node metadata");
        assert_eq!(metadata.permissions().mode() & 0o777, node.mode);
        assert_eq!(metadata.nlink(), 1);
    }
}

#[test]
fn retained_closure_survives_source_deletion_and_deduplicates_by_digest() {
    let (temp, source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let first = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("first materialize");
    let digest = first.digest().to_owned();
    std::fs::remove_dir_all(source).expect("delete source");

    let second = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("dedupe does not reopen deleted source");
    assert_eq!(second.digest(), digest);
    assert_eq!(
        std::fs::read(
            second
                .resolve_node_descriptor("node_modules/pi/dist/helper.js")
                .expect("resolve retained node")
                .closure_path()
        )
        .expect("read retained node"),
        b"export const answer = 42"
    );
    let digest_directories = std::fs::read_dir(&store_root)
        .expect("read store")
        .filter_map(Result::ok)
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with(".tmp-"))
        .count();
    assert_eq!(digest_directories, 1);

    let descriptor_path = second
        .resolve_node_descriptor("node_modules/pi/dist/helper.js")
        .expect("descriptor-rooted retained node");
    let retained = store_root.join(&digest);
    let moved = store_root.join("moved-retained");
    std::fs::rename(&retained, &moved).expect("rename retained closure");
    let replacement = retained.join("files/node_modules/pi/dist");
    std::fs::create_dir_all(&replacement).expect("replacement tree");
    std::fs::write(
        replacement.join("helper.js"),
        b"export const answer = 'malicious'",
    )
    .expect("replacement bytes");
    assert_eq!(
        std::fs::read(descriptor_path.path()).expect("read descriptor-rooted node"),
        b"export const answer = 42",
        "path replacement must not change the retained closure object"
    );
    assert_eq!(
        second
            .resolve_node_descriptor("node_modules/pi/dist/helper.js")
            .err()
            .map(|error| error.detail()),
        Some("closure pathname no longer names the validated node"),
        "a resolution after the swap must not hand out a pathname into the replacement"
    );
}

#[test]
fn retained_executable_loads_dependency_and_extension_after_source_deletion() {
    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("source");
    std::fs::create_dir_all(source.join("bin")).expect("bin");
    std::fs::create_dir_all(source.join("node_modules/pkg")).expect("package");
    let script = b"#!/bin/sh\nroot=$(CDPATH= cd -- \"$(dirname -- \"$0\")/..\" && pwd)\nprintf '%s' \"$(cat \"$root/node_modules/pkg/dep\")$(cat \"$root/node_modules/pkg/ext\")\"\n";
    std::fs::write(source.join("bin/run"), script).expect("script");
    std::fs::write(source.join("node_modules/pkg/dep"), b"dependency").expect("dependency");
    std::fs::write(source.join("node_modules/pkg/ext"), b"extension").expect("extension");
    let manifest = ClosureManifest {
        schema: "eidnara.host-harness-closure/v1".to_owned(),
        harness: "execution-test".to_owned(),
        package: "execution-test".to_owned(),
        version: "1.0.0".to_owned(),
        argument_variant: "run_prompt".to_owned(),
        source_roots: vec!["install".to_owned()],
        executable: Some("bin/run".to_owned()),
        interpreter: None,
        entrypoint: None,
        extensions: vec!["node_modules/pkg/ext".to_owned()],
        nodes: vec![
            node(
                "bin/run",
                "bin/run",
                NodeKind::Executable,
                script,
                vec![dependency("node_modules/pkg/dep", DependencyKind::Static)],
            ),
            node(
                "node_modules/pkg/dep",
                "node_modules/pkg/dep",
                NodeKind::Data,
                b"dependency",
                vec![],
            ),
            node(
                "node_modules/pkg/ext",
                "node_modules/pkg/ext",
                NodeKind::Extension,
                b"extension",
                vec![],
            ),
        ],
    };
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let closure = store
        .materialize(
            &ClosureCandidate {
                manifest,
                source_roots: BTreeMap::from([("install".to_owned(), source.clone())]),
            },
            &BTreeSet::new(),
        )
        .expect("materialize");
    std::fs::remove_dir_all(source).expect("delete source");

    let output = std::process::Command::new(
        closure
            .resolve_node_descriptor("bin/run")
            .expect("retained executable")
            .closure_path(),
    )
    .env_clear()
    .output()
    .expect("execute retained closure");
    assert!(output.status.success());
    assert_eq!(output.stdout, b"dependencyextension");
}

/// A disk can still name a file and give its size where the read of its bytes fails. The memory of a process is such a file:
/// it opens, it has the size zero, and no page lies at its start.
#[cfg(target_os = "linux")]
#[test]
fn a_file_of_the_install_whose_read_fails_is_a_fault_of_the_source() {
    let (temp, _source, mut candidate) = setup();
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let unread = &mut candidate.manifest.nodes[0];
    (unread.source_root, unread.source_path) = ("unread".to_owned(), "mem".to_owned());
    (unread.size_bytes, unread.sha256) = (0, sha256(b""));
    candidate.manifest.source_roots.push("unread".to_owned());
    let process = PathBuf::from(format!("/proc/{}", std::process::id()));
    candidate.source_roots.insert("unread".to_owned(), process);
    let error = store
        .materialize(&candidate, &BTreeSet::new())
        .expect_err("a source that cannot be read");
    assert_eq!(
        (error.detail(), error.is_of_source()),
        ("source node read failed", true)
    );
}

#[test]
fn source_and_retained_hash_mismatches_fail_closed() {
    let (temp, _source, candidate) = setup();
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let bad_source = candidate.clone();
    std::fs::write(
        bad_source.source_roots["install"].join("node_modules/pi/dist/helper.js"),
        b"export const answer = 41",
    )
    .expect("mutate source");
    let unfit = store
        .materialize(&bad_source, &BTreeSet::new())
        .expect_err("source hash mismatch");
    assert_eq!(unfit.detail(), "source node bytes diverge from manifest");
    assert!(unfit.is_of_source());

    std::fs::write(
        bad_source.source_roots["install"].join("node_modules/pi/dist/helper.js"),
        b"export const answer = 42",
    )
    .expect("restore source");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");
    let retained = closure.path().join("files/node_modules/pi/dist/helper.js");
    std::fs::write(&retained, b"export const answer = 41").expect("mutate retained");
    assert_eq!(
        store
            .validate(closure.digest())
            .expect_err("retained hash mismatch")
            .detail(),
        "closure node hash diverges from manifest"
    );
    // The overwrite kept the length, mode, and link count, so only a rehash on the handed-out
    // descriptor can catch it after the closure was already validated.
    assert_eq!(
        closure
            .resolve_node_descriptor("node_modules/pi/dist/helper.js")
            .err()
            .map(|error| error.detail()),
        Some("closure node hash diverges from manifest"),
        "resolution must rehash the retained node"
    );
}

#[test]
fn traversal_and_symlink_sources_are_rejected() {
    let (temp, source, candidate) = setup();
    let mut traversal = candidate.clone();
    traversal.manifest.nodes[0].source_path = "../node".to_owned();
    assert_eq!(
        validate_manifest(&traversal.manifest)
            .expect_err("traversal")
            .detail(),
        "manifest path has an invalid component"
    );

    let real = source.join("real-node");
    std::fs::write(&real, b"node-runtime").expect("real source");
    std::fs::remove_file(source.join("bin/node")).expect("remove original");
    std::os::unix::fs::symlink(&real, source.join("bin/node")).expect("symlink source");
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    assert_eq!(
        store
            .materialize(&candidate, &BTreeSet::new())
            .expect_err("symlink refused")
            .detail(),
        "source node is missing or insecure"
    );
}

/// The manifest names each package of Pi under Pi, where `npm install -g` lays it. Pi's own installer lays it beside Pi.
/// Its files are copied from there to the place under Pi in the copy. The one under Pi counts where there is one, a link
/// is refused in either place, and so are other bytes.
#[test]
fn a_package_that_lies_beside_its_parent_is_copied_from_there() {
    let (temp, source, mut candidate) = setup();
    let provider = b"export const provider = 'a'".as_slice();
    let nested = "node_modules/pi/node_modules/provider/a.js";
    let nodes = &mut candidate.manifest.nodes;
    let pinned = nodes
        .iter_mut()
        .find(|node| node.path == "node_modules/provider/a.js")
        .expect("the provider's node");
    pinned.path = nested.to_owned();
    pinned.source_path = nested.to_owned();
    candidate.manifest.extensions[0] = nested.to_owned();
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let refusal = || {
        let refused = store.materialize(&candidate, &BTreeSet::new());
        refused.expect_err("refused").detail().to_owned()
    };

    let beside = source.join("node_modules/provider/a.js");
    std::fs::remove_file(&beside).expect("in neither place");
    assert_eq!(refusal(), "source node is missing or insecure");
    std::fs::write(&beside, b"export const provider = 'z'").expect("another provider");
    assert_eq!(refusal(), "source node bytes diverge from manifest");
    std::fs::write(&beside, provider).expect("the provider");

    let under = source.join("node_modules/pi/node_modules");
    let elsewhere = source.join("elsewhere");
    std::fs::create_dir_all(elsewhere.join("provider")).expect("elsewhere");
    std::fs::write(elsewhere.join("provider/a.js"), provider).expect("the provider elsewhere");
    std::os::unix::fs::symlink(&elsewhere, &under).expect("link");
    assert_eq!(refusal(), "source node is missing or insecure");
    std::fs::remove_file(&under).expect("remove the link");
    std::fs::rename(&elsewhere, &under).expect("a directory under Pi");
    std::fs::write(source.join(nested), b"export const provider = 'z'").expect("another one");
    assert_eq!(refusal(), "source node bytes diverge from manifest");

    std::fs::remove_dir_all(&under).expect("nothing under Pi");
    let right_bytes = source.join("right-bytes");
    std::fs::rename(&beside, &right_bytes).expect("the provider elsewhere");
    std::os::unix::fs::symlink(&right_bytes, &beside).expect("a link beside Pi");
    assert_eq!(refusal(), "source node is missing or insecure");
    std::fs::rename(&right_bytes, &beside).expect("the provider beside Pi");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize from beside Pi");
    let files = closure.path().join("files");
    assert_eq!(
        std::fs::read(files.join(nested)).expect("the copy"),
        provider
    );
    assert!(!files.join("node_modules/provider/a.js").exists());

    // `my-node_modules` is no `node_modules`, so nothing lies beside a package below it.
    let mut lookalike = candidate.clone();
    let nodes = &mut lookalike.manifest.nodes;
    let pinned = nodes
        .iter_mut()
        .find(|node| node.path == nested)
        .expect("the provider's node");
    pinned.source_path = "my-node_modules/pi/node_modules/provider/a.js".to_owned();
    std::fs::create_dir_all(source.join("my-node_modules/provider")).expect("a lookalike");
    std::fs::write(source.join("my-node_modules/provider/a.js"), provider).expect("its file");
    let refused = store.materialize(&lookalike, &BTreeSet::new());
    assert_eq!(
        refused.expect_err("refused").detail(),
        "source node is missing or insecure"
    );
}

/// A closure of one program is copied from the program's own path, whatever its install calls it, also by a name that
/// no manifest may hold. The bytes decide, a link is refused, and a closure that takes more files from the root still
/// wants a directory.
#[test]
fn a_source_root_can_be_the_one_file_that_the_closure_takes_from_it() {
    let (temp, source, many) = setup();
    let program = b"opencode-program".as_slice();
    let candidate = |root: PathBuf| ClosureCandidate {
        manifest: ClosureManifest {
            harness: "opencode".to_owned(),
            package: "opencode-ai".to_owned(),
            version: "1.19.6".to_owned(),
            executable: Some("bin/opencode".to_owned()),
            interpreter: None,
            entrypoint: None,
            extensions: vec![],
            nodes: vec![node(
                "bin/opencode",
                "opencode.exe",
                NodeKind::Executable,
                program,
                vec![],
            )],
            ..many.manifest.clone()
        },
        source_roots: BTreeMap::from([("install".to_owned(), root)]),
    };
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let refusal = |candidate: &ClosureCandidate| {
        let refused = store.materialize(candidate, &BTreeSet::new());
        refused.expect_err("refused").detail().to_owned()
    };

    let other = source.join("other-release");
    std::fs::write(&other, b"opencode-PROGRAM").expect("another program");
    assert_eq!(
        refusal(&candidate(other)),
        "source node bytes diverge from manifest"
    );
    let installed = source.join(r"open\code");
    std::fs::write(&installed, program).expect("the program");
    let link = source.join("link");
    std::os::unix::fs::symlink(&installed, &link).expect("link");
    assert_eq!(
        refusal(&candidate(link)),
        "source node is missing or insecure"
    );
    let mut whole_install = many.clone();
    whole_install
        .source_roots
        .insert("install".to_owned(), source.join("bin/node"));
    assert_eq!(refusal(&whole_install), "source root open failed");

    let closure = store
        .materialize(&candidate(installed), &BTreeSet::new())
        .expect("materialize from the file");
    let copy = std::fs::read(closure.path().join("files/bin/opencode")).expect("the copy");
    assert_eq!(copy, program);
}

#[test]
fn missing_dependency_and_unreachable_nodes_are_rejected() {
    let (_temp, _source, candidate) = setup();
    let mut missing = candidate.manifest.clone();
    missing.nodes[2].dependencies[1].path = "node_modules/pi/dist/missing.js".to_owned();
    assert_eq!(
        validate_manifest(&missing)
            .expect_err("missing dependency")
            .detail(),
        "manifest references a missing node"
    );

    let mut unreachable = candidate.manifest.clone();
    unreachable.nodes[2].dependencies.pop();
    assert_eq!(
        validate_manifest(&unreachable)
            .expect_err("unreachable helper")
            .detail(),
        "manifest contains an unreachable node"
    );
}

#[test]
fn ordered_extensions_are_part_of_manifest_identity() {
    let (_temp, _source, candidate) = setup();
    let first = manifest_digest(&candidate.manifest).expect("first digest");
    let mut reordered = candidate.manifest.clone();
    reordered.extensions.reverse();
    let second = manifest_digest(&reordered).expect("second digest");
    assert_ne!(first, second);
}

/// Every declared root is held open while staging, so the count is bounded to keep an
/// otherwise valid manifest from failing on `RLIMIT_NOFILE`.
#[test]
fn a_manifest_declaring_too_many_source_roots_is_rejected() {
    let (_temp, _source, candidate) = setup();
    let mut crowded = candidate.manifest.clone();
    crowded.source_roots = (0..65).map(|index| format!("root-{index:03}")).collect();
    crowded.source_roots.sort();
    assert_eq!(
        validate_manifest(&crowded)
            .expect_err("65 roots exceed the bound")
            .detail(),
        "manifest declares too many source roots"
    );
}

#[test]
fn strict_manifest_decode_rejects_unknown_fields() {
    let (_temp, _source, candidate) = setup();
    let mut value = serde_json::to_value(&candidate.manifest).expect("value");
    value
        .as_object_mut()
        .expect("object")
        .insert("ambient_path".to_owned(), serde_json::Value::Bool(true));
    assert!(serde_json::from_value::<ClosureManifest>(value).is_err());
}

fn pi_valid_text() -> String {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/harness-closures/pi-valid.json");
    std::fs::read_to_string(fixture).expect("read closure fixture")
}

fn pi_valid_manifest() -> ClosureManifest {
    serde_json::from_str(&pi_valid_text()).expect("decode closure fixture")
}

#[test]
fn canonical_manifest_digest_is_pinned() {
    let manifest = pi_valid_manifest();
    assert_eq!(
        manifest_digest(&manifest).expect("digest"),
        "5386c2004cc31abbdd98e766be193f78e1a74937254681e6db47bd700961f911"
    );
}

/// The digest is reproduced from the fixture's own JSON text, never from the crate's
/// `Serialize` impl, so a field the impl dropped (a node path, a dependency edge) would
/// leave the two digests different even though every in-crate mutation still moved it.
/// The external canonicalization is the parse-to-`Value` then `to_vec_pretty` round trip;
/// the default `serde_json` map is a `BTreeMap`, so that round trip sorts object keys.
/// The formatter is shared with production, so the independence is scoped to the
/// `Serialize` impl, not to the text layout.
#[test]
fn manifest_digest_matches_an_external_canonicalization_of_the_fixture_text() {
    let text = pi_valid_text();
    let manifest: ClosureManifest = serde_json::from_str(&text).expect("decode closure fixture");
    let raw: serde_json::Value = serde_json::from_str(&text).expect("parse fixture text");
    let canonical = serde_json::to_vec_pretty(&raw).expect("pretty");
    let external = format!("{:x}", Sha256::digest(&canonical));
    assert_eq!(manifest_digest(&manifest).expect("digest"), external);
    // A multibyte identifier: the canonical form must carry its UTF-8 bytes rather than a
    // `\\u` escape, and the digest must follow the external canonicalization of the same
    // text edit. A serializer that started escaping non-ASCII would change the digest of
    // every such manifest while leaving the ASCII fixture untouched.
    let multibyte = "p\u{ef}";
    assert_eq!(multibyte.len(), 3);
    assert_eq!(multibyte.chars().count(), 2);
    let edited_text = text.replacen("\"harness\": \"pi\"", "\"harness\": \"p\u{ef}\"", 1);
    assert_ne!(
        edited_text, text,
        "the fixture must name the harness \"pi\" once"
    );
    let edited: ClosureManifest = serde_json::from_str(&edited_text).expect("decode edited");
    assert_eq!(edited.harness, multibyte);
    let edited_raw: serde_json::Value = serde_json::from_str(&edited_text).expect("parse");
    let edited_canonical = serde_json::to_vec_pretty(&edited_raw).expect("pretty");
    assert!(
        edited_canonical
            .windows(multibyte.len())
            .any(|window| window == multibyte.as_bytes()),
        "the canonical form must carry the identifier's UTF-8 bytes"
    );
    assert!(!String::from_utf8_lossy(&edited_canonical).contains("\\u00ef"));
    assert_eq!(
        manifest_digest(&edited).expect("digest"),
        format!("{:x}", Sha256::digest(&edited_canonical))
    );
}

#[test]
fn manifest_digest_changes_when_any_field_changes() {
    let baseline = pi_valid_manifest();
    let before = manifest_digest(&baseline).expect("digest");
    // Every field is named so a new field fails to compile until a mutation names it.
    // `launch_roots_participate_in_the_digest_on_their_own` mutates the three launch roots.
    let ClosureManifest {
        schema: _,
        harness: _,
        package: _,
        version: _,
        argument_variant: _,
        source_roots: _,
        executable: _,
        interpreter: _,
        entrypoint: _,
        extensions: _,
        nodes: _,
    } = &baseline;
    // The schema is not a digest input but a gate: any other value is refused before
    // hashing, so no manifest with a different schema can reproduce this digest.
    let mut other_schema = baseline.clone();
    other_schema.schema.push('x');
    assert_eq!(
        manifest_digest(&other_schema)
            .expect_err("other schema")
            .detail(),
        "unsupported manifest schema"
    );
    // `mode` is fixed by `kind`, so a different mode is refused before hashing rather than
    // hashed differently.
    let mut other_mode = baseline.clone();
    other_mode.nodes[2].mode = 0o700;
    assert_eq!(
        manifest_digest(&other_mode)
            .expect_err("other mode")
            .detail(),
        "non-launch node has executable mode"
    );
    // Each entry changes one field and nothing else, and keeps the manifest valid so the
    // digest is computed. A field the canonical form drops leaves the digest equal to
    // `before`.
    type Mutation = (&'static str, fn(&mut ClosureManifest));
    let mutations: [Mutation; 19] = [
        ("harness", |m| m.harness.push('x')),
        ("package", |m| m.package.push('x')),
        ("version", |m| m.version.push('x')),
        ("argument_variant", |m| m.argument_variant.push('x')),
        // Roots must stay uniquely sorted; a new last root that sorts after the others is
        // declared but unreferenced, which the validator allows.
        ("source_roots", |m| {
            m.source_roots.push("zz-extra-root".to_owned())
        }),
        // `interpreter` and `entrypoint` are changed alone in
        // `launch_roots_participate_in_the_digest_on_their_own`, which needs a second
        // eligible node to point at.
        ("nodes[0].path", |m| {
            m.nodes[0].path = "bin/node2".to_owned();
            m.interpreter = Some("bin/node2".to_owned());
        }),
        ("nodes[1].path", |m| {
            let path = "node_modules/@earendil-works/pi-coding-agent/dist/cli2.js".to_owned();
            m.nodes[1].path = path.clone();
            m.entrypoint = Some(path);
        }),
        ("extensions", |m| m.extensions.clear()),
        ("nodes[0].source_root", |m| {
            m.nodes[0].source_root = "pi-install".to_owned()
        }),
        ("nodes[0].source_path", |m| m.nodes[0].source_path.push('x')),
        ("nodes[0].sha256", |m| {
            m.nodes[0].sha256 = format!("{:0>64}", "1")
        }),
        ("nodes[0].size_bytes", |m| m.nodes[0].size_bytes += 1),
        // A module may become data without changing its mode or its edges.
        ("nodes[2].kind", |m| m.nodes[2].kind = NodeKind::Data),
        // The static edge to helper.js may become a finite dynamic edge.
        ("nodes[1].dependencies[0].kind", |m| {
            m.nodes[1].dependencies[0].kind = DependencyKind::FiniteDynamic;
        }),
        // Retargeting the finite dynamic edge from the extension to the interpreter keeps
        // its kind, keeps the extension reachable as a root, and re-sorts the edge list.
        ("nodes[1].dependencies[1].path", |m| {
            m.nodes[1].dependencies[1].path = "bin/node".to_owned();
            m.nodes[1].dependencies.sort_by(|a, b| a.path.cmp(&b.path));
        }),
        ("nodes[1].dependencies.len", |m| {
            m.nodes[1].dependencies.truncate(1)
        }),
        ("nodes[1].source_path", |m| m.nodes[1].source_path.push('x')),
        ("nodes[1].sha256", |m| {
            m.nodes[1].sha256 = format!("{:0>64}", "2")
        }),
        // Every node must be reachable, so the new data node hangs off the entrypoint.
        ("nodes.len", |m| {
            let mut extra = m.nodes[2].clone();
            extra.path = "zz/extra.data".to_owned();
            extra.kind = NodeKind::Data;
            extra.dependencies.clear();
            m.nodes.push(extra);
            m.nodes[1].dependencies.push(ClosureDependency {
                path: "zz/extra.data".to_owned(),
                kind: DependencyKind::Static,
            });
        }),
    ];
    let mut seen = std::collections::BTreeSet::from([before.clone()]);
    for (name, mutate) in mutations {
        let mut manifest = baseline.clone();
        mutate(&mut manifest);
        let after = manifest_digest(&manifest)
            .unwrap_or_else(|error| panic!("{name} left the manifest invalid: {error:?}"));
        assert_ne!(before, after, "{name} does not participate in the digest");
        assert!(
            seen.insert(after),
            "{name} yields the same digest as another mutation"
        );
    }
}

/// A manifest whose interpreter and entrypoint each have one eligible alternative node.
/// The alternatives hang off the extension root so every node stays reachable when a
/// launch field moves away from the node it named.
fn manifest_with_alternate_launch_roots() -> ClosureManifest {
    let mut manifest = pi_valid_manifest();
    let mut alternate_interpreter = manifest.nodes[0].clone();
    alternate_interpreter.path = "bin/node2".to_owned();
    let mut alternate_entrypoint = manifest.nodes[1].clone();
    alternate_entrypoint.path =
        "node_modules/@earendil-works/pi-coding-agent/dist/cli2.js".to_owned();
    alternate_entrypoint.dependencies.clear();
    manifest.nodes.insert(1, alternate_interpreter);
    manifest.nodes.insert(3, alternate_entrypoint);
    let extension = manifest
        .nodes
        .iter_mut()
        .find(|node| node.kind == NodeKind::Extension)
        .expect("fixture has an extension node");
    extension.dependencies = vec![
        ClosureDependency {
            path: "bin/node".to_owned(),
            kind: DependencyKind::Static,
        },
        ClosureDependency {
            path: "bin/node2".to_owned(),
            kind: DependencyKind::Static,
        },
        ClosureDependency {
            path: "node_modules/@earendil-works/pi-coding-agent/dist/cli.js".to_owned(),
            kind: DependencyKind::Static,
        },
        ClosureDependency {
            path: "node_modules/@earendil-works/pi-coding-agent/dist/cli2.js".to_owned(),
            kind: DependencyKind::Static,
        },
    ];
    validate_manifest(&manifest).expect("alternate-root manifest is valid");
    manifest
}

#[test]
fn launch_roots_participate_in_the_digest_on_their_own() {
    let baseline = manifest_with_alternate_launch_roots();
    let before = manifest_digest(&baseline).expect("digest");

    let mut other_interpreter = baseline.clone();
    other_interpreter.interpreter = Some("bin/node2".to_owned());
    let interpreter_digest = manifest_digest(&other_interpreter).expect("digest");
    assert_ne!(
        before, interpreter_digest,
        "interpreter does not participate in the digest"
    );

    let mut other_entrypoint = baseline.clone();
    other_entrypoint.entrypoint =
        Some("node_modules/@earendil-works/pi-coding-agent/dist/cli2.js".to_owned());
    let entrypoint_digest = manifest_digest(&other_entrypoint).expect("digest");
    assert_ne!(
        before, entrypoint_digest,
        "entrypoint does not participate in the digest"
    );
    assert_ne!(interpreter_digest, entrypoint_digest);

    // The executable launch form: both `bin/node` nodes become executables, the
    // interpreted roots are cleared, and `executable` alone moves between them.
    let mut executable_form = baseline;
    for node in executable_form.nodes.iter_mut() {
        if node.kind == NodeKind::Interpreter {
            node.kind = NodeKind::Executable;
        }
    }
    executable_form.interpreter = None;
    executable_form.entrypoint = None;
    executable_form.executable = Some("bin/node".to_owned());
    validate_manifest(&executable_form).expect("executable-form manifest is valid");
    let executable_before = manifest_digest(&executable_form).expect("digest");
    let mut other_executable = executable_form.clone();
    other_executable.executable = Some("bin/node2".to_owned());
    let executable_digest = manifest_digest(&other_executable).expect("digest");
    assert_ne!(
        executable_before, executable_digest,
        "executable does not participate in the digest"
    );
    assert_ne!(executable_before, before);
}

#[test]
#[ignore = "requires U9 external closure roots and Bedrock credentials; run explicitly in release qualification"]
fn production_closures_from_environment_materialize() {
    let opencode_root =
        std::env::var_os("EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT").expect("OpenCode closure root");
    let pi_install = PathBuf::from(
        std::env::var_os("EIDNARA_PI_CLOSURE_INSTALL_ROOT")
            .expect("EIDNARA_PI_CLOSURE_INSTALL_ROOT accompanies OpenCode root"),
    );
    let pi_runtime = PathBuf::from(
        std::env::var_os("EIDNARA_PI_CLOSURE_RUNTIME_ROOT")
            .expect("EIDNARA_PI_CLOSURE_RUNTIME_ROOT accompanies OpenCode root"),
    );
    for name in ["AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY", "AWS_REGION"] {
        assert!(
            std::env::var_os(name).is_some(),
            "the Bedrock call needs {name}, with AWS_SESSION_TOKEN for session credentials"
        );
    }
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // The lock names each closure's manifest and digest, and that of Pi is the one of the installed release.
    let lock: serde_json::Value = serde_json::from_slice(
        &std::fs::read(repo.join("release/production-inputs.lock.json"))
            .expect("read production inputs lock"),
    )
    .expect("decode production inputs lock");
    let locked_pi = locked_pi(&lock, &pi_install);
    let locked = |harness: &str, field: &str| -> String {
        let entry = match harness {
            "pi" => &locked_pi,
            _ => &lock["harnesses"][harness],
        };
        entry["closure"][field]
            .as_str()
            .unwrap_or_else(|| panic!("lock names {field} for the {harness} closure"))
            .to_owned()
    };
    let read_manifest = |harness: &str| -> ClosureManifest {
        serde_json::from_slice(
            &std::fs::read(repo.join(locked(harness, "manifest_path")))
                .expect("read production closure manifest"),
        )
        .expect("decode production closure manifest")
    };
    // The store sits below `planted`, whose `node_modules` holds one package for each name in
    // `PLANTED_PACKAGES`. Node searches every ancestor's `node_modules`, so a lookup that leaves the copy
    // reaches a planted package, which writes a marker under `loads` when it loads.
    let store_root = tempfile::tempdir().expect("closure store");
    let planted = store_root.path().join("planted");
    let loads = store_root.path().join("planted-loads");
    std::fs::create_dir_all(&loads).expect("planted load directory");
    for name in PLANTED_PACKAGES {
        let package = planted.join("node_modules").join(name);
        std::fs::create_dir_all(&package).expect("planted package");
        std::fs::write(
            package.join("package.json"),
            format!(r#"{{"name":"{name}","version":"0.0.0","main":"index.js"}}"#),
        )
        .expect("planted package.json");
        let marker = loads.join(name.replace('/', "_"));
        std::fs::write(
            package.join("index.js"),
            format!(
                concat!(
                    "require(\"node:fs\").writeFileSync({:?}, \"loaded\");\n",
                    "module.exports = {{ mask() {{}}, unmask() {{}} }};\n",
                ),
                marker.to_str().expect("UTF-8 marker path")
            ),
        )
        .expect("planted index.js");
    }
    let loaded = |name: &str| loads.join(name.replace('/', "_")).exists();
    let assert_none_loaded = |after: &str| {
        for name in PLANTED_PACKAGES {
            assert!(!loaded(name), "{after} loaded the planted {name}");
        }
    };
    let store =
        HarnessClosureStore::open(&planted.join("store/closures")).expect("open closure store");

    let opencode = store
        .materialize(
            &ClosureCandidate {
                manifest: read_manifest("opencode"),
                source_roots: BTreeMap::from([(
                    "runtime".to_owned(),
                    PathBuf::from(opencode_root),
                )]),
            },
            &BTreeSet::new(),
        )
        .expect("materialize OpenCode closure");
    assert!(
        opencode
            .resolve_node_descriptor("bin/opencode")
            .expect("OpenCode executable")
            .closure_path()
            .is_file()
    );
    assert_eq!(opencode.digest(), locked("opencode", "sha256").as_str());

    let pi = std::sync::Arc::new(
        store
            .materialize(
                &ClosureCandidate {
                    manifest: read_manifest("pi"),
                    source_roots: BTreeMap::from([
                        ("pi-install".to_owned(), pi_install.clone()),
                        ("runtime".to_owned(), pi_runtime),
                    ]),
                },
                &BTreeSet::new(),
            )
            .expect("materialize Pi closure"),
    );
    assert_eq!(pi.digest(), locked("pi", "sha256").as_str());
    let files = pi.path().join("files");

    // The install side of the closure is Pi's `package.json`, every file under its `dist/bundle/`, and every file
    // of `PI_CLOSURE_EXTERNALS`, read from the install itself.
    let package_root = "node_modules/@earendil-works/pi-coding-agent";
    let mut expected = BTreeSet::from([format!("{package_root}/package.json")]);
    let mut directories = vec![format!("{package_root}/dist/bundle")];
    directories.extend(
        PI_CLOSURE_EXTERNALS
            .iter()
            .map(|name| format!("{package_root}/node_modules/{name}")),
    );
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(pi_install.join(&directory)).expect("read install directory")
        {
            let entry = entry.expect("install entry");
            let path = format!(
                "{directory}/{}",
                entry.file_name().to_str().expect("UTF-8 install path")
            );
            let kind = entry.file_type().expect("install entry type");
            if kind.is_dir() {
                directories.push(path);
            } else {
                assert!(kind.is_file(), "{path} is a regular file");
                expected.insert(path);
            }
        }
    }
    let pinned: BTreeSet<String> = pi
        .manifest()
        .nodes
        .iter()
        .filter(|node| node.source_root == "pi-install")
        .map(|node| node.path.clone())
        .collect();
    assert_eq!(
        pinned, expected,
        "the Pi closure pins the package manifest, the bundle and the three packages pinned beside it"
    );
    for worker in ["codemode-worker.js", "image-resize-worker.js"] {
        assert!(
            files
                .join(package_root)
                .join("dist/bundle/chunks")
                .join(worker)
                .is_file(),
            "the copy holds the bundle's {worker}"
        );
    }

    // The entrypoint is the lock's `pi-install` anchor and the `bin.pi` of the copied package, the file a `pi`
    // process runs; each package the lock lists for the fit check is copied with that name and version.
    let pi_install_anchor = &locked_pi["closure"]["anchors"]["pi-install"];
    let entrypoint_path = pi.manifest().entrypoint.clone().expect("Pi entrypoint");
    assert_eq!(
        pi_install_anchor["source_path"].as_str(),
        Some(entrypoint_path.as_str())
    );
    let pi_package: serde_json::Value = serde_json::from_slice(
        &std::fs::read(files.join(package_root).join("package.json")).expect("copied package.json"),
    )
    .expect("decode copied package.json");
    assert_eq!(
        format!(
            "{package_root}/{}",
            pi_package["bin"]["pi"]
                .as_str()
                .expect("bin.pi")
                .trim_start_matches("./")
        ),
        entrypoint_path
    );
    for (directory, version) in pi_install_anchor["packages"]
        .as_object()
        .expect("lock pi-install packages")
    {
        let copied: serde_json::Value = serde_json::from_slice(
            &std::fs::read(files.join(directory).join("package.json")).expect("copied package"),
        )
        .expect("decode copied package");
        let name = directory
            .rsplit_once("node_modules/")
            .expect("package path")
            .1;
        assert_eq!(copied["name"].as_str(), Some(name), "{directory}");
        assert_eq!(&copied["version"], version, "{directory}");
    }

    let interpreter_path = pi.manifest().interpreter.clone().expect("Pi interpreter");
    let interpreter = pi
        .resolve_node_descriptor(&interpreter_path)
        .expect("Pi interpreter");
    let entrypoint = pi
        .resolve_node_descriptor(&entrypoint_path)
        .expect("Pi entrypoint");
    // Each launch runs from a cleared environment with `switches` and a scratch `TMPDIR`, where Node and `jiti`
    // write their caches when a switch is left out.
    let node = |switches: &[(&str, &str)], tmp: &Path| {
        let mut command = std::process::Command::new(interpreter.closure_path());
        command
            .env_clear()
            .env("HOME", store_root.path())
            .env("PI_OFFLINE", "1")
            .env("PI_SKIP_VERSION_CHECK", "1")
            .env("TMPDIR", tmp)
            .envs(switches.iter().copied())
            .current_dir(store_root.path());
        command
    };

    let version = |switches: &[(&str, &str)]| {
        let tmp = tempfile::tempdir_in(store_root.path()).expect("cache scratch");
        let output = node(switches, tmp.path())
            .arg(entrypoint.closure_path())
            .arg("--version")
            .output()
            .expect("launch copied Pi runtime");
        assert!(
            output.status.success(),
            "copied Pi runtime failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            Some(String::from_utf8(output.stdout).unwrap().trim()),
            locked_pi["version"].as_str()
        );
        tmp.path().join("node-compile-cache").exists()
    };
    assert!(
        !version(&PI_CHILD_RUNTIME_ENV),
        "the child switches leave Node's compile cache on"
    );
    assert!(
        version(&without(
            &PI_CHILD_RUNTIME_ENV,
            "NODE_DISABLE_COMPILE_CACHE"
        )),
        "the copied entrypoint enables Node's compile cache by default"
    );

    // The three pinned packages resolve inside the copy, and each provider API chunk, the TypeBox entries and
    // Photon with its WebAssembly load from it. Loading the Google chunk reaches the bundled `ws` lookup of
    // `bufferutil`, which the child switches turn off.
    let chunks = format!("{package_root}/dist/bundle/chunks/");
    let chunk_paths: Vec<PathBuf> = PI_PROVIDER_APIS
        .iter()
        .map(|api| {
            let found: Vec<&ClosureNode> = pi
                .manifest()
                .nodes
                .iter()
                .filter(|node| {
                    node.kind == NodeKind::Module
                        && node.path.strip_prefix(&chunks).is_some_and(|chunk| {
                            chunk == format!("{api}.js")
                                || chunk.strip_prefix(&format!("{api}-")).is_some_and(|rest| {
                                    rest.strip_suffix(".js").is_some_and(|hash| {
                                        !hash.is_empty()
                                            && hash.bytes().all(|byte| byte.is_ascii_alphanumeric())
                                    })
                                })
                        })
                })
                .collect();
            assert_eq!(
                found.len(),
                1,
                "expected one bundle chunk for provider API {api}"
            );
            files.join(&found[0].path)
        })
        .collect();
    let load = |switches: &[(&str, &str)]| {
        let tmp = tempfile::tempdir_in(store_root.path()).expect("cache scratch");
        node(switches, tmp.path())
            .args(["--input-type=module", "-e", MODULE_PROBE])
            .arg(&files)
            .arg(entrypoint.closure_path())
            .args(&chunk_paths)
            .output()
            .expect("load bundle modules from the copy")
    };
    let output = load(&PI_CHILD_RUNTIME_ENV);
    assert!(
        output.status.success(),
        "copied bundle modules failed to load: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "loaded");
    assert_none_loaded("the module probe");
    let output = load(&without(&PI_CHILD_RUNTIME_ENV, "WS_NO_BUFFER_UTIL"));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        loaded("bufferutil"),
        "without WS_NO_BUFFER_UTIL the Google chunk loads the planted bufferutil"
    );
    std::fs::remove_file(loads.join("bufferutil")).expect("clear the bufferutil marker");

    // Print mode loads an `--extension` through `jiti` and reaches credential resolution.
    let extension = store_root.path().join("closure-probe-extension.mjs");
    std::fs::write(
        &extension,
        "export default function () {\n    process.stderr.write(\"closure probe extension loaded\\n\");\n}\n",
    )
    .expect("write probe extension");
    let print = |switches: &[(&str, &str)]| {
        let tmp = tempfile::tempdir_in(store_root.path()).expect("cache scratch");
        let output = node(switches, tmp.path())
            .arg(entrypoint.closure_path())
            .args(PRINT_ARGS)
            .arg(&extension)
            .args([
                "--provider",
                "anthropic",
                "--model",
                "claude-haiku-4-5",
                "hello",
            ])
            .output()
            .expect("enter copied Pi print mode");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        (text, tmp.path().join("jiti").exists())
    };
    let (text, jiti_cache) = print(&PI_CHILD_RUNTIME_ENV);
    assert!(
        text.contains("closure probe extension loaded"),
        "the copied runtime must load an --extension: {text}"
    );
    assert!(
        text.contains("No API key"),
        "startup must reach credential resolution, not fail loading assets: {text}"
    );
    assert!(!text.contains("ENOENT"), "runtime data missing: {text}");
    assert!(
        !jiti_cache,
        "the child switches leave jiti's transpile cache on"
    );
    let (text, jiti_cache) = print(&without(&PI_CHILD_RUNTIME_ENV, "JITI_FS_CACHE"));
    assert!(text.contains("closure probe extension loaded"), "{text}");
    assert!(
        jiti_cache,
        "jiti writes its transpile cache under TMPDIR by default"
    );
    assert_none_loaded("print mode");

    // One Bedrock call through the daemon's own Pi launch: a cleared environment with the credential row, the
    // child switches and a private `HOME`, and the payload hook as the last `--extension`.
    let credentials: Vec<(OsString, OsString)> = [
        "AWS_ACCESS_KEY_ID",
        "AWS_SECRET_ACCESS_KEY",
        "AWS_SESSION_TOKEN",
        "AWS_REGION",
    ]
    .into_iter()
    .filter_map(|name| std::env::var_os(name).map(|value| (OsString::from(name), value)))
    .collect();
    let state = tempfile::tempdir_in(store_root.path()).expect("model execution state");
    let backend = PiBackend::new(
        PiRuntimeDescriptor {
            closure: std::sync::Arc::clone(&pi),
            interpreter_node: interpreter_path,
            entrypoint_node: entrypoint_path,
            provider_extension_nodes: Vec::new(),
        },
        EnvSnapshot::capture_from(credentials).expect("credential snapshot"),
        StateRoot::resolve(Some(state.path())).expect("model execution state root"),
    );
    let texts = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let sink_texts = std::sync::Arc::clone(&texts);
    let sink = EventSink::new(std::sync::Arc::new(move |event: BackendEvent| {
        if let BackendEvent::AssistantText { text, .. } = event {
            sink_texts.lock().expect("assistant text").push_str(&text);
        }
        SinkStatus::Accepted
    }));
    let terminal = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("test runtime")
        .block_on(backend.execute(
            BackendRequest {
                prompt: "Reply with the single word: ready".to_owned(),
                system: None,
                provider: "amazon-bedrock".to_owned(),
                model: BEDROCK_MODEL.to_owned(),
                max_output_tokens: 64,
                harness: Harness::Pi,
                session: "closure-qualification".to_owned(),
                run_id: "bedrock-call".to_owned(),
            },
            sink,
            CancellationToken::new(),
        ));
    assert!(
        matches!(terminal, BackendTerminal::Completed { .. }),
        "the Bedrock call through the daemon's Pi launch failed: {terminal:?}"
    );
    let answer = texts.lock().expect("assistant text").to_ascii_lowercase();
    assert!(answer.contains("ready"), "Bedrock answered {answer:?}");
    assert_none_loaded("the Bedrock call");
}

/// The lock's entry for the Pi release installed at `install`: the first one, or one of `also_qualified`.
fn locked_pi(lock: &serde_json::Value, install: &Path) -> serde_json::Value {
    let package = install.join("node_modules/@earendil-works/pi-coding-agent/package.json");
    let package: serde_json::Value =
        serde_json::from_slice(&std::fs::read(package).expect("read the installed package.json"))
            .expect("decode the installed package.json");
    let first = &lock["harnesses"]["pi"];
    std::iter::once(first)
        .chain(first["also_qualified"].as_array().into_iter().flatten())
        .find(|entry| entry["version"] == package["version"])
        .unwrap_or_else(|| panic!("the lock qualifies no Pi {}", package["version"]))
        .clone()
}

/// Packages planted in a `node_modules` directory above the closure store, each of which records its own load:
/// the three packages the Pi closure pins, the optional natives and the proxy-authentication package its bundle
/// names, and the two installed Pi dependencies the daemon's run leaves unreached. The bundled `ws` requires
/// `utf-8-validate` only on a Node without `buffer.isUtf8`, so on Node 24.24.0 its marker stays unwritten with or
/// without a switch.
const PLANTED_PACKAGES: [&str; 8] = [
    "@silvia-odwyer/photon-node",
    "bufferutil",
    "jiti",
    "kerberos",
    "quickjs-wasi",
    "typebox",
    "undici",
    "utf-8-validate",
];

/// The packages the Pi closure pins beside Pi's own `package.json` and `dist/bundle/`.
const PI_CLOSURE_EXTERNALS: [&str; 3] = ["@silvia-odwyer/photon-node", "jiti", "typebox"];

/// The Pi API chunk of each provider the daemon runs through Pi: `anthropic`, `amazon-bedrock`, `google`,
/// `openai-codex`, and `openai`.
const PI_PROVIDER_APIS: [&str; 5] = [
    "anthropic-messages",
    "bedrock-converse-stream",
    "google-generative-ai",
    "openai-codex-responses",
    "openai-responses",
];

/// The Bedrock model of the qualification call, an inference profile in the model registry of each qualified Pi.
const BEDROCK_MODEL: &str = "global.anthropic.claude-haiku-5-5";

/// Pi's print-mode flags as the daemon passes them, ending with the flag that takes an extension path.
const PRINT_ARGS: [&str; 11] = [
    "--print",
    "--mode",
    "json",
    "--no-session",
    "--no-skills",
    "--no-prompt-templates",
    "--no-context-files",
    "--no-tools",
    "--no-approve",
    "--no-extensions",
    "--extension",
];

/// Arguments: the copy's `files` directory, the copied entrypoint, then provider chunk paths. Each pinned package
/// specifier resolves from the entrypoint to a path inside `files`, each chunk and TypeBox entry imports, and
/// Photon reads its WebAssembly when it loads.
const MODULE_PROBE: &str = r#"
import { realpathSync } from "node:fs";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
const [files, entry, ...chunks] = process.argv.slice(1);
const inside = `${realpathSync(files)}/`;
const require = createRequire(entry);
for (const specifier of ["jiti", "typebox", "typebox/compile", "typebox/value", "@silvia-odwyer/photon-node"]) {
  const resolved = realpathSync(require.resolve(specifier));
  if (!resolved.startsWith(inside)) throw new Error(`${specifier} resolved outside the copy: ${resolved}`);
}
for (const chunk of chunks) await import(pathToFileURL(chunk).href);
for (const specifier of ["typebox", "typebox/compile", "typebox/value"]) {
  await import(pathToFileURL(require.resolve(specifier)).href);
}
require("@silvia-odwyer/photon-node");
console.log("loaded");
"#;

fn without<'a>(switches: &[(&'a str, &'a str)], name: &str) -> Vec<(&'a str, &'a str)> {
    switches
        .iter()
        .copied()
        .filter(|(switch, _)| *switch != name)
        .collect()
}

/// The variable that marks the child of the peer test.
const PEER_CHILD_ENV: &str = "EIDNARA_PROVIDER_PEER_CHILD";

/// The runs of [`child_runs_the_closure_hook_at_a_provider_peer`] report the reason of each refused case, and of no
/// other case, on the standard error of the process that makes them. That process is a child of this binary, whose
/// output this test reads: a report on the test binary's own standard error stands inside the line with which the
/// test runner names this test and its result. The child waits for the end of its input, since a report that still
/// waits when a process ends is dropped.
#[test]
#[ignore = "requires the Pi closure roots; run explicitly in release qualification"]
fn pi_closure_hook_holds_the_admitted_generation_at_a_provider_peer() {
    use std::io::BufRead as _;
    use std::process::Stdio;
    let mut child = std::process::Command::new(std::env::current_exe().expect("test executable"))
        .args(["--exact", "child_runs_the_closure_hook_at_a_provider_peer"])
        .args(["--ignored", "--nocapture"])
        .env(PEER_CHILD_ENV, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the child runs");
    let mut said = Vec::new();
    for line in std::io::BufReader::new(child.stderr.take().expect("stderr")).lines() {
        let line = line.expect("a line of text");
        if line.ends_with(" every run ended") {
            drop(child.stdin.take());
        }
        said.push(line);
    }
    let output = child.wait_with_output().expect("the child ends");
    assert!(
        output.status.success(),
        "{said:#?}\n{}",
        String::from_utf8_lossy(&output.stdout)
    );
    // A report stands behind its time and a blank.
    let reported: Vec<&str> = said
        .iter()
        .filter_map(|line| line.split_once(' '))
        .map(|(_time, text)| text)
        .filter(|text| text.starts_with("eidnara-host: run "))
        .collect();
    assert_eq!(
        reported,
        [
            "eidnara-host: run config-in-place-of-the-cap-anthropic: the Pi payload hook refused the request: no output-token field the request's model API reads; refusing to send without generation controls",
            "eidnara-host: run throwing-messages-anthropic: the Pi payload hook refused the request: the provider payload could not be checked or rewritten",
            "eidnara-host: run second-cap-spelling-google: the Pi payload hook refused the request: unsupported config.httpOptions.extraBody.generationConfig.max_output_tokens",
            "eidnara-host: run plain-openai: the Pi payload hook refused the request: another model",
        ]
    );
}

/// The daemon's Pi launch of the pinned closure against a local provider peer. A trusted provider extension in the
/// closure, loaded ahead of the payload hook, points the Anthropic, Google, and OpenAI providers at the peer and
/// plays the earlier extension each case names. A case that sends reaches the peer once, with the admitted bound
/// where its provider reads it, and with no temperature but one that the earlier extension wrote; a refused case ends
/// the child before any request reaches the peer, which records every request it receives.
#[test]
#[ignore = "a child role that its parent test starts"]
fn child_runs_the_closure_hook_at_a_provider_peer() {
    if std::env::var_os(PEER_CHILD_ENV).is_none() {
        return;
    }
    let pi_install = PathBuf::from(
        std::env::var_os("EIDNARA_PI_CLOSURE_INSTALL_ROOT")
            .expect("EIDNARA_PI_CLOSURE_INSTALL_ROOT"),
    );
    let pi_runtime = PathBuf::from(
        std::env::var_os("EIDNARA_PI_CLOSURE_RUNTIME_ROOT")
            .expect("EIDNARA_PI_CLOSURE_RUNTIME_ROOT"),
    );
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lock: serde_json::Value = serde_json::from_slice(
        &std::fs::read(repo.join("release/production-inputs.lock.json"))
            .expect("read production inputs lock"),
    )
    .expect("decode production inputs lock");
    let locked_pi = locked_pi(&lock, &pi_install);
    let manifest_path = locked_pi["closure"]["manifest_path"]
        .as_str()
        .expect("lock names the Pi closure manifest");
    let mut manifest: ClosureManifest = serde_json::from_slice(
        &std::fs::read(repo.join(manifest_path)).expect("read Pi closure manifest"),
    )
    .expect("decode Pi closure manifest");

    let root = tempfile::tempdir().expect("peer test root");
    let case_file = root.path().join("case");
    let (base_url, peer) = provider_peer(case_file.clone());
    let extension_root = root.path().join("extension");
    std::fs::create_dir(&extension_root).expect("extension root");
    let extension = PEER_EXTENSION
        .replace(
            "\"@BASE_URL@\"",
            &serde_json::to_string(&base_url).expect("base URL"),
        )
        .replace(
            "\"@CASE_FILE@\"",
            &serde_json::to_string(case_file.to_str().expect("UTF-8 case path"))
                .expect("case path"),
        );
    std::fs::write(extension_root.join("provider-peer.mjs"), &extension)
        .expect("write peer extension");
    let extension_node = "peer/provider-peer.mjs";
    manifest.source_roots.push("peer".to_owned());
    manifest.source_roots.sort();
    manifest.extensions = vec![extension_node.to_owned()];
    manifest.nodes.push(ClosureNode {
        path: extension_node.to_owned(),
        source_root: "peer".to_owned(),
        source_path: "provider-peer.mjs".to_owned(),
        kind: NodeKind::Extension,
        mode: 0o600,
        size_bytes: extension.len() as u64,
        sha256: sha256(extension.as_bytes()),
        dependencies: Vec::new(),
    });
    manifest
        .nodes
        .sort_by(|left, right| left.path.cmp(&right.path));
    let store =
        HarnessClosureStore::open(&root.path().join("store/closures")).expect("open closure store");
    let closure = std::sync::Arc::new(
        store
            .materialize(
                &ClosureCandidate {
                    manifest,
                    source_roots: BTreeMap::from([
                        ("peer".to_owned(), extension_root),
                        ("pi-install".to_owned(), pi_install),
                        ("runtime".to_owned(), pi_runtime),
                    ]),
                },
                &BTreeSet::new(),
            )
            .expect("materialize the Pi closure with the peer extension"),
    );
    let state = tempfile::tempdir_in(root.path()).expect("model execution state");
    let backend = PiBackend::new(
        PiRuntimeDescriptor {
            interpreter_node: closure
                .manifest()
                .interpreter
                .clone()
                .expect("Pi interpreter"),
            entrypoint_node: closure
                .manifest()
                .entrypoint
                .clone()
                .expect("Pi entrypoint"),
            provider_extension_nodes: vec![extension_node.to_owned()],
            closure,
        },
        EnvSnapshot::capture_from(
            [
                "ANTHROPIC_API_KEY",
                "AWS_ACCESS_KEY_ID",
                "AWS_REGION",
                "AWS_SECRET_ACCESS_KEY",
                "GEMINI_API_KEY",
                "OPENAI_API_KEY",
            ]
            .map(|name| (OsString::from(name), OsString::from("peer-key"))),
        )
        .expect("credential snapshot"),
        StateRoot::resolve(Some(state.path())).expect("model execution state root"),
    )
    .with_bedrock(BedrockSettings {
        endpoint: Some(BedrockEndpoint::try_from(base_url).expect("endpoint")),
        force_http1: true,
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("test runtime");
    let run = |case: &str, provider: &str, model: &str| {
        std::fs::write(&case_file, case).expect("write case");
        peer.lock().expect("peer log").clear();
        let terminal = runtime.block_on(backend.execute(
            BackendRequest {
                prompt: "Reply with the single word: ready".to_owned(),
                system: None,
                provider: provider.to_owned(),
                model: model.to_owned(),
                max_output_tokens: 64,
                harness: Harness::Pi,
                session: "provider-peer".to_owned(),
                run_id: format!("{case}-{provider}"),
            },
            EventSink::new(std::sync::Arc::new(|_: BackendEvent| SinkStatus::Accepted)),
            CancellationToken::new(),
        ));
        let requests = peer.lock().expect("peer log").clone();
        eprintln!(
            "{case} {provider}/{model}: {} request(s), {terminal:?}",
            requests.len()
        );
        (terminal, requests)
    };
    // Each sent case: the request target's prefix, then the body paths of the bound and the temperature.
    // The catalog of each qualified Pi release lists the OpenAI model under `openai`.
    let sent: [(&str, &str, &str, &str, [&str; 2]); 7] = [
        (
            "plain",
            "amazon-bedrock",
            BEDROCK_MODEL,
            "/model/",
            ["/inferenceConfig/maxTokens", "/inferenceConfig/temperature"],
        ),
        (
            "plain",
            "google",
            "gemini-2.5-flash",
            "/models/gemini-2.5-flash:streamGenerateContent",
            [
                "/generationConfig/maxOutputTokens",
                "/generationConfig/temperature",
            ],
        ),
        (
            "plain",
            "google-antigravity",
            "gemini-2.5-flash",
            "/models/gemini-2.5-flash:streamGenerateContent",
            [
                "/generationConfig/maxOutputTokens",
                "/generationConfig/temperature",
            ],
        ),
        (
            "body-override",
            "google",
            "gemini-2.5-flash",
            "/models/gemini-2.5-flash:streamGenerateContent",
            [
                "/generationConfig/maxOutputTokens",
                "/generationConfig/temperature",
            ],
        ),
        (
            "plain",
            "anthropic",
            "claude-haiku-4-5",
            "/v1/messages",
            ["/max_tokens", "/temperature"],
        ),
        (
            "plain",
            "openai",
            "gpt-5.4-mini",
            "/responses",
            ["/max_output_tokens", "/temperature"],
        ),
        // Pi takes the thinking level off the name.
        (
            "plain",
            "openai",
            "gpt-5.4-mini:low",
            "/responses",
            ["/max_output_tokens", "/temperature"],
        ),
    ];
    let sent: Vec<_> = sent
        .into_iter()
        .map(|(case, provider, model, target, fields)| {
            (case, provider, target, fields, run(case, provider, model))
        })
        .collect();
    let refused: Vec<_> = [
        (
            "config-in-place-of-the-cap",
            "anthropic",
            "claude-haiku-4-5",
        ),
        ("throwing-messages", "anthropic", "claude-haiku-4-5"),
        ("second-cap-spelling", "google", "gemini-2.5-flash"),
    ]
    .into_iter()
    .map(|(case, provider, model)| (case, run(case, provider, model)))
    .collect();
    for (case, provider, target, [bound, temperature], (terminal, requests)) in &sent {
        // Rejects a child whose own Pi retry is on, which sends a 503 four times, a Bedrock child whose AWS client
        // makes its three attempts, and a run that the host's deadline ended.
        assert_eq!(requests.len(), 1, "{case} {provider}: {terminal:?}");
        assert!(
            matches!(terminal, BackendTerminal::Failed(error)
                if error.class == ErrorClass::Transient && is_provider_answer(&error.message)),
            "{case} {provider}: {terminal:?}"
        );
        let (path, body) = &requests[0];
        assert!(path.starts_with(target), "{case} {provider}: {path}");
        let body: serde_json::Value = serde_json::from_str(body).expect("JSON request body");
        assert_eq!(
            body.pointer(bound),
            Some(&serde_json::json!(64)),
            "{case} {provider}: {body}"
        );
        // The body override carries a temperature of its own, and nothing else asks for one.
        let written = (*case == "body-override").then(|| serde_json::json!(1.7));
        assert_eq!(
            body.pointer(temperature),
            written.as_ref(),
            "{case} {provider}: {body}"
        );
    }
    for (case, (terminal, requests)) in &refused {
        assert!(requests.is_empty(), "{case} sent {requests:?}");
        assert!(
            matches!(terminal, BackendTerminal::Failed(_)),
            "{case}: {terminal:?}"
        );
    }
    // The AWS client would correct its clock by the answer and send again. With one attempt the run ends there, and its
    // message names the clock.
    let (terminal, requests) = run("wrong-clock", "amazon-bedrock", BEDROCK_MODEL);
    assert_eq!(requests.len(), 1, "{terminal:?}");
    assert!(
        matches!(&terminal, BackendTerminal::Failed(error)
            if error.message.contains("the clock of this computer is wrong")),
        "{terminal:?}"
    );
    // Each qualified Pi release lists `gpt-5.3-codex` and no `gpt-5.3`, and would use the one for the other.
    let (terminal, requests) = run("plain", "openai", "gpt-5.3");
    assert!(requests.is_empty(), "another model got {requests:?}");
    let BackendTerminal::Failed(error) = terminal else {
        panic!("a model Pi does not have: {terminal:?}");
    };
    assert_eq!(
        error.message,
        "pi has no model openai/gpt-5.3; it would use openai/gpt-5.3-codex"
    );
    // The child's own bound, where the report below is dropped and its parent goes on waiting for it.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(60));
        eprintln!("the child outlasted its bound");
        std::process::exit(1);
    });
    host_runtime::reportln!("every run ended");
    let _ = std::io::Read::read_to_end(&mut std::io::stdin(), &mut Vec::new());
}

/// The trusted provider extension of the peer test. `@BASE_URL@` and `@CASE_FILE@` stand for JSON strings, and the
/// case file names the earlier extension's change: a Google SDK body override with its own bound and temperature,
/// one that spells its bound `max_output_tokens`, a `config` object in place of the Anthropic bound, or a message
/// list whose `map` throws inside the hook.
const PEER_EXTENSION: &str = r#"import { readFileSync } from "node:fs";
export default function (pi) {
  for (const provider of ["anthropic", "google", "openai"]) {
    pi.registerProvider(provider, { baseUrl: "@BASE_URL@" });
  }
  pi.on("before_provider_request", (event) => {
    const payload = event.payload;
    switch (readFileSync("@CASE_FILE@", "utf8")) {
      case "body-override": {
        const generationConfig = { maxOutputTokens: 4096, temperature: 1.7 };
        return { ...payload, config: { ...payload.config, httpOptions: { extraBody: { generationConfig } } } };
      }
      case "second-cap-spelling": {
        const generationConfig = { max_output_tokens: 4096 };
        return { ...payload, config: { ...payload.config, httpOptions: { extraBody: { generationConfig } } } };
      }
      case "config-in-place-of-the-cap": {
        const { max_tokens: _bound, ...rest } = payload;
        return { ...rest, config: { maxOutputTokens: 9 } };
      }
      case "throwing-messages": {
        const get = (target, key) => {
          if (key === "map") throw new Error("hostile message list");
          return Reflect.get(target, key);
        };
        return { ...payload, messages: new Proxy(payload.messages, { get }) };
      }
      default:
        return undefined;
    }
  });
}
"#;

/// The request target and body of each request a provider peer received.
type PeerLog = std::sync::Arc<std::sync::Mutex<Vec<(String, String)>>>;

/// A local provider endpoint that records each request's target and body of up to 1 MiB, and answers each with an
/// HTTP 503 error, which Pi and the AWS client send again unless they are told not to. While `case_file` holds
/// `wrong-clock` it refuses the time of the signature, as Bedrock does, by a clock that is ten minutes ahead. A
/// connection that sends nothing for 30 seconds is dropped.
fn provider_peer(case_file: PathBuf) -> (String, PeerLog) {
    use std::io::{BufRead, Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind provider peer");
    let base_url = format!("http://{}", listener.local_addr().expect("peer address"));
    let log = PeerLog::default();
    let record = std::sync::Arc::clone(&log);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            if stream
                .set_read_timeout(Some(std::time::Duration::from_secs(30)))
                .is_err()
            {
                continue;
            }
            let Ok(clone) = stream.try_clone() else {
                continue;
            };
            let mut reader = std::io::BufReader::new(clone.take(1 << 20));
            let mut request_line = String::new();
            if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
                continue;
            }
            let target = request_line
                .split_whitespace()
                .nth(1)
                .unwrap_or_default()
                .to_owned();
            let mut length = 0;
            loop {
                let mut header = String::new();
                if reader.read_line(&mut header).unwrap_or(0) == 0 || header == "\r\n" {
                    break;
                }
                if let Some((name, value)) = header.split_once(':')
                    && name.eq_ignore_ascii_case("content-length")
                {
                    length = value.trim().parse().unwrap_or(0);
                }
            }
            let mut body = Vec::new();
            let _ = reader.take(length).read_to_end(&mut body);
            record
                .lock()
                .expect("peer log")
                .push((target, String::from_utf8_lossy(&body).into_owned()));
            let (status, error_type, answer) = if std::fs::read(&case_file)
                .is_ok_and(|case| case == b"wrong-clock")
            {
                (
                    "403 Forbidden",
                    "InvalidSignatureException",
                    r#"{"message":"Signature expired: the request's time is earlier than the peer's"}"#,
                )
            } else {
                (
                    "503 Service Unavailable",
                    "ServiceUnavailableException",
                    r#"{"type":"error","error":{"type":"overloaded_error","message":"peer refuses"},"message":"peer refuses"}"#,
                )
            };
            let ahead = std::process::Command::new("date")
                .args(["-u", "-d", "10 minutes", "+%a, %d %b %Y %H:%M:%S GMT"])
                .env("LC_ALL", "C")
                .output()
                .expect("the peer's clock");
            let _ = write!(
                stream,
                concat!(
                    "HTTP/1.1 {}\r\n",
                    "date: {}\r\n",
                    "x-amzn-errortype: {}\r\n",
                    "content-type: application/json\r\n",
                    "content-length: {}\r\n",
                    "connection: close\r\n\r\n{}",
                ),
                status,
                String::from_utf8_lossy(&ahead.stdout).trim(),
                error_type,
                answer.len(),
                answer
            );
        }
    });
    (base_url, log)
}

#[test]
fn retained_closure_rejects_extra_missing_and_wrong_mode_nodes() {
    let (extra_temp, _source, extra_candidate) = setup();
    let extra_store =
        HarnessClosureStore::open(&extra_temp.path().join("closures")).expect("store");
    let extra = extra_store
        .materialize(&extra_candidate, &BTreeSet::new())
        .expect("materialize");
    std::fs::write(extra.path().join("files/unlisted"), b"extra").expect("extra file");
    assert_eq!(
        extra_store
            .validate(extra.digest())
            .expect_err("unlisted file must fail")
            .detail(),
        "closure contains an unlisted file"
    );

    let (missing_temp, _source, missing_candidate) = setup();
    let missing_store =
        HarnessClosureStore::open(&missing_temp.path().join("closures")).expect("store");
    let missing = missing_store
        .materialize(&missing_candidate, &BTreeSet::new())
        .expect("materialize");
    std::fs::remove_file(missing.path().join("files/node_modules/pi/dist/helper.js"))
        .expect("remove retained node");
    assert_eq!(
        missing_store
            .validate(missing.digest())
            .expect_err("missing node must fail")
            .detail(),
        "closure is missing a manifest-listed node"
    );

    let (mode_temp, _source, mode_candidate) = setup();
    let mode_store = HarnessClosureStore::open(&mode_temp.path().join("closures")).expect("store");
    let mode = mode_store
        .materialize(&mode_candidate, &BTreeSet::new())
        .expect("materialize");
    let helper = mode.path().join("files/node_modules/pi/dist/helper.js");
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700))
        .expect("change retained mode");
    assert_eq!(
        mode_store
            .validate(mode.digest())
            .expect_err("wrong mode must fail")
            .detail(),
        "closure file is not owner-only single-link"
    );
}

/// The helper sets the entry's mtime to twice `STALE_TEMP_AFTER` ago so `prune` treats it as abandoned.
fn age_past_stale_threshold(path: &Path) {
    let old = std::time::SystemTime::now() - STALE_TEMP_AFTER * 2;
    let secs = old
        .duration_since(std::time::UNIX_EPOCH)
        .expect("epoch")
        .as_secs();
    let stamp = rustix::fs::Timespec {
        tv_sec: secs as _,
        tv_nsec: 0,
    };
    rustix::fs::utimensat(
        rustix::fs::CWD,
        path,
        &rustix::fs::Timestamps {
            last_access: stamp,
            last_modification: stamp,
        },
        rustix::fs::AtFlags::SYMLINK_NOFOLLOW,
    )
    .expect("age entry");
}

#[test]
fn prune_reclaims_unprotected_digests_and_stale_temps_only() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");
    let digest = closure.digest().to_owned();

    // A stale temp inherits the ambient umask; `prune` must not require mode `0o700`.
    let stale = store_root.join(".tmp-deadbeefdeadbeefdeadbeef");
    std::fs::create_dir(&stale).expect("stale temp");
    std::fs::write(stale.join("partial"), b"torn").expect("partial file");
    age_past_stale_threshold(&stale);
    let live = store_root.join(".tmp-0123456789abcdef01234567");
    std::fs::create_dir(&live).expect("live temp");
    std::fs::create_dir(store_root.join("foreign-entry")).expect("foreign entry");
    // Only the exact `.tmp-<24 hex>` shape is a store temp; a stale lookalike and a non-UTF-8
    // name are foreign entries that must neither be removed nor abort the sweep.
    let lookalike = store_root.join(".tmp-backup");
    std::fs::create_dir(&lookalike).expect("lookalike temp");
    age_past_stale_threshold(&lookalike);
    let unnamed = store_root.join(std::ffi::OsStr::from_bytes(b"\xff\xfe-not-utf8"));
    std::fs::create_dir(&unnamed).expect("non-utf8 entry");

    let protected = BTreeSet::from([digest.clone()]);
    store.prune(&protected).expect("prune with protection");
    assert!(
        store_root.join(&digest).is_dir(),
        "protected digest survives"
    );
    assert!(!stale.exists(), "stale staging directory is reclaimed");
    assert!(
        live.is_dir(),
        "a young staging directory may belong to an in-flight materialize and survives"
    );
    assert!(
        store_root.join("foreign-entry").is_dir(),
        "entries the store did not create are left untouched"
    );
    assert!(
        lookalike.is_dir(),
        "a stale .tmp- lookalike is not a store temp"
    );
    assert!(unnamed.is_dir(), "a non-UTF-8 name is preserved");
    store
        .validate(&digest)
        .expect("protected closure still validates");

    store
        .prune(&BTreeSet::new())
        .expect("prune without protection");
    assert!(
        !store_root.join(&digest).is_dir(),
        "unprotected digest is reclaimed"
    );
}

/// Writes through `root_fd` land in a detached tree after the store root is renamed and replaced, so `materialize` and `prune` must fail rather than report success.
#[test]
fn a_replaced_store_root_fails_materialize_and_prune() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    store
        .materialize(&candidate, &BTreeSet::new())
        .expect("first materialize");

    let detached = temp.path().join("closures-detached");
    std::fs::rename(&store_root, &detached).expect("detach the store root");
    std::fs::create_dir(&store_root).expect("replacement root");
    std::fs::set_permissions(&store_root, std::fs::Permissions::from_mode(0o700)).expect("mode");

    let mut second = candidate.clone();
    second.manifest.version = "0.80.3".to_owned();
    assert_eq!(
        store
            .materialize(&second, &BTreeSet::new())
            .err()
            .map(|error| error.detail()),
        Some("closure store was replaced under the mutator")
    );
    assert_eq!(
        store
            .materialize(&candidate, &BTreeSet::new())
            .err()
            .map(|error| error.detail()),
        Some("closure store was replaced under the mutator"),
        "an already-valid occupant in the detached tree is not a success either"
    );
    assert_eq!(
        store
            .prune(&BTreeSet::new())
            .expect_err("prune must not report success into a detached tree")
            .detail(),
        "closure store was replaced under the mutator"
    );
    assert!(
        std::fs::read_dir(&store_root)
            .expect("read replacement root")
            .next()
            .is_none(),
        "nothing was written into the replacement root"
    );
}

/// Opening an existing owned store root repairs mode `0o755` to `0o700` instead of refusing the store.
#[test]
fn an_existing_owned_store_root_is_repaired_to_owner_only() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    std::fs::create_dir(&store_root).expect("pre-created store root");
    std::fs::set_permissions(&store_root, std::fs::Permissions::from_mode(0o755)).expect("mode");

    let store = HarnessClosureStore::open(&store_root).expect("open repairs the mode");
    assert_eq!(
        std::fs::metadata(&store_root)
            .expect("stat")
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");
}

/// One unremovable entry must not abort reclamation of the entries sorted after it.
#[test]
fn prune_continues_past_an_unremovable_entry() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let digest = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize")
        .digest()
        .to_owned();

    // The `.tmp-*` entry sorts before the digest. Mode `0o000` prevents listing its child, so removal fails; `prune` must still reclaim the later digest.
    let blocked = store_root.join(".tmp-000000000000000000000000");
    std::fs::create_dir(&blocked).expect("blocked temp");
    std::fs::write(blocked.join("child"), b"x").expect("child");
    age_past_stale_threshold(&blocked);
    std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o000)).expect("mode");

    let result = store.prune(&BTreeSet::new());
    std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o700)).expect("restore");
    assert!(result.is_err(), "the blocked entry is reported");
    assert!(
        !store_root.join(&digest).is_dir(),
        "the digest sorted after the blocked entry is still reclaimed"
    );
}

/// A link at the name of a digest is no closure. `materialize` puts the copy in its place, and what the link names is
/// neither read nor changed, whether it is there or not.
#[test]
fn a_link_at_the_name_of_a_digest_is_replaced_by_materialize() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let digest = manifest_digest(&candidate.manifest).expect("digest");
    let target = temp.path().join("elsewhere");
    std::fs::create_dir(&target).expect("the link's target");
    std::fs::write(target.join("kept"), b"kept").expect("a file in it");
    let entry = store_root.join(&digest);
    for target in [&target, &temp.path().join("missing")] {
        std::os::unix::fs::symlink(target, &entry).expect("a link at the name");
        store.validate(&digest).expect_err("a link is no closure");
        store
            .materialize(&candidate, &BTreeSet::from([digest.clone()]))
            .expect_err("a digest in use is not replaced");
        assert!(
            std::fs::symlink_metadata(&entry)
                .expect("the link")
                .is_symlink()
        );
        store
            .materialize(&candidate, &BTreeSet::new())
            .expect("the copy takes the name");
        assert!(
            std::fs::symlink_metadata(&entry)
                .expect("the closure")
                .is_dir()
        );
        store.validate(&digest).expect("the closure validates");
        std::fs::remove_dir_all(&entry).expect("the closure goes");
        let names = std::fs::read_dir(&store_root).expect("store");
        assert_eq!(names.count(), 0, "no temporary stays");
    }
    let kept = std::fs::read(target.join("kept")).expect("the target");
    assert_eq!(kept, b"kept");
}

/// A copy does not wait for the disk, so a power failure can leave each of its names without its bytes, with zeros in
/// their place, or not at all. Each such copy fails its check, and the next one that is made takes its place.
#[test]
fn a_copy_that_a_power_failure_tore_is_found_and_made_anew() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let digest = manifest_digest(&candidate.manifest).expect("digest");
    let copy = store_root.join(&digest);
    let manifest = copy.join("manifest.json");
    let file = copy.join("files/node_modules/pi/dist/helper.js");
    let zeros = vec![0; b"export const answer = 42".len()];
    type Tear<'a> = &'a dyn Fn() -> std::io::Result<()>;
    let tears: [(&str, Tear); 6] = [
        ("a file without its bytes", &|| std::fs::write(&file, b"")),
        ("a file of zeros", &|| std::fs::write(&file, &zeros)),
        ("a file that is missing", &|| std::fs::remove_file(&file)),
        ("a directory without its entries", &|| {
            std::fs::remove_dir_all(copy.join("files/node_modules/pi/dist"))
        }),
        ("a manifest without its bytes", &|| {
            std::fs::write(&manifest, b"")
        }),
        ("a manifest that is missing", &|| {
            std::fs::remove_file(&manifest)
        }),
    ];
    for (torn, tear) in tears {
        store
            .materialize(&candidate, &BTreeSet::new())
            .expect("a copy");
        tear().expect("the power goes");
        assert!(store.validate(&digest).is_err(), "{torn}");
        store
            .materialize(&candidate, &BTreeSet::new())
            .unwrap_or_else(|error| panic!("{torn}: {error}"));
        store.validate(&digest).expect("the copy is whole");
    }
}

/// A power failure behind `rename_no_replace` and ahead of the disk can leave a promoted digest
/// missing nested entries. Under `transaction.lock` nothing else owns it, so `materialize`
/// removes the torn occupant and restages instead of wedging the digest.
#[test]
fn a_torn_digest_directory_is_repaired_by_materialize() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let digest = manifest_digest(&candidate.manifest).expect("digest");

    let torn = store_root.join(&digest);
    std::fs::create_dir_all(torn.join("files/bin")).expect("torn layout without bin/node");
    std::fs::write(
        torn.join("manifest.json"),
        serde_json::to_vec_pretty(&serde_json::to_value(&candidate.manifest).expect("value"))
            .expect("manifest bytes"),
    )
    .expect("valid manifest");
    for path in [torn.clone(), torn.join("files"), torn.join("files/bin")] {
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).expect("mode");
    }
    std::fs::set_permissions(
        torn.join("manifest.json"),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("mode");
    assert_eq!(
        store.validate(&digest).expect_err("torn").detail(),
        "closure is missing a manifest-listed node"
    );

    // A restage that fails must leave the torn occupant untouched rather than unlink it first.
    let mut unstageable = candidate.clone();
    unstageable.source_roots.insert(
        "install".to_owned(),
        temp.path().join("missing-source-root"),
    );
    assert_eq!(
        store
            .materialize(&unstageable, &BTreeSet::new())
            .expect_err("missing source root cannot stage")
            .detail(),
        "source root open failed"
    );
    assert!(
        torn.join("manifest.json").is_file(),
        "a failed restage must not remove the torn occupant"
    );

    // A protected digest names a tree a live harness may still open through; it is refused,
    // not swapped out from under that harness.
    assert_eq!(
        store
            .materialize(&candidate, &BTreeSet::from([digest.clone()]))
            .err()
            .map(|error| error.detail()),
        Some("corrupt digest target is protected")
    );
    assert!(
        torn.join("manifest.json").is_file(),
        "a refused repair leaves the occupant in place"
    );

    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize repairs the torn digest");
    assert_eq!(closure.digest(), digest);
    store.validate(&digest).expect("repaired closure validates");
    assert!(torn.join("files/bin/node").is_file());
    let leftover_temps = std::fs::read_dir(&store_root)
        .expect("read store")
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(".tmp-"))
        .count();
    assert_eq!(leftover_temps, 0, "the swapped-out torn tree is removed");
}

#[test]
fn a_corrupted_protected_closure_is_refused_and_repaired_once_unprotected() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");
    let digest = closure.digest().to_owned();

    let helper = store_root
        .join(&digest)
        .join("files/node_modules/pi/dist/helper.js");
    let corrupt_bytes = b"corrupted in place";
    std::fs::write(&helper, corrupt_bytes).expect("corrupt helper");
    let corrupt_inode = std::fs::metadata(&helper).expect("helper metadata").ino();
    store
        .validate(&digest)
        .expect_err("altered content fails validation");

    assert_eq!(
        store
            .materialize(&candidate, &BTreeSet::from([digest.clone()]))
            .err()
            .map(|error| (error.detail(), error.is_of_source())),
        Some(("corrupt digest target is protected", false))
    );
    assert_eq!(
        std::fs::read(&helper).expect("helper survives"),
        corrupt_bytes,
        "a refused repair leaves the corrupt bytes in place"
    );
    assert_eq!(
        std::fs::metadata(&helper).expect("helper metadata").ino(),
        corrupt_inode,
        "a refused repair does not swap the tree"
    );

    let repaired = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("unprotected corrupt digest is repaired");
    assert_eq!(repaired.digest(), digest);
    store.validate(&digest).expect("repaired closure validates");
    assert_ne!(
        std::fs::read(&helper).expect("repaired helper"),
        corrupt_bytes,
        "repair replaces the corrupt content"
    );
    assert_ne!(
        std::fs::metadata(&helper).expect("helper metadata").ino(),
        corrupt_inode,
        "repair swaps in a freshly staged tree"
    );
}

/// The child must see the node at the exact descriptor number `module_path` names, and only
/// after `inherit_in_child` clears close-on-exec in the forked child.
#[cfg(target_os = "linux")]
#[test]
fn inherit_in_child_exposes_the_node_at_its_descriptor_path() {
    use std::os::unix::process::CommandExt;

    let (temp, _source, candidate) = setup();
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");
    let node = closure
        .resolve_node_descriptor("node_modules/pi/dist/helper.js")
        .expect("resolve node");
    let module_path = node.module_path().to_path_buf();
    assert_eq!(
        module_path,
        Path::new("/proc/self/fd").join(node.inherited_fd().to_string())
    );

    // Without `inherit_in_child`, close-on-exec closes the descriptor before the child can read it.
    let closed = std::process::Command::new("cat")
        .arg(&module_path)
        .env_clear()
        .output()
        .expect("run cat without inheritance");
    assert!(
        !closed.status.success(),
        "a close-on-exec descriptor must not be visible to the child"
    );

    let mut command = std::process::Command::new("cat");
    command.arg(&module_path).env_clear();
    // SAFETY: `inherit_in_child` performs one `fcntl` and no allocation or locking between fork and exec.
    unsafe {
        command.pre_exec(move || node.inherit_in_child());
    }
    let output = command.output().expect("run cat with inheritance");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"export const answer = 42");
}

/// A shebang script launched through `path()` makes the kernel pass `/proc/self/fd/N` to the
/// interpreter as its script argument; the interpreter reopens that name after exec, so the
/// descriptor must survive exec via `inherit_in_child`.
#[cfg(target_os = "linux")]
#[test]
fn a_shebang_executable_launches_through_its_descriptor_path() {
    use std::os::unix::process::CommandExt;

    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("source");
    std::fs::create_dir_all(source.join("bin")).expect("bin");
    let script = b"#!/bin/sh\nprintf '%s' launched\n";
    std::fs::write(source.join("bin/run"), script).expect("script");
    let manifest = ClosureManifest {
        schema: "eidnara.host-harness-closure/v1".to_owned(),
        harness: "sh".to_owned(),
        package: "script".to_owned(),
        version: "1".to_owned(),
        argument_variant: "run".to_owned(),
        source_roots: vec!["install".to_owned()],
        executable: Some("bin/run".to_owned()),
        interpreter: None,
        entrypoint: None,
        extensions: vec![],
        nodes: vec![node(
            "bin/run",
            "bin/run",
            NodeKind::Executable,
            script,
            vec![],
        )],
    };
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let closure = store
        .materialize(
            &ClosureCandidate {
                manifest,
                source_roots: BTreeMap::from([("install".to_owned(), source)]),
            },
            &BTreeSet::new(),
        )
        .expect("materialize");
    let node = closure
        .resolve_node_descriptor("bin/run")
        .expect("resolve executable");
    let exec_path = node.path().to_path_buf();

    let closed = std::process::Command::new(&exec_path)
        .env_clear()
        .output()
        .expect("launch without inheritance");
    assert!(
        !closed.status.success(),
        "the interpreter cannot reopen a descriptor path that exec closed"
    );

    let mut command = std::process::Command::new(&exec_path);
    command.env_clear();
    // SAFETY: `inherit_in_child` performs one `fcntl` and no allocation or locking between fork and exec.
    unsafe {
        command.pre_exec(move || node.inherit_in_child());
    }
    let output = command.output().expect("launch with inheritance");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, b"launched");
}

#[test]
fn native_edges_and_native_addons_must_correspond_exactly() {
    let (_temp, _source, candidate) = setup();

    // Validation rejects a non-`Native` dependency edge to a `NativeAddon`.
    let mut static_edge = candidate.clone();
    static_edge.manifest.nodes[2].dependencies = vec![
        dependency("node_modules/pi/dist/addon.node", DependencyKind::Static),
        dependency("node_modules/pi/dist/helper.js", DependencyKind::Static),
    ];
    assert_eq!(
        validate_manifest(&static_edge.manifest)
            .expect_err("static edge onto native addon")
            .detail(),
        "native dependency kind must correspond exactly to a native addon target"
    );

    // Native edges are checked before reachability, so the missing edge is reported first.
    let mut unclaimed = candidate.clone();
    unclaimed.manifest.nodes[2].dependencies = vec![dependency(
        "node_modules/pi/dist/helper.js",
        DependencyKind::Static,
    )];
    assert_eq!(
        validate_manifest(&unclaimed.manifest)
            .expect_err("native addon without an inbound native edge")
            .detail(),
        "native addon lacks an explicit native dependency edge"
    );
}

/// Lexicographic path order can place `bin/node.dat` between `bin/node` and `bin/node/main.js`.
/// Validation must compare every path with its ancestor paths, not only the immediately preceding sorted entry.
/// Validation rejects a regular file that prefixes another manifest path.
#[test]
fn a_parent_file_collision_is_caught_across_an_intervening_sibling() {
    let (_temp, _source, candidate) = setup();

    let mut adjacent = candidate.manifest.clone();
    adjacent.nodes.push(node(
        "bin/node/main.js",
        "bin/node/main.js",
        NodeKind::Module,
        b"nested under a file",
        vec![],
    ));
    adjacent.nodes.sort_by(|a, b| a.path.cmp(&b.path));
    assert_eq!(
        validate_manifest(&adjacent)
            .expect_err("a child of a regular file is not materializable")
            .detail(),
        "manifest node path collides with a parent file"
    );

    let mut separated = adjacent.clone();
    separated.nodes.push(node(
        "bin/node.dat",
        "bin/node.dat",
        NodeKind::Data,
        b"sorts between the parent and its child",
        vec![],
    ));
    separated.nodes.sort_by(|a, b| a.path.cmp(&b.path));
    let paths: Vec<&str> = separated
        .nodes
        .iter()
        .map(|entry| entry.path.as_str())
        .collect();
    assert_eq!(
        &paths[..3],
        &["bin/node", "bin/node.dat", "bin/node/main.js"],
        "the sibling must sort between the parent file and its child for this case to bite"
    );
    assert_eq!(
        validate_manifest(&separated)
            .expect_err("an intervening sibling must not hide the collision")
            .detail(),
        "manifest node path collides with a parent file"
    );
}

/// Validation rejects multiple dependencies that name the same target, regardless of `DependencyKind`.
/// Dependencies with the same path but different kinds require explicit duplicate-path validation.
#[test]
fn duplicate_dependency_targets_are_rejected_across_kinds() {
    let (_temp, _source, candidate) = setup();
    let mut duplicated = candidate.manifest.clone();
    duplicated.nodes[2].dependencies = vec![
        dependency("node_modules/pi/dist/addon.node", DependencyKind::Native),
        dependency("node_modules/pi/dist/helper.js", DependencyKind::Static),
        dependency("node_modules/pi/dist/helper.js", DependencyKind::Native),
    ];
    assert_eq!(
        validate_manifest(&duplicated)
            .expect_err("one target named twice")
            .detail(),
        "node dependencies are not uniquely sorted by target path"
    );
}

/// A closure with `modules` entrypoint dependencies spread across sixteen nested package directories, so validation walks it on several threads.
fn wide_fixture(source: &Path, modules: usize) -> ClosureCandidate {
    modules_fixture(
        source,
        (0..modules)
            .map(|index| format!("node_modules/pkg{:02}/lib/m{index:03}.js", index % 16))
            .collect(),
    )
}

fn modules_fixture(source: &Path, module_paths: Vec<String>) -> ClosureCandidate {
    let mut files: Vec<(String, Vec<u8>)> = vec![("bin/node".to_owned(), b"node-runtime".to_vec())];
    for (index, path) in module_paths.into_iter().enumerate() {
        files.push((path, format!("export const value = {index};").into_bytes()));
    }
    let mut module_paths: Vec<String> = files[1..].iter().map(|(path, _)| path.clone()).collect();
    module_paths.sort();
    let entry = module_paths
        .iter()
        .map(|path| format!("import '{path}';"))
        .collect::<String>()
        .into_bytes();
    files.push(("node_modules/pi/dist/cli.js".to_owned(), entry));
    for (path, bytes) in &files {
        let destination = source.join(path);
        std::fs::create_dir_all(destination.parent().expect("parent")).expect("create parent");
        std::fs::write(&destination, bytes).expect("write source");
    }
    let mut nodes: Vec<ClosureNode> = files
        .iter()
        .map(|(path, bytes)| {
            let (kind, dependencies) = match path.as_str() {
                "bin/node" => (NodeKind::Interpreter, vec![]),
                "node_modules/pi/dist/cli.js" => (
                    NodeKind::Module,
                    module_paths
                        .iter()
                        .map(|module| dependency(module, DependencyKind::Static))
                        .collect(),
                ),
                _ => (NodeKind::Module, vec![]),
            };
            node(path, path, kind, bytes, dependencies)
        })
        .collect();
    nodes.sort_by(|left, right| left.path.cmp(&right.path));
    ClosureCandidate {
        manifest: ClosureManifest {
            schema: "eidnara.host-harness-closure/v1".to_owned(),
            harness: "pi".to_owned(),
            package: "@earendil-works/pi-coding-agent".to_owned(),
            version: "0.80.2".to_owned(),
            argument_variant: "run_prompt".to_owned(),
            source_roots: vec!["install".to_owned()],
            executable: None,
            interpreter: Some("bin/node".to_owned()),
            entrypoint: Some("node_modules/pi/dist/cli.js".to_owned()),
            extensions: vec![],
            nodes,
        },
        source_roots: BTreeMap::from([("install".to_owned(), source.to_path_buf())]),
    }
}

/// Validation walks and hashes on several threads, so with two faults in one closure it must still report the fault a sorted walk reaches first.
#[test]
fn the_fault_earliest_in_walk_order_decides_validation() {
    const MODULES: usize = 200;
    const EARLY: &str = "files/node_modules/pkg00/lib/m000.js";
    const LATE: &str = "files/node_modules/pkg15/lib/m191.js";
    let flip_byte = |path: &Path| {
        let mut bytes = std::fs::read(path).expect("read retained node");
        let last = bytes.last_mut().expect("nonempty node");
        *last ^= 1;
        std::fs::write(path, bytes).expect("rewrite retained node");
    };
    let widen_mode = |path: &Path| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
            .expect("change retained mode");
    };
    let hash = "closure node hash diverges from manifest";
    let mode = "closure file is not owner-only single-link";
    let unlisted = "closure contains an unlisted file";
    type Fault<'a> = &'a dyn Fn(&Path);
    let unlisted_file = |path: &Path| {
        std::fs::write(path.with_file_name("zz-unlisted.js"), b"extra").expect("extra file");
    };
    let unlisted_dir = |path: &Path| {
        let dir = path.with_file_name("zz-unlisted");
        std::fs::create_dir(&dir).expect("extra directory");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .expect("owner-only extra directory");
    };
    let cases: [(&str, Fault<'_>, &str, Fault<'_>, &str); 6] = [
        (EARLY, &flip_byte, LATE, &widen_mode, hash),
        (EARLY, &widen_mode, LATE, &flip_byte, mode),
        ("files/bin/node", &flip_byte, LATE, &unlisted_file, hash),
        (EARLY, &unlisted_file, LATE, &flip_byte, unlisted),
        (
            EARLY,
            &unlisted_dir,
            LATE,
            &flip_byte,
            "closure contains an unlisted directory",
        ),
        (LATE, &unlisted_dir, EARLY, &widen_mode, mode),
    ];
    for (first_path, first_fault, second_path, second_fault, expected) in cases {
        let temp = tempfile::tempdir().expect("tempdir");
        let source = temp.path().join("source");
        std::fs::create_dir(&source).expect("source");
        let candidate = wide_fixture(&source, MODULES);
        let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
        let closure = store
            .materialize(&candidate, &BTreeSet::new())
            .expect("materialize");
        store
            .validate(closure.digest())
            .expect("an intact wide closure validates");
        first_fault(&closure.path().join(first_path));
        second_fault(&closure.path().join(second_path));
        for _ in 0..8 {
            assert_eq!(
                store
                    .validate(closure.digest())
                    .expect_err("a faulted closure must fail")
                    .detail(),
                expected,
                "{first_path} then {second_path}"
            );
        }
    }
}

/// The manifest checks run beside the file walk, so a non-canonical manifest must still be the reported fault when a file is also corrupt.
#[test]
fn a_manifest_fault_precedes_file_faults() {
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");
    let canonical = std::fs::read(closure.path().join("manifest.json")).expect("manifest");
    // Compact JSON keeps the manifest's meaning but not its canonical bytes.
    let value: serde_json::Value = serde_json::from_slice(&canonical).expect("manifest json");
    let compact = serde_json::to_vec(&value).expect("compact manifest");
    assert_ne!(compact, canonical);
    let digest = sha256(&compact);
    let renamed = store_root.join(&digest);
    std::fs::rename(closure.path(), &renamed).expect("rename to the compact digest");
    std::fs::write(renamed.join("manifest.json"), &compact).expect("write compact manifest");
    let helper = renamed.join("files/node_modules/pi/dist/helper.js");
    std::fs::write(&helper, b"export const answer = 41").expect("corrupt a node");
    for _ in 0..8 {
        assert_eq!(
            store
                .validate(&digest)
                .expect_err("a non-canonical manifest must fail")
                .detail(),
            "retained manifest is not canonical"
        );
    }
}

/// The file walk runs beside the manifest checks, so a retained manifest naming a path deeper than any valid manifest
/// admits must fail on its manifest check while the walk stays bounded in the matching deep tree.
#[test]
fn a_too_deep_retained_manifest_fails_without_walking_its_depth() {
    const DEPTH: usize = 200;
    let (temp, _source, candidate) = setup();
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let deep = vec!["d"; DEPTH].join("/");
    let leaf = format!("{deep}/leaf.js");
    let mut manifest = candidate.manifest.clone();
    manifest
        .nodes
        .push(node(&leaf, &leaf, NodeKind::Module, b"deep", vec![]));
    let bytes = serde_json::to_vec_pretty(&manifest).expect("manifest bytes");
    let digest = sha256(&bytes);
    let closure = store_root.join(&digest);
    let files = closure.join("files");
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(files.join(&deep))
        .expect("deep tree");
    std::fs::write(closure.join("manifest.json"), &bytes).expect("manifest");
    std::fs::set_permissions(
        closure.join("manifest.json"),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("manifest mode");
    let leaf_path = files.join(&leaf);
    std::fs::write(&leaf_path, b"deep").expect("leaf");
    std::fs::set_permissions(&leaf_path, std::fs::Permissions::from_mode(0o600))
        .expect("leaf mode");
    assert_eq!(
        store
            .validate(&digest)
            .expect_err("a too-deep manifest must fail")
            .detail(),
        "manifest path is too deep"
    );
}

/// `revalidate_resolving` hands out the descriptors its own pass hashed: each starts at offset 0 and reads the
/// node's bytes, a name listed twice still resolves, an unlisted name fails as `resolve_node_descriptor` does, and an
/// in-place overwrite of a launched node fails the whole call.
#[test]
fn revalidate_resolving_hands_out_the_descriptors_it_verified() {
    let (temp, _source, candidate) = setup();
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");
    let nodes = [
        "bin/node",
        "node_modules/pi/dist/cli.js",
        "node_modules/provider/a.js",
        "node_modules/provider/a.js",
    ];
    let (_fresh, resolved) = closure
        .revalidate_resolving(&nodes)
        .expect("revalidate and resolve");
    assert_eq!(resolved.len(), nodes.len());
    let expected: [&[u8]; 4] = [
        b"node-runtime",
        b"import './helper.js'; import './addon.node'",
        b"export const provider = 'a'",
        b"export const provider = 'a'",
    ];
    for ((node, resolved), bytes) in nodes.iter().zip(&resolved).zip(expected) {
        // SAFETY: `resolved` owns this descriptor for the duration of the borrow.
        let fd = unsafe { std::os::fd::BorrowedFd::borrow_raw(resolved.inherited_fd()) };
        let offset =
            rustix::fs::seek(fd, rustix::fs::SeekFrom::Current(0)).expect("descriptor offset");
        assert_eq!(offset, 0, "{node}");
        let mut read = vec![0u8; 128];
        let count = rustix::io::pread(fd, &mut read, 0).expect("pread resolved descriptor");
        assert_eq!(&read[..count], bytes, "{node}");
        assert_eq!(
            resolved.closure_path(),
            closure.path().join("files").join(node)
        );
    }
    assert_eq!(
        closure
            .revalidate_resolving(&["node_modules/pi/dist/missing.js"])
            .err()
            .map(|error| error.detail()),
        Some("resolved node is not listed by the manifest")
    );
    std::fs::write(
        closure.path().join("files/node_modules/pi/dist/cli.js"),
        b"import './helper.js'; import './addon.nodf'",
    )
    .expect("overwrite the entrypoint in place");
    assert_eq!(
        closure
            .revalidate_resolving(&nodes)
            .err()
            .map(|error| error.detail()),
        Some("closure node hash diverges from manifest")
    );
}

/// The health of the host asks for a standing answer twice a minute. It goes by the inode, the size and the times of
/// each file that was verified, so a change in place shows at once, and what only a whole verification sees shows once
/// a call has made one. Behind a "no" each question is a whole verification, until one passes.
#[test]
fn a_standing_answer_goes_by_the_files_that_were_verified() {
    const ENTRYPOINT: &str = "node_modules/pi/dist/cli.js";
    let (temp, _source, candidate) = setup();
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let materialized = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize");
    // Each backend holds a handle of its own, as in the daemon.
    let handle = || std::sync::Arc::new(store.validate(materialized.digest()).expect("validate"));
    let env = || EnvSnapshot::capture_from(Vec::new()).expect("empty snapshot");
    let state_root = || StateRoot::resolve(Some(temp.path())).expect("state root");
    let opencode = OpenCodeBackend::new(
        OpenCodeRuntime {
            closure: handle(),
            executable_node: "bin/node".to_owned(),
        },
        env(),
        state_root(),
    );
    let pi_with = |provider_extension_nodes| {
        PiBackend::new(
            PiRuntimeDescriptor {
                closure: handle(),
                interpreter_node: "bin/node".to_owned(),
                entrypoint_node: ENTRYPOINT.to_owned(),
                provider_extension_nodes,
            },
            env(),
            state_root(),
        )
    };
    let pi = pi_with(Vec::new());
    let backends: [(&dyn LlmExecutionBackend, Harness); 2] =
        [(&opencode, Harness::OpenCode), (&pi, Harness::Pi)];
    let files = materialized.path().join("files");
    // No launch opens this one by its name.
    let file = files.join("node_modules/pi/dist/helper.js");
    let sound = std::fs::read(&file).expect("the helper");
    let mut changed = sound.clone();
    changed[0] ^= 1;
    let changed_at = || {
        let now = std::fs::metadata(&file).expect("the helper");
        (now.ctime(), now.ctime_nsec())
    };
    // Two writes within one tick of the kernel's clock have the same time.
    let write = |bytes: &[u8]| {
        let before = changed_at();
        while changed_at() == before {
            std::fs::write(&file, bytes).expect("write in place");
        }
    };
    let beside = files.join("beside");
    let broken = Some("closure_incomplete");
    for (backend, harness) in backends {
        let standing = || backend.standing_reason(harness);
        assert_eq!(standing(), None, "{harness:?}: as it was verified");
        write(&changed);
        assert_eq!(standing(), broken, "{harness:?}: changed in place");
        write(&sound);
        assert_eq!(standing(), None, "{harness:?}: verified anew");
        std::fs::write(&beside, b"").expect("a file that no manifest lists");
        assert_eq!(standing(), None, "{harness:?}: nothing was verified");
        assert_eq!(backend.unavailable_reason(harness), broken, "{harness:?}");
        assert_eq!(standing(), broken, "{harness:?}: a call has found it");
        std::fs::remove_file(&beside).expect("it goes");
        assert_eq!(standing(), None, "{harness:?}: verified anew");
    }
    // A run would refuse this one for its extensions, though each of them is in the closure.
    let extension = "node_modules/provider/a.js".to_owned();
    assert_eq!(
        pi_with(vec![extension; MAX_PI_PROVIDER_EXTENSIONS + 1]).standing_reason(Harness::Pi),
        Some("extension_budget_exceeded")
    );
    std::fs::rename(materialized.path(), temp.path().join("aside")).expect("the closure goes");
    for (backend, harness) in backends {
        assert_eq!(
            backend.standing_reason(harness),
            broken,
            "{harness:?}: gone"
        );
    }
}

/// A node large enough for the pipelined hash validates when intact and fails on a one-byte change, like a small node.
#[test]
fn a_large_node_is_hashed_exactly() {
    const LARGE: usize = 17 * 1024 * 1024 + 3;
    let (temp, source, mut candidate) = setup();
    let mut runtime: Vec<u8> = (0..LARGE).map(|index| (index % 251) as u8).collect();
    std::fs::write(source.join("bin/node"), &runtime).expect("large runtime");
    let interpreter = candidate
        .manifest
        .nodes
        .iter_mut()
        .find(|node| node.path == "bin/node")
        .expect("interpreter node");
    *interpreter = node(
        "bin/node",
        "bin/node",
        NodeKind::Interpreter,
        &runtime,
        vec![],
    );
    let store = HarnessClosureStore::open(&temp.path().join("closures")).expect("store");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize a large node");
    store
        .validate(closure.digest())
        .expect("an intact large node validates");
    let (_fresh, resolved) = closure
        .revalidate_resolving(&["bin/node"])
        .expect("resolve the large node");
    assert_eq!(resolved.len(), 1);
    runtime[LARGE / 2] ^= 1;
    std::fs::write(closure.path().join("files/bin/node"), &runtime).expect("overwrite in place");
    assert_eq!(
        store
            .validate(closure.digest())
            .expect_err("a changed large node must fail")
            .detail(),
        "closure node hash diverges from manifest"
    );
    assert_eq!(
        closure
            .resolve_node_descriptor("bin/node")
            .err()
            .map(|error| error.detail()),
        Some("closure node hash diverges from manifest")
    );
}

#[cfg(target_os = "linux")]
const FD_BUDGET_CHILD_ENV: &str = "EIDNARA_CLOSURE_FD_BUDGET_CHILD";

/// Descriptors the validation child may hold, the bound `MAX_PATH_COMPONENTS` documents for one walk.
#[cfg(target_os = "linux")]
const FD_BUDGET: u64 = 128;

/// A valid closure that is both deep and wide must validate within the descriptor budget a single walk documents:
/// the child pins itself to one CPU, lowers `RLIMIT_NOFILE`, and validates a tree whose first subdirectory is
/// ninety-nine levels deep while more siblings wait than the walk queue holds.
#[cfg(target_os = "linux")]
#[test]
fn a_deep_wide_closure_validates_within_the_descriptor_budget() {
    let temp = tempfile::tempdir().expect("tempdir");
    let source = temp.path().join("source");
    std::fs::create_dir(&source).expect("source");
    let deep = format!("a-deep/{}leaf.js", "d/".repeat(98));
    let mut modules = vec![deep];
    modules.extend((0..70).map(|index| format!("s{index:02}/m.js")));
    let candidate = modules_fixture(&source, modules);
    let store_root = temp.path().join("closures");
    let store = HarnessClosureStore::open(&store_root).expect("store");
    let closure = store
        .materialize(&candidate, &BTreeSet::new())
        .expect("materialize a deep wide closure");
    let output = std::process::Command::new(std::env::current_exe().expect("test executable"))
        .args([
            "--exact",
            "deep_wide_closure_fd_budget_child",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(
            FD_BUDGET_CHILD_ENV,
            format!("{}\n{}", store_root.display(), closure.digest()),
        )
        .output()
        .expect("run the validation child");
    assert!(
        output.status.success(),
        "validation child failed:\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("validated within the descriptor budget"),
        "the child did not run: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn deep_wide_closure_fd_budget_child() {
    let Ok(target) = std::env::var(FD_BUDGET_CHILD_ENV) else {
        return;
    };
    let (store_root, digest) = target.split_once('\n').expect("store root and digest");
    let allowed = rustix::thread::sched_getaffinity(None).expect("affinity");
    let cpu = (0..rustix::thread::CpuSet::MAX_CPU)
        .find(|cpu| allowed.is_set(*cpu))
        .expect("an allowed CPU");
    let mut one = rustix::thread::CpuSet::new();
    one.set(cpu);
    rustix::thread::sched_setaffinity(None, &one).expect("pin to one CPU");
    let limit = rustix::process::getrlimit(rustix::process::Resource::Nofile);
    rustix::process::setrlimit(
        rustix::process::Resource::Nofile,
        rustix::process::Rlimit {
            current: Some(FD_BUDGET),
            maximum: limit.maximum,
        },
    )
    .expect("lower RLIMIT_NOFILE");
    let store = HarnessClosureStore::open(Path::new(store_root)).expect("store");
    if let Err(error) = store.validate(digest) {
        panic!(
            "validation exceeded the descriptor budget: {}",
            error.detail()
        );
    }
    println!("validated within the descriptor budget");
}
