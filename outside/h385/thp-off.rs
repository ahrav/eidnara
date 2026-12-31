// Outside seat h385: runs a command under the kernel's flag that gives a process no transparent huge
// pages (PR_SET_THP_DISABLE), which a child and an exec keep. A measuring tool of the seat, no product code.
use std::os::unix::process::CommandExt;

unsafe extern "C" {
    fn prctl(option: i32, arg2: u64, arg3: u64, arg4: u64, arg5: u64) -> i32;
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let program = args.next().expect("usage: thp-off <program> [arguments]");
    // SAFETY: prctl with PR_SET_THP_DISABLE (41) takes one flag and three zeros and touches no memory.
    let set = unsafe { prctl(41, 1, 0, 0, 0) };
    assert_eq!(set, 0, "the kernel refused the flag");
    let error = std::process::Command::new(program).args(args).exec();
    panic!("{error}");
}
