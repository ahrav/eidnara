//! One run of the conformance suite from a second repository, by the README's blocks: a build, a set of case files,
//! and a client's program between them or none. Prints the report as JSON on standard output.
use portable_conformance::{BuildProvider, Launch, ThroughProgram, Variation, fixtures_dir, fixtures_version_2_dir, run_dir};
use std::ffi::OsString;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

fn arg(name: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(word) = args.next() {
        if word == name {
            return args.next();
        }
    }
    None
}

fn main() {
    let build = arg("--build").expect("--build pinned | <unpacked package directory>");
    let cases = arg("--cases").expect("--cases 1 | 2 | <directory>");
    let data = PathBuf::from(arg("--data").expect("--data <a new directory's name>"));
    std::fs::DirBuilder::new().mode(0o700).create(&data).expect("a new data root");
    let fixtures = fixtures_dir();
    let repository = fixtures.ancestors().nth(3).unwrap().to_path_buf();
    let dir = match cases.as_str() {
        "1" => fixtures.clone(),
        "2" => fixtures_version_2_dir(),
        other => PathBuf::from(other),
    };
    let mut provider = if build == "pinned" {
        BuildProvider::from_release(&repository, &data).unwrap()
    } else if let Some(launcher) = arg("--place") {
        // The client's program in a gateway's place, behind a launcher of this seat's.
        let package = Path::new(&build);
        let host = package.join("payload/bin/eidnara-host");
        let mut env: Vec<(OsString, OsString)> = vec![
            ("PATH".into(), std::env::var_os("PATH").unwrap()),
            ("H569_FILTER".into(), arg("--filter").expect("--filter").into()),
            ("H569_HOST".into(), host.clone().into()),
        ];
        if let Some(mistake) = arg("--mistake") {
            env.push(("H569_MISTAKE".into(), mistake.into()));
        }
        let launch = Launch {
            launcher: launcher.into(),
            start_args: vec![
                "--payload-dir".into(),
                package.into(),
                "--payload-manifest-digest".into(),
                arg("--digest").expect("--digest").into(),
            ],
            env,
        };
        let mut provider = BuildProvider::new(launch, &data).unwrap();
        provider.name_program(&host).unwrap();
        provider
    } else {
        let package = Path::new(&build);
        let launch = Launch {
            launcher: package.join("payload/bin/eidnara-host"),
            start_args: vec![
                "--payload-dir".into(),
                package.into(),
                "--payload-manifest-digest".into(),
                arg("--digest").expect("--digest").into(),
            ],
            env: Vec::new(),
        };
        BuildProvider::new(launch, &data).unwrap()
    };
    if arg("--reading").as_deref() == Some("client") {
        provider.read_as_a_client();
    }
    let revision = arg("--revision").unwrap_or_else(|| "h569".into());
    let report = match arg("--program") {
        None => {
            let report = run_dir(&mut provider, &dir, &revision);
            provider.stop().unwrap();
            report
        }
        Some(program) => {
            let program: Vec<OsString> = program.split(' ').map(OsString::from).collect();
            let env: Vec<(OsString, OsString)> =
                arg("--mistake").map(|m| ("H569_MISTAKE".into(), m.into())).into_iter().collect();
            let pipes = arg("--pipes").map_or_else(|| data.clone(), PathBuf::from);
            let mut through = ThroughProgram::new(provider, program, env, pipes);
            if arg("--varied").is_some() {
                through = through.varied(Variation::ALL);
            }
            let report = run_dir(&mut through, &dir, &revision);
            match through.into_inner() {
                Ok(mut provider) => provider.stop().unwrap(),
                Err(failure) => eprintln!("into_inner: {failure:?}"),
            }
            report
        }
    };
    let report = report.unwrap();
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
