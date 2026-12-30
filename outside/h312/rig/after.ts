// Seat h312: the product's own account of a cell's session behind its withdrawal. bun after.ts <person> <cell-label>
// The session opened again: the agent's search for the withdrawn preference by its matter, and the status.
import { readFileSync, writeFileSync } from "node:fs";
import { homeOf, OcSession, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
import { cellsOf, marksIn, question } from "./words";
const [person, cellLabel] = process.argv.slice(2) as [string, string];
const isPi = person.startsWith("p");
const cellRec = JSON.parse(readFileSync(`${S}/out/cells/${person}-${cellLabel}.json`, "utf8")) as { session: string; cell: { n: number } };
const c = cellsOf(person).find((x) => x.n === cellRec.cell.n);
if (!c) throw new Error("no such cell");
const label = `after-${cellLabel}`;
setCell(person, label);
const rec = `${S}/out/rec/${person}/${label}.jsonl`;
const repo = `${homeOf(person)}/work/shop`;
const s = isPi ? await PiSession.open(repo, personEnv(person), rec, `--session ${cellRec.session}`) : await OcSession.open(repo, personEnv(person), rec, cellRec.session);
await s.prompt(`CALL eidnara_search {"query":"${question("p", c)}"}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`);
await sleep(1000);
const records = peerRecords(person, label).filter((r) => r.caller === "conversation");
const last = records.at(-1);
const result = JSON.stringify((last?.body?.messages?.at(-1)?.content ?? []).filter((b) => (b as { toolResult?: unknown }).toolResult)) || String((last?.cut as { lastToolResult?: string } | undefined)?.lastToolResult ?? "");
const status = isPi ? (await (s as PiSession).command("/eidnara-status")).join("\n") : await (s as OcSession).command("eidnara-status", "");
const out = { person, cellLabel, at: new Date().toISOString(), searchFound: marksIn(result).filter((m) => m.endsWith(`${c.t}${c.nn}x`)), searchHoldsASummary: result.includes("SUMMARY-H312"), searchResult: result.slice(0, 3000), status: status.slice(0, 2500) };
writeFileSync(`${S}/out/cells/${person}-${label}.json`, JSON.stringify(out, null, 1));
console.log(JSON.stringify(out));
await s.quit();
process.exit(0);
