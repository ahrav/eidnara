// Outside seat h478: a changed label behind a held result. No road of the contract sets a label, so the mark is
// sent by a scratch build of the gateway that stands in no commit: the seeding mode's `retire`, which with the
// environment variable `H478_MARK` sends the operation `{"op":"disposition","object_id":…,"event":<the variable>}`
// of `kernel.commit` in the retire's place. The patch, against `crates/portable-gateway/src/seed.rs` at the head:
//
//     SeedStatement::Retire { memory, .. } => {
//         let mark = std::env::var("H478_MARK").ok();
//         let operation = match &mark {
//             Some(event) => json!({"op": "disposition", "object_id": memory.object_id, "event": event}),
//             None => json!({"op": "retire_decision", "object_id": memory.object_id}),
//         };
//         let kind = mark.as_deref().unwrap_or("retire");
//         Commit {
//             operation,
//             key: digest(&[kind, &memory.object_id, &memory.revision.to_string()]),
//             written: memory.clone(),
//             source_kind: SOURCE_KIND,
//         }
//     }
//
// The daemon and the host's gateway are the head's build, unpatched. The host holds a Find's result with its state;
// a record is then marked, in the host's workspace or in a neighbour's, and the host refreshes.
//
//   H478_SCRATCH=<scratch> H478_MARKER=<the scratch build> bun mark.ts <out.json>
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { bound, endDaemon, envOf, startedDaemon } from "./rig";
import { pairsOf, refresh, same } from "./held";

const MARKER = process.env.H478_MARKER ?? "";
const root = await startedDaemon("c-mark");
writeFileSync(join(root, "eidnara/portable-seeding.marker"), "");
const out: unknown[] = [];
const mark = (workspace: string, key: string, event: string) => {
    const statement = { workspace, existing_project: false, write: { retire: { memory: { object_id: key, revision: 1 } } } };
    const ran = spawnSync(MARKER, ["gateway", "--seed", JSON.stringify(statement)], {
        env: { ...envOf(root), H478_MARK: event },
        stdio: ["ignore", "pipe", "pipe"],
        encoding: "utf8",
    });
    return `${ran.stdout.trim()} ${ran.stderr.trim()}`.trim() + ` (status ${ran.status})`;
};
try {
    let at = 0;
    for (const [event, where] of [
        ["mark_stale", "the host's workspace"],
        ["explicit_reject", "the host's workspace"],
        ["quarantine", "the host's workspace"],
        ["mark_stale", "a neighbour workspace"],
        ["explicit_reject", "a neighbour workspace"],
    ] as const) {
        const workspace = `ws-mark-${at++}`;
        const writer = await bound(root, workspace, "p-1");
        const keys: string[] = [];
        for (const summary of ["harbor fees are paid monthly", "the harbor master is Ilse", "the harbor opens at six"]) {
            keys.push((await writer.put(summary)).answer.key);
        }
        const theirs = await bound(root, `${workspace}-n`, "p-9");
        const neighbourKey = (await theirs.put("the harbor of the neighbour")).answer.key;
        // The daemon's own commits behind the puts land ahead of the host's Find.
        await new Promise((done) => setTimeout(done, 12000));
        const host = await bound(root, workspace, "p-1");
        const found = await host.find("harbor", 2, { expected_state: "" });
        const held = pairsOf(found);
        const heldLabels = found.answer.results.map((result: any) => result.label ?? "none");
        const said = where === "the host's workspace" ? mark(workspace, held[0].key, event) : mark(`${workspace}-n`, neighbourKey, event);
        const refreshed = await refresh(host, held);
        const labels = refreshed.answers.map((answer: any) => (answer.outcome === "content" ? (answer.provenance.label ?? "none") : answer.outcome));
        const fresh = await host.find("harbor", 2);
        const freshLabels = fresh.answer.results.map((result: any) => result.label ?? "none");
        const expected = await host.find("harbor", 2, { expected_state: found.answer.state });
        const unchanged = expected.answer.sources.every((report: any) => report.outcome === "unchanged");
        const line = {
            event,
            where,
            the_mark_said: said.slice(0, 300),
            held_labels: heldLabels,
            reads: refreshed.words,
            reads_labels: labels,
            new_find_same_pairs: same(held, pairsOf(fresh)),
            new_find_labels: freshLabels,
            expected_state: unchanged ? "unchanged" : "a whole answer",
        };
        out.push(line);
        console.log(
            `${event} in ${where}: the mark said ${JSON.stringify(said.slice(0, 120))} | held labels ${heldLabels.join(",")} | reads ${refreshed.words.join(",")} with labels ${labels.join(",")} | a new Find: ${line.new_find_same_pairs ? "the same pairs" : "other pairs"}, labels ${freshLabels.join(",")} | expected state: ${line.expected_state}`,
        );
        for (const gateway of [writer, theirs, host]) await gateway.close();
    }
} finally {
    endDaemon(root);
}
writeFileSync(process.argv[2] ?? "mark.json", JSON.stringify(out, null, 1) + "\n");
