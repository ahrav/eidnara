//! keepout <allowed dir>... -- <program> [args]
//!
//! The probe's launcher of the outside seat h520. It gives up, for itself and every process it starts, the right to
//! open a file for reading or writing outside the named directories (Landlock, Linux 5.13 and later, no privilege
//! needed), then runs the program. What the program already holds open, and every other kind of access, stays.
use std::ffi::CString;
use std::os::raw::{c_int, c_long, c_void};
use std::os::unix::process::CommandExt;

extern "C" {
    fn syscall(number: c_long, ...) -> c_long;
    fn prctl(option: c_int, ...) -> c_int;
    fn open(path: *const i8, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
}

const SYS_LANDLOCK_CREATE_RULESET: c_long = 444;
const SYS_LANDLOCK_ADD_RULE: c_long = 445;
const SYS_LANDLOCK_RESTRICT_SELF: c_long = 446;
const LANDLOCK_RULE_PATH_BENEATH: c_int = 1;
const ACCESS_FS_WRITE_FILE: u64 = 1 << 1;
const ACCESS_FS_READ_FILE: u64 = 1 << 2;
const PR_SET_NO_NEW_PRIVS: c_int = 38;
const O_PATH: c_int = 0o10000000;
const O_CLOEXEC: c_int = 0o2000000;

#[repr(C)]
struct RulesetAttr {
    handled_access_fs: u64,
}

#[repr(C, packed)]
struct PathBeneathAttr {
    allowed_access: u64,
    parent_fd: i32,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let split = args.iter().position(|arg| arg == "--").expect("keepout <dir>... -- <program> [args]");
    let (allowed, program) = (&args[..split], &args[split + 1..]);
    let handled = ACCESS_FS_READ_FILE | ACCESS_FS_WRITE_FILE;
    unsafe {
        let attr = RulesetAttr { handled_access_fs: handled };
        let ruleset = syscall(
            SYS_LANDLOCK_CREATE_RULESET,
            &attr as *const RulesetAttr as *const c_void,
            std::mem::size_of::<RulesetAttr>(),
            0u32,
        ) as c_int;
        assert!(ruleset >= 0, "landlock_create_ruleset: {}", std::io::Error::last_os_error());
        for dir in allowed {
            let path = CString::new(dir.as_str()).expect("a path");
            let fd = open(path.as_ptr(), O_PATH | O_CLOEXEC);
            assert!(fd >= 0, "open {dir}: {}", std::io::Error::last_os_error());
            let rule = PathBeneathAttr { allowed_access: handled, parent_fd: fd };
            let added = syscall(
                SYS_LANDLOCK_ADD_RULE,
                ruleset,
                LANDLOCK_RULE_PATH_BENEATH,
                &rule as *const PathBeneathAttr as *const c_void,
                0u32,
            );
            assert!(added == 0, "landlock_add_rule {dir}: {}", std::io::Error::last_os_error());
            close(fd);
        }
        assert!(prctl(PR_SET_NO_NEW_PRIVS, 1u64, 0u64, 0u64, 0u64) == 0, "no_new_privs");
        let restricted = syscall(SYS_LANDLOCK_RESTRICT_SELF, ruleset, 0u32);
        assert!(restricted == 0, "landlock_restrict_self: {}", std::io::Error::last_os_error());
        close(ruleset);
    }
    let error = std::process::Command::new(&program[0]).args(&program[1..]).exec();
    panic!("exec {}: {error}", program[0]);
}
