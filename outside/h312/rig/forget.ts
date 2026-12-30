// Seat h312: the first half of the README's way for a Pi session whose messages still wait: the three rules typed while the provider
// refuses the reading for memory, the session named and Pi closed. bun forget.ts <person> <cell-number>
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { homeOf, now, peerDir, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
import { cellsOf, type Kind, rule } from "./words";
const person = process.argv[2] as string;
const c = cellsOf(person).find((x) => x.n === Number(process.argv[3]));
if (!c) throw new Error("no such cell");
const refuse = `${peerDir(person)}/failcapture`;
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
setCell(person, c.label);
const s = await PiSession.open(`${homeOf(person)}/work/shop`, personEnv(person), `${S}/out/rec/${person}/${c.label}.jsonl`);
const steps: Array<Record<string, unknown>> = [];
const file = (await s.state()).sessionFile ?? "";
await s.prompt("Hello.");
await sleep(1500);
writeFileSync(refuse, "1");
steps.push({ step: "from here on the provider refuses a reading for memory (403)", at: now() });
for (const k of ["p", "d", "c"] as Kind[]) steps.push({ step: "typed", at: now(), typed: rule(k, c), answered: (await s.prompt(rule(k, c)).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`)).slice(0, 80) });
await sleep(c.moment === "Z" ? 25000 : 2000);
steps.push({ step: "the readings were refused and the messages wait", at: now(), refused: peerRecords(person, c.label).filter((r) => r.caller === "memory_capture-refused").length });
await s.rpc("set_session_name", { name: `cell${c.nn}` });
const told = s.told.filter((t) => !/^\[setStatus\]/.test(t));
await s.quit();
if (c.moment !== "X") {
    rmSync(refuse, { force: true });
    steps.push({ step: "the provider answers readings for memory again from here on", at: now() });
}
writeFileSync(`${S}/out/cells/${person}-${c.label}.json`, JSON.stringify({ person, harness: "pi", cell: c, session: file, steps, told, how: "the second half was typed at Pi's terminal by the seat; see the screens beside this file" }, null, 1));
console.log(`FORGET-FIRST-HALF ${c.label} ${file} ${now()}`);
process.exit(0);
