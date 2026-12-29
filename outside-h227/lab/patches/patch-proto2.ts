// patch-proto2.ts: seat h227's second prototype: an erase ends the harness capture that the erased record cited,
// where no live row is left to cite it (its session was deleted or its capture expired).
import { readFileSync, writeFileSync } from "node:fs";
const root = "/data/tsw/checkout/";
const edit = (path: string, from: string, to: string) => {
    const text = readFileSync(root + path, "utf8");
    if (!text.includes(from)) throw new Error(`no anchor in ${path}: ${from.slice(0, 60)}`);
    writeFileSync(root + path, text.replace(from, to));
};

edit(
    "crates/kernel/src/slice/write.rs",
    `    /// Every live evidence object that names the artifact \`digest\`. The read passes each row of the digest, the ended ones too.`,
    `    /// The object ids of the evidence of \`retention_class\` that the decision \`object_id\` cites, by its own row and
    /// by its events, whatever the decision's and the evidence's state. A prototype of outside seat h227: what an
    /// erase of the record may leave uncited.
    pub fn evidence_cited_by_decision(
        &self,
        object_id: &str,
        retention_class: &str,
    ) -> Result<Vec<String>, KernelError> {
        self.tx
            .prepare_cached(
                "SELECT e.object_id FROM decisions d
                 JOIN evidence_meta e ON e.evidence_id=d.evidence_id
                 WHERE d.object_id=?1 AND e.retention_class=?2
                 UNION
                 SELECT e.object_id FROM decisions d
                 JOIN decision_events de ON de.decision_id=d.decision_id
                 JOIN evidence_meta e ON e.evidence_id=de.evidence_id
                 WHERE d.object_id=?1 AND e.retention_class=?2",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([object_id, retention_class], |row| row.get(0))?
                    .collect()
            })
            .map_err(map_sqlite)
    }

    /// Every live evidence object that names the artifact \`digest\`. The read passes each row of the digest, the ended ones too.`,
);

edit(
    "crates/daemon/src/kernel_routes/erase.rs",
    `    let (descriptors, evidence) = published_ids(decisions.iter())?;
    let (tip, (owed, digests)) = store.preview(Instant::now() + READ_WAIT, |preview| {
        let mut owed = false;`,
    `    let (descriptors, mut evidence) = published_ids(decisions.iter())?;
    // A prototype of outside seat h227: the harness captures that the erased revisions cited. Each is retired below
    // only where no live row cites it any more, a live descriptor of its session among those rows, so the capture of
    // a session that stands is left, and the one of a deleted session ends with its last citing record.
    let cited = store.preview(Instant::now() + READ_WAIT, |preview| {
        let mut cited = Vec::new();
        for row in decisions {
            cited.extend(preview.evidence_cited_by_decision(
                &row.object_id,
                kernel::HARNESS_CAPTURE_RETENTION_CLASS,
            )?);
        }
        Ok(cited)
    })?;
    evidence.extend(cited.1);
    let (tip, (owed, digests)) = store.preview(Instant::now() + READ_WAIT, |preview| {
        let mut owed = false;`,
);
