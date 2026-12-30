// Seat h303: a session that is open across an erase. bun openerase.ts <person> <sentence number of the person, 1..20>
// The session's first request (the block), the erase at a shell until done, then two more typed messages: does a request still hold the word?
import { HOST_BIN, homeOf, peerRecords, personEnv, run, S, sleep } from "./lib";
import { readFileSync, writeFileSync } from "node:fs";
import { open, repoOf } from "./sess";
import { firstOf, marker } from "./words";
const [person, k] = process.argv.slice(2) as [string, string];
const m = marker(firstOf(person) + Number(k) - 1);
const id = (JSON.parse(readFileSync(`${S}/out/ids-${person}.json`, "utf8")) as Record<string, string[]>)[m]?.[0] as string;
const cell = `openerase-${k}`;
const out: string[] = [];
const say = (line: string): void => { out.push(line); console.log(line); };
const where = (index: number): string => {
    const r = peerRecords(person, cell).filter((x) => x.caller === "conversation")[index];
    if (!r) return "no such request";
    const text = JSON.stringify(r.body ?? r.cut ?? {});
    const block = /<project-memory>[\s\S]*?<\/project-memory>/.exec(text)?.[0] ?? "";
    const n = text.split(m).length - 1;
    return `${r.bytes} bytes, ${r.body ? "whole" : "cut"}; ${m} ${n} times, in a <project-memory> block: ${block.includes(m) ? "yes" : "no"}; blocks in the request: ${text.split("<project-memory>").length - 1}`;
};
const s = await open(person, cell);
await s.prompt("Hello.");
await sleep(600);
say(`request 1 (before the erase): ${where(0)}`);
for (let i = 1; i <= 4; i++) {
    const done = run(HOST_BIN(person), ["workspace", "erase-record", "--workspace", "any", "--directory", repoOf(person), "--key", id, "--operator", "me"], personEnv(person), `${homeOf(person)}/eidnara-install`);
    say(`erase run ${i}: exit ${done.status} ${done.out.split("\n")[0]}`);
    if (done.status === 0) break;
    await sleep(3000);
}
await s.prompt("Hello again.");
await sleep(600);
say(`request 2 (the open session's next request behind the erase): ${where(1)}`);
await s.prompt("And once more.");
await sleep(600);
say(`request 3: ${where(2)}`);
say(`told: ${s.told.filter((t) => !/^\[setStatus\]/.test(t)).join(" | ").slice(0, 600) || "-"}`);
await s.quit();
writeFileSync(`${S}/out/openerase-${person}-${k}.txt`, `${out.join("\n")}\n`);
process.exit(0);
