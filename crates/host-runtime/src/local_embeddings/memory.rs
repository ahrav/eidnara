//! The memory that the limits over this process still leave it, read before the search model's weights are loaded.
//!
//! A load that a limit cannot hold ends the daemon in one of two ways. Under a limit on its address space, the read
//! of the weights is an allocation that fails, and that ends the process. Under a cgroup's `memory.max` the kernel
//! ends a process of the cgroup. Reading the limits first turns both into a refusal that names the limit.

use std::path::Path;

use rustix::process::{Resource, getrlimit};

/// How a refusal for too little memory begins, so that the lane can tell it from a fault of the bundle.
pub(super) const MEMORY_SHORT: &str = "too little memory for the search model";

/// The bytes that a load holds resident at its peak for each byte of weights: the verified weights stand beside ONNX
/// Runtime's own copies of them until the session is built.
const RESIDENT_BYTES_PER_WEIGHT_BYTE: u64 = 3;

const CGROUP_ROOT: &str = "/sys/fs/cgroup";
const MIB: u64 = 1024 * 1024;

/// A limit over the process, the bytes that it still leaves, and the bytes of them that a load takes for each byte
/// of weights before the daemon itself would end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Limit {
    pub name: &'static str,
    pub left: u64,
    pub needed_per_weight_byte: u64,
}

/// The limits that stand over this process: `memory.max` of its cgroup and of each cgroup above, which counts what
/// is resident, and its own `RLIMIT_DATA` and `RLIMIT_AS`, which refuse the mapping that the weights are read into.
pub(super) fn limits() -> Vec<Limit> {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let limit = |name, left: Option<u64>, needed_per_weight_byte| {
        left.map(|left| Limit {
            name,
            left,
            needed_per_weight_byte,
        })
    };
    [
        limit(
            "memory.max of its cgroup",
            own_cgroup(&cgroup).and_then(|own| cgroup_headroom(Path::new(CGROUP_ROOT), own)),
            RESIDENT_BYTES_PER_WEIGHT_BYTE,
        ),
        limit(
            "RLIMIT_DATA",
            rlimit_headroom(
                getrlimit(Resource::Data).current,
                status_kib(&status, "VmData:"),
            ),
            1,
        ),
        limit(
            "RLIMIT_AS",
            rlimit_headroom(
                getrlimit(Resource::As).current,
                status_kib(&status, "VmSize:"),
            ),
            1,
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Why weights of `weights_bytes` cannot be loaded under `limits`, by the first of them that leaves too little;
/// `None` where the load fits them all.
pub(super) fn refusal(weights_bytes: u64, limits: &[Limit]) -> Option<String> {
    limits.iter().find_map(|limit| {
        let needed = weights_bytes.saturating_mul(limit.needed_per_weight_byte);
        (limit.left < needed).then(|| {
            format!(
                "{MEMORY_SHORT}: the load needs about {} MiB and {} leaves the daemon {} MiB",
                needed / MIB,
                limit.name,
                limit.left / MIB
            )
        })
    })
}

/// The process's cgroup in the unified hierarchy, as `/proc/<pid>/cgroup` names it.
fn own_cgroup(proc_cgroup: &str) -> Option<&str> {
    proc_cgroup
        .lines()
        .find_map(|line| line.strip_prefix("0::"))
}

/// The least that `memory.max` leaves at `own` and at each cgroup above it, below `root`.
fn cgroup_headroom(root: &Path, own: &str) -> Option<u64> {
    let mut least: Option<u64> = None;
    let mut directory = root.join(own.trim_start_matches('/'));
    while directory.starts_with(root) && directory != root {
        if let Some(left) = level_headroom(&directory) {
            least = Some(least.map_or(left, |least| least.min(left)));
        }
        if !directory.pop() {
            break;
        }
    }
    least
}

/// What one cgroup's `memory.max` leaves: the limit less what is charged, where the file cache that the kernel can
/// drop does not count as charged. `None` where the cgroup has no limit.
fn level_headroom(directory: &Path) -> Option<u64> {
    let number = |name: &str| -> Option<u64> {
        std::fs::read_to_string(directory.join(name))
            .ok()?
            .trim()
            .parse()
            .ok()
    };
    let max = number("memory.max")?;
    let current = number("memory.current")?;
    let stat = std::fs::read_to_string(directory.join("memory.stat")).unwrap_or_default();
    let field = |name: &str| -> u64 {
        stat.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(' ')?.parse().ok())
            .unwrap_or(0)
    };
    // `file` counts shared memory as well, which no reclaim frees.
    let reclaimable = field("file").saturating_sub(field("shmem"));
    Some(max.saturating_sub(current.saturating_sub(reclaimable)))
}

fn rlimit_headroom(limit: Option<u64>, used_kib: Option<u64>) -> Option<u64> {
    Some(limit?.saturating_sub(used_kib?.saturating_mul(1024)))
}

/// A size of `/proc/<pid>/status`, which stands there in kibibytes.
fn status_kib(status: &str, name: &str) -> Option<u64> {
    status.lines().find_map(|line| {
        line.strip_prefix(name)?
            .trim()
            .strip_suffix("kB")?
            .trim()
            .parse()
            .ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cgroup(directory: &Path, max: &str, current: &str, stat: &str) {
        std::fs::create_dir_all(directory).unwrap();
        std::fs::write(directory.join("memory.max"), max).unwrap();
        std::fs::write(directory.join("memory.current"), current).unwrap();
        std::fs::write(directory.join("memory.stat"), stat).unwrap();
    }

    /// A reading of the process's own cgroup alone finds no limit here, one that counts the whole charge leaves
    /// 384 MiB, and one that takes all of `file` for reclaimable leaves 448 MiB.
    #[test]
    fn a_limit_above_the_own_cgroup_counts_less_the_charge_that_no_reclaim_frees() {
        let root = tempfile::tempdir().unwrap();
        cgroup(
            &root.path().join("box"),
            "536870912\n",
            "134217728\n",
            "anon 62914560\nfile 67108864\nshmem 4194304\n",
        );
        cgroup(&root.path().join("box/session"), "max\n", "134217728\n", "");
        // 512 MiB less the 128 MiB charged, of which 64 MiB of file cache less 4 MiB of shared memory can be dropped.
        assert_eq!(
            cgroup_headroom(root.path(), "/box/session"),
            Some((512 - 128 + 60) * MIB)
        );
        assert_eq!(cgroup_headroom(root.path(), "/"), None);
    }

    #[test]
    fn the_unified_hierarchy_names_the_own_cgroup() {
        assert_eq!(
            own_cgroup("1:name=systemd:/old\n0::/system.slice/daemon.service\n"),
            Some("/system.slice/daemon.service")
        );
        assert_eq!(own_cgroup("3:memory:/only-version-one\n"), None);
    }

    /// The release's model is 596,392,315 bytes, 568.76 MiB; three times that are 1,706.3 MiB.
    #[test]
    fn a_cgroup_must_leave_three_times_the_weights_and_an_rlimit_the_weights_themselves() {
        let weights = 596_392_315;
        let cgroup = |mib: u64| Limit {
            name: "memory.max of its cgroup",
            left: mib * MIB,
            needed_per_weight_byte: RESIDENT_BYTES_PER_WEIGHT_BYTE,
        };
        let data = |mib: u64| Limit {
            name: "RLIMIT_DATA",
            left: mib * MIB,
            needed_per_weight_byte: 1,
        };
        assert_eq!(
            refusal(weights, &[cgroup(444)]).as_deref(),
            Some(
                "too little memory for the search model: the load needs about 1706 MiB and memory.max of its \
                 cgroup leaves the daemon 444 MiB"
            )
        );
        assert!(refusal(weights, &[cgroup(1706)]).is_some());
        assert_eq!(refusal(weights, &[cgroup(1707)]), None);
        assert_eq!(
            refusal(weights, &[cgroup(1707), data(568)]).as_deref(),
            Some(
                "too little memory for the search model: the load needs about 568 MiB and RLIMIT_DATA leaves \
                 the daemon 568 MiB"
            )
        );
        assert_eq!(refusal(weights, &[cgroup(1707), data(569)]), None);
        assert_eq!(refusal(weights, &[]), None);
    }

    #[test]
    fn an_rlimit_leaves_what_the_process_has_not_mapped_and_none_where_it_is_unlimited() {
        let status = "VmSize:\t 2097152 kB\nVmData:\t  262144 kB\n";
        assert_eq!(
            rlimit_headroom(Some(1024 * MIB), status_kib(status, "VmData:")),
            Some(768 * MIB)
        );
        assert_eq!(
            rlimit_headroom(Some(1024 * MIB), status_kib(status, "VmSize:")),
            Some(0)
        );
        assert_eq!(rlimit_headroom(None, status_kib(status, "VmData:")), None);
    }
}
