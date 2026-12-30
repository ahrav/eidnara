// One long Pi session, then /eidnara-wrapup and the status: what the product says when the summarizer gives nothing usable.
import { now, personEnv, PiSession, S, setCell, sleep } from "./lib";
const lane = { name: "a", port: 18300 };
const env = personEnv(lane, `${S}/d/c15`, `${S}/hl-c15`, "i-tip");
setCell(lane, "c15-wrap2");
const pi = await PiSession.open(`${S}/w/c15/repo`, env, `${S}/w/c15/wrap2.jsonl`);
for (let i = 1; i <= 14; i++) await pi.prompt(`hello number ${i}, with a few more words so that the message is not empty`);
console.log(now(), "typed 14");
for (const c of ["/eidnara-wrapup", "/eidnara-wrapup", "WAIT", "/eidnara-wrapup", "/eidnara-wrapup"]) {
    if (c === "WAIT") { await sleep(48000); console.log(now(), "waited 48 s"); continue; }
    console.log(now(), ">", c);
    console.log((await pi.command(c, 9000)).filter((l) => !l.startsWith("{")).join("\n").slice(0, 2500));
}
console.log(now(), "told:", JSON.stringify(pi.told.filter((t) => !t.includes("Module Cache"))).slice(0, 3000));
await pi.quit();
process.exit(0);
