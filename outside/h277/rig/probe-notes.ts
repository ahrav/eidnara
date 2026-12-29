// Seat h277: a session note (eidnara_note) under two hands. A note belongs to a session, so the two hands are one
// person with the same Pi session open in two windows (pi --session <id>), and an OpenCode window beside them.
// Run: H277_LANE=b bun probe-notes.ts <series>
import { env, iso, lane, OcSession, OUT, PiSession, readFileSync, repo, setCell, sleep, timed, writeFileSync } from "./hands";

const series = process.argv[2] ?? "n";
const label = `probe-notes-${series}`;
setCell(lane, label);
const strip = (t: string): string => t.replace(/§\d+§ ?/g, "");
const out: Record<string, unknown> = { label, began: new Date().toISOString(), steps: [] as string[], races: [] as unknown[] };
const save = (): void => writeFileSync(`${OUT}/${label}.json`, JSON.stringify(out, null, 1));
const step = (what: string, said: string): void => {
    (out.steps as string[]).push(`${iso()} ${what}: ${said}`);
    console.log(`${iso()} ${what}: ${said.replace(/\s+/g, " ").slice(0, 600)}`);
    save();
};
const a = await PiSession.open(repo, env, `${OUT}/${label}.a.jsonl`);
const opened = (file: string): { state?: { data?: { sessionId?: string; sessionFile?: string } } } => readFileSync(file, "utf8").split("\n").filter((l) => l.includes('"opened"')).map((l) => JSON.parse(l))[0] ?? {};
const first = opened(`${OUT}/${label}.a.jsonl`);
const sessionId = first.state?.data?.sessionId ?? "";
step("the first window's session", `${first.state?.data?.sessionId} ${first.state?.data?.sessionFile}`);
const note = (session: PiSession | OcSession, j: Record<string, unknown>): Promise<string> => session.prompt(`CALL eidnara_note ${JSON.stringify(j)}`).then(strip);
const wrote = await note(a, { action: "write", content: `Revisit ${series}note00 after the release.` });
step("window 1 writes a note", wrote);
const id0 = Number(/#(\d+)|note_id[":\s]+(\d+)|Note (\d+)/i.exec(wrote)?.slice(1).find(Boolean) ?? NaN);
const oc = await OcSession.open(repo, env, `${OUT}/${label}.oc.jsonl`);
step("OpenCode window reads notes", await note(oc, { action: "read" }));
step("OpenCode window reads notes, filter all", await note(oc, { action: "read", filter: "all" }));
step(`OpenCode window updates note ${id0}`, await note(oc, { action: "update", note_id: id0, content: `Revisit ${series}note00 before the release.` }));
step(`OpenCode window dismisses note ${id0}`, await note(oc, { action: "dismiss", note_id: id0 }));
step("window 1 reads its notes", await note(a, { action: "read", filter: "all" }));
const b = await PiSession.open(repo, env, `${OUT}/${label}.b.jsonl`, `--session ${sessionId}`);
const second = opened(`${OUT}/${label}.b.jsonl`);
step("the second window's session", `${second.state?.data?.sessionId} ${second.state?.data?.sessionFile}`);
step("window 2 (same session) reads notes", await note(b, { action: "read", filter: "all" }));
const deltas = [0, 10, -10, 30, -30, 80, -80, 200, -200, 500, -500];
for (const pair of ["update+dismiss", "update+update", "dismiss+dismiss"] as const) {
    for (let n = 0; n < deltas.length; n++) {
        const topic = `${series}${pair.replace(/[a-z+]/g, (c) => (c === "+" ? "" : c)).slice(0, 2)}${pair.endsWith("update") ? "u" : "d"}${String(n + 1).padStart(2, "0")}`;
        const made = await note(a, { action: "write", content: `Revisit ${topic} after amber.` });
        const id = Number(/#(\d+)|note_id[":\s]+(\d+)|Note (\d+)/i.exec(made)?.slice(1).find(Boolean) ?? NaN);
        const d = deltas[n] as number;
        const A = { hand: "pi window 1", act: `eidnara_note update ${id} -> birch`, run: () => note(a, { action: "update", note_id: id, content: `Revisit ${topic} after birch.` }) };
        const A2 = { hand: "pi window 1", act: `eidnara_note dismiss ${id}`, run: () => note(a, { action: "dismiss", note_id: id }) };
        const Bu = { hand: "pi window 2", act: `eidnara_note update ${id} -> cedar`, run: () => note(b, { action: "update", note_id: id, content: `Revisit ${topic} after cedar.` }) };
        const Bd = { hand: "pi window 2", act: `eidnara_note dismiss ${id}`, run: () => note(b, { action: "dismiss", note_id: id }) };
        const [x, y] = await Promise.all([timed(pair === "dismiss+dismiss" ? A2 : A, Math.max(0, -d)), timed(pair === "update+update" ? Bu : Bd, Math.max(0, d))]);
        await sleep(150);
        const read1 = await note(a, { action: "read", filter: "all" });
        const line = read1.split("\n").filter((l) => l.includes(topic)).join(" | ");
        (out.races as unknown[]).push({ pair, topic, id, delta: d, made, a: x, b: y, afterLine: line });
        save();
        console.log(`${iso()} ${pair} ${topic} d=${d}: A ${x.answer.replace(/\s+/g, " ").slice(0, 140)} || B ${y.answer.replace(/\s+/g, " ").slice(0, 140)} || after: ${line.slice(0, 200)}`);
    }
}
step("window 1 reads all at the end", (await note(a, { action: "read", filter: "all" })).slice(0, 3000));
step("window 2 reads all at the end", (await note(b, { action: "read", filter: "all" })).slice(0, 3000));
out.toldA = a.told.filter((x) => !x.startsWith("[setStatus]")).map(strip);
out.toldB = b.told.filter((x) => !x.startsWith("[setStatus]")).map(strip);
save();
await a.quit();
await b.quit();
await oc.quit();
console.log(`${iso()} done`);
process.exit(0);
