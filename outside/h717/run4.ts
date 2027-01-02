// h717 run 4: the prototype's guard (the command built from the seat's branch; the daemons are the tip's).
// An import is refused where the workspace shows records and none of the file's, unless --beside is given.
import { readFileSync, writeFileSync } from "node:fs";
import { CMD, OUT, S, linesOf, op, say, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";
import { Entry } from "./scene";
import { diff, settled, tally } from "./ask";

transcriptTo(`run4${process.env.H717_SFX ?? ""}-transcript.log`);
const [B, C] = ["b", "c"];
for (const root of [B, C]) startRoot(root);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const out = (ran: { out: string; err: string; status: number; ms: number }) => `status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).slice(0, 400)}`;
const PEOPLE = ["--principal", "ana=ana", "--principal", "bea=bea"];
const file1 = `${OUT}/run1-file1.jsonl`;
const twinFile = `${S}/files/run1-twin-c-behind.jsonl`;
const SFX = process.env.H717_SFX ?? "";
const G2 = `ws-9${SFX}`;
const G5 = `ws-21${SFX}`;
row(`the command: ${CMD}: ${Bun.spawnSync([CMD, "--version"]).stdout.toString().replace(/\n/g, " ")}`);

function entriesOf(path: string): Entry[] {
    const byId = new Map<string, Entry>();
    const entries: Entry[] = [];
    for (const line of linesOf(path).slice(1, -1)) {
        const value = JSON.parse(line);
        const entry = value.replaces ? byId.get(value.replaces)! : { name: value.object_id, kind: "", key: value.object_id, last: { object_id: value.object_id, revision: value.revision }, lines: 0 };
        if (!value.replaces) entries.push(entry);
        entry.last = { object_id: value.object_id, revision: value.revision };
        byId.set(value.object_id, entry);
    }
    return entries;
}

// g1. The mistyped id of run 3 (1a): ws-1's file under the twin's id on c.
{
    const twin = entriesOf(twinFile);
    const session = await Session.open(C, "ws-2", "ana", "c-guard-ana");
    const base = (await settled(session, twin, "tmark")).lines;
    row(`g1 twin ws-2 on c before: ${ws(C, "show", "ws-2").out.trim()}; ${tally(base)}`);
    row(`g1 import of ws-1's file under --workspace ws-2 on c: ${out(ws(C, "import", "ws-2", ["--from", file1, ...PEOPLE]))}`);
    const behind = (await settled(session, twin, "tmark")).lines;
    const d = diff(base, behind);
    row(`g1 twin ws-2 on c behind: ${ws(C, "show", "ws-2").out.trim()}; ${d.differing} of ${d.lines} answers differ`);
    await session.close();
}
// g2. The twin's file under ${G2} on c, which holds the 26 records of ws-1's file under keys of its own: refused, then told.
{
    if (SFX !== "") row(`g2 first, ws-1's file under ${G2} on c, which holds nothing: ${out(ws(C, "import", G2, ["--from", file1, ...PEOPLE]))}`);
    row(`g2 show c ${G2} before: ${ws(C, "show", G2).out.trim()}`);
    row(`g2 import of the twin's file under ${G2} on c: ${out(ws(C, "import", G2, ["--from", twinFile, ...PEOPLE]))}`);
    row(`g2 show c ${G2}: ${ws(C, "show", G2).out.trim()}`);
    row(`g2 the same with --beside: ${out(ws(C, "import", G2, ["--from", twinFile, ...PEOPLE, "--beside"]))}`);
    row(`g2 show c ${G2} behind: ${ws(C, "show", G2).out.trim()}`);
    row(`g2 the same command again, without --beside: ${out(ws(C, "import", G2, ["--from", twinFile, ...PEOPLE]))}`);
}
// g3. The file of ws-9 (keys of ws-9) read in under ws-1 on b, where the memories stand under their first keys.
{
    row(`g3 show b ws-1 before: ${ws(B, "show", "ws-1").out.trim()}`);
    row(`g3 the file of ws-9 read in under ws-1 on b: ${out(ws(B, "import", "ws-1", ["--from", `${S}/files/run3-ws9-from-b.jsonl`, ...PEOPLE]))}`);
    row(`g3 show b ws-1 behind: ${ws(B, "show", "ws-1").out.trim()}`);
}
// g4. The same import sent again into ws-4 on b, where a session wrote two memories of its own since the first import.
{
    row(`g4 show b ws-4 before: ${ws(B, "show", "ws-4").out.trim()}`);
    row(`g4 the first import sent again under ws-4 on b: ${out(ws(B, "import", "ws-4", ["--from", file1, ...PEOPLE]))}`);
    row(`g4 show b ws-4 behind: ${ws(B, "show", "ws-4").out.trim()}`);
}
// g5. A workspace that holds nothing, ws-21 on c: the import, and the same import again.
{
    row(`g5 show c ${G5} before: ${ws(C, "show", G5).out.trim()}`);
    row(`g5 import under ${G5} on c: ${out(ws(C, "import", G5, ["--from", file1, ...PEOPLE]))}`);
    row(`g5 the same again: ${out(ws(C, "import", G5, ["--from", file1, ...PEOPLE]))}`);
    row(`g5 show c ${G5} behind: ${ws(C, "show", G5).out.trim()}`);
}
// g7. With no person named, the file's own refusal is told ahead of the guard's.
row(`g7 ws-1's file under ws-2 on c with no --principal: ${out(ws(C, "import", "ws-2", ["--from", file1])).slice(0, 200)}`);
// g6. The command's own reading of the flag.
row(`g6 --beside in a value's place: ${out(op(C, ["workspace", "import", "--workspace", G5, "--operator", "--beside", "--from", file1]))}`);
writeFileSync(`${OUT}/run4${SFX}-table.txt`, rows.join("\n") + "\n");
say("run 4 ended");
