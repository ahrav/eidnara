// Builds the result table of the seat h361 from the census lines of 1c1a755e3 and a hand-written map of where each
// method binds. Run: bun result-table.ts <census.tsv> > table.md
import { readFileSync } from "node:fs";

const lines = readFileSync(process.argv[2], "utf8").split("\n").filter((l) => l.startsWith("CENSUS\t"));
type Row = { maker: string; probe: string; route: number; cls: string; marks: string; changed: string; answer: string };
const rows: Row[] = lines.map((l) => {
    const f = l.split("\t");
    return { maker: f[1], probe: f[2], route: Number(f[3]), cls: f[4], marks: f[5], changed: f[6], answer: f[7] ?? "" };
});
const L = "crates/daemon/src/lib.rs";
const K = "crates/daemon/src/kernel_routes";
// probe -> [door, where it binds]
const where: Record<string, [string, string]> = {
    status: ["data root", `\`handle_status_value\` ${L}:10722, no route asked`],
    "status+session": ["lineage", `\`bound_session\` in the dispatch, ${L}:16891`],
    "health+session": ["lineage", `the same arm`],
    "diagnostics+session": ["lineage", `the same arm`],
    "authority.status": ["body", `${L}:10001, takes no route`],
    "authority.prepare": ["body", `${L}:10022, the route only to bind its root at \`MODULE\``],
    "authority.seed": ["body", `${L}:10119, takes no route`],
    "authority.drain.begin": ["body", `${L}:10172, takes no route (eleven names)`],
    "guidance.get": ["lineage", `\`ask_lineage\` ${L}:10471`],
    "manifest.get": ["lineage", `\`ask_lineage\` ${L}:10412`],
    "memory.capture.next": ["reader", `\`closed_binding\` crates/daemon/src/memory_capture.rs:3004, from memory_capture/native.rs:576`],
    "memory.capture.submit": ["reader", `the same, from native.rs:861`],
    "memory.capture": ["reader", `the same, from memory_capture.rs:2676`],
    "memory.review.classify.next": ["reader", `\`closed_binding\`, from memory_reviewer/classifier_wire.rs:18`],
    "memory.review.classify.submit": ["reader", `the same`],
    "memory.capture.status": ["reader", `\`closed_binding\`, from memory_capture.rs:2817`],
    "memory.capture.drop": ["reader", `\`closed_binding\`, from memory_capture.rs:2846; with \`all\` every project of the same person or of none`],
    "memory_classifier.run_task": ["lineage", `\`management_binding\` ${L}:13489, \`ask_lineage\` ${L}:13503`],
    transform: ["window", `\`ask_lineage_of_pass\` ${L}:10996 and 11016`],
    "transform(window)": ["window", `the same, with a window that shows the session`],
    "transform.boundary": ["binding", `\`management_binding\` alone, ${L}:8342`],
    state_sync: ["lineage", `\`ask_lineage\` ${L}:12500, of the route's own session`],
    "agent_drops.append": ["lineage", `\`ask_lineage\` ${L}:8117`],
    "note.evaluate": ["nothing", `retired, answers \`protocol_retired\``],
    "note.evaluation.register": ["notes authority", `\`resolve_note_evaluator_project\` ${L}:5498, from ${L}:14717`],
    "note.evaluation.heartbeat": ["notes authority", `from ${L}:14801`],
    "note.evaluation.unregister": ["notes authority", `from ${L}:14868`],
    "note.evaluation.next": ["notes authority", `from ${L}:14906`],
    "note.evaluation.renew": ["notes authority", `from ${L}:15059`],
    "note.evaluation.complete": ["notes authority", `from ${L}:15114`],
    "note.evaluation.abandon": ["notes authority", `from ${L}:15188`],
    "transform.ack": ["lineage", `\`resolve_facade_scope\` ${L}:14347, from ${L}:15261`],
    "transform.nack": ["lineage", `the same`],
    "todo_state.set": ["lineage", `\`bound_session\` ${L}:8392`],
    "session.flush": ["lineage", `\`bound_session\` ${L}:8438`],
    "session.recomp": ["lineage", `\`bound_session\` ${L}:8462`],
    "session.status": ["lineage", `\`bound_session\` ${L}:8934`],
    "session.delete": ["lineage", `\`management_binding\` ${L}:8697, \`ask_lineage\` ${L}:8716`],
    "session.wrapup": ["lineage", `\`bound_session\` ${L}:9437`],
    echo: ["nothing", `the dispatch answers the request back`],
    eidnara_memory: ["lineage", `\`resolve_facade_scope\` ${L}:14347 (\`session_proven_on_root\` ${L}:14377), from ${L}:14592`],
    eidnara_search: ["lineage", `the same, from ${L}:14636`],
    eidnara_reduce: ["lineage", `the same, from ${L}:14478`],
    eidnara_note: ["lineage", `the same, from ${L}:15325`],
    "eidnara_note(write)": ["lineage", `the same`],
    "kernel.read": ["reader", `\`kernel_memory_request\` ${K}/mod.rs:750, from read.rs:1929`],
    "kernel.chain": ["reader", `\`kernel_memory_request\`, from chain.rs:718`],
    "kernel.project.show": ["reader", `\`kernel_request\` ${K}/mod.rs:735, from show.rs:21`],
    "kernel.project.export": ["reader", `\`kernel_request\`, from export.rs:224`],
    "kernel.commit": ["reader", `\`kernel_request_behind_switch\` ${K}/mod.rs:768, from commit.rs:1603`],
    "kernel.eligibility.batch": ["reader", `\`kernel_memory_request\`, from eligibility.rs:311`],
    "kernel.egress.decide": ["reader", `\`kernel_memory_request\`, from egress.rs:214`],
    "kernel.artifact.ingest.begin": ["reader", `\`kernel_request_behind_switch\`, from ingest.rs:628`],
    "kernel.artifact.ingest.page": ["reader", `the same, from ingest.rs:736`],
    "kernel.artifact.ingest.finish": ["reader", `the same, from ingest.rs:846`],
    "retrieval.query": ["reader", `\`kernel_request_behind_switch\`, from query_route.rs:2415`],
    "retrieval.prepare": ["reader", `\`kernel_request_behind_switch\`, from edit_receipts.rs:970`],
    "retrieval.apply": ["reader", `the same, from edit_receipts.rs:1010`],
    "retrieval.confirm": ["reader", `the same, from edit_receipts.rs:1064`],
    "review.list": ["reader", `\`bind_review\` memory_reviewer/wire.rs:207, from wire.rs:229`],
    "review.read": ["reader", `the same, from wire.rs:266`],
    "review.accept": ["reader", `from wire.rs:366`],
    "review.use_outcome": ["reader", `from wire.rs:314`],
    "review.candidates": ["reader", `\`management_binding\` and \`kernel_request\`, contradiction_candidates/read.rs:204`],
    "search.lifecycle.status": ["reader, then the data root", `\`bind_search_lifecycle\` search_lifecycle_wire.rs:114, then the data root's one lifecycle record`],
    "search.lifecycle.rebuild": ["reader, then the data root", `the same`],
    "search.lifecycle.disable": ["reader, then the data root", `the same`],
    "search.lifecycle.recover": ["reader, then the data root", `the same`],
    "search.lifecycle.abandon": ["reader, then the data root", `the same`],
};
const REFUSAL = "session_unresolved: this session is not open on this route";
function cell(maker: string, probe: string, route: number): string {
    const own = rows.find((r) => r.maker === maker && r.probe === probe && r.route === 7)!;
    const r = rows.find((x) => x.maker === maker && x.probe === probe && x.route === route)!;
    if (r.answer.startsWith(REFUSAL)) return "refused";
    const marks = r.marks === "marks=[]" ? "" : ", holds marks";
    const changed = r.changed === "changed=[]" ? "" : ", writes";
    const same = r.answer.slice(0, 60) === own.answer.slice(0, 60) ? "as its own route" : "other answer";
    return `${same}${marks}${changed}`;
}
const probes = [...new Set(rows.map((r) => r.probe))];
console.log("| probe | door | where it binds | another root, no name (8) | another person, same root (9, session of alice) | no name, same root (10, session of alice) | a named person at a no-name session (9) |");
console.log("| --- | --- | --- | --- | --- | --- | --- |");
for (const probe of probes) {
    const [door, binds] = where[probe] ?? ["?", "?"];
    console.log(`| \`${probe}\` | ${door} | ${binds} | ${cell("NoName", probe, 8)} | ${cell("Alice", probe, 9)} | ${cell("Alice", probe, 10)} | ${cell("NoName", probe, 9)} |`);
}
