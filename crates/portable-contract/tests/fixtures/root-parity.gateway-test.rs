// Where this file goes: it is the gateway's side of `root-parity.json`, kept beside the fixture because this
// branch holds no gateway crate. Append everything below this comment to
// `crates/portable-gateway/src/identity.rs` on #1332's branch, where `mapped_root` is private; the path in its
// `include_str!` is written for that place. It ran there at 8f9a005e1: `cargo test -p portable-gateway --lib
// --locked root_parity` passes, and `cargo fmt --check` and clippy with `-D warnings` are clean.

/// The gateway's side of `crates/portable-contract/tests/fixtures/root-parity.json`: the root vectors that the
/// plugin's own function runs too, in `packages/opencode-plugin/src/features/context/project-root-parity.test.ts`.
/// A case with `root` holds the plugin and the gateway together; a case with `plugin` and `crate` holds a named
/// difference in place.
#[cfg(all(test, unix))]
mod root_parity_tests {
    use std::path::{Path, PathBuf};

    use serde_json::Value;

    use super::mapped_root;

    /// The fixture's tree under a fresh directory, removed when the test ends.
    struct Tree(PathBuf);

    impl Tree {
        fn build(entries: &[Value]) -> Self {
            let made = std::env::temp_dir().join(format!("root-parity-{}", std::process::id()));
            std::fs::create_dir(&made).expect("the tree's directory is new");
            let base = std::fs::canonicalize(&made).expect("the tree's directory resolves");
            let tree = Self(base);
            // A `.git` above the tree would be the root of every case that expects none.
            for above in tree.0.ancestors() {
                assert!(
                    !above.join(".git").exists(),
                    "{} holds .git",
                    above.display()
                );
            }
            for entry in entries {
                if let Some(dir) = entry["dir"].as_str() {
                    std::fs::create_dir_all(tree.0.join(dir)).expect("a directory is made");
                } else if let Some(file) = entry["file"].as_str() {
                    std::fs::write(tree.0.join(file), "gitdir: elsewhere\n")
                        .expect("a file is written");
                } else {
                    let link = entry["link"]
                        .as_str()
                        .expect("an entry is a dir, a file or a link");
                    let to = entry["to"].as_str().expect("a link names its target");
                    std::os::unix::fs::symlink(to, tree.0.join(link)).expect("a link is made");
                }
            }
            tree
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_root_vectors() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../portable-contract/tests/fixtures/root-parity.json"
        ))
        .expect("the fixture parses");
        let tree = Tree::build(fixture["tree"].as_array().expect("tree is a list"));
        let cases = fixture["cases"].as_array().expect("cases is a list");
        assert!(!cases.is_empty());
        for case in cases {
            let expected = if case.get("root").is_some() {
                assert!(
                    case.get("plugin").is_none() && case.get("crate").is_none(),
                    "{case}"
                );
                &case["root"]
            } else {
                assert!(
                    case["why"].is_string() && case["plugin"] != case["crate"],
                    "{case}"
                );
                &case["crate"]
            };
            // `Path::join` keeps a parent component, as the spelling a host sends holds it.
            let directory = tree.0.join(
                case["directory"]
                    .as_str()
                    .expect("a case names a directory"),
            );
            let home = case["home"].as_str().map(|home| tree.0.join(home));
            let got = mapped_root(&directory, home.as_deref()).map(|root| {
                let relative: &Path = root
                    .strip_prefix(&tree.0)
                    .expect("the root lies in the tree");
                Value::from(relative.to_str().expect("the tree's names are UTF-8"))
            });
            assert_eq!(got.unwrap_or(Value::Null), *expected, "{}", case["name"]);
        }
    }
}
