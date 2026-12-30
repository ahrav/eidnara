// Seventeen Pi processes on one daemon: what the seventeenth is told, and whether the advice (close another, wait half a minute, send again) cures.
import { now, personEnv, PiSession, S, setCell, sleep } from "./lib";
const lane = { name: "a", port: 18300 };
const env = personEnv(lane, `${S}/d/c16`, `${S}/hl-c16`, "i-tip");
setCell(lane, "c16-seventeen");
const first: PiSession[] = [];
for (let i = 1; i <= 16; i++) {
    const pi = await PiSession.open(`${S}/w/c16/repo`, env, `${S}/w/c16/seventeen-${i}.jsonl`);
    await pi.prompt(`hello from terminal ${i}`);
    first.push(pi);
}
console.log(now(), "sixteen open and answered");
const last = await PiSession.open(`${S}/w/c16/repo`, env, `${S}/w/c16/seventeen-17.jsonl`);
console.log(now(), "17th answered:", await last.prompt("hello from terminal 17"));
await sleep(3000);
console.log(now(), "17th told:", JSON.stringify(last.told));
console.log((await last.command("/eidnara-memory-mark list")).filter((l) => !l.startsWith("{")).join("\n").slice(0, 700));
console.log(now(), "closing terminal 1");
await (first[0] as PiSession).quit();
await sleep(35000);
console.log(now(), "35 s later, the next message:", await last.prompt("We indent with tabs."));
await sleep(4000);
console.log((await last.command("/eidnara-memory-mark list")).filter((l) => !l.startsWith("{")).join("\n").slice(0, 700));
console.log(now(), "17th told at the end:", JSON.stringify(last.told.slice(-4)).slice(0, 1500));
for (const pi of [...first.slice(1), last]) await pi.quit(5000);
process.exit(0);
