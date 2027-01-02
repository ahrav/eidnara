// h717 run 8: the one road by which a workspace reads another's memory, an alias that a `reach` mapped, across the whole
// hand-over. The twin's session on root a holds the alias `team` of the subject; the twin's session on root b holds the
// alias of the subject's id there before anything is imported.
import { writeFileSync } from "node:fs";
import { OUT, S, say, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";
import { Entry, lay } from "./scene";

transcriptTo("run8-transcript.log");
const [A, B] = ["a", "b"];
for (const root of [A, B]) startRoot(root);
const [W, T] = [process.env.H717_W ?? "ws-41", process.env.H717_T ?? "ws-42"];
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const out = (ran: { out: string; err: string; status: number; ms: number }) => `status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).slice(0, 300)}`;
const PEOPLE = ["--principal", "ana=ana", "--principal", "bea=bea"];
const wEntries = lay(A, W, "wmark");
const tEntries = { [A]: lay(A, T, "tmark"), [B]: lay(B, T, "tmark") };

async function holder(root: string, name: string) {
    const session = await Session.open(root, T, "ana", name, [2], { sources: ["memory", "team"], operations: ["find", "read", "reach"] });
    const reached = await session.raw("reach", "h-1", { sources: [{ source: "team", workspace: W }] });
    row(`${root}: the twin's session binds ${T} with the alias team and reaches ${W}: ${reached.raw}`);
    return session;
}
/** What the holder of the alias is given: its own results and the alias's for the two marks, and a Read of each key of the subject through the alias. */
async function look(session: Session, root: string, when: string) {
    const own = await session.raw("find", `f-own-${when}`, { query: "tmark wmark harbor", sources: ["memory"], limit: 32, deadline_ms: 5000 });
    const both = await session.raw("find", `f-both-${when}`, { query: "tmark wmark harbor", sources: ["memory", "team"], limit: 32, deadline_ms: 5000 });
    const team = (both.val.results ?? []).filter((result: any) => result.source === "team").length;
    const reads: Record<string, number> = {};
    for (const entry of wEntries) {
        const answer = await session.raw("read", `r-${entry.name}-${when}`, { source: "team", key: entry.key, revision: entry.last.revision, deadline_ms: 5000 });
        reads[answer.val.outcome ?? answer.val.refusal] = (reads[answer.val.outcome ?? answer.val.refusal] ?? 0) + 1;
    }
    const ownReads: Record<string, number> = {};
    for (const entry of tEntries[root] as Entry[]) {
        const answer = await session.read(`o-${entry.name}-${when}`, entry.key, entry.last.revision);
        ownReads[answer.val.outcome] = (ownReads[answer.val.outcome] ?? 0) + 1;
    }
    row(`${root} ${when}: own memory ${own.val.results.length} results, Reads ${JSON.stringify(ownReads)}; with the alias ${both.val.results.length} results, ${team} of them the subject's; reports ${JSON.stringify(both.val.sources)}; Reads of the subject's 27 keys through the alias ${JSON.stringify(reads)}`);
}
const onA = await holder(A, "a-alias");
const onB = await holder(B, "b-alias");
await look(onA, A, "before");
await look(onB, B, "before");
const file = `${S}/files/run8-${W}.jsonl`;
row(`a archive: ${out(ws(A, "archive", W))}`);
await look(onA, A, "behind the archive");
row(`a export: ${out(ws(A, "export", W, ["--to", file]))}`);
await look(onA, A, "behind the export");
row(`b import: ${out(ws(B, "import", W, ["--from", file, ...PEOPLE]))}`);
await look(onB, B, "behind the import");
row(`b archive: ${out(ws(B, "archive", W))}`);
await look(onB, B, "behind b's archive");
row(`b restore: ${out(ws(B, "restore", W))}`);
await look(onB, B, "behind b's restore");
row(`a delete-memory: ${out(ws(A, "delete-memory", W))}`);
await look(onA, A, "behind the delete");
row(`a restore: ${out(ws(A, "restore", W))}`);
await look(onA, A, "behind the restore");
await onA.close();
await onB.close();
writeFileSync(`${OUT}/run8-table.txt`, rows.join("\n") + "\n");
say("run 8 ended");
