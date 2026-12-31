//! Seat h423: the door that the walk lacked, as a program: the scripted provider served line by line on standard
//! input and output, so that a host in any language has something to send a `refer` to.
//!
//! One process holds one store and any number of gateways, each named by the host, since a pointer is handed in under
//! one principal's binding and found under another gateway of the same principal. Each input line is a gateway's name,
//! a tab and one request line of the contract; the answer is the name, a tab and the answer line. `<name>\t!close`
//! ends that gateway, as the end of a real gateway's input does, and `!restart` restarts the store under every gateway.
use host_day::bridge::Bridge;
use portable_conformance::Provider;
use std::io::{BufRead, Write};

fn main() {
    let scan_bound = (std::env::args().nth(1)).map(|bound| bound.parse().expect("a scan bound"));
    let mut bridge = Bridge::new(scan_bound);
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("a line of UTF-8");
        let answer = match line.split_once('\t') {
            None if line == "!restart" => {
                bridge.restart();
                "!restarted".to_owned()
            }
            None => "!a line is a gateway's name, a tab and a request line".to_owned(),
            Some((name, "!close")) => match bridge.provider.close(name) {
                Ok(()) => format!("{name}\t!closed"),
                Err(error) => format!("{name}\t!{error}"),
            },
            Some((name, request)) => format!("{name}\t{}", bridge.answer(name, request)),
        };
        writeln!(out, "{answer}").expect("the answer is written");
        out.flush().expect("the answer leaves");
    }
}
