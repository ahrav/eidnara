use std::ffi::OsString;

use host_runtime::harness_closure::{ClosureManifest, manifest_digest};
use host_runtime::model_execution::source_claim::{
    SOURCE_CLAIM_CANONICALIZATION as CREDENTIAL_FINGERPRINT_CANONICALIZATION,
    SOURCE_CLAIM_DOMAIN as CREDENTIAL_FINGERPRINT_DOMAIN,
};
use host_runtime::model_execution::subprocess::{
    CREDENTIAL_VALUE_CAP_BYTES, CREDENTIAL_VARIABLES, CredentialMechanism, EnvSnapshot,
    credential_variable_mechanism,
};

fn release_file(name: &str) -> serde_json::Value {
    let path = format!("{}/../../release/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(&path).expect("release file is readable"))
        .expect("release file parses")
}

/// Every committed release file names the same release and the same contract digest.
fn assert_release_binding(doc: &serde_json::Value, name: &str) {
    assert_eq!(
        doc["release"]["version"].as_str(),
        Some(daemon::release_contract::RELEASE_VERSION),
        "{name} must name the daemon crate's release version"
    );
    assert_eq!(
        doc["release_contract_sha256"].as_str(),
        Some(daemon::release_contract::release_contract_sha256()),
        "{name} must pin the committed contract digest"
    );
}

#[test]
fn credential_constants_match_the_release_contract() {
    let contract: serde_json::Value =
        serde_json::from_str(daemon::release_contract::RELEASE_CONTRACT_JSON)
            .expect("release contract parses");

    let fingerprint = &contract["credential_fingerprint"];
    assert_eq!(
        fingerprint["domain"].as_str(),
        Some(CREDENTIAL_FINGERPRINT_DOMAIN),
        "fingerprint key-derivation domain must match the published contract"
    );
    assert_eq!(
        fingerprint["canonicalization"].as_str(),
        Some(CREDENTIAL_FINGERPRINT_CANONICALIZATION),
        "fingerprint canonicalization id must match the published contract"
    );

    let caps = &contract["harness_unavailable"];
    assert_eq!(
        caps["value_cap_bytes"].as_u64(),
        Some(CREDENTIAL_VALUE_CAP_BYTES as u64),
        "credential value cap must match the published contract"
    );
}

#[test]
fn provider_credential_matrix_matches_the_published_doc() {
    let doc = release_file("provider-credentials.json");
    assert_release_binding(&doc, "provider-credentials.json");
    assert_eq!(
        doc["fingerprint"]["domain"].as_str(),
        Some(CREDENTIAL_FINGERPRINT_DOMAIN)
    );
    assert_eq!(
        doc["fingerprint"]["canonicalization"].as_str(),
        Some(CREDENTIAL_FINGERPRINT_CANONICALIZATION)
    );
    assert_eq!(
        doc["caps"]["value_cap_bytes"].as_u64(),
        Some(CREDENTIAL_VALUE_CAP_BYTES as u64)
    );
    assert_eq!(
        doc["caps"].as_object().map(|caps| caps.len()),
        Some(1),
        "the value cap is the only credential cap the runtime enforces"
    );

    let harnesses = doc["harnesses"]
        .as_object()
        .expect("harnesses object is published");
    assert_eq!(
        harnesses.keys().collect::<Vec<_>>(),
        vec!["opencode", "pi"],
        "published harness set must match the runtime allowlist"
    );
    for (harness, spec) in harnesses {
        let providers = spec["providers"]
            .as_object()
            .expect("providers object is published");
        assert_eq!(
            providers.keys().map(String::as_str).collect::<Vec<_>>(),
            EnvSnapshot::SUPPORTED_PROVIDERS,
            "published provider set for {harness} must match the runtime allowlist"
        );
        for (provider, row) in providers {
            assert_eq!(
                host_runtime::model_execution::subprocess::canonical_provider(harness, provider),
                Ok(provider.as_str()),
                "canonical provider {provider} must be accepted for {harness}"
            );
            let published: Vec<&str> = row["credential_variables"]
                .as_array()
                .expect("credential_variables is an array")
                .iter()
                .filter_map(serde_json::Value::as_str)
                .collect();
            // Runtime row selection over exactly the published variables must select exactly those variables.
            let snapshot = EnvSnapshot::capture_from(
                published
                    .iter()
                    .map(|name| (OsString::from(name), OsString::from("secret"))),
            )
            .expect("published variables fit the snapshot ceiling");
            let selected: Vec<String> = snapshot
                .provider_row(harness, provider)
                .expect("published variables satisfy the runtime row")
                .into_iter()
                .map(|(name, _)| name.into_string().expect("variable name is UTF-8"))
                .collect();
            assert_eq!(
                selected, published,
                "published variables for {harness}/{provider} must match the runtime row selection"
            );
            // Each published optional variable is one the runtime row forms without; dropping
            // a required one leaves no row.
            let optional: Vec<&str> = row["optional_variables"]
                .as_array()
                .map(|values| {
                    values
                        .iter()
                        .filter_map(serde_json::Value::as_str)
                        .collect()
                })
                .unwrap_or_default();
            let mechanism = row["mechanism"].as_str().expect("mechanism is published");
            for name in &published {
                let published_mechanism = match credential_variable_mechanism(name) {
                    Some(CredentialMechanism::DirectApiKey) => "direct_api_key",
                    Some(CredentialMechanism::StaticCredentials) => "static_credentials",
                    None => panic!("{harness}/{provider} publishes unknown variable {name}"),
                };
                assert_eq!(
                    published_mechanism, mechanism,
                    "{harness}/{provider} mechanism must match the runtime row for {name}"
                );
            }
            for absent in &published {
                let snapshot = EnvSnapshot::capture_from(
                    published
                        .iter()
                        .filter(|name| name != &absent)
                        .map(|name| (OsString::from(name), OsString::from("secret"))),
                )
                .expect("published variables fit the snapshot ceiling");
                let row = snapshot.provider_row(harness, provider);
                if optional.contains(absent) {
                    let selected: Vec<String> = row
                        .expect("a row forms without an optional variable")
                        .into_iter()
                        .map(|(name, _)| name.into_string().expect("variable name is UTF-8"))
                        .collect();
                    assert!(
                        !selected.iter().any(|name| name == absent),
                        "{harness}/{provider} row must omit the absent optional {absent}"
                    );
                } else {
                    assert!(
                        row.is_err(),
                        "{harness}/{provider} must not form a row without required {absent}"
                    );
                }
            }
        }
        let published_variables: std::collections::BTreeSet<&str> = providers
            .values()
            .flat_map(|row| row["credential_variables"].as_array())
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .collect();
        assert_eq!(
            published_variables,
            CREDENTIAL_VARIABLES.iter().copied().collect(),
            "every launcher-admitted credential variable for {harness} is a published row variable"
        );
        let aliases = spec["aliases"]
            .as_object()
            .expect("aliases object is published");
        for (alias, spec) in aliases {
            let canonical = spec["canonical"].as_str().expect("alias canonical name");
            assert_eq!(
                host_runtime::model_execution::subprocess::canonical_provider(harness, alias),
                Ok(canonical),
                "published {harness} alias {alias} must canonicalize identically at runtime"
            );
        }
    }
    for harness in ["opencode", "pi"] {
        assert!(
            host_runtime::model_execution::subprocess::canonical_provider(harness, "bedrock")
                .is_err(),
            "unpublished provider must stay rejected for {harness}"
        );
    }
    assert!(
        host_runtime::model_execution::subprocess::canonical_provider(
            "opencode",
            "google-antigravity"
        )
        .is_err(),
        "Pi-only aliases must stay rejected for opencode"
    );
}

/// The contract's supported platforms.
fn supported_platforms() -> Vec<serde_json::Value> {
    let contract: serde_json::Value =
        serde_json::from_str(daemon::release_contract::RELEASE_CONTRACT_JSON)
            .expect("release contract parses");
    let rows = contract["platforms"]["supported"].as_array();
    rows.expect("contract lists supported platforms").clone()
}

fn target_of(row: &serde_json::Value) -> &str {
    row["target"].as_str().expect("platform target")
}

/// The target of the row for the machine that this test is built for, by what the compiler says of it and not by what
/// `build.rs` wrote.
fn target_here() -> Option<String> {
    let machine = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let libc = if cfg!(target_env = "gnu") {
        "glibc"
    } else {
        ""
    };
    supported_platforms()
        .iter()
        .find(|row| row["native_target"] == machine.as_str() && row["libc"] == libc)
        .map(|row| target_of(row).to_owned())
}

/// A build for a machine with a row has that row, and with it `cfg(supported_platform)`. Without the cfg the tests that
/// it gates are left out without a word.
#[test]
fn a_build_for_a_supported_machine_has_its_row_and_the_cfg() {
    let platform = daemon::release_contract::BUILD_PLATFORM;
    assert_eq!(
        platform.map(|platform| platform.target.to_owned()),
        target_here()
    );
    assert_eq!(cfg!(supported_platform), target_here().is_some());
}

/// Each supported platform has a closure for each release that the lock names, whose digest is the one that the daemon
/// computes, and a build embeds those of its own platform. A platform that is listed ahead of its closures fails here.
#[test]
fn rust_canonical_encoding_reproduces_every_qualified_closure_digest() {
    let lock: serde_json::Value =
        serde_json::from_str(daemon::production_inputs::PRODUCTION_INPUTS_LOCK_JSON)
            .expect("production inputs lock parses");
    assert_release_binding(&lock, "production-inputs.lock.json");
    let harnesses = lock["harnesses"]
        .as_object()
        .expect("lock publishes a harnesses object");
    let locked: Vec<(&str, &str, &serde_json::Value)> = harnesses
        .iter()
        .flat_map(|(name, first)| {
            std::iter::once(first)
                .chain(first["also_qualified"].as_array().into_iter().flatten())
                .map(move |entry| {
                    let version = entry["version"].as_str().expect("the release's version");
                    (name.as_str(), version, entry)
                })
        })
        .collect();
    let releases: std::collections::BTreeSet<_> = locked
        .iter()
        .map(|(name, version, _)| (*name, *version))
        .collect();
    assert_eq!(releases.len(), locked.len(), "each release is locked once");
    let here = target_here();
    let embedded = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES;
    assert_eq!(
        embedded.len(),
        here.as_ref().map_or(0, |_| locked.len()),
        "a build embeds the closures of its platform"
    );
    for (row, (at, (name, version, entry))) in supported_platforms()
        .iter()
        .flat_map(|row| locked.iter().enumerate().map(move |one| (row, one)))
    {
        let target = target_of(row);
        let closure = &lock["platforms"][target]["closures"][name][version];
        let manifest_path = closure["manifest_path"]
            .as_str()
            .unwrap_or_else(|| panic!("the lock has no closure of {name} {version} for {target}"));
        let digest = closure["sha256"].as_str().expect("the closure's digest");
        let on_disk = std::fs::read_to_string(format!(
            "{}/../../{manifest_path}",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("locked manifest path is readable");
        if here.as_deref() == Some(target) {
            assert!(
                embedded[at] == (*name, digest, on_disk.as_str()),
                "the embedded closures are the locked ones, each harness's first and then its also_qualified: {name} {version}"
            );
        }
        let manifest: ClosureManifest =
            serde_json::from_str(&on_disk).expect("qualified closure manifest parses");
        assert_eq!(
            manifest.harness, *name,
            "manifest for {name} must declare that harness"
        );
        assert_eq!(
            manifest_digest(&manifest).expect("manifest validates and digests"),
            digest,
            "Rust-derived canonical digest for {name} {version} on {target} must equal the locked digest"
        );
        assert_eq!(closure["qualified"], serde_json::json!(true));
        assert_eq!(
            *version, manifest.version,
            "lock version for {name} must equal the manifest's version"
        );
        assert_eq!(
            harnesses[*name]["package"].as_str(),
            Some(manifest.package.as_str()),
            "lock package for {name} must equal the manifest's package"
        );
        // The lock's anchors let a parent resolve each source root from its own
        // process paths without reading the manifest; each anchor must name the
        // manifest's executable, interpreter, or entrypoint node for that root.
        let anchors = entry["closure"]["anchors"]
            .as_object()
            .expect("lock closure publishes anchors");
        assert_eq!(
            anchors.keys().collect::<Vec<_>>(),
            manifest.source_roots.iter().collect::<Vec<_>>(),
            "anchors for {name} cover exactly the manifest's source roots"
        );
        for (root, anchor) in anchors {
            let from = anchor["from"].as_str().expect("anchor names its source");
            let expected_path = match from {
                "executable" => manifest.executable.as_deref(),
                "interpreter" => manifest.interpreter.as_deref(),
                "entrypoint" => manifest.entrypoint.as_deref(),
                other => panic!("anchor for {name}/{root} names unknown source {other}"),
            }
            .unwrap_or_else(|| panic!("manifest for {name} has no {from} for root {root}"));
            let node = manifest
                .nodes
                .iter()
                .find(|node| node.path == expected_path && node.source_root == *root)
                .unwrap_or_else(|| {
                    panic!("manifest for {name} has no node {expected_path} under {root}")
                });
            assert_eq!(
                anchor["source_path"].as_str(),
                Some(node.source_path.as_str()),
                "anchor source path for {name}/{root} must be the node's source path"
            );
            // A parent sends a candidate for an npm install only when each package directory the anchor lists
            // holds that package at that version, so the list is every npm package directory the manifest pins
            // under the root, with the anchor's own package at the closure's version.
            let packages = anchor.get("packages");
            assert_eq!(
                packages.is_some(),
                from == "entrypoint",
                "the entrypoint anchor for {name}/{root} lists its pinned packages"
            );
            if let Some(packages) = packages {
                let packages = packages
                    .as_object()
                    .expect("anchor packages map directories to versions");
                let pinned: std::collections::BTreeSet<String> = manifest
                    .nodes
                    .iter()
                    .filter(|pinned| pinned.source_root == *root)
                    .filter_map(|pinned| npm_package_directory(&pinned.path))
                    .collect();
                assert_eq!(
                    packages
                        .keys()
                        .cloned()
                        .collect::<std::collections::BTreeSet<_>>(),
                    pinned,
                    "packages for {name}/{root} are the npm package directories the manifest pins"
                );
                for (directory, version) in packages {
                    assert!(
                        manifest
                            .nodes
                            .iter()
                            .any(|pinned| pinned.source_root == *root
                                && pinned.path == format!("{directory}/package.json")),
                        "manifest for {name} pins {directory}/package.json"
                    );
                    assert!(version.is_string(), "{directory} names a version");
                }
                let owner = npm_package_directory(&node.path).expect("anchor package");
                assert_eq!(
                    packages[&owner].as_str(),
                    Some(manifest.version.as_str()),
                    "the anchor's package carries the closure's version"
                );
            }
        }
    }
}

/// The npm package directory holding `path`: the path through its last `node_modules/<name>`, or
/// `node_modules/@scope/<name>`, segment.
fn npm_package_directory(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split('/').collect();
    let npm = parts[..parts.len() - 1]
        .iter()
        .rposition(|part| *part == "node_modules")?;
    let end = npm
        + if parts.get(npm + 1)?.starts_with('@') {
            3
        } else {
            2
        };
    (end < parts.len()).then(|| parts[..end].join("/"))
}

/// The lock states the Pi closure's Pi and Node releases twice: as `harnesses.pi.version` and
/// `harness_runtimes.node`, and in the manifest's file name. The Pi plugin withholds a Pi candidate
/// from a Node release other than `harness_runtimes.node`, and no other check ties that field to the
/// manifest, so a move that changed one copy alone would pass the rest. The interpreter's bytes are
/// held to the manifest by the closure's own hash check when it is materialized, which this test
/// does not repeat.
#[test]
fn the_pi_manifest_path_names_the_locked_pi_and_node_releases() {
    let lock: serde_json::Value =
        serde_json::from_str(daemon::production_inputs::PRODUCTION_INPUTS_LOCK_JSON)
            .expect("production inputs lock parses");
    let node = lock["harness_runtimes"]["node"]
        .as_str()
        .expect("lock names the Node release");
    for row in supported_platforms() {
        let machine = |key: &str| row[key].as_str().expect("the row's machine").to_owned();
        let platform = format!("{}-{}", machine("os"), machine("cpu"));
        let closures = &lock["platforms"][target_of(&row)]["closures"]["pi"];
        for (pi, closure) in closures.as_object().expect("the platform's Pi closures") {
            let name = format!("pi-{platform}-{pi}-node-{node}.json");
            assert_eq!(
                closure["manifest_path"].as_str(),
                Some(format!("release/harness-closures/{name}").as_str()),
                "the Pi manifest's file name must carry its platform, its release and harness_runtimes.node"
            );
        }
    }
}

/// `production-inputs.lock.json` repeats the contract's install layouts and model
/// lane, and holds one block for each platform of the contract. Pinning each copy
/// independently lets them drift; this holds the two files to one value.
#[test]
fn lock_platform_blocks_match_the_release_contract() {
    let contract: serde_json::Value =
        serde_json::from_str(daemon::release_contract::RELEASE_CONTRACT_JSON)
            .expect("release contract parses");
    let lock: serde_json::Value =
        serde_json::from_str(daemon::production_inputs::PRODUCTION_INPUTS_LOCK_JSON)
            .expect("production inputs lock parses");

    assert_eq!(
        lock["install_layouts"], contract["install_layouts"],
        "lock install layouts must equal the contract's"
    );

    for key in ["execution_provider", "id"] {
        assert_eq!(
            lock["model_lane"][key], contract["model_lane"][key],
            "lock model_lane.{key} must equal the contract's"
        );
    }

    let blocks = lock["platforms"].as_object().expect("the lock's platforms");
    let supported = supported_platforms();
    assert_eq!(
        blocks
            .keys()
            .map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>(),
        supported.iter().map(target_of).collect(),
        "the lock has one block for each supported platform"
    );
}

/// The published `closure_manifest_schema` mirrors `host_runtime::harness_closure`'s
/// `deny_unknown_fields` types. A field or variant added in Rust without a doc
/// update would otherwise drift silently; this derives the published lists from
/// the serde types themselves.
#[test]
fn published_closure_manifest_schema_matches_the_runtime_types() {
    use host_runtime::harness_closure::{
        CLOSURE_SCHEMA, ClosureDependency, ClosureNode, DependencyKind, NodeKind,
    };

    let doc = release_file("provider-credentials.json");
    let schema = &doc["closure_manifest_schema"];

    assert_eq!(
        schema["id"].as_str(),
        Some(CLOSURE_SCHEMA),
        "published schema id must be the id the runtime validates"
    );

    fn object_keys(value: &serde_json::Value) -> Vec<String> {
        value
            .as_object()
            .expect("serialized struct is an object")
            .keys()
            .cloned()
            .collect()
    }
    fn published_strings(value: &serde_json::Value) -> Vec<String> {
        value
            .as_array()
            .expect("published list is an array")
            .iter()
            .map(|v| v.as_str().expect("published list entry").to_owned())
            .collect()
    }

    let node = ClosureNode {
        path: String::new(),
        source_root: String::new(),
        source_path: String::new(),
        kind: NodeKind::Data,
        mode: 0,
        size_bytes: 0,
        sha256: String::new(),
        dependencies: Vec::new(),
    };
    let manifest = ClosureManifest {
        schema: String::new(),
        harness: String::new(),
        package: String::new(),
        version: String::new(),
        argument_variant: String::new(),
        source_roots: Vec::new(),
        executable: None,
        interpreter: None,
        entrypoint: None,
        extensions: Vec::new(),
        nodes: Vec::new(),
    };
    let dependency = ClosureDependency {
        path: String::new(),
        kind: DependencyKind::Static,
    };

    let mut manifest_fields = object_keys(&serde_json::to_value(&manifest).unwrap());
    manifest_fields.sort();
    assert_eq!(
        published_strings(&schema["fields"]),
        manifest_fields,
        "published manifest fields must equal ClosureManifest's serialized keys"
    );

    let mut node_fields = object_keys(&serde_json::to_value(&node).unwrap());
    node_fields.sort();
    assert_eq!(
        published_strings(&schema["node"]["fields"]),
        node_fields,
        "published node fields must equal ClosureNode's serialized keys"
    );

    let mut dependency_fields = object_keys(&serde_json::to_value(&dependency).unwrap());
    dependency_fields.sort();
    assert_eq!(
        published_strings(&schema["dependency"]["fields"]),
        dependency_fields,
        "published dependency fields must equal ClosureDependency's serialized keys"
    );

    // Adding an enum variant breaks these matches at compile time, which
    // forces the lists below (and the published doc) to be revisited.
    let node_kinds = [
        NodeKind::Interpreter,
        NodeKind::Executable,
        NodeKind::Module,
        NodeKind::NativeAddon,
        NodeKind::Extension,
        NodeKind::Data,
    ];
    for kind in node_kinds {
        match kind {
            NodeKind::Interpreter
            | NodeKind::Executable
            | NodeKind::Module
            | NodeKind::NativeAddon
            | NodeKind::Extension
            | NodeKind::Data => {}
        }
    }
    let mut node_kind_names: Vec<String> = node_kinds
        .iter()
        .map(|kind| {
            serde_json::to_value(kind)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    node_kind_names.sort();
    assert_eq!(
        published_strings(&schema["node_kinds"]),
        node_kind_names,
        "published node kinds must equal NodeKind's serialized variants"
    );

    let dependency_kinds = [
        DependencyKind::Static,
        DependencyKind::FiniteDynamic,
        DependencyKind::Native,
    ];
    for kind in dependency_kinds {
        match kind {
            DependencyKind::Static | DependencyKind::FiniteDynamic | DependencyKind::Native => {}
        }
    }
    let mut dependency_kind_names: Vec<String> = dependency_kinds
        .iter()
        .map(|kind| {
            serde_json::to_value(kind)
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    dependency_kind_names.sort();
    assert_eq!(
        published_strings(&schema["dependency"]["kinds"]),
        dependency_kind_names,
        "published dependency kinds must equal DependencyKind's serialized variants"
    );
}

/// The committed f32 bundle manifest and corpus are the bytes the lock pins, and the
/// manifest's fingerprint is the canonical embedding-space fingerprint over them. The
/// literals restate the approved artifact identities independently of the lock.
#[test]
fn committed_f32_bundle_matches_the_approved_identities_and_the_lock() {
    use host_runtime::local_embeddings::bundle::{BundleManifest, canonical_fingerprint};
    use sha2::Digest as _;

    let sha256 = |bytes: &[u8]| format!("{:x}", sha2::Sha256::digest(bytes));
    let bundle_dir = format!(
        "{}/../../release/local-embeddings/gte-modernbert-base-f32",
        env!("CARGO_MANIFEST_DIR")
    );
    let corpus = std::fs::read(format!("{bundle_dir}/corpus.json")).expect("corpus");
    assert_eq!(corpus.len(), 49_056);
    assert_eq!(
        sha256(&corpus),
        "df864f8a8ab3c914b9be5dbd340f9a1f83061b75a0a735845babdeb9db5e266d"
    );
    let manifest_bytes = std::fs::read(format!("{bundle_dir}/manifest.json")).expect("manifest");
    let manifest: BundleManifest =
        serde_json::from_slice(&manifest_bytes).expect("manifest parses");
    assert_eq!(manifest.model, "gte-modernbert-base-f32");
    assert_eq!(
        manifest.model_file.sha256,
        "947f31df7effaeec4edb57c50e4ed7e0f2034d9336063f92615b92e3e0d24d78"
    );
    assert_eq!(manifest.corpus.sha256, sha256(&corpus));
    assert_eq!(manifest.fingerprint, canonical_fingerprint(&manifest));

    let lock: serde_json::Value =
        serde_json::from_str(daemon::production_inputs::PRODUCTION_INPUTS_LOCK_JSON)
            .expect("production inputs lock parses");
    let inputs = &lock["inputs"];
    let x64 = &lock["platforms"]["linux-x64-gnu"];
    let ort = &x64["inputs"]["ort_runtime"];
    let pinned = |key: &str| {
        (
            inputs[key]["sha256"].as_str().expect("sha256").to_owned(),
            inputs[key]["size_bytes"].as_u64().expect("size"),
        )
    };
    assert_eq!(
        pinned("bundle_manifest"),
        (sha256(&manifest_bytes), manifest_bytes.len() as u64)
    );
    assert_eq!(pinned("corpus"), (sha256(&corpus), corpus.len() as u64));
    assert_eq!(
        pinned("model_onnx"),
        (manifest.model_file.sha256.clone(), 596_392_315)
    );
    for (key, artifact) in [
        ("tokenizer", &manifest.tokenizer.tokenizer),
        ("config", &manifest.tokenizer.config),
        ("special_tokens_map", &manifest.tokenizer.special_tokens_map),
        ("tokenizer_config", &manifest.tokenizer.tokenizer_config),
    ] {
        assert_eq!(pinned(key).0, artifact.sha256, "{key} digest");
        assert_eq!(
            inputs[key]["payload_path"].as_str(),
            Some(format!("payload/model/gte-modernbert-base-f32/{}", artifact.name).as_str())
        );
    }
    assert_eq!(
        (&ort["sha256"], &ort["size_bytes"]),
        (
            &serde_json::json!("ffc84d48e845cf0b562ba4ea5ca32aaafc0d4069019fef4f63095b307d0270ad"),
            &serde_json::json!(22_065_056)
        )
    );
    assert_eq!(
        ort["archive"],
        serde_json::json!({
            "member": "onnxruntime-linux-x64-1.24.2/lib/libonnxruntime.so.1.24.2",
            "sha256": "43725474ba5663642e17684717946693850e2005efbd724ac72da278fead25e6",
            "size_bytes": 8_123_282
        })
    );
    assert_eq!(lock["model_lane"]["id"], "gte-modernbert-base-f32");
    assert_eq!(
        x64["package_size_limits_bytes"]["unpacked_max"],
        900 * 1024 * 1024
    );
}

#[test]
fn source_health_vocabulary_matches_the_release_contract() {
    use host_runtime::model_execution::source_health::{
        MAX_EXPIRES_IN_SECONDS, MAX_NEXT_RETRY_IN_SECONDS, SourceKind, SourceState,
    };
    let contract: serde_json::Value =
        serde_json::from_str(daemon::release_contract::RELEASE_CONTRACT_JSON).expect("contract");
    let vocabulary = &contract["aws_credentials"];
    let kinds = SourceKind::ALL.map(SourceKind::as_str);
    let states = SourceState::ALL.map(SourceState::as_str);
    assert_eq!(vocabulary["kinds"], serde_json::json!(kinds));
    assert_eq!(vocabulary["states"], serde_json::json!(states));
    assert_eq!(vocabulary["max_expires_in_seconds"], MAX_EXPIRES_IN_SECONDS);
    assert_eq!(
        vocabulary["max_next_retry_in_seconds"],
        MAX_NEXT_RETRY_IN_SECONDS
    );
}

/// The number of connections that the texts for a full daemon name is the daemon's. The test of the start notices holds
/// the texts to the same file.
#[test]
fn the_texts_for_a_full_daemon_have_the_number_of_its_connections() {
    let named: serde_json::Value = serde_json::from_str(include_str!(
        "../../../packages/opencode-plugin/src/shared/host-lifecycle/__fixtures__/connections.json"
    ))
    .expect("the fixture is JSON");
    let connections = host_runtime::HostLimits::default().max_connections;
    assert_eq!(connections, 16);
    assert_eq!(
        named,
        serde_json::json!({"max_connections": connections, "in_words": "sixteen"})
    );
}

/// The portable contract's section on the default branch's build names the number of this daemon's connections, and one
/// less for a host's gateways, since a stop by command connects too. A changed bound fails here, beside the two
/// sentences to change.
#[test]
fn the_portable_contract_has_the_number_of_a_later_builds_connections() {
    let document = include_str!("../../../docs/portable-contract.md");
    let (_, later) = document
        .split_once("\n## What the default branch's build serves\n")
        .expect("the section on the default branch's build");
    let later = later.split("\n## ").next().unwrap_or_default();
    let later = later.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(host_runtime::HostLimits::default().max_connections, 16);
    for stated in [
        "Sixteen connections for the daemon's clients",
        "binds at most fifteen gateways at a time",
    ] {
        assert!(later.contains(stated), "{stated}");
    }
}

/// The portable contract's Deployment section pairs the reason of a data root that is too long, of one the rule
/// refuses, and of a start whose copy a limit on file size refused, with the remediation the release file gives that
/// reason. A sentence that names another remediation, or a reason the release file does not hold, fails here.
#[test]
fn the_portable_contract_pairs_three_reasons_with_their_remediations() {
    let document = include_str!("../../../docs/portable-contract.md");
    let document = document.split_whitespace().collect::<Vec<_>>().join(" ");
    let contract = release_file("host-release.json");
    let failing = contract["cli"]["reasons"]["failing_by_precedence"]
        .as_array()
        .expect("the failing reasons");
    for reason in [
        "data_dir_too_long",
        "data_dir_insecure",
        "native_payload_invalid",
    ] {
        let entry = failing.iter().find(|entry| entry["id"] == reason);
        let remediation = entry.and_then(|entry| entry["remediation"].as_str());
        let remediation = remediation.unwrap_or_else(|| panic!("{reason} has no remediation"));
        let sentence = format!("the reason `{reason}` and the remediation `{remediation}`");
        assert!(document.contains(&sentence), "{sentence}");
    }
}
