// Seat h573: one OpenCode session of a person over the rig (lib.ts, after seat h303): bun ocwalk.ts <person> <label> <directory> <message>...
// A new server and a new session in the directory; each message typed as one prompt; then what OpenCode told (toasts).
import { mkdirSync } from "node:fs";
import { OcSession, peerRecords, personEnv, S, setCell, sleep } from "./lib";
const [person, label, directory, ...messages] = process.argv.slice(2) as string[];
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
setCell(person, label);
const oc = await OcSession.open(directory, personEnv(person), `${S}/out/rec/${person}/${label}.jsonl`);
console.log(JSON.stringify({ opened: directory, session: oc.id }));
for (const message of messages.length > 0 ? messages : ["Hello."]) {
    const answer = await oc.prompt(message).catch((e) => `NO ANSWER: ${String(e).slice(0, 300)}`);
    console.log(JSON.stringify({ typed: message, answered: answer.slice(0, 200) }));
    await sleep(1500);
}
await sleep(3000);
const requests = peerRecords(person, label).filter((r) => r.caller === "conversation");
console.log(JSON.stringify({ requests: requests.map((r) => ({ bytes: r.bytes, marks: r.marks })) }));
console.log(JSON.stringify({ told: oc.told.map((t) => t.slice(0, 400)) }));
await oc.quit();
process.exit(0);
