//! Runs one directory of case files on one build that stands outside the checkout, and prints each case's result.
//! Seat h685 used it to lay the version 2 case files of a release tag and of the default branch beside the builds of
//! both: `cross_build <eidnara-host> <payload dir> <payload manifest digest> <case directory> <data root> [client]`.
//! The data root is an empty directory of mode 0700 that the caller made; `client` asks for a client's reading.

use portable_conformance::{BuildProvider, CaseResult, Launch, run_dir};
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [launcher, payload, digest, cases, data, rest @ ..] = args.as_slice() else {
        eprintln!("usage: cross_build LAUNCHER PAYLOAD-DIR DIGEST CASE-DIR DATA-ROOT [client]");
        std::process::exit(2);
    };
    let env = ["HOME", "XDG_CONFIG_HOME"]
        .into_iter()
        .filter_map(|name| std::env::var_os(name).map(|value| (name.into(), value)))
        .collect();
    let launch = Launch {
        launcher: launcher.into(),
        start_args: [
            "--payload-dir",
            payload,
            "--payload-manifest-digest",
            digest,
        ]
        .map(Into::into)
        .to_vec(),
        env,
    };
    let mut provider = BuildProvider::new(launch, Path::new(data)).expect("the provider");
    if rest.first().is_some_and(|word| word == "client") {
        provider.read_as_a_client();
    }
    let report = run_dir(&mut provider, Path::new(cases), "seat h685");
    provider.stop().expect("the daemon stops");
    let report = report.expect("the case files load");
    let (mut pass, mut fail, mut not_served) = (0, 0, 0);
    for case in &report.cases {
        match &case.result {
            CaseResult::Pass => pass += 1,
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
        "TOTAL\tcases {}\tpass {pass}\tfail {fail}\tnot_served {not_served}\tlisted_but_not_served {}\tbound_versions {:?}\tpassed {}\tprogram {:?}\tpassed_over {}",
        report.cases.len(),
        report.listed_but_not_served.len(),
        report.bound_versions,
        report.passed,
        report.program,
        report.passed_over.len(),
    );
    for place in &report.passed_over {
        println!("PASSED_OVER\t{place}");
    }
}
