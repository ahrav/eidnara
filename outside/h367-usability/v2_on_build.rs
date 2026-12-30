//! Seat h367's run: version 2's case files against a real build behind a launcher of the seat's own, as the README's
//! section on the conformance suite gives it. usage: h367_v2_on_build <eidnara-host> <payload dir> <digest> <data root>
//! <home> <revision>
use std::ffi::OsString;
use std::path::PathBuf;

use portable_conformance::{BuildProvider, Launch, fixtures_version_2_dir, run_dir};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let mut next = || args.next().expect("six arguments");
    let launcher = PathBuf::from(next());
    let (payload, digest) = (next(), next());
    let data_root = PathBuf::from(next());
    let home = next();
    let revision = next().into_string().expect("a revision in UTF-8");
    let launch = Launch {
        launcher,
        start_args: vec![
            OsString::from("--payload-dir"),
            payload,
            OsString::from("--payload-manifest-digest"),
            digest,
        ],
        env: vec![
            (OsString::from("PATH"), OsString::from("/usr/bin:/bin")),
            (OsString::from("HOME"), home),
        ],
    };
    let mut provider = BuildProvider::new(launch, &data_root).expect("the build starts");
    let report = run_dir(&mut provider, &fixtures_version_2_dir(), &revision).expect("the case files load");
    println!("{}", serde_json::to_string(&report).expect("a report encodes"));
    provider.stop().expect("the daemon stops");
}
