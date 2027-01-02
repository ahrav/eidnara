//! Runs one directory of case files through a client that is a program, on a build outside the checkout, and prints
//! each case's result. Seat h685 used it to hold a Perl client to the suite:
//! `through_program <eidnara-host> <payload dir> <digest> <case dir> <data root> <pipes dir> <vary> <program> [<arg>...]`,
//! where `<vary>` is `none`, `all`, or one variation's name in lower case.

use portable_conformance::{BuildProvider, CaseResult, Launch, ThroughProgram, Variation, run_dir};
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [
        launcher,
        payload,
        digest,
        cases,
        data,
        pipes,
        vary,
        program @ ..,
    ] = args.as_slice()
    else {
        eprintln!(
            "usage: through_program LAUNCHER PAYLOAD-DIR DIGEST CASE-DIR DATA-ROOT PIPES-DIR VARY PROGRAM..."
        );
        std::process::exit(2);
    };
    let vary: Vec<Variation> = match vary.as_str() {
        "none" => Vec::new(),
        "all" => Variation::ALL.to_vec(),
        name => Variation::ALL
            .iter()
            .copied()
            .filter(|one| format!("{one:?}").eq_ignore_ascii_case(name))
            .collect(),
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
    let provider = BuildProvider::new(launch, Path::new(data)).expect("the provider");
    let program = program.iter().map(Into::into).collect();
    let mut through =
        ThroughProgram::new(provider, program, Vec::new(), PathBuf::from(pipes)).varied(&vary);
    let report = run_dir(&mut through, Path::new(cases), "seat h685");
    match through.into_inner() {
        Ok(mut provider) => provider.stop().expect("the daemon stops"),
        Err(left) => println!("LEFT\t{left:?}"),
    }
    let report = report.expect("the case files load");
    let (mut pass, mut fail, mut not_served) = (0, 0, 0);
    for case in &report.cases {
        match &case.result {
            CaseResult::Pass => pass += 1,
            CaseResult::Fail { step, reason } => {
                fail += 1;
                println!("FAIL\t{}\tstep {step:?}\t{reason}", case.name);
            }
            CaseResult::NotServed { .. } => not_served += 1,
        }
    }
    println!(
        "TOTAL\tcases {}\tpass {pass}\tfail {fail}\tnot_served {not_served}\tpassed {}",
        report.cases.len(),
        report.passed
    );
}
