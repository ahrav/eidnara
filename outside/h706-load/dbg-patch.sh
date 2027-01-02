#!/bin/bash
# Seat h706: instrumentation of a scratch worktree's addon (counters only; not for landing).
# usage: dbg-patch.sh <worktree>
set -e
cd "${1:?a worktree}"
f=packages/shm-native/src/scheduling.rs
# counters
sed -i 's|^/// Identifies the control eventfd; channel events start at 4, so none share it.|pub(crate) static DBG: [std::sync::atomic::AtomicU64; 8] = [const { std::sync::atomic::AtomicU64::new(0) }; 8];\n\n/// Identifies the control eventfd; channel events start at 4, so none share it.|' $f
# watcher: count calls
perl -0pi -e 's{(                            let status = callback\.call\(\(\), ThreadsafeFunctionCallMode::NonBlocking\);\n)}{$1                            DBG[if status == Status::Ok { 0 } else { 1 }].fetch_add(1, Ordering::Relaxed);\n}' $f
perl -0pi -e 's{(                        if closing\.load\(Ordering::Acquire\) \{\n                            break;\n                        \}\n)}{$1                        DBG[7].fetch_add(1, Ordering::Relaxed);\n                        if ready \&\& pending.load(Ordering::Acquire) { DBG[2].fetch_add(1, Ordering::Relaxed); }\n}' $f
perl -0pi -e 's{(    pub\(crate\) fn handled\(&self\) -> bool \{\n)}{$1        DBG[3].fetch_add(1, Ordering::Relaxed);\n}' $f
perl -0pi -e 's{(        state\.seal\(\);\n        true\n    \})}{        DBG[4].fetch_add(1, Ordering::Relaxed);\n$1\n\n    pub(crate) fn pending_now(\&self) -> bool {\n        self.pending.load(Ordering::Acquire)\n    }}' $f
g=packages/shm-native/src/lib.rs
perl -0pi -e 's{(pub fn readiness_handled\(\) -> bool \{\n    REGISTRY\.with\(\|registry\| \{\n        let Ok\(mut registry\) = registry\.try_borrow_mut\(\) else \{\n)}{$1            scheduling::DBG[5].fetch_add(1, Ordering::Relaxed);\n}' $g
perl -0pi -e 's{(        let Some\(reactor\) = reactor\.as_mut\(\) else \{\n)(            return false;\n        \};\n        // Dispatch completion settles)}{$1            scheduling::DBG[6].fetch_add(1, Ordering::Relaxed);\n$2}' $g
cat >> $g <<'RS'

/// Seat h706 instrumentation: [tsfn calls ok, tsfn calls rejected, watcher saw readiness while pending, handled calls,
/// handled claimed the next dispatch, readiness_handled found the registry busy, readiness_handled found no reactor,
/// watcher wakes, pending now (0/1, 2 when the registry is busy)].
#[napi]
pub fn debug_counters() -> Vec<f64> {
    let mut out: Vec<f64> = scheduling::DBG.iter().map(|c| c.load(Ordering::Relaxed) as f64).collect();
    let pending = REGISTRY.with(|registry| match registry.try_borrow() {
        Ok(registry) => registry.reactor.as_ref().map_or(-1.0, |reactor| if reactor.pending_now() { 1.0 } else { 0.0 }),
        Err(_) => 2.0,
    });
    out.push(pending);
    out
}
RS
h=packages/shm-native/index.ts
perl -0pi -e 's{function dispatchReadiness\(\): void \{\n    try \{}{let dbgTsfnRuns = 0;\nlet dbgDispatchRuns = 0;\nlet dbgRedispatches = 0;\nfunction tsfnDispatch(): void {\n    dbgTsfnRuns += 1;\n    dispatchReadiness();\n}\nexport function debugCounters(): unknown {\n    return { tsfnRuns: dbgTsfnRuns, dispatchRuns: dbgDispatchRuns, redispatches: dbgRedispatches, native: (loaded as any)?.debugCounters?.() };\n}\n\nfunction dispatchReadiness(): void {\n    dbgDispatchRuns += 1;\n    try \{}' $h
perl -0pi -e 's{        if \(loaded\?\.readinessHandled\(\)\) \{\n            scheduleRedispatch\(\);}{        if (loaded?.readinessHandled()) {\n            dbgRedispatches += 1;\n            scheduleRedispatch();}' $h
sed -i 's|            this.native.watch(this.id, dispatchReadiness);|            this.native.watch(this.id, tsfnDispatch);|' $h
git diff --stat
