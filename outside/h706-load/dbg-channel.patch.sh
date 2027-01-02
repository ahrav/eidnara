#!/bin/bash
# Seat h706: a probe of one channel's wait for a scratch build (not for landing): the ring's data-wake generation and
# parked marker, whether a frame is visible, and the addon's own `data_armed`. usage: dbg-channel.patch.sh <worktree>
set -e
cd "${1:?a worktree}"
r=crates/shm-transport/src/backend/ring.rs
python_free_marker='    /// `has_data` checks for a published frame using `consumed_local` and the verified'
grep -q "$python_free_marker" $r
perl -0pi -e 's{(    /// `has_data` checks for a published frame using `consumed_local` and the verified\n)}{    /// Seat h706 probe: (data-wake generation, parked marker, whether a frame is visible).\n    pub fn debug_data_wake(&self) -> (u64, u64, bool) {\n        let (generation, parked) = match self.retained.data_wake() {\n            Ok(wake) => (wake.generation.load(Ordering::SeqCst), wake.parked.load(Ordering::SeqCst)),\n            Err(_) => (u64::MAX, u64::MAX),\n        };\n        let consumed = self.consumed_local.get();\n        let visible = self.verified_published(consumed).map(|published| published != consumed).unwrap_or(false);\n        (generation, parked, visible)\n    }\n\n$1}' $r
g=packages/shm-native/src/lib.rs
cat >> $g <<'RS'

/// Seat h706 probe: for each channel [id, data_armed, data-wake generation, parked marker, frame visible, next_lease,
/// dispatched_lease, closed]. An empty list where the registry is busy.
#[napi]
pub fn debug_channels() -> Vec<Vec<f64>> {
    REGISTRY.with(|registry| {
        let Ok(registry) = registry.try_borrow() else {
            return Vec::new();
        };
        registry
            .channels
            .iter()
            .map(|(id, channel)| {
                let (generation, parked, visible) = channel.from_host.debug_data_wake();
                vec![
                    f64::from(*id),
                    if channel.data_armed { 1.0 } else { 0.0 },
                    generation as f64,
                    parked as f64,
                    if visible { 1.0 } else { 0.0 },
                    f64::from(channel.next_lease),
                    f64::from(channel.dispatched_lease),
                    if channel.closed { 1.0 } else { 0.0 },
                ]
            })
            .collect()
    })
}
RS
h=packages/shm-native/index.ts
sed -i 's|    return { tsfnRuns: dbgTsfnRuns, dispatchRuns: dbgDispatchRuns, redispatches: dbgRedispatches, native: (loaded as any)?.debugCounters?.() };|    return { tsfnRuns: dbgTsfnRuns, dispatchRuns: dbgDispatchRuns, redispatches: dbgRedispatches, native: (loaded as any)?.debugCounters?.(), channels: (loaded as any)?.debugChannels?.() };|' $h
grep -c 'debugChannels' $h
