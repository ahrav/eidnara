// Seat h277: the session note with the daemon restarted between the two answers (one Pi session in two windows).
// Run: H277_LANE=b bun probe-notes-restart.ts <series>
import { eidnaraCli, env, iso, lane, OUT, PiSession, readFileSync, repo, setCell, writeFileSync } from "./hands";

const series = process.argv[2] ?? "t";
const label = `probe-notes-restart-${series}`;
setCell(lane, label);
const strip = (t: string): string => t.replace(/§\d+§ ?/g, "");
const out: Record<string, unknown> = { label, began: new Date().toISOString(), steps: [] as string[] };
const step = (what: string, said: string): void => {
    (out.steps as string[]).push(`${iso()} ${what}: ${said}`);
    console.log(`${iso()} ${what}: ${said.replace(/\s+/g, " ").slice(0, 400)}`);
    writeFileSync(`${OUT}/${label}.json`, JSON.stringify(out, null, 1));
};
const a = await PiSession.open(repo, env, `${OUT}/${label}.a.jsonl`);
const opened = (file: string): { state?: { data?: { sessionId?: string } } } => readFileSync(file, "utf8").split("\n").filter((l) => l.includes('"opened"')).map((l) => JSON.parse(l)).at(-1) ?? {};
const sessionId = opened(`${OUT}/${label}.a.jsonl`).state?.data?.sessionId ?? "";
await a.prompt("SAY ready");
const b = await PiSession.open(repo, env, `${OUT}/${label}.b.jsonl`, `--session ${sessionId}`);
const note = (session: PiSession, j: Record<string, unknown>): Promise<string> => session.prompt(`CALL eidnara_note ${JSON.stringify(j)}`).then(strip).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`);
const idOf = (said: string): number => Number(/#(\d+)/.exec(said)?.[1] ?? NaN);
for (const pair of ["update, restart, dismiss", "update, restart, update", "dismiss, restart, update"] as const) {
    const topic = `${series}nr${pair.replace(/[^a-z]/g, "").slice(0, 6)}${pair.length}`;
    const made = await note(a, { action: "write", content: `Revisit ${topic} after amber.` });
    const id = idOf(made);
    step(`${pair} | window 1 writes`, made);
    const first = pair.startsWith("update") ? await note(a, { action: "update", note_id: id, content: `Revisit ${topic} after birch.` }) : await note(a, { action: "dismiss", note_id: id });
    step(`${pair} | window 1`, first);
    step(`${pair} | eidnara daemon restart`, (await eidnaraCli(["daemon", "restart"])).slice(0, 140));
    const second = pair.endsWith("dismiss") ? await note(b, { action: "dismiss", note_id: id }) : await note(b, { action: "update", note_id: id, content: `Revisit ${topic} after cedar.` });
    step(`${pair} | window 2, behind the restart`, second);
    step(`${pair} | window 1 reads all`, (await note(a, { action: "read", filter: "all" })).split("\n").filter((l) => l.includes(topic)).join(" | "));
}
out.toldA = a.told.filter((x) => !x.startsWith("[setStatus]")).map(strip);
out.toldB = b.told.filter((x) => !x.startsWith("[setStatus]")).map(strip);
writeFileSync(`${OUT}/${label}.json`, JSON.stringify(out, null, 1));
await a.quit();
await b.quit();
console.log(`${iso()} done`);
process.exit(0);
