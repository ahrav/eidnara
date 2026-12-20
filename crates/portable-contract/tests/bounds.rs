//! The crate's constants hold the values the document states, and the crate depends on `serde` and
//! `serde_json` alone (ID4); dev-dependencies stay outside that rule.

#[test]
fn each_bound_holds_the_documents_value() {
    use portable_contract as c;
    assert_eq!(c::CONTRACT_VERSION, 1);
    assert_eq!(c::SERVED_VERSIONS, &[1]);
    assert_eq!(c::MAX_LINE_BYTES, 16_777_216);
    assert_eq!(c::REQUEST_ID_BYTES, (1, 128));
    assert_eq!(c::HANDLE_BYTES, (1, 128));
    assert_eq!(c::NAME_BYTES, (1, 256));
    assert_eq!(c::WORD_BYTES, (1, 64));
    assert_eq!(c::MAX_DIRECTORY_BYTES, 4096);
    assert_eq!(c::MAX_LIST_ENTRIES, 16);
    assert_eq!(c::MAX_QUERY_BYTES, 4096);
    assert_eq!(c::LIMIT, (1, 32));
    assert_eq!(c::DEADLINE_MS, (1, 5000));
    assert_eq!(c::KEY_BYTES, (1, 512));
    assert_eq!(c::MAX_REVISION, 9_007_199_254_740_991);
    assert_eq!(c::MAX_CANDIDATES, 1024);
    assert_eq!(c::MAX_CANDIDATE_FIELDS, 16);
    assert_eq!(c::MAX_CANDIDATE_FIELDS_TOTAL_BYTES, 4096);
    assert_eq!(c::MAX_TEXT_FIELD_BYTES, 524_288);
    assert_eq!(c::MAX_SOURCE_KIND_BYTES, 4096);
    assert_eq!(c::MAX_LINEAGE_BYTES, 4096);
    assert_eq!(c::CLIENT_GRACE_MS, 250);
    assert_eq!(c::MAX_CHANGED_FOLLOWS, 3);
    assert_eq!(c::RELEASE_1_CORRECTIONS_BOUND, 65_000);
}

#[test]
fn the_crate_depends_on_serde_and_serde_json_alone() {
    let output = std::process::Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
            "--manifest-path",
        ])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let package = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| package["name"] == "portable-contract")
        .unwrap();
    let mut normal: Vec<(&str, &str)> = package["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|dependency| dependency["kind"] != "dev")
        .map(|dependency| {
            (
                dependency["name"].as_str().unwrap(),
                dependency["source"].as_str().unwrap_or("a path"),
            )
        })
        .collect();
    normal.sort_unstable();
    assert_eq!(
        normal,
        [
            (
                "serde",
                "registry+https://github.com/rust-lang/crates.io-index"
            ),
            (
                "serde_json",
                "registry+https://github.com/rust-lang/crates.io-index"
            ),
        ]
    );
}

#[test]
fn the_resolved_graph_of_the_crate_reaches_no_package_of_a_path() {
    let output = std::process::Command::new(env!("CARGO"))
        .args([
            "tree",
            "-p",
            "portable-contract",
            "--edges",
            "normal,build",
            "--locked",
            "--offline",
            "--prefix",
            "none",
            "--format",
            "{p}",
            "--target",
            "all",
            "--all-features",
            "--manifest-path",
        ])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tree = String::from_utf8(output.stdout).unwrap();
    let mut packages = tree.lines();
    assert!(packages.next().unwrap().starts_with("portable-contract "));
    let reached: Vec<&str> = packages.collect();
    assert!(
        reached
            .iter()
            .any(|package| package.starts_with("serde_json "))
    );
    for package in reached {
        for (_, source) in package
            .match_indices(" (")
            .map(|(at, _)| package.split_at(at + 2))
        {
            let drive = matches!(source.as_bytes().get(1..3), Some(b":\\" | b":/"));
            assert!(
                !source.starts_with(['/', '\\']) && !drive,
                "{package} resolves to a path"
            );
        }
    }
}
