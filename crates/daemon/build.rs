//! Writes what the daemon has of its platform: the row of `release/host-release.json` for this build's target, and the
//! harness closures that `release/production-inputs.lock.json` qualifies there. A target without a row gets neither.

fn main() {
    let row = platform_table::emit_cfg();
    let lock = platform_table::release_file("production-inputs.lock.json");
    let (mut platform, mut closures) = ("None".to_owned(), String::new());
    if let Some(row) = row {
        let text = |key: &str| row[key].as_str().expect("the row names it").to_owned();
        let (target, package) = (text("target"), text("package"));
        platform = format!("Some(Platform {{ target: {target:?}, package: {package:?} }})");
        for [harness, digest, manifest] in platform_table::qualified_closures(&lock, &target) {
            let manifest = manifest
                .strip_prefix("release/")
                .expect("a path in release/");
            let path = platform_table::release_path(manifest);
            closures += &format!("({harness:?}, {digest:?}, include_str!({path:?})),\n");
        }
    }
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    std::fs::write(format!("{out}/build_platform.rs"), platform).expect("the row is written");
    std::fs::write(
        format!("{out}/harness_closures.rs"),
        format!("&[{closures}]"),
    )
    .expect("the closures are written");
}
