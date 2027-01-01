//! kernel-floor: run a command as a Linux kernel of a stated release would run it, as far as the system call
//! table goes. It installs a seccomp filter for the command and every process it starts. The filter answers
//! `ENOSYS` to each x86-64 system call that the stated release does not have, which is what that release answers,
//! and the error an older release gives to a flag or a command of an old call that it does not know. With
//! `--errno EPERM` the missing calls answer `EPERM`, as the default profile of a container runtime does that is
//! older than the calls.
//!
//! The filter emulates which calls and which of the listed flags exist. It says nothing of what an old kernel does
//! differently inside a call that both kernels have, and nothing of flags outside its list (`--list` prints it).
//!
//! Usage: kernel-floor --floor <major.minor> [--errno ENOSYS|EPERM] [--enosys <name,...>] [--list] -- <program> [args]

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_long};

unsafe extern "C" {
    fn prctl(option: c_int, ...) -> c_int;
    fn execvp(file: *const c_char, argv: *const *const c_char) -> c_int;
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SockFilter {
    code: u16,
    jt: u8,
    jf: u8,
    k: u32,
}

#[repr(C)]
struct SockFprog {
    len: u16,
    filter: *const SockFilter,
}

const LD_W_ABS: u16 = 0x20;
const JEQ_K: u16 = 0x15;
const JGE_K: u16 = 0x35;
const JSET_K: u16 = 0x45;
const RET_K: u16 = 0x06;
const ALLOW: u32 = 0x7fff_0000;
const ERRNO: u32 = 0x0005_0000;
const AUDIT_ARCH_X86_64: u32 = 0xc000_003e;
const OFF_NR: u32 = 0;
const OFF_ARCH: u32 = 4;
const ENOSYS: u32 = 38;
const EPERM: u32 = 1;
const EINVAL: u32 = 22;
const EOPNOTSUPP: u32 = 95;
const ENOPROTOOPT: u32 = 92;
/// The first number no release of this table knows: a call at or above it is newer than every floor.
const FIRST_UNKNOWN: u32 = 463;
/// The x32 calls carry this bit, and the filter leaves them alone.
const X32_BIT: u32 = 0x4000_0000;

/// An x86-64 system call and the first release that has it. Calls older than Linux 3.0 are not listed.
const CALLS: &[(u32, &str, (u32, u32))] = &[
    (307, "sendmmsg", (3, 0)),
    (308, "setns", (3, 0)),
    (310, "process_vm_readv", (3, 2)),
    (311, "process_vm_writev", (3, 2)),
    (312, "kcmp", (3, 5)),
    (313, "finit_module", (3, 8)),
    (314, "sched_setattr", (3, 14)),
    (315, "sched_getattr", (3, 14)),
    (316, "renameat2", (3, 15)),
    (317, "seccomp", (3, 17)),
    (318, "getrandom", (3, 17)),
    (319, "memfd_create", (3, 17)),
    (320, "kexec_file_load", (3, 17)),
    (321, "bpf", (3, 18)),
    (322, "execveat", (3, 19)),
    (323, "userfaultfd", (4, 3)),
    (324, "membarrier", (4, 3)),
    (325, "mlock2", (4, 4)),
    (326, "copy_file_range", (4, 5)),
    (327, "preadv2", (4, 6)),
    (328, "pwritev2", (4, 6)),
    (329, "pkey_mprotect", (4, 9)),
    (330, "pkey_alloc", (4, 9)),
    (331, "pkey_free", (4, 9)),
    (332, "statx", (4, 11)),
    (333, "io_pgetevents", (4, 18)),
    (334, "rseq", (4, 18)),
    (424, "pidfd_send_signal", (5, 1)),
    (425, "io_uring_setup", (5, 1)),
    (426, "io_uring_enter", (5, 1)),
    (427, "io_uring_register", (5, 1)),
    (428, "open_tree", (5, 2)),
    (429, "move_mount", (5, 2)),
    (430, "fsopen", (5, 2)),
    (431, "fsconfig", (5, 2)),
    (432, "fsmount", (5, 2)),
    (433, "fspick", (5, 2)),
    (434, "pidfd_open", (5, 3)),
    (435, "clone3", (5, 3)),
    (436, "close_range", (5, 9)),
    (437, "openat2", (5, 6)),
    (438, "pidfd_getfd", (5, 6)),
    (439, "faccessat2", (5, 8)),
    (440, "process_madvise", (5, 10)),
    (441, "epoll_pwait2", (5, 11)),
    (442, "mount_setattr", (5, 12)),
    (443, "quotactl_fd", (5, 14)),
    (444, "landlock_create_ruleset", (5, 13)),
    (445, "landlock_add_rule", (5, 13)),
    (446, "landlock_restrict_self", (5, 13)),
    (447, "memfd_secret", (5, 14)),
    (448, "process_mrelease", (5, 15)),
    (449, "futex_waitv", (5, 16)),
    (450, "set_mempolicy_home_node", (5, 17)),
    (451, "cachestat", (6, 5)),
    (452, "fchmodat2", (6, 6)),
    (453, "map_shadow_stack", (6, 6)),
    (454, "futex_wake", (6, 7)),
    (455, "futex_wait", (6, 7)),
    (456, "futex_requeue", (6, 7)),
    (457, "statmount", (6, 8)),
    (458, "listmount", (6, 8)),
    (459, "lsm_get_self_attr", (6, 8)),
    (460, "lsm_set_self_attr", (6, 8)),
    (461, "lsm_list_modules", (6, 8)),
    (462, "mseal", (6, 10)),
];

/// What an argument must hold for a rule to answer: one of the bits, or the value.
#[derive(Clone, Copy)]
enum Holds {
    Bits(u32),
    Is(u32),
}

/// A flag or a command of an old call that first came with `since`: where every `(argument, test)` holds, a
/// release before `since` answers `errno`. Only the low 32 bits of an argument are read.
struct Later {
    nr: u32,
    what: &'static str,
    since: (u32, u32),
    tests: &'static [(u32, Holds)],
    errno: u32,
}

// One rule a line, so that the list reads as a table.
#[rustfmt::skip]
const LATER: &[Later] = &[
    Later { nr: 319, what: "memfd_create MFD_NOEXEC_SEAL|MFD_EXEC", since: (6, 3), tests: &[(1, Holds::Bits(0x18))], errno: EINVAL },
    Later { nr: 318, what: "getrandom GRND_INSECURE", since: (5, 6), tests: &[(2, Holds::Bits(0x4))], errno: EINVAL },
    Later { nr: 72, what: "fcntl F_ADD_SEALS F_SEAL_FUTURE_WRITE", since: (5, 1), tests: &[(1, Holds::Is(1033)), (2, Holds::Bits(0x10))], errno: EINVAL },
    Later { nr: 72, what: "fcntl F_ADD_SEALS F_SEAL_EXEC", since: (6, 3), tests: &[(1, Holds::Is(1033)), (2, Holds::Bits(0x20))], errno: EINVAL },
    Later { nr: 72, what: "fcntl F_DUPFD_QUERY", since: (6, 10), tests: &[(1, Holds::Is(1027))], errno: EINVAL },
    Later { nr: 28, what: "madvise MADV_COLD", since: (5, 4), tests: &[(2, Holds::Is(20))], errno: EINVAL },
    Later { nr: 28, what: "madvise MADV_PAGEOUT", since: (5, 4), tests: &[(2, Holds::Is(21))], errno: EINVAL },
    Later { nr: 28, what: "madvise MADV_POPULATE_READ", since: (5, 14), tests: &[(2, Holds::Is(22))], errno: EINVAL },
    Later { nr: 28, what: "madvise MADV_POPULATE_WRITE", since: (5, 14), tests: &[(2, Holds::Is(23))], errno: EINVAL },
    Later { nr: 28, what: "madvise MADV_DONTNEED_LOCKED", since: (5, 18), tests: &[(2, Holds::Is(24))], errno: EINVAL },
    Later { nr: 28, what: "madvise MADV_COLLAPSE", since: (6, 1), tests: &[(2, Holds::Is(25))], errno: EINVAL },
    Later { nr: 28, what: "madvise MADV_FREE", since: (4, 5), tests: &[(2, Holds::Is(8))], errno: EINVAL },
    Later { nr: 28, what: "madvise MADV_WIPEONFORK", since: (4, 14), tests: &[(2, Holds::Is(18))], errno: EINVAL },
    Later { nr: 25, what: "mremap MREMAP_DONTUNMAP", since: (5, 7), tests: &[(3, Holds::Bits(0x4))], errno: EINVAL },
    Later { nr: 157, what: "prctl PR_SET_VMA", since: (5, 17), tests: &[(0, Holds::Is(0x5356_4d41))], errno: EINVAL },
    Later { nr: 157, what: "prctl PR_SET_IO_FLUSHER", since: (5, 6), tests: &[(0, Holds::Is(57))], errno: EINVAL },
    Later { nr: 157, what: "prctl PR_SET_SYSCALL_USER_DISPATCH", since: (5, 11), tests: &[(0, Holds::Is(59))], errno: EINVAL },
    Later { nr: 157, what: "prctl PR_SCHED_CORE", since: (5, 14), tests: &[(0, Holds::Is(62))], errno: EINVAL },
    Later { nr: 157, what: "prctl PR_SET_MDWE", since: (6, 3), tests: &[(0, Holds::Is(65))], errno: EINVAL },
    Later { nr: 157, what: "prctl PR_SET_MEMORY_MERGE", since: (6, 4), tests: &[(0, Holds::Is(67))], errno: EINVAL },
    Later { nr: 157, what: "prctl PR_GET_AUXV", since: (6, 4), tests: &[(0, Holds::Is(0x4155_5856))], errno: EINVAL },
    Later { nr: 247, what: "waitid P_PIDFD", since: (5, 4), tests: &[(0, Holds::Is(3))], errno: EINVAL },
    Later { nr: 327, what: "preadv2 RWF_NOAPPEND|RWF_ATOMIC|RWF_DONTCACHE", since: (6, 9), tests: &[(5, Holds::Bits(0xe0))], errno: EOPNOTSUPP },
    Later { nr: 328, what: "pwritev2 RWF_NOAPPEND|RWF_ATOMIC|RWF_DONTCACHE", since: (6, 9), tests: &[(5, Holds::Bits(0xe0))], errno: EOPNOTSUPP },
    Later { nr: 328, what: "pwritev2 RWF_APPEND", since: (4, 16), tests: &[(5, Holds::Bits(0x10))], errno: EOPNOTSUPP },
    Later { nr: 54, what: "setsockopt SO_PASSPIDFD", since: (6, 5), tests: &[(1, Holds::Is(1)), (2, Holds::Is(76))], errno: ENOPROTOOPT },
    Later { nr: 55, what: "getsockopt SO_PEERPIDFD", since: (6, 5), tests: &[(1, Holds::Is(1)), (2, Holds::Is(77))], errno: ENOPROTOOPT },
];

fn stmt(code: u16, k: u32) -> SockFilter {
    SockFilter {
        code,
        jt: 0,
        jf: 0,
        k,
    }
}

fn jump(code: u16, k: u32, jt: u8, jf: u8) -> SockFilter {
    SockFilter { code, jt, jf, k }
}

/// The filter of `floor`: `missing` is the errno of a call the floor lacks, but for the calls named in `enosys`.
fn filter(floor: (u32, u32), missing: u32, enosys: &[String]) -> Vec<SockFilter> {
    let mut program = vec![
        stmt(LD_W_ABS, OFF_ARCH),
        jump(JEQ_K, AUDIT_ARCH_X86_64, 1, 0),
        stmt(RET_K, ALLOW),
        stmt(LD_W_ABS, OFF_NR),
        jump(JGE_K, X32_BIT, 0, 1),
        stmt(RET_K, ALLOW),
        jump(JGE_K, FIRST_UNKNOWN, 0, 1),
        stmt(RET_K, ERRNO | missing),
    ];
    for &(nr, name, since) in CALLS {
        if since > floor {
            let errno = if enosys.iter().any(|exempt| exempt == name) {
                ENOSYS
            } else {
                missing
            };
            program.push(jump(JEQ_K, nr, 0, 1));
            program.push(stmt(RET_K, ERRNO | errno));
        }
    }
    for later in LATER.iter().filter(|later| later.since > floor) {
        // One block a rule: the call's number, then each test; a test that fails jumps behind the block's answer.
        let length = 2 + 2 * later.tests.len() + 1;
        let to_end = |at: usize| u8::try_from(length - 1 - at).expect("a short block");
        program.push(stmt(LD_W_ABS, OFF_NR));
        program.push(jump(JEQ_K, later.nr, 0, to_end(1)));
        for (index, &(argument, holds)) in later.tests.iter().enumerate() {
            let at = 2 + 2 * index;
            program.push(stmt(LD_W_ABS, 16 + 8 * argument));
            program.push(match holds {
                Holds::Bits(mask) => jump(JSET_K, mask, 0, to_end(at + 1)),
                Holds::Is(value) => jump(JEQ_K, value, 0, to_end(at + 1)),
            });
        }
        program.push(stmt(RET_K, ERRNO | later.errno));
    }
    program.push(stmt(RET_K, ALLOW));
    program
}

fn usage() -> ! {
    eprintln!(
        "usage: kernel-floor --floor <major.minor> [--errno ENOSYS|EPERM] [--enosys <name,...>] [--list] -- <program> [args]"
    );
    std::process::exit(2)
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let (mut floor, mut missing, mut enosys, mut list) = (None, ENOSYS, Vec::new(), false);
    let mut command: Vec<String> = Vec::new();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--floor" => {
                let value = arguments.next().unwrap_or_else(|| usage());
                let parts = value
                    .split_once('.')
                    .and_then(|(major, minor)| Some((major.parse().ok()?, minor.parse().ok()?)));
                floor = Some(parts.unwrap_or_else(|| usage()));
            }
            "--errno" => match arguments.next().as_deref() {
                Some("ENOSYS") => missing = ENOSYS,
                Some("EPERM") => missing = EPERM,
                _ => usage(),
            },
            "--enosys" => {
                let names = arguments.next().unwrap_or_else(|| usage());
                enosys = names.split(',').map(str::to_owned).collect();
            }
            "--list" => list = true,
            "--" => {
                command = arguments.by_ref().collect();
            }
            _ => usage(),
        }
    }
    let floor: (u32, u32) = floor.unwrap_or_else(|| usage());
    if floor < (3, 0) {
        eprintln!("kernel-floor: the table begins at Linux 3.0");
        std::process::exit(2);
    }
    if let Some(unknown) = enosys
        .iter()
        .find(|name| !CALLS.iter().any(|call| call.1 == name.as_str()))
    {
        eprintln!("kernel-floor: --enosys names no call of the table: {unknown}");
        std::process::exit(2);
    }
    if list {
        for &(nr, name, since) in CALLS.iter().filter(|call| call.2 > floor) {
            println!("call\t{nr}\t{name}\t{}.{}", since.0, since.1);
        }
        for later in LATER.iter().filter(|later| later.since > floor) {
            println!(
                "flag\t{}\t{}\t{}.{}\terrno {}",
                later.nr, later.what, later.since.0, later.since.1, later.errno
            );
        }
        if command.is_empty() {
            return;
        }
    }
    if command.is_empty() {
        usage();
    }
    let program = filter(floor, missing, &enosys);
    let fprog = SockFprog {
        len: u16::try_from(program.len()).expect("a filter within the kernel's bound"),
        filter: program.as_ptr(),
    };
    let words: Vec<CString> = command
        .iter()
        .map(|word| CString::new(word.as_str()).expect("no NUL in an argument"))
        .collect();
    let mut argv: Vec<*const c_char> = words.iter().map(|word| word.as_ptr()).collect();
    argv.push(std::ptr::null());
    // SAFETY: both `prctl` calls take integers and one pointer to `fprog`, which lives to the end of `main`; `execvp`
    // takes the NUL-ended words, which `words` owns, and a NULL-ended array of them.
    unsafe {
        // PR_SET_NO_NEW_PRIVS, which a process without CAP_SYS_ADMIN needs ahead of a filter.
        if prctl(38, 1 as c_long, 0 as c_long, 0 as c_long, 0 as c_long) != 0 {
            eprintln!(
                "kernel-floor: PR_SET_NO_NEW_PRIVS: {}",
                std::io::Error::last_os_error()
            );
            std::process::exit(3);
        }
        // PR_SET_SECCOMP with SECCOMP_MODE_FILTER. The `seccomp` call itself can be one the floor lacks.
        if prctl(22, 2 as c_long, &fprog as *const SockFprog) != 0 {
            eprintln!(
                "kernel-floor: PR_SET_SECCOMP: {}",
                std::io::Error::last_os_error()
            );
            std::process::exit(3);
        }
        execvp(argv[0], argv.as_ptr());
    }
    eprintln!(
        "kernel-floor: {}: {}",
        command[0],
        std::io::Error::last_os_error()
    );
    std::process::exit(3)
}
