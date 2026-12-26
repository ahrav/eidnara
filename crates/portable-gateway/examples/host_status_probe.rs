//! Prints the `host.status` answer of the daemon behind a connection file: its health, and the `metrics` object
//! whole. Seat h144's probe for the table of store states against what a caller is told; no part of the product.
//!
//! Usage: `host_status_probe <data root>/eidnara/run/connection.json`.

use std::process::ExitCode;

use host_runtime::client::Client;

fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("usage: host_status_probe <connection.json>");
        return ExitCode::from(2);
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("host_status_probe: no runtime: {error}");
            return ExitCode::from(3);
        }
    };
    runtime.block_on(async {
        let client = match Client::connect(&path).await {
            Ok(client) => client,
            Err(error) => {
                eprintln!("host_status_probe: connect failed: {}", error.code());
                return ExitCode::from(1);
            }
        };
        let status = client.host_status().await;
        // The answer stands either way; a close that fails changes nothing the probe printed.
        let _ = client.close().await;
        match status {
            Ok(snapshot) => {
                let line = serde_json::json!({
                    "health": format!("{:?}", snapshot.health),
                    "metrics": snapshot.metrics,
                });
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("host_status_probe: host.status failed: {error:?}");
                ExitCode::from(1)
            }
        }
    })
}
