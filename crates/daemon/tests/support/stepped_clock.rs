//! A wall clock that one child process reads, and that a test steps while the child runs.
//!
//! `stepped_clock.c` is built into a shared object that the child preloads. In the child, `CLOCK_REALTIME`
//! reads the host's clock and the signed count of milliseconds in a file the test holds, or stands still at
//! the reading the test names; the monotonic clocks
//! pass through. So the child's wall clock steps while its elapsed time keeps its pace, which is what a time
//! service's correction, a resume or an operator's `date` does to a running daemon. Nothing sets the host's
//! clock, and the test's own process reads it unchanged.
//!
//! The times the file system stamps on the child's files stay the host's. A check in the child that compares
//! such a stamp with its own clock sees the step as the file's age.

use std::fs::File;
use std::os::unix::fs::FileExt;
use std::path::PathBuf;
use std::process::Command;

const SOURCE: &str = include_str!("stepped_clock.c");

pub struct SteppedClock {
    library: PathBuf,
    step_path: PathBuf,
    step: File,
    _dir: tempfile::TempDir,
}

impl SteppedClock {
    /// Builds the preload with the host's `cc`, with the clock stepped by `step_ms` from the child's first read.
    pub fn starting_at(step_ms: i64) -> Self {
        let dir = tempfile::tempdir().expect("a directory for the preloaded clock");
        let source = dir.path().join("stepped_clock.c");
        let library = dir.path().join("libsteppedclock.so");
        std::fs::write(&source, SOURCE).expect("write the clock's source");
        let built = Command::new("cc")
            .args(["-shared", "-fPIC", "-O2", "-o"])
            .arg(&library)
            .arg(&source)
            .arg("-ldl")
            .output()
            .expect("the preloaded clock is built by the host's `cc`");
        assert!(
            built.status.success(),
            "cc did not build the preloaded clock: {}",
            String::from_utf8_lossy(&built.stderr)
        );
        let step_path = dir.path().join("step");
        let step = File::options()
            .create_new(true)
            .read(true)
            .write(true)
            .open(&step_path)
            .expect("the file that holds the step");
        // Two counts: the step, and the reading the clock stands at where it is not zero.
        step.set_len(16).expect("the file's two counts");
        let clock = Self {
            library,
            step_path,
            step,
            _dir: dir,
        };
        clock.step_to(step_ms);
        clock
    }

    /// The variables that put the child under this clock.
    pub fn env(&self) -> [(&'static str, String); 2] {
        [
            ("LD_PRELOAD", self.library.display().to_string()),
            ("STEPCLOCK_FILE", self.step_path.display().to_string()),
        ]
    }

    /// Sets the child's wall clock to the host's and `step_ms`, from its next read.
    pub fn step_to(&self, step_ms: i64) {
        self.step
            .write_all_at(&step_ms.to_ne_bytes(), 0)
            .expect("write the step");
    }

    /// Holds the child's wall clock at the reading it has now, the host's and `step_ms`, from its next read.
    pub fn stand_still_at(&self, step_ms: i64) {
        let host = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the host's clock reads past 1970");
        let reading = i64::try_from(host.as_millis()).expect("a count of milliseconds") + step_ms;
        self.step
            .write_all_at(&reading.to_ne_bytes(), 8)
            .expect("write the standing reading");
    }
}
