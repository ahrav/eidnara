// Seat h312: how many filler turns of a given size until a summary of Eidnara's stands in a request. bun foldprobe.ts <person> <kb>
import { mkdirSync } from "node:fs";
import { homeOf, OcSession, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
const person = process.argv[2] as string;
const kb = Number(process.argv[3] ?? 64);
const env = personEnv(person);
const repo = `${homeOf(person)}/work/shop`;
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
const label = `foldprobe-${kb}`;
setCell(person, label);
const rec = `${S}/out/rec/${person}/${label}.jsonl`;
const s = person.startsWith("p") ? await PiSession.open(repo, env, rec) : await OcSession.open(repo, env, rec);
await s.prompt("Hello.");
for (let turn = 1; turn <= 30; turn++) {
    const from = peerRecords(person, label).length;
    const t0 = Date.now();
    let answer = "";
    try { answer = await s.prompt(`Tell me about the topic${turn} module.\nFILL ${kb} topic${turn}`); } catch (e) { answer = `NO ANSWER ${String(e).slice(0, 200)}`; }
    await sleep(800);
    const all = peerRecords(person, label).slice(from);
    const conv = all.filter((r) => r.caller === "conversation");
    console.log(`turn ${turn} ${Date.now() - t0} ms answer ${answer.length} conv ${conv.map((r) => `${r.bytes}b/${r.messages}m/sum${r.marks?.summary ?? 0}`).join(" ")} others ${all.filter((r) => r.caller !== "conversation").map((r) => r.caller).join(",")}`);
    if (conv.some((r) => (r.marks?.summary ?? 0) > 0)) { console.log(`FOLDED at turn ${turn}`); break; }
}
console.log("told:", JSON.stringify(s.told.filter((t) => !t.startsWith("[setStatus]"))).slice(0, 2000));
await s.quit();
process.exit(0);
