// h717 run 2: the bound of one file. A workspace `big` is filled through one host session to 8,192 revisions, then to
// 8,193, and handed from root a to root b. A neighbour's session is asked all the while, and how long each answer took
// is kept: a Find of the twin ws-2 and a write into a third workspace ws-3.
import { readFileSync, statSync, writeFileSync } from "node:fs";
import { OUT, Probe, S, log, op, say, sha256, startRoot, transcriptTo, ws, wsAsync } from "./lib";
import { Session } from "./session";

transcriptTo("run2-transcript.log");
const [A, B] = ["a", "b"];
const BIG = process.env.H717_BIG ?? "big";
const ROWS = Number(process.env.H717_ROWS ?? 8192);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
for (const root of [A, B]) startRoot(root);
const file = (name: string) => `${S}/files/run2-${BIG}-${name}.jsonl`;
const PEOPLE = ["--principal", "ana=ana"];

/** The neighbour's probes on `root`: a Find in the twin, and a put into ws-3. */
async function neighbours(root: string) {
    const finder = await Session.open(root, "ws-2", "ana", `${root}-probe-find-${BIG}`);
    const writer = await Session.open(root, "ws-3", "ana", `${root}-probe-write-${BIG}`);
    const stamp = Date.now();
    const find = new Probe((n) => finder.find(`p-${n}`, "tmark harbor"));
    const write = new Probe((n) => writer.put(`${stamp}-${n}`, { category: "FACT", summary: `nmark neighbour note ${stamp} ${n}`, rationale: "" }));
    return {
        start() {
            find.start();
            write.start();
        },
        async stop(what: string) {
            const [found, wrote] = [await find.stop(), await write.stop()];
            row(`neighbour on ${root} during ${what}: Find of ws-2: ${found}`);
            row(`neighbour on ${root} during ${what}: write into ws-3: ${wrote}`);
        },
        async close() {
            await finder.close();
            await writer.close();
        },
    };
}
/** Runs one operator's act with the neighbour's probes going. */
async function timed(root: string, probes: Awaited<ReturnType<typeof neighbours>>, what: string, id: string, more: string[] = []) {
    probes.start();
    const ran = await wsAsync(root, what, id, more);
    await probes.stop(`${what} ${id}`);
    row(`act ${root} ${what} ${id}: status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).slice(0, 420)}`);
    return ran;
}

// 1. Fill.
const filler = await Session.open(A, BIG, "ana", `a-fill-${BIG}`);
const keys: string[] = [];
const fillBegan = performance.now();
const text = (n: number) => `bigmark row ${n} the lighthouse log entry number ${n} was signed at the east quay`;
for (let n = 0; n < ROWS; n++) {
    const answer = await filler.put(`fill-${n}`, { category: "FACT", summary: text(n), rationale: "" });
    if (answer.val.outcome !== "written") throw new Error(`put ${n}: ${answer.raw}`);
    keys.push(answer.val.key);
}
row(`filled ${BIG} on a with ${ROWS} memories through one host session in ${Math.round(performance.now() - fillBegan)} ms`);
row(`show a ${BIG}: ${ws(A, "show", BIG).out.trim()}`);

// 2. The same build against itself: the neighbour asked twice while nothing else runs.
const probesA = await neighbours(A);
const probesB = await neighbours(B);
for (const round of [1, 2]) {
    for (const probes of [probesA, probesB]) {
        probes.start();
        await Bun.sleep(4000);
        await probes.stop(`nothing (idle round ${round}, 4 s)`);
    }
}

// 3. At the bound: archive, export.
await timed(A, probesA, "archive", BIG);
const first = await timed(A, probesA, "export", BIG, ["--to", file("at-bound")]);
if (first.status === 0) row(`file at the bound: ${statSync(file("at-bound")).size} bytes, sha256 ${sha256(readFileSync(file("at-bound"))).slice(0, 16)}`);

// 4. One revision past the bound.
await timed(A, probesA, "restore", BIG);
const one = await filler.put(`fill-${ROWS}`, { category: "FACT", summary: text(ROWS), rationale: "" });
keys.push(one.val.key);
row(`one more memory: ${one.raw}; show: ${ws(A, "show", BIG).out.trim()}`);
await timed(A, probesA, "archive", BIG);
const past = await timed(A, probesA, "export", BIG, ["--to", file("past-bound")]);
row(`export one revision past the bound: status ${past.status}; standard output ${JSON.stringify(past.out)}; standard error ${JSON.stringify(past.err)}`);

// 5. What brings it back under the bound: a retirement does not (the README: a retired memory counts), an erase does.
await timed(A, probesA, "restore", BIG);
const retired = await filler.ask("write", "retire-1", { source: "memory", write_id: `w-retire-${BIG}-1`, deadline_ms: 5000, retire: { key: keys[1], revision: 1 } });
row(`retire of row 1 through the host session: ${retired.raw}`);
await timed(A, probesA, "archive", BIG);
const behindRetire = await timed(A, probesA, "export", BIG, ["--to", file("past-bound-retired")]);
row(`export behind one retirement: status ${behindRetire.status}: ${(behindRetire.out.trim() || behindRetire.err.trim()).slice(0, 200)}`);
const erased = await timed(A, probesA, "erase-record", BIG, ["--key", keys[0]]);
row(`erase of row 0 under the archive: status ${erased.status}`);
const behindErase = await timed(A, probesA, "export", BIG, ["--to", file("behind-erase")]);
row(`export behind one erase: status ${behindErase.status}: ${(behindErase.out.trim() || behindErase.err.trim()).slice(0, 300)}`);

// 6. The file at the bound under root b: import, and the same import again.
row(`show b ${BIG} before: ${ws(B, "show", BIG).out.trim()}`);
await timed(B, probesB, "import", BIG, ["--from", file("at-bound"), ...PEOPLE]);
await timed(B, probesB, "import", BIG, ["--from", file("at-bound"), ...PEOPLE]);
row(`show b ${BIG} behind: ${ws(B, "show", BIG).out.trim()}`);

// 7. The second export, on b, against the first.
await timed(B, probesB, "archive", BIG);
const second = await timed(B, probesB, "export", BIG, ["--to", file("at-bound-from-b")]);
if (second.status === 0) {
    const [one1, two] = [readFileSync(file("at-bound")), readFileSync(file("at-bound-from-b"))];
    row(`file at the bound from a against its export from b: equal ${one1.equals(two)} (${one1.length} and ${two.length} bytes)`);
}
await timed(B, probesB, "restore", BIG);

// 8. A second file of the same workspace, written on a behind the erase, read in on b: the workspace on b passes the bound.
if (behindErase.status === 0) {
    await timed(B, probesB, "import", BIG, ["--from", file("behind-erase"), ...PEOPLE]);
    row(`show b ${BIG} behind the second file: ${ws(B, "show", BIG).out.trim()}`);
    const again = await timed(B, probesB, "import", BIG, ["--from", file("behind-erase"), ...PEOPLE]);
    row(`the same import sent again on b: status ${again.status}; standard output ${JSON.stringify(again.out)}; standard error ${JSON.stringify(again.err.slice(0, 400))}`);
    const firstAgain = await timed(B, probesB, "import", BIG, ["--from", file("at-bound"), ...PEOPLE]);
    row(`the first file sent again on b: status ${firstAgain.status}; ${JSON.stringify((firstAgain.out + firstAgain.err).slice(0, 300))}`);
    await timed(B, probesB, "archive", BIG);
    const stuck = await timed(B, probesB, "export", BIG, ["--to", file("from-b-past-bound")]);
    row(`export of ${BIG} on b: status ${stuck.status}; ${JSON.stringify((stuck.out + stuck.err).slice(0, 300))}`);
    await timed(B, probesB, "restore", BIG);
}

// 9. The end in the old place.
const deleted = await timed(A, probesA, "delete-memory", BIG);
if (deleted.status !== 0) await timed(A, probesA, "delete-memory", BIG);
await timed(A, probesA, "restore", BIG);
row(`show a ${BIG} at the end: ${ws(A, "show", BIG).out.trim()}`);
await filler.close();
await probesA.close();
await probesB.close();
writeFileSync(`${OUT}/run2-${BIG}-table.txt`, rows.join("\n") + "\n");
say("run 2 ended");
