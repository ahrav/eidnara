// h717 run 3: five short looks with the file of run 1 (ws-1's export from root a, 31 lines).
// 1a a mistyped id: the file read in under the twin's id; 1b a seeded put under a name that the import brought;
// 1c a session of the receiving workspace that is open before the import, and a write under an archive;
// 1d one person named under another name and one not named; 1e another id, on two roots.
import { readFileSync, writeFileSync } from "node:fs";
import { OUT, S, linesOf, log, say, seed, sha256, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";
import { Entry } from "./scene";
import { diff, settled, tally } from "./ask";

transcriptTo("run3-transcript.log");
const [A, B, C] = ["a", "b", "c"];
for (const root of [A, B, C]) startRoot(root);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const file1 = `${OUT}/run1-file1.jsonl`;
const PEOPLE = ["--principal", "ana=ana", "--principal", "bea=bea"];
const out = (ran: { out: string; err: string; status: number; ms: number }) => `status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).slice(0, 500)}`;

/** The records of an export's file as entries: the key of each and the revision of its last line. */
function entriesOf(path: string): Entry[] {
    const byId = new Map<string, Entry>();
    const entries: Entry[] = [];
    for (const line of linesOf(path).slice(1, -1)) {
        const value = JSON.parse(line);
        const entry = value.replaces ? byId.get(value.replaces)! : { name: value.object_id, kind: "", key: value.object_id, last: { object_id: value.object_id, revision: value.revision }, lines: 0 };
        if (!value.replaces) entries.push(entry);
        entry.last = { object_id: value.object_id, revision: value.revision };
        entry.lines += 1;
        entry.retired = value.state === "retired";
        byId.set(value.object_id, entry);
    }
    return entries;
}
/** A file's lines with no id: each line's members but its ids, and the place of the line that it replaces. */
function shapes(path: string): string[] {
    const place = new Map<string, number>();
    return linesOf(path)
        .slice(1, -1)
        .map((line, at) => {
            const { object_id, decision_id, replaces, ...rest } = JSON.parse(line);
            place.set(object_id, at);
            return JSON.stringify({ replaces: replaces === undefined ? -1 : place.get(replaces), ...rest });
        });
}
function exported(root: string, id: string, name: string): string {
    const path = `${S}/files/run3-${name}.jsonl`;
    ws(root, "archive", id);
    const ran = ws(root, "export", id, ["--to", path]);
    ws(root, "restore", id);
    row(`export ${root} ${id}: ${out(ran)}`);
    return path;
}

// 1a. A mistyped id on root c: the file of ws-1 read in under the twin ws-2.
{
    const twin = entriesOf(`${S}/files/run1-twin-c-behind.jsonl`);
    const own = new Set(twin.map((entry) => entry.key));
    const session = await Session.open(C, "ws-2", "ana", "c-typo-ana");
    const base = (await settled(session, twin, "tmark")).lines;
    row(`1a twin ws-2 on c before: ${ws(C, "show", "ws-2").out.trim()}; ${tally(base)}`);
    row(`1a import of ws-1's file under --workspace ws-2 on c: ${out(ws(C, "import", "ws-2", ["--from", file1, ...PEOPLE]))}`);
    const mixed = (await settled(session, twin, "tmark")).lines;
    const d = diff(base, mixed);
    let [foreign, ownResults] = [0, 0];
    for (const line of mixed) for (const result of JSON.parse(line).results ?? []) own.has(result.key) ? (ownResults += 1) : (foreign += 1);
    row(`1a twin ws-2 on c behind: ${ws(C, "show", "ws-2").out.trim()}; ${tally(mixed)}; ${d.differing} of ${d.lines} answers differ; of its Find results ${ownResults} are its own and ${foreign} are the other workspace's`);
    const first = mixed.map((line) => JSON.parse(line)).find((value) => Array.isArray(value.results));
    log(`[1a first search behind the mix] ${JSON.stringify(first).slice(0, 2000)}`);
    // The way back: each memory that came in is erased by its key, which an export of the twin shows.
    const path = exported(C, "ws-2", "typo-twin-mixed");
    const came = linesOf(path).slice(1, -1).map((line) => JSON.parse(line)).filter((value) => !value.replaces && !own.has(value.object_id));
    const times: number[] = [];
    let failed = 0;
    for (const value of came) {
        const more = ["--key", value.object_id, ...(value.own ? ["--principal", value.own === value.author && value.summary.includes("ownbea") ? "bea" : "ana"] : [])];
        const ran = ws(C, "erase-record", "ws-2", more);
        times.push(ran.ms);
        if (ran.status !== 0) failed += 1;
    }
    row(`1a the way back: ${came.length} erase-record commands, one for each memory that came in, ${times.reduce((a, b) => a + b, 0)} ms together (least ${Math.min(...times)} ms, most ${Math.max(...times)} ms), ${failed} did not end with status 0`);
    const back = (await settled(session, twin, "tmark")).lines;
    const dBack = diff(base, back);
    row(`1a twin ws-2 on c behind the erases: ${ws(C, "show", "ws-2").out.trim()}; ${dBack.differing} of ${dBack.lines} answers differ from before the mix`);
    await session.close();
}

// 1b. On root b, where the import brought ws-1: a seeding put under a name that a memory of the file was seeded under.
{
    const key = linesOf(file1).slice(1, -1).map((line) => JSON.parse(line)).find((value) => value.summary.includes("plain"))!.object_id;
    const statement = { workspace: "ws-1", existing_project: false, write: { put: { name: "plain", memory: { category: "FACT", summary: "wmark plain the harbor opens at six", rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } };
    const { op } = await import("./lib");
    const same = op(B, ["gateway", "--seed", JSON.stringify(statement)]);
    row(`1b seeding put on b under the name "plain" with the same text (the import brought ${key}): ${out(same)}`);
    statement.write.put.memory.summary = "wmark plain the harbor opens at noon";
    const other = op(B, ["gateway", "--seed", JSON.stringify(statement)]);
    row(`1b seeding put on b under the name "plain" with another text: ${out(other)}`);
    row(`1b show b ws-1: ${ws(B, "show", "ws-1").out.trim()}`);
}

// 1c. A session of the receiving workspace that is open before the import (ws-4 on b), and a write under an archive.
{
    const session = await Session.open(B, "ws-4", "ana", "b-early-ana");
    const before = await session.find("early-1", "wmark harbor ferry");
    row(`1c session of ws-4 on b, opened before the import: Find ${before.raw.slice(0, 200)}`);
    row(`1c import of the file under ws-4 on b: ${out(ws(B, "import", "ws-4", ["--from", file1, ...PEOPLE]))}`);
    const behind = await session.find("early-2", "wmark harbor ferry");
    row(`1c the same session behind the import: ${behind.val.results.length} results, report ${JSON.stringify(behind.val.sources)}`);
    const put = await session.put("early-put", { category: "FACT", summary: "wmark early the session's own note", rationale: "" });
    row(`1c a put of the open session: ${put.raw}`);
    row(`1c archive ws-4: ${out(ws(B, "archive", "ws-4"))}`);
    const under = await session.find("early-3", "wmark harbor ferry");
    row(`1c Find under the archive: ${under.raw}`);
    const read = await session.read("early-r", put.val.key, put.val.revision);
    row(`1c Read of the session's own key under the archive: ${read.raw}`);
    const denied = await session.put("early-put-2", { category: "FACT", summary: "wmark early written under the archive", rationale: "" });
    row(`1c a put under the archive: ${denied.raw}`);
    row(`1c restore ws-4: ${out(ws(B, "restore", "ws-4"))}`);
    const again = await session.put("early-put-2", { category: "FACT", summary: "wmark early written under the archive", rationale: "" });
    row(`1c the same put (same write_id) behind the restore: ${again.raw}`);
    const found = await session.find("early-4", "wmark harbor ferry early");
    row(`1c Find behind the restore: ${found.val.results.length} results, report ${JSON.stringify(found.val.sources)}`);
    await session.close();
}

// 1d. On root c under ws-5: ana is given another name, bea is not named.
{
    row(`1d import under ws-5 on c with --principal ana=ann alone: ${out(ws(C, "import", "ws-5", ["--from", file1, "--principal", "ana=ann"]))}`);
    row(`1d the same with --drop-unnamed-authors: ${out(ws(C, "import", "ws-5", ["--from", file1, "--principal", "ana=ann", "--drop-unnamed-authors"]))}`);
    const path = exported(C, "ws-5", "ws5-from-c");
    const [first, moved] = [shapes(file1), shapes(path)];
    const names: Record<string, number> = {};
    let same = 0;
    const left = new Set(moved);
    for (const shape of first) if (left.has(shape)) same += 1;
    for (let at = 0; at < Math.min(first.length, moved.length); at++) {
        const [a, b] = [JSON.parse(first[at]), JSON.parse(moved[at])];
        for (const name of new Set([...Object.keys(a), ...Object.keys(b)])) if (JSON.stringify(a[name]) !== JSON.stringify(b[name])) names[name] = (names[name] ?? 0) + 1;
    }
    row(`1d file of ws-5 from c against file 1, ids set aside: ${first.length} and ${moved.length} lines, ${same} lines of file 1 stand there unchanged; members that differ line by line (the lines behind a line that was left behind all differ): ${JSON.stringify(names)}`);
}

// 1e. Another id, ws-9, on roots b and c: the keys are to be the same at every run.
{
    row(`1e import under ws-9 on b: ${out(ws(B, "import", "ws-9", ["--from", file1, ...PEOPLE]))}`);
    row(`1e import under ws-9 on c: ${out(ws(C, "import", "ws-9", ["--from", file1, ...PEOPLE]))}`);
    row(`1e import under ws-9 on c again: ${out(ws(C, "import", "ws-9", ["--from", file1, ...PEOPLE]))}`);
    const [fromB, fromC] = [exported(B, "ws-9", "ws9-from-b"), exported(C, "ws-9", "ws9-from-c")];
    row(`1e file of ws-9 from b against the one from c: equal ${readFileSync(fromB).equals(readFileSync(fromC))} (${readFileSync(fromB).length} bytes, sha256 ${sha256(readFileSync(fromB)).slice(0, 16)})`);
    const [first, moved] = [shapes(file1), shapes(fromB)];
    const names: Record<string, number> = {};
    let differing = 0;
    for (let at = 0; at < first.length; at++) {
        if (first[at] === moved[at]) continue;
        differing += 1;
        const [a, b] = [JSON.parse(first[at]), JSON.parse(moved[at] ?? "{}")];
        for (const name of new Set([...Object.keys(a), ...Object.keys(b)])) {
            if (JSON.stringify(a[name]) !== JSON.stringify(b[name])) {
                names[name] = (names[name] ?? 0) + 1;
                log(`[1e line ${at + 2}] ${name}: ${JSON.stringify(a[name]).slice(0, 700)} -> ${JSON.stringify(b[name]).slice(0, 700)}`);
            }
        }
    }
    const ids = linesOf(file1).slice(1, -1).filter((line, at) => JSON.parse(line).object_id === JSON.parse(linesOf(fromB)[at + 1]).object_id).length;
    row(`1e file of ws-9 against file 1: ${first.length} and ${moved.length} lines; lines with the same key ${ids}; with the ids set aside ${differing} lines differ, in the members ${JSON.stringify(names)}`);
    // Back under the old id on c, where the memories of ws-1 stand: the README says each comes as a new record.
    row(`1e show c ws-1 before: ${ws(C, "show", "ws-1").out.trim()}`);
    row(`1e the file of ws-9 read in under ws-1 on c: ${out(ws(C, "import", "ws-1", ["--from", fromB, ...PEOPLE]))}`);
    row(`1e show c ws-1 behind: ${ws(C, "show", "ws-1").out.trim()}`);
}
writeFileSync(`${OUT}/run3-table.txt`, rows.join("\n") + "\n");
say("run 3 ended");
