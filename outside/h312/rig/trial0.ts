// Seat h312: the first trial of the rig. bun trial0.ts <person>
import { mkdirSync } from "node:fs";
import { homeOf, OcSession, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
const person = process.argv[2] as string;
const env = personEnv(person);
const repo = `${homeOf(person)}/work/shop`;
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
setCell(person, "trial0");
const rec = `${S}/out/rec/${person}/trial0.jsonl`;
const s = person.startsWith("p") ? await PiSession.open(repo, env, rec) : await OcSession.open(repo, env, rec);
console.log("opened", new Date().toISOString());
console.log("hello ->", (await s.prompt("Hello.")).slice(0, 200));
console.log("rule ->", (await s.prompt("I prefer the qzpx00x palette for the charts of area toppx00.".replaceAll("px00", `p${person[0]}00`))).slice(0, 200));
for (let i = 0; i < 40; i++) {
    await sleep(1000);
    const callers = peerRecords(person, "trial0").map((r) => r.caller);
    if (callers.includes("memory_capture")) break;
}
await sleep(3000);
console.log("callers:", peerRecords(person, "trial0").map((r) => r.caller).join(","));
console.log("told:", JSON.stringify(s.told).slice(0, 3000));
await s.quit();
process.exit(0);
