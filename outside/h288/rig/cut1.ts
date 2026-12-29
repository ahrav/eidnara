// A power cut right behind the first sentence: bun cut1.ts <lane> <port> <cell> <install> <pi|opencode> <folder>
// The decision is typed, the agent answers, and 300 ms later every process of the person is ended with SIGKILL.
import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { type Lane, now, OcSession, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
const [laneName, port, cell, install, harness, folder] = process.argv.slice(2) as string[];
const lane: Lane = { name: laneName as string, port: Number(port) };
const env = personEnv(lane, `${S}/d/${cell}`, `${S}/hl-${cell}`, install as string);
mkdirSync(`${S}/d/${cell}`, { recursive: true, mode: 0o700 });
const label = `${cell}-cut1`;
setCell(lane, label);
const s = harness === "pi" ? await PiSession.open(folder as string, env, `${S}/w/${cell}/${label}.jsonl`) : await OcSession.open(folder as string, env, `${S}/w/${cell}/${label}.jsonl`);
console.log(now(), "answer:", await s.prompt("We deploy from the release branch only."));
await sleep(300);
console.log(now(), spawnSync("bash", [`${S}/rig/killcell.sh`, `${S}/d/${cell}`], { encoding: "utf8" }).stdout.split("\n").map((l) => l.slice(0, 60)).join(" ; "));
console.log(now(), "capture requests the model had been sent by then:", peerRecords(lane, label).filter((r) => r.caller === "memory_capture").length);
process.exit(0);
