//! The size of the process's descriptor table.

/// The slots of the table that [`reserve`] asks for.
#[cfg(unix)]
const SLOTS: u64 = 2048;

/// Grows the process's descriptor table once, to at least 2,048 slots, or under a lower soft limit on open files to the
/// power of two that covers the limit, 64 at the least, by duplicating standard error at the first free slot from 2,047
/// on, or at the limit's last, and closing the duplicate: Linux keeps a table at the size it has reached. The 2,048
/// slots are above the 1,184 descriptors that `host_runtime::OpenFiles` counts for the default limits of the daemon. The
/// soft limit is the one at the call: `eidnara-host serve` raises one below those 1,184 later in its start, as far as its
/// hard limit lets it, and calls again behind that raise, so that the table covers the soft limit that stands then and
/// does not double while the daemon serves: 2,048 slots for a limit raised past 1,024, and the power of two that
/// covers a limit that the hard limit holds at 1,024 or less.
///
/// Linux sizes a new process's table by the highest descriptor its parent holds at the fork, in powers of two from
/// 64, and doubles it at the first descriptor past its end. Where threads share the table, the call that opens that
/// descriptor waits for an RCU grace period (`expand_fdtable` in the kernel's `fs/file.c`), whether it opens a
/// connection, a file of a store or an accepted socket. A caller's first reservation is the first act of its process,
/// while that is one thread that shares its table with none, so the growth skips that wait. The second call of `serve`
/// runs behind the threads that validate a harness and ahead of its runtime's: its growth skips the wait while no other
/// thread shares the table, and waits once, in the start, where one still does. A duplication that fails leaves the
/// table as it was.
pub fn reserve() {
    #[cfg(unix)]
    {
        let limit = rustix::process::getrlimit(rustix::process::Resource::Nofile).current;
        let slots = limit.unwrap_or(u64::MAX).min(SLOTS);
        if let Some(last) = slots
            .checked_sub(1)
            .and_then(|last| i32::try_from(last).ok())
        {
            let _ = rustix::io::fcntl_dupfd_cloexec(std::io::stderr(), last);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    /// A default limit raised past the table would let the table grow again with the daemon's threads running.
    #[test]
    fn the_table_covers_the_descriptors_that_the_default_limits_count() {
        let limits = host_runtime::HostLimits::default();
        let needed = host_runtime::OpenFiles::read(&limits).needed;
        assert!(needed <= super::SLOTS, "the limits count {needed}");
    }
}
