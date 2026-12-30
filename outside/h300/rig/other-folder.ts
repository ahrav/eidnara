// One Pi opened in another folder on a session file of the first folder: what the product says and where a typed rule goes.
import { mkdirSync } from "node:fs";
import { now, personEnv, PiSession, S, setCell, sleep } from "./lib";
const lane = { name: "a", port: 18300 };
const env = personEnv(lane, `${S}/d/c12`, `${S}/hl-c12`, "i-tip");
setCell(lane, "c12-otherfolder");
const pi = await PiSession.open(`${S}/w/c12/other`, env, `${S}/w/c12/otherfolder.jsonl`, "--session /data/tsw/tmp/h300.w8J3W5/hl-c12/.pi/agent/sessions/--data-tsw-tmp-h300.w8J3W5-w-c12-repo--/2026-12-30T01-33-46-620Z_01a2c494-f6fb-70e4-83c5-fe32506bc4a7.jsonl");
console.log(now(), "open; told:", JSON.stringify(pi.told));
console.log(now(), await pi.prompt("We indent with spaces in the other folder."));
await sleep(6000);
console.log((await pi.command("/eidnara-status")).join("\n").slice(0, 1500));
console.log((await pi.command("/eidnara-memory-mark list")).join("\n").slice(0, 900));
console.log(now(), "told:", JSON.stringify(pi.told).slice(0, 3000));
await pi.quit();
process.exit(0);
