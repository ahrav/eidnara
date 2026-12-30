//! Seat h302's grid runner: the case files of one directory run through this release's own `BuildProvider`
//! against the `eidnara-host` of any build. Arguments: launcher, data root, payload directory, case directory, and
//! optionally the word `as-a-client`, under which the provider reads each answer as a client of the contract does.
//! It prints the suite's report as one JSON line, or one line that opens `GRID-ERROR`, and behind it one line that opens
//! `GRID-AHEAD` for each sentence of what the build sent that this release does not define.

use std::path::PathBuf;

use portable_conformance::{BuildProvider, Launch, run_dir};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let launcher = PathBuf::from(args.next().expect("launcher"));
    let data_root = PathBuf::from(args.next().expect("data root"));
    let payload = args.next().expect("payload directory");
    let cases = PathBuf::from(args.next().expect("case directory"));
    let as_a_client = args.next().is_some_and(|word| word == "as-a-client");
    let launch = Launch {
        launcher,
        start_args: vec!["--payload-dir".into(), payload],
        env: vec![
            ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
            ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
        ],
    };
    let mut provider = match BuildProvider::new(launch, &data_root) {
        Ok(provider) => provider,
        Err(error) => {
            println!("GRID-ERROR provider: {error:?}");
            return;
        }
    };
    if as_a_client {
        provider.read_as_a_client();
    }
    match run_dir(&mut provider, &cases, "h302-grid") {
        Ok(report) => println!(
            "{}",
            serde_json::to_string(&report).expect("the report is JSON")
        ),
        Err(error) => println!("GRID-ERROR cases: {error:?}"),
    }
    for sentence in provider.ahead() {
        println!(
            "GRID-AHEAD the build is ahead of this suite's release, which is the side to update: {sentence}"
        );
    }
    if let Err(error) = provider.stop() {
        println!("GRID-ERROR stop: {error:?}");
    }
}
