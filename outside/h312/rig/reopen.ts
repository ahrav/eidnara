// Seat h312: a cell's session opened again and gone on with. bun reopen.ts <person> <cell-label> [<line>]
// Prints where the cell's marked words stand in the request behind the typed line, and what the harness shows of them.
import { readFileSync, writeFileSync } from "node:fs";
import { homeOf, OcSession, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
import { marksIn, NEUTRAL } from "./words";
const [person, cellLabel, line = NEUTRAL] = process.argv.slice(2) as [string, string, string?];
const isPi = person.startsWith("p");
const cellRec = JSON.parse(readFileSync(`${S}/out/cells/${person}-${cellLabel}.json`, "utf8")) as { session: string; cell: { nn: string; t: string } };
const label = `reopen-${cellLabel}`;
setCell(person, label);
const rec = `${S}/out/rec/${person}/${label}.jsonl`;
const repo = `${homeOf(person)}/work/shop`;
const s = isPi ? await PiSession.open(repo, personEnv(person), rec, `--session ${cellRec.session}`) : await OcSession.open(repo, personEnv(person), rec, cellRec.session);
const own = new RegExp(`qz[a-z]${cellRec.cell.t}${cellRec.cell.nn}x`);
const answer = await s.prompt(line).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`);
await sleep(1500);
const request = peerRecords(person, label).find((r) => r.caller === "conversation") as { places?: Record<string, string[]>; messages?: number; marks?: { summary?: number } } | undefined;
const places = Object.fromEntries(Object.entries(request?.places ?? {}).filter(([m]) => own.test(m)));
let shows: string[] = [];
if (isPi) shows = marksIn(JSON.stringify(await (s as PiSession).rpc("get_messages"))).filter((m) => own.test(m));
else shows = marksIn(JSON.stringify(await (s as OcSession).messages())).filter((m) => own.test(m));
const out = { person, cellLabel, at: new Date().toISOString(), typed: line, answer: answer.slice(0, 100), requestHolds: places, requestMessages: request?.messages, summaries: request?.marks?.summary, harnessShows: shows, told: s.told.filter((t) => !/^\[setStatus\]/.test(t)) };
writeFileSync(`${S}/out/cells/${person}-${label}.json`, JSON.stringify(out, null, 1));
console.log(JSON.stringify(out));
await s.quit();
process.exit(0);
