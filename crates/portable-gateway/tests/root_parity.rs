//! The crate's guard on `fixtures/root-parity.json`, the root vectors that `mapped_root` runs in
//! `src/identity.rs` and the plugin's own function runs in
//! `packages/opencode-plugin/src/features/context/project-root-parity.test.ts`. The plugin reads its own copy, in
//! `__fixtures__` beside its test, and each side checks that the two copies are equal, so a change of one copy
//! alone fails on the side whose checks the change runs.

/// The plugin's copy of the root vectors is the crate's, byte for byte.
#[test]
fn the_plugin_s_copy_of_the_root_vectors_is_the_crate_s() {
    let plugin = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packages/opencode-plugin/src/features/context/__fixtures__/root-parity.json"
    ))
    .expect("the plugin's copy is read");
    assert!(
        plugin == include_bytes!("fixtures/root-parity.json"),
        "the plugin's copy of the root vectors differs from the crate's"
    );
}
