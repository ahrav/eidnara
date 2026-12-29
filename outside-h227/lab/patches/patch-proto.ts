// patch-proto.ts: writes seat h227's prototype into the checkout: the Kernel lists the artifacts that a session's
// delete ended, and the daemon's maintenance pass asks the collector for each of them once more.
import { readFileSync, writeFileSync } from "node:fs";
const root = "/data/tsw/checkout/";
const edit = (path: string, from: string, to: string) => {
    const text = readFileSync(root + path, "utf8");
    if (!text.includes(from)) throw new Error(`no anchor in ${path}: ${from.slice(0, 60)}`);
    writeFileSync(root + path, text.replace(from, to));
};

// 1. The Kernel: the digests whose every evidence row has ended and of which a commit under a given key ended one.
edit(
    "crates/kernel/src/cas/gc.rs",
    `    /// Reclaims the artifact \`digest\` by the collector's own step and returns whether the store holds neither an object`,
    `    /// The digests of the artifacts of \`retention_class\` that no live evidence row names and of which a commit whose
    /// operation key begins with \`key_prefix\` ended an evidence row at or after \`since\` (Unix epoch milliseconds),
    /// the newest end first, at most \`max\`. A prototype of outside seat h227: what a session's delete ended and may
    /// not have handed to the collector. The read passes every ended row of the class, so a landing form wants a
    /// cursor or an index on \`invalidated_commit_seq\`.
    ///
    /// # Errors
    ///
    /// Returns [\`KernelError::Io\`] when the store cannot be read.
    pub fn artifacts_ended_by(
        &self,
        retention_class: &str,
        key_prefix: &str,
        since: i64,
        max: usize,
    ) -> Result<Vec<String>, KernelError> {
        let reader = self.lock_reader()?;
        let mut statement = reader
            .prepare_cached(
                "SELECT e.artifact_digest,MAX(e.invalidated_commit_seq) AS ended
                 FROM evidence_meta e
                 JOIN commit_log c ON c.commit_seq=e.invalidated_commit_seq
                 WHERE e.retention_class=?1
                   AND substr(c.operation_key,1,length(?2))=?2
                   AND c.recorded_at>=?3
                   AND NOT EXISTS(SELECT 1 FROM evidence_meta l
                                  WHERE l.artifact_digest=e.artifact_digest
                                    AND l.invalidated_commit_seq IS NULL)
                 GROUP BY e.artifact_digest
                 ORDER BY ended DESC
                 LIMIT ?4",
            )
            .map_err(|_| KernelError::Io)?;
        let max = i64::try_from(max).unwrap_or(i64::MAX);
        let rows = statement
            .query_map(params![retention_class, key_prefix, since, max], |row| {
                row.get::<_, String>(0)
            })
            .map_err(|_| KernelError::Io)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|_| KernelError::Io)
    }

    /// Whether the object file of \`digest\` stands, for a caller that asks for many digests and skips the absent ones.
    pub fn artifact_object_stands(&self, digest: &str) -> bool {
        is_artifact_digest(digest) && self.artifact_object_is_present(digest)
    }

    /// Reclaims the artifact \`digest\` by the collector's own step and returns whether the store holds neither an object`,
);

// 2. The daemon: the key that a session's retirement pages commit under, by name.
edit(
    "crates/daemon/src/source_capture.rs",
    `        operation_key: format!("source-session-retire:{digest}"),`,
    `        operation_key: format!("{SESSION_RETIREMENT_KEY}{digest}"),`,
);
edit(
    "crates/daemon/src/source_capture.rs",
    `/// Leads the bytes a session-retirement page's receipt key binds.`,
    `/// Leads the operation key of each session-retirement page, by which the maintenance pass finds what a delete ended.
pub(crate) const SESSION_RETIREMENT_KEY: &str = "source-session-retire:";
/// How far back the maintenance pass asks the collector for what a session's delete ended: the retention of a capture, behind which the collector's own clocks have run out.
pub(crate) const OWED_HAND_OVER_WINDOW_MS: i64 = crate::harness_sources::HARNESS_CAPTURE_RETENTION_MS;
/// How many ended artifacts one maintenance pass asks for.
pub(crate) const OWED_HAND_OVERS_PER_PASS: usize = 512;

/// A prototype of outside seat h227. Asks the collector once more for each artifact that a session's delete ended
/// and that still stands: the delete's own hand-over is one try, made by the process that committed the end, so an
/// object stays for the collector's clocks where that process ended ahead of it, where a consumer had yet to pass the
/// capture's descriptor, or where a hold stood that a rebuild has let go since. The collector's checks decide as in
/// [\`hand_over\`]. Returns how many objects went.
pub(crate) fn hand_over_owed(store: &KernelStore, now: i64) -> Result<usize, KernelError> {
    let owed = store.artifacts_ended_by(
        kernel::HARNESS_CAPTURE_RETENTION_CLASS,
        SESSION_RETIREMENT_KEY,
        now - OWED_HAND_OVER_WINDOW_MS,
        OWED_HAND_OVERS_PER_PASS,
    )?;
    let mut taken = 0;
    for digest in owed {
        if !store.artifact_object_stands(&digest) {
            continue;
        }
        let until = Instant::now() + Duration::from_secs(1);
        if store.reclaim_artifact(&digest, now, until) == Ok(true) {
            taken += 1;
        }
    }
    Ok(taken)
}

/// Leads the bytes a session-retirement page's receipt key binds.`,
);

// 3. The maintenance pass: behind the collector's own run.
edit(
    "crates/daemon/src/memory_reviewer/lifecycle.rs",
    `    Ok(
        maintenance_slice(cancelled, || kernel.run_staging_maintenance(now_ms))?
            .map(|maintained| advanced || maintained),
    )`,
    `    let maintained = maintenance_slice(cancelled, || kernel.run_staging_maintenance(now_ms))?;
    if maintained.is_none() || cancelled() {
        return Ok(None);
    }
    // A prototype of outside seat h227: what a session's delete ended and could not hand to the collector at once.
    advanced |= crate::source_capture::hand_over_owed(kernel, now_ms)? > 0;
    Ok(maintained.map(|maintained| advanced || maintained))`,
);
