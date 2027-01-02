// h717 run 1: the hand-over of ws-1 from root a to root b to root c under the same id, beside a twin ws-2 of equal
// names on every root, with sessions of each open at every act. File 1 is a's export, file 2 is b's, file 3 is c's.
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";
import { OUT, S, linesOf, log, op, say, sha256, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";
import { Entry, lay } from "./scene";
import { Diff, battery, diff, print, settled, tally } from "./ask";

const TAG = process.env.H717_TAG ?? "run1";
transcriptTo(`${TAG}-transcript.log`);
const [A, B, C] = ["a", "b", "c"];
const W = process.env.H717_W ?? "ws-1";
const T = process.env.H717_T ?? "ws-2";
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const PEOPLE = ["--principal", "ana=ana", "--principal", "bea=bea"];

for (const root of [A, B, C]) startRoot(root);
say(`build: ${op(A, ["--version"], true).out.replace(/\n/g, " ")}`);

// The scene: the workspace and its twin on a; the twin alone on b and c.
const wEntries = lay(A, W, "wmark");
const twins: Record<string, Entry[]> = { [A]: lay(A, T, "tmark"), [B]: lay(B, T, "tmark"), [C]: lay(C, T, "tmark") };
row(`scene: ${W} on a holds ${wEntries.length} memories in ${wEntries.reduce((n, e) => n + e.lines, 0)} lines; ${T} holds the same names on a, b and c`);
for (const root of [A, B, C]) row(`show ${root} ${T}: ${ws(root, "show", T).out.trim()}`);
row(`show a ${W}: ${ws(A, "show", W).out.trim()}`);

// The twin's own export ahead of every act on ws-1, as the instrument: archive, export, restore.
const twinFile = (root: string, when: string) => `${S}/files/${TAG}-twin-${root}-${when}.jsonl`;
for (const root of [A, B, C]) {
    ws(root, "archive", T);
    const ran = ws(root, "export", T, ["--to", twinFile(root, "before")]);
    ws(root, "restore", T);
    row(`twin export before, ${root}: ${ran.out.trim()} sha256 ${sha256(readFileSync(twinFile(root, "before"))).slice(0, 16)}`);
}

// Sessions, open from here to the end: of ws-1 on a under versions 2 and 1, and of the twin on each root as ana and bea.
const sW = await Session.open(A, W, "ana", "a-w-ana");
const sW1 = await Session.open(A, W, "ana", "a-w-ana-v1", [1]);
const sWbea = await Session.open(A, W, "bea", "a-w-bea");
const twinSessions: { root: string; who: string; session: Session; base: string[] }[] = [];
for (const root of [A, B, C]) {
    for (const who of ["ana", "bea"]) {
        const session = await Session.open(root, T, who, `${root}-t-${who}`);
        const base = (await settled(session, twins[root], "tmark")).lines;
        twinSessions.push({ root, who, session, base });
        row(`twin base ${root} ${who}: ${tally(base)} print ${print(base)}`);
    }
}
const wBase = {
    ana: (await settled(sW, wEntries, "wmark")).lines,
    v1: (await settled(sW1, wEntries, "wmark")).lines,
    bea: (await settled(sWbea, wEntries, "wmark")).lines,
};
writeFileSync(`${OUT}/${TAG}-w-base-ana.jsonl`, wBase.ana.join("\n") + "\n");
writeFileSync(`${OUT}/${TAG}-w-base-v1.jsonl`, wBase.v1.join("\n") + "\n");
writeFileSync(`${OUT}/${TAG}-w-base-bea.jsonl`, wBase.bea.join("\n") + "\n");
row(`ws-1 base on a, ana v2: ${tally(wBase.ana)}`);
row(`ws-1 base on a, ana v1: ${tally(wBase.v1)}`);
row(`ws-1 base on a, bea v2: ${tally(wBase.bea)}`);

/** Asks every twin session at once behind `act`: first asking and settled asking against the base. */
async function twinsBehind(act: string) {
    let [firstDiffs, settledDiffs, bytes] = [0, 0, 0];
    for (const twin of twinSessions) {
        const first = await battery(twin.session, twins[twin.root], "tmark");
        const after = (await settled(twin.session, twins[twin.root], "tmark")).lines;
        const [d1, d2]: Diff[] = [diff(twin.base, first), diff(twin.base, after)];
        firstDiffs += d1.differing;
        settledDiffs += d2.differing;
        bytes += d2.bytes;
        if (d1.differing || d2.differing) {
            log(`[twin differs behind ${act}] ${twin.root} ${twin.who}: first asking ${d1.differing} lines, settled ${d2.differing} lines\n${JSON.stringify(d1.first ?? d2.first)}`);
        }
    }
    row(`twin behind "${act}": ${twinSessions.length} sessions x ${twinSessions[0].base.length} answers; differing answers at the first asking ${firstDiffs}, settled ${settledDiffs} (${bytes} bytes)`);
}
const act = async (root: string, what: string, id: string, more: string[] = []) => {
    const ran = ws(root, what, id, more);
    row(`act ${root} ${what} ${id}: status ${ran.status}, ${ran.ms} ms: ${ran.out.trim() || ran.err.trim().slice(0, 300)}`);
    await twinsBehind(`${root} ${what} ${id}`);
    return ran;
};

// Hop 1: a to b under the same id.
const file = (n: number) => `${S}/files/${TAG}-file${n}.jsonl`;
await act(A, "archive", W);
row(`ws-1 under its archive on a, ana v2 (session opened before): ${tally(await battery(sW, wEntries, "wmark"))}`);
await act(A, "export", W, ["--to", file(1)]);
row(`show b ${W} before the import: ${ws(B, "show", W).out.trim()}`);
const bare = ws(B, "import", W, ["--from", file(1)]);
row(`import on b with no --principal: status ${bare.status}: ${(bare.out.trim() || bare.err.trim()).slice(0, 240)}`);
await act(B, "import", W, ["--from", file(1), ...PEOPLE]);
await act(B, "import", W, ["--from", file(1), ...PEOPLE]);
row(`show b ${W} behind the import: ${ws(B, "show", W).out.trim()}`);

// What the moved workspace is served on b, against what it was served on a before its archive.
const movedSessions = {
    ana: await Session.open(B, W, "ana", "b-w-ana"),
    v1: await Session.open(B, W, "ana", "b-w-ana-v1", [1]),
    bea: await Session.open(B, W, "bea", "b-w-bea"),
};
for (const who of ["ana", "v1", "bea"] as const) {
    const moved = (await settled(movedSessions[who], wEntries, "wmark")).lines;
    writeFileSync(`${OUT}/${TAG}-w-moved-${who}.jsonl`, moved.join("\n") + "\n");
    const d = diff(wBase[who], moved);
    row(`ws-1 served on b against ws-1 served on a before its archive, ${who}: ${d.differing} of ${d.lines} answers differ (${d.bytes} bytes); b: ${tally(moved)}`);
    for (let at = 0; at < moved.length; at++) {
        if (wBase[who][at] !== moved[at]) log(`[moved differs, ${who}, answer ${at}]\n a: ${wBase[who][at]?.slice(0, 1500)}\n b: ${moved[at]?.slice(0, 1500)}`);
    }
}
await act(B, "archive", W);
await act(B, "export", W, ["--to", file(2)]);

// Hop 2: b to c under the same id.
await act(C, "import", W, ["--from", file(2), ...PEOPLE]);
await act(C, "import", W, ["--from", file(2), ...PEOPLE]);
await act(C, "archive", W);
await act(C, "export", W, ["--to", file(3)]);

/** File `n` against file `m`: equal bytes, or the lines and members that differ. */
function compare(n: number, m: number) {
    const [first, second] = [readFileSync(file(n)), readFileSync(file(m))];
    if (first.equals(second)) {
        row(`file ${n} against file ${m}: equal, ${first.length} bytes, sha256 ${sha256(first).slice(0, 16)}`);
        return;
    }
    const [a, b] = [linesOf(file(n)), linesOf(file(m))];
    const byId = new Map(b.slice(1, -1).map((line) => [JSON.parse(line).object_id as string, line]));
    const members: Record<string, number> = {};
    let [lacking, changed, moved] = [0, 0, 0];
    a.slice(1, -1).forEach((line, at) => {
        const value = JSON.parse(line);
        const other = byId.get(value.object_id);
        if (other === undefined) {
            lacking += 1;
            log(`[file ${m} lacks a line of file ${n}] ${line.slice(0, 400)}`);
            return;
        }
        if (b[at + 1] !== other) moved += 1;
        if (other === line) return;
        changed += 1;
        const there = JSON.parse(other);
        for (const name of new Set([...Object.keys(value), ...Object.keys(there)])) {
            if (JSON.stringify(value[name]) !== JSON.stringify(there[name])) {
                members[name] = (members[name] ?? 0) + 1;
                log(`[file ${n} line ${at + 2} against file ${m}] ${value.object_id} ${name}: ${JSON.stringify(value[name])?.slice(0, 200)} -> ${JSON.stringify(there[name])?.slice(0, 200)}`);
            }
        }
    });
    const extra = b.length - 2 - (a.length - 2 - lacking);
    row(`file ${n} against file ${m}: NOT equal (${first.length} and ${second.length} bytes); lines ${a.length - 2} and ${b.length - 2}; file ${m} lacks ${lacking}, has ${extra} more, ${changed} changed, ${moved} at another place; members that differ: ${JSON.stringify(members)}; heads equal: ${a[0] === b[0]}`);
}
compare(1, 2);
compare(2, 3);
compare(1, 3);

// The end in the old place, as the README's last paragraph has it: delete-memory, then restore.
await act(A, "delete-memory", W);
await act(A, "delete-memory", W);
await act(A, "restore", W);
row(`show a ${W} behind the delete and the restore: ${ws(A, "show", W).out.trim()}`);
row(`ws-1 on a behind the delete, ana v2 (session opened before): ${tally(await battery(sW, wEntries, "wmark"))}`);
await act(B, "restore", W);
await act(C, "restore", W);
const last = (await settled(movedSessions.ana, wEntries, "wmark")).lines;
const dLast = diff(wBase.ana, last);
row(`ws-1 served on b at the end against a before its archive, ana v2: ${dLast.differing} of ${dLast.lines} answers differ`);

// The twin's own export behind every act.
for (const root of [A, B, C]) {
    ws(root, "archive", T);
    const ran = ws(root, "export", T, ["--to", twinFile(root, "behind")]);
    ws(root, "restore", T);
    const [before, behind] = [readFileSync(twinFile(root, "before")), readFileSync(twinFile(root, "behind"))];
    row(`twin export behind, ${root}: ${ran.out.trim()}; equal to the export before: ${before.equals(behind)} (${before.length} bytes)`);
}
for (const twin of twinSessions) {
    const after = (await settled(twin.session, twins[twin.root], "tmark")).lines;
    const d = diff(twin.base, after);
    row(`twin at the end ${twin.root} ${twin.who}: ${d.differing} of ${d.lines} answers differ; ${tally(after)}`);
}
for (const session of [sW, sW1, sWbea, ...Object.values(movedSessions), ...twinSessions.map((twin) => twin.session)]) await session.close();
writeFileSync(`${OUT}/${TAG}-table.txt`, rows.join("\n") + "\n");
for (const n of [1, 2, 3]) copyFileSync(file(n), `${OUT}/${TAG}-file${n}.jsonl`);
say("run 1 ended");
