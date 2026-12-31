//! The test seeder: writes one test memory through the gateway crate's own seeding functions, which hold the rule of the
//! marker file, under the data root that the environment names. It takes the arguments of the pinned build's
//! `eidnara-host gateway --seed`, so that one client of the conformance crate seeds both builds; this source's binary has
//! no such mode.
//!
//! `test_seeder gateway --seed <part> [--seed <part>]...` joins the parts as given and writes the statement they make.
//! It prints the written pair as one JSON line and ends with 0. On a failure it prints one line on standard error and ends
//! with 1. For a statement that is refused, or whose outcome is unknown, the line begins as the pinned build's first one
//! does, up to the reason in parentheses, which the conformance crate's build provider reads. No failure's line holds text of the statement. Where standard output refuses
//! the pair's line, the failure says that the statement was written.

use std::io::Write as _;
use std::process::ExitCode;

use portable_gateway::{GatewayConfig, SeedLine};

fn main() -> ExitCode {
    let printed = written().and_then(|pair| {
        let mut stdout = std::io::stdout().lock();
        let printed = writeln!(stdout, "{pair}").and_then(|()| stdout.flush());
        printed.map_err(|error| {
            let kind = error.kind();
            format!("the statement was written, and its line was not printed: {kind}")
        })
    });
    match printed {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            // A standard error that refuses the line changes no status.
            let _ = writeln!(std::io::stderr(), "eidnara-host gateway: seeding {reason}");
            ExitCode::FAILURE
        }
    }
}

/// Writes the statement of the arguments and returns the written pair's line, or why there is none.
fn written() -> Result<String, String> {
    let statement = SeedLine::parse(&statement()?)?;
    let managed = host_runtime::managed_dir_path(None).map_err(|error| error.to_string())?;
    let runtime_dir = host_runtime::runtime_dir_path(None).map_err(|error| error.to_string())?;
    let config = GatewayConfig::new(runtime_dir.join(host_runtime::CONNECTION_FILE_NAME));
    // No pool of async workers: one that still starts while the process ends leaves a line in a trace of the process that
    // the power-cut test cannot read. The client's discovery and its ring still run on threads of their own.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();
    let runtime = runtime.map_err(|error| error.to_string())?;
    let written = runtime.block_on(statement.seed(&config, &managed));
    // A look at a file system that stalls does not hold the exit.
    runtime.shutdown_background();
    let written = written.map_err(|error| error.to_string())?;
    Ok(serde_json::json!(written).to_string())
}

/// The statement that the parts of `gateway --seed <part> [--seed <part>]...` make.
fn statement() -> Result<String, String> {
    let args: Option<Vec<String>> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().ok())
        .collect();
    match args.as_deref() {
        Some([mode, parts @ ..])
            if mode == "gateway"
                && !parts.is_empty()
                && parts
                    .chunks(2)
                    .all(|pair| pair.len() == 2 && pair[0] == "--seed") =>
        {
            Ok(parts.chunks(2).map(|pair| pair[1].as_str()).collect())
        }
        _ => Err("takes gateway --seed <part> [--seed <part>]... alone, in UTF-8".to_owned()),
    }
}
