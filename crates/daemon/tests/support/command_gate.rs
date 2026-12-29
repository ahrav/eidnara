//! A gate that holds an `eidnara-host` command of the test feature between two of its steps.

use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::Duration;

use rustix::fs::OFlags;

/// A FIFO that a command reads to its end where one of its test gates names it: the command waits at the gate from
/// the moment the FIFO opens for writing until the returned descriptor is dropped.
pub fn gate_in(dir: &Path) -> PathBuf {
    let gate = dir.join("gate");
    let mode = rustix::fs::Mode::from_raw_mode(0o600);
    rustix::fs::mknodat(rustix::fs::CWD, &gate, rustix::fs::FileType::Fifo, mode, 0).expect("gate");
    gate
}

/// Holds the command at its gate: returns once the command reads the gate. A command that ends ahead of its gate
/// fails here with its answer.
pub fn hold_at(gate: &Path, command: &mut Child) -> rustix::fd::OwnedFd {
    let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
    loop {
        if let Ok(held) = rustix::fs::open(gate, flags, rustix::fs::Mode::empty()) {
            return held;
        }
        if command.try_wait().expect("child state").is_some() {
            let mut answer = String::new();
            if let Some(mut stdout) = command.stdout.take() {
                let _ = std::io::Read::read_to_string(&mut stdout, &mut answer);
            }
            panic!("the command ended ahead of its gate: {answer}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
