// h717 run 7: the hand-over of a project's memory, named by its folder (--directory), beside a twin project whose folder
// has the same name under another parent. On root b the folder is the same real path (the README: the keys are kept); on
// root c it is a clone at another path (the README: each memory gets a key of the workspace that receives it).
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { OUT, S, linesOf, say, sha256, startRoot, transcriptTo, ws } from "./lib";
import { Session } from "./session";
import { lay } from "./scene";
import { battery, diff, settled, tally } from "./ask";

transcriptTo("run7-transcript.log");
const [A, B, C] = ["a", "b", "c"];
for (const root of [A, B, C]) startRoot(root);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const out = (ran: { out: string; err: string; status: number; ms: number }) => `status ${ran.status}, ${ran.ms} ms: ${(ran.out.trim() || ran.err.trim()).slice(0, 400)}`;
const PEOPLE = ["--principal", "ana=ana", "--principal", "bea=bea"];
const TAG = process.env.H717_TAG ?? "p1";
const [dirW, dirT, dirClone] = [`${S}/proj-${TAG}/one/app`, `${S}/proj-${TAG}/two/app`, `${S}/proj-${TAG}/clone/app`];
for (const dir of [dirW, dirT, dirClone]) mkdirSync(dir, { recursive: true });
const at = (dir: string) => ["--directory", dir];
const mapped = (dir: string) => ({ directory: dir, existing_project: true });
const shapes = (path: string) => {
    const place = new Map<string, number>();
    return linesOf(path).slice(1, -1).map((line, n) => {
        const { object_id, decision_id, replaces, ...rest } = JSON.parse(line);
        place.set(object_id, n);
        return JSON.stringify({ replaces: replaces === undefined ? -1 : place.get(replaces), ...rest });
    });
};

const wEntries = lay(A, "any-id", "wmark", dirW);
const tEntries = lay(A, "any-id", "tmark", dirT);
row(`show a, the project at one/app: ${ws(A, "show", "x", at(dirW)).out.trim()}; the twin at two/app: ${ws(A, "show", "x", at(dirT)).out.trim()}`);
const twin = await Session.open(A, "host-twin", "ana", `a-proj-t-${TAG}`, [1, 2], mapped(dirT));
const subject = await Session.open(A, "host-subject", "ana", `a-proj-w-${TAG}`, [1, 2], mapped(dirW));
const twinBase = (await settled(twin, tEntries, "tmark")).lines;
const wBase = (await settled(subject, wEntries, "wmark")).lines;
row(`a: the twin's session, mapped to two/app: ${tally(twinBase)}; the subject's, mapped to one/app: ${tally(wBase)}`);
const twinBehind = async (act: string) => {
    const d = diff(twinBase, (await settled(twin, tEntries, "tmark")).lines);
    row(`twin behind "${act}": ${d.differing} of ${d.lines} answers differ`);
};
const file = (n: string) => `${S}/files/run7-${TAG}-${n}.jsonl`;
row(`a archive --directory one/app: ${out(ws(A, "archive", "x", at(dirW)))}`);
await twinBehind("archive");
row(`the subject's session under the archive: ${tally(await battery(subject, wEntries, "wmark"))}`);
row(`a export: ${out(ws(A, "export", "x", [...at(dirW), "--to", file("1")]))}`);
await twinBehind("export");
row(`file 1's first line: ${linesOf(file("1"))[0]}`);

// Root b, the same real path.
row(`b show before: ${ws(B, "show", "x", at(dirW)).out.trim()}`);
row(`b import --directory one/app: ${out(ws(B, "import", "y", [...at(dirW), "--from", file("1"), ...PEOPLE]))}`);
row(`b the same again: ${out(ws(B, "import", "y", [...at(dirW), "--from", file("1"), ...PEOPLE]))}`);
const onB = await Session.open(B, "host-subject", "ana", `b-proj-w-${TAG}`, [1, 2], mapped(dirW));
const moved = (await settled(onB, wEntries, "wmark")).lines;
const dMoved = diff(wBase, moved);
row(`b: the project's session against a's before the archive: ${dMoved.differing} of ${dMoved.lines} answers differ; ${tally(moved)}`);
ws(B, "archive", "y", at(dirW));
row(`b export: ${out(ws(B, "export", "y", [...at(dirW), "--to", file("2")]))}`);
ws(B, "restore", "y", at(dirW));
row(`file 1 against file 2 (b, same path): equal ${readFileSync(file("1")).equals(readFileSync(file("2")))} (${readFileSync(file("1")).length} bytes, sha256 ${sha256(readFileSync(file("1"))).slice(0, 16)})`);

// Root c, a clone at another path.
row(`c import --directory clone/app: ${out(ws(C, "import", "z", [...at(dirClone), "--from", file("1"), ...PEOPLE]))}`);
row(`c the same again: ${out(ws(C, "import", "z", [...at(dirClone), "--from", file("1"), ...PEOPLE]))}`);
ws(C, "archive", "z", at(dirClone));
row(`c export: ${out(ws(C, "export", "z", [...at(dirClone), "--to", file("3")]))}`);
ws(C, "restore", "z", at(dirClone));
const [one, three] = [shapes(file("1")), shapes(file("3"))];
const sameKeys = linesOf(file("1")).slice(1, -1).filter((line, n) => JSON.parse(line).object_id === JSON.parse(linesOf(file("3"))[n + 1] ?? "{}").object_id).length;
row(`file 1 against file 3 (c, a clone at another path): ${one.length} and ${three.length} lines; lines with the same key ${sameKeys}; with the ids set aside ${one.filter((shape, n) => shape !== three[n]).length} lines differ; first lines equal: ${linesOf(file("1"))[0] === linesOf(file("3"))[0]}`);

// The end in the old place, and the twin at the end.
row(`a delete-memory --directory one/app: ${out(ws(A, "delete-memory", "x", at(dirW)))}`);
await twinBehind("delete-memory");
row(`a restore: ${out(ws(A, "restore", "x", at(dirW)))}`);
await twinBehind("restore");
row(`show a at the end, one/app: ${ws(A, "show", "x", at(dirW)).out.trim()}; two/app: ${ws(A, "show", "x", at(dirT)).out.trim()}`);
for (const session of [twin, subject, onB]) await session.close();
writeFileSync(`${OUT}/run7-${TAG}-table.txt`, rows.join("\n") + "\n");
say("run 7 ended");
