//! The size of the process's descriptor table.

/// Grows the process's descriptor table once, to 1,024 slots, or under a lower soft limit on open files to the power
/// of two that covers the limit, 64 at the least, by duplicating standard error at slot 1,023 or at the limit's last
/// slot and closing the duplicate: Linux keeps a table at the size it has reached. The 1,024 slots are above the 864
/// descriptors that `host_runtime::OpenFiles` counts for the default limits of the daemon.
///
/// Linux sizes a new process's table by the highest descriptor its parent holds at the fork, in powers of two from
/// 64, and doubles it at the first descriptor past its end. In a process of more than one thread the call that opens
/// that descriptor waits for an RCU grace period (`expand_fdtable` in the kernel's `fs/file.c`), whether it opens a
/// connection, a file of a store or an accepted socket. A caller reserves as the first act of its process, while that
/// is one thread and the growth waits for nothing. A duplication that fails leaves the table as it was.
pub fn reserve() {
    #[cfg(unix)]
    {
        const SLOTS: u64 = 1024;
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
