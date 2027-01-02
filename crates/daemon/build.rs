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
        let harnesses = lock["harnesses"].as_object().expect("the lock's harnesses");
        for (harness, first) in harnesses {
            let also = first["also_qualified"].as_array().into_iter().flatten();
            let own = &lock["platforms"][&target]["closures"][harness];
            for release in std::iter::once(first).chain(also) {
                let closure = &own[release["version"].as_str().expect("the release's version")];
                if closure["qualified"] != true {
                    continue;
                }
                let digest = closure["sha256"].as_str().expect("the closure's digest");
                let manifest = closure["manifest_path"].as_str();
                let manifest = manifest.and_then(|path| path.strip_prefix("release/"));
                let path = platform_table::release_path(manifest.expect("a path in release/"));
                closures += &format!("({harness:?}, {digest:?}, include_str!({path:?})),\n");
            }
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
