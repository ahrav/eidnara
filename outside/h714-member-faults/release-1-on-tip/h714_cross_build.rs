//! Seat h714: the release tag's own runner over one directory of case files and one build outside the checkout,
//! after seat h685's `cross_build_at_the_release_tag.rs`. The launcher may be a script that records each gateway.
use portable_conformance::{BuildProvider, CaseResult, Launch, run_dir};
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [launcher, payload, digest, cases, data] = args.as_slice() else {
        eprintln!("usage: h714_cross_build LAUNCHER PAYLOAD-DIR DIGEST CASE-DIR DATA-ROOT");
        std::process::exit(2);
    };
    let env = ["HOME", "XDG_CONFIG_HOME", "PATH", "H714_REC", "H714_HOST", "H714_FILTER", "CLIENT_FILTER_LOG"]
        .into_iter()
        .filter_map(|name| std::env::var_os(name).map(|value| (name.into(), value)))
        .collect();
    let launch = Launch {
        launcher: launcher.into(),
        start_args: ["--payload-dir", payload, "--payload-manifest-digest", digest].map(Into::into).to_vec(),
        env,
    };
    let mut provider = BuildProvider::new(launch, Path::new(data)).expect("the provider");
    let report = run_dir(&mut provider, Path::new(cases), "seat h714");
    provider.stop().expect("the daemon stops");
    let report = report.expect("the case files load");
    let (mut pass, mut fail, mut not_served) = (0, 0, 0);
    for case in &report.cases {
        match &case.result {
            CaseResult::Pass => {
                pass += 1;
                println!("PASS\t{}", case.name);
            }
            CaseResult::Fail { step, reason } => {
                fail += 1;
                println!("FAIL\t{}\tstep {step:?}\t{reason}", case.name);
            }
            CaseResult::NotServed { capability } => {
                not_served += 1;
                println!("NOT_SERVED\t{}\t{capability:?}", case.name);
            }
        }
    }
    println!(
        "TOTAL\tcases {}\tpass {pass}\tfail {fail}\tnot_served {not_served}\tlisted_but_not_served {}\tpassed {}",
        report.cases.len(),
        report.listed_but_not_served.len(),
        report.passed
    );
}
