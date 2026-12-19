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
}

#[test]
fn the_crate_depends_on_serde_and_serde_json_alone() {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let tables: Vec<&str> = manifest
        .lines()
        .filter(|line| {
            line.starts_with('[')
                && line.contains("dependencies")
                && !line.contains("dev-dependencies")
        })
        .collect();
    assert_eq!(
        tables,
        ["[dependencies]"],
        "one table of normal dependencies"
    );
    let dependencies: Vec<&str> = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap()
        .lines()
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.trim().is_empty())
        .collect();
    assert_eq!(
        dependencies,
        [
            "serde = { workspace = true }",
            "serde_json = { workspace = true }"
        ]
    );
}
