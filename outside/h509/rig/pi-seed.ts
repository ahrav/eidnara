// Seeds one project's memory in the native house (seat h509): bun pi-seed.ts <place>
// One Pi session types the three rules, waits, lists, and quits. It does not touch the peer's cell file.
import { mkdirSync, writeFileSync } from "node:fs";
import { now, personEnv, PiSession, S, sleep } from "./lib";

const [place] = process.argv.slice(2) as [string];
const dataRoot = process.env.H509_DATA_ROOT ?? `${S}/d/base`;
const env = personEnv({ name: "a", port: 18509 }, dataRoot);
mkdirSync(`${S}/out/seed`, { recursive: true });
const name = place.split("/").filter(Boolean).slice(-2).join("-");
const pi = await PiSession.open(place, env, `${S}/out/seed/${name}.jsonl`);
await sleep(1500);
for (const line of ["We ship the tidepool service from the harbor branch.", "Always run the quillfish linter before a commit.", "Never write the kelp ledger by hand."]) {
    await pi.prompt(line);
    await sleep(600);
}
let listed = "";
for (let i = 0; i < 8; i++) {
    await sleep(3000);
    listed = (await pi.command("/eidnara-memory-mark list", 4000)).join("\n");
    if ((listed.match(/mem_[0-9a-f]{32}/g) ?? []).length >= 3) break;
}
await pi.quit();
const id = (word: string): string => new RegExp(`- (mem_[0-9a-f]{32})\\n\\s+block: [^\\n]*${word}`).exec(listed)?.[1] ?? "";
writeFileSync(`${place}/../ids.json`, JSON.stringify({ at: now(), ship: id("harbor"), lint: id("quillfish"), kelp: id("kelp") }));
console.log(JSON.stringify({ at: now(), place, ship: id("harbor"), lint: id("quillfish"), kelp: id("kelp") }));
process.exit(0);
