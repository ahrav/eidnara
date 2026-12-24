//! An outside seat's probe (h121, attack, faults): a gateway whose input a second gateway of the same host inherited.
//!
//! The contract lets a host end its gateway by closing the gateway's input. The gateway reads that input to its
//! end, and a pipe ends once its last writer has closed it. A host that starts its gateways with descriptors that
//! stay open across `exec` (a shell, or a C program with plain `pipe`, `fork` and `exec`) hands each later gateway
//! the pipes it holds to the earlier ones. The later gateway never uses them and never closes them, so the earlier
//! gateway's input has a writer for as long as the later one lives: the host closes the input, the gateway does
//! not end, and it keeps its connection, one of the daemon's five.
//!
//! The daemon's launcher closes every descriptor it inherited before it starts the daemon (`close_range` in
//! `src/bin/eidnara_host/spawn.rs`). The gateway mode closes none.
//!
//! What the tests hold. A host starts a first gateway, then a second one, and closes the first one's input; the
//! first gateway ends within five seconds. The control starts the second gateway with no descriptor of the first.
//! In the other test the second gateway is started with the writing end of the first one's input as its descriptor
//! 3, as a host with no close-on-exec starts it; at the commit that added this file that test failed, the first
//! gateway still running five seconds behind the close. No daemon runs: a gateway reads its input to the end with
//! or without one.
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_inherited_input
//! ```
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone. Found
//! by the outside seat `outside-attack-faults` (h121) of the portable memory interface campaign; its runs beside a
//! daemon stand in its finding `OUTSIDE-attack-gateway-keeps-descriptors-it-inherited`.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::io::PipeWriter;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// How long the first gateway has to end behind the close of its input.
const ENDS_WITHIN: Duration = Duration::from_secs(5);

/// The children of one test, killed and reaped at its end, passed or failed.
struct Children(Vec<Child>);

impl Drop for Children {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// A gateway under `root` whose input is a pipe; the gateway and the writing end of that input.
fn first_gateway(root: &Path) -> (Child, PipeWriter) {
    let (input, writer) = std::io::pipe().expect("a pipe");
    let child = Command::new(BIN)
        .arg("gateway")
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .stdin(input)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the first gateway starts");
    (child, writer)
}

/// A second gateway under `root` and the writing end of its own input. With `inherits`, it is started as a host with
/// no close-on-exec starts it: with the writing end of the first gateway's input, `first_input`, as its descriptor 3.
/// A shell stands between, since this crate's tests place no descriptor past the standard three themselves: it
/// takes `first_input` as its standard input and the second gateway's input as its standard error, moves each to
/// its place, and becomes the gateway.
fn second_gateway(root: &Path, first_input: &PipeWriter, inherits: bool) -> (Child, PipeWriter) {
    let (input, writer) = std::io::pipe().expect("a pipe");
    let script = if inherits {
        r#"exec 3>&0 0<&2 2>/dev/null; exec "$1" gateway"#
    } else {
        r#"exec 0<&2 2>/dev/null; exec "$1" gateway"#
    };
    let child = Command::new("/bin/sh")
        .args(["-c", script, "sh", BIN])
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .stdin(first_input.try_clone().expect("the first input's writer"))
        .stdout(Stdio::null())
        .stderr(input)
        .spawn()
        .expect("the second gateway starts");
    (child, writer)
}

/// Whether the first gateway ended within [`ENDS_WITHIN`] of the close of its input, beside a second gateway.
fn the_first_gateway_ends_at_its_inputs_close(inherits: bool) -> bool {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let root = scratch.path().join("data");
    std::fs::create_dir(&root).expect("the data root");
    let (first, first_input) = first_gateway(&root);
    let (second, _second_input) = second_gateway(&root, &first_input, inherits);
    let (input_of_first, third_of_second) = (
        format!("/proc/{}/fd/0", first.id()),
        format!("/proc/{}/fd/3", second.id()),
    );
    let mut children = Children(vec![first, second]);
    // The shell has become the second gateway once it reads its input; half a second covers its two steps.
    std::thread::sleep(Duration::from_millis(500));
    for child in &mut children.0 {
        let status = child.try_wait().expect("a gateway's status");
        assert!(
            status.is_none(),
            "a gateway ended ahead of the close: {status:?}"
        );
    }
    // A shell that closes its descriptors above 2 at `exec` would start the second gateway without the first one's
    // input, and the first would then end for that reason alone. Both names read `pipe:[<the pipe's number>]`.
    let pipe = std::fs::read_link(&input_of_first).expect("the first gateway's input");
    assert_eq!(
        std::fs::read_link(&third_of_second).ok().as_ref() == Some(&pipe),
        inherits,
        "whether the second gateway's descriptor 3 is the first one's input"
    );
    drop(first_input);
    let closed = Instant::now();
    while closed.elapsed() < ENDS_WITHIN {
        let first = children.0.first_mut().expect("the first gateway");
        if first
            .try_wait()
            .expect("the first gateway's status")
            .is_some()
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

/// The control: the second gateway holds no descriptor of the first.
#[test]
fn a_gateway_ends_at_its_inputs_close_beside_a_second_gateway() {
    assert!(the_first_gateway_ends_at_its_inputs_close(false));
}

#[test]
fn a_gateway_ends_at_its_inputs_close_where_a_second_gateway_inherited_that_input() {
    assert!(
        the_first_gateway_ends_at_its_inputs_close(true),
        "the first gateway still runs {ENDS_WITHIN:?} behind the close of its input: the second gateway holds the \
         writing end it inherited, so the input has not ended"
    );
}
