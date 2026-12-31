//! Outside seat h445's instrument, which no change lands: one access filter of the Kernel or the daemon switched off
//! at a time, to count the barriers that still stand behind it.

use std::path::PathBuf;
use std::sync::OnceLock;

/// Whether the seat's switch file holds `name` in its list, names with commas between. The file is the one that the
/// environment variable `EIDNARA_H445_FAULT_FILE` names, as a fixture daemon inherits it, or `h445-fault` under
/// `XDG_CONFIG_HOME` where that file stands at the first call, which is how the switch reaches a real build's daemon:
/// its environment holds the configuration's variables and nothing else. The process settles the file once and reads
/// it at each call, so that a test writes its world with no fault and switches one on behind it. With neither, as in
/// every run but the seat's, the answer is `false` and nothing is read.
pub fn h445_fault(name: &str) -> bool {
    static FILE: OnceLock<Option<PathBuf>> = OnceLock::new();
    let settle = || {
        let named = std::env::var_os("EIDNARA_H445_FAULT_FILE").map(PathBuf::from);
        let beside = || {
            let file = PathBuf::from(std::env::var_os("XDG_CONFIG_HOME")?).join("h445-fault");
            file.is_file().then_some(file)
        };
        named.or_else(beside)
    };
    let Some(file) = FILE.get_or_init(settle) else {
        return false;
    };
    let listed = std::fs::read_to_string(file).unwrap_or_default();
    listed.trim().split(',').any(|fault| fault == name)
}
