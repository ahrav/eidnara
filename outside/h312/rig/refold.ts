// Seat h312: a cell's session opened again behind its withdrawal and worked in until Eidnara folds it. bun refold.ts <person> <cell-label>
// Prints, turn by turn, where the cell's marked words stand in the request, and at the end what the harness shows of them.
import { readFileSync, writeFileSync } from "node:fs";
import { homeOf, OcSession, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
import { marksIn } from "./words";
const [person, cellLabel] = process.argv.slice(2) as [string, string];
const isPi = person.startsWith("p");
const cellRec = JSON.parse(readFileSync(`${S}/out/cells/${person}-${cellLabel}.json`, "utf8")) as { session: string; cell: { nn: string; t: string } };
const label = `refold-${cellLabel}`;
setCell(person, label);
const rec = `${S}/out/rec/${person}/${label}.jsonl`;
const repo = `${homeOf(person)}/work/shop`;
const s = isPi ? await PiSession.open(repo, personEnv(person), rec, `--session ${cellRec.session}`) : await OcSession.open(repo, personEnv(person), rec, cellRec.session);
const own = new RegExp(`qz[a-z]${cellRec.cell.t}${cellRec.cell.nn}x`);
const turns: Array<Record<string, unknown>> = [];
let foldedAt = -1;
for (let turn = 1; turn <= 18; turn++) {
    const from = peerRecords(person, label).length;
    const answer = await s.prompt(`Tell me about the later${turn} module.\nFILL 64 later${turn}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`);
    await sleep(800);
    const requests = peerRecords(person, label).slice(from).filter((r) => r.caller === "conversation") as Array<{ places?: Record<string, string[]>; messages?: number; bytes?: number; marks?: { summary?: number } }>;
    const last = requests.at(-1);
    const holds = Object.fromEntries(Object.entries(last?.places ?? {}).filter(([m]) => own.test(m)));
    turns.push({ turn, bytes: last?.bytes, messages: last?.messages, summaries: last?.marks?.summary, requestHolds: holds, noAnswer: answer.startsWith("NO ANSWER") ? answer : undefined });
    if (foldedAt < 0 && (last?.marks?.summary ?? 0) > 0) foldedAt = turn;
    if (foldedAt > 0 && turn >= foldedAt + 2) break;
}
const shows = marksIn(JSON.stringify(isPi ? await (s as PiSession).rpc("get_messages") : await (s as OcSession).messages())).filter((m) => own.test(m));
const out = { person, cellLabel, at: new Date().toISOString(), foldedAt, turns, harnessShows: shows, told: s.told.filter((t) => !/^\[setStatus\]/.test(t)) };
writeFileSync(`${S}/out/cells/${person}-${label}.json`, JSON.stringify(out, null, 1));
console.log(JSON.stringify(out));
await s.quit();
process.exit(0);
