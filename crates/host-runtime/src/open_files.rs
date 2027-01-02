//! How many files the daemon may have open at once, against what serving every connection takes.

use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

use crate::config::HostLimits;

/// The files that this process may open and those that serving all of its connections takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenFiles {
    /// For every connection of the limits, the sockets that have not proved themselves yet, and the rest of the daemon.
    pub needed: u64,
    /// The soft limit of this process; the largest number where it has none.
    pub limit: u64,
}

impl OpenFiles {
    /// Descriptors that one connection takes at most. While it serves it holds fourteen: a mapping and its own ends of
    /// two doorbells for each of its two rings, three duplicates that its thread waits on, four of that thread's event
    /// loop, and the setup socket. The six that its peer is given stand beside them until they are sent.
    pub const PER_CONNECTION: u64 = 20;

    /// Room for everything else that the daemon opens: its stores and their readers, the walk that counts the stored
    /// artifacts, the listener, its log, the pipes of the model runs, both ends of the connection that those runs share, and
    /// the connections of an operator's commands.
    pub const BESIDE_CONNECTIONS: u64 = 512;

    /// Reads the limit of this process.
    pub fn read(limits: &HostLimits) -> Self {
        Self::of(limits, getrlimit(Resource::Nofile).current)
    }

    fn of(limits: &HostLimits, soft: Option<u64>) -> Self {
        let count = |limit: usize| u64::try_from(limit).unwrap_or(u64::MAX);
        Self {
            needed: count(limits.max_connections)
                .saturating_mul(Self::PER_CONNECTION)
                .saturating_add(count(limits.max_handshakes))
                .saturating_add(Self::BESIDE_CONNECTIONS),
            limit: soft.unwrap_or(u64::MAX),
        }
    }

    /// Whether the process may open fewer files than it needs.
    pub fn falls_short(&self) -> bool {
        self.limit < self.needed
    }

    /// Raises the soft limit of this process to what it needs, as far as the hard limit lets it, and leaves one that is
    /// higher as it is. A refusal leaves the limit as it was, and the answer says what stands. The programs that the
    /// daemon starts inherit the limit.
    pub fn raise(limits: &HostLimits) -> Self {
        let stands = getrlimit(Resource::Nofile);
        let open = Self::of(limits, stands.current);
        if !open.falls_short() {
            return open;
        }
        let raised = stands
            .maximum
            .map_or(open.needed, |hard| open.needed.min(hard));
        if raised > open.limit {
            let _ = setrlimit(
                Resource::Nofile,
                Rlimit {
                    current: Some(raised),
                    maximum: stands.maximum,
                },
            );
        }
        Self::read(limits)
    }
}

impl std::fmt::Display for OpenFiles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the daemon may open {} files at once and needs {} to serve every session that it admits; raise the hard limit \
             on open files (`ulimit -Hn`) and start it anew",
            self.limit, self.needed
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_limits_need_1184_files_and_fewer_fall_short() {
        let limits = HostLimits::default();
        assert_eq!(OpenFiles::of(&limits, None).needed, 1_184);
        for (soft, short) in [(Some(1_183), true), (Some(1_184), false), (None, false)] {
            assert_eq!(
                OpenFiles::of(&limits, soft).falls_short(),
                short,
                "{soft:?}"
            );
        }
        let one = HostLimits {
            max_connections: 1,
            ..HostLimits::default()
        };
        assert_eq!(OpenFiles::of(&one, None).needed, 564);
    }
}
