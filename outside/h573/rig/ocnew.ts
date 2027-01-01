// Seat h573: the recipe with a new session in the same OpenCode server in place of a new server. bun ocnew.ts <person> <label> <directory> <go file>
// One server: "Hello." in its first session; a wait until <go file> stands (the list is emptied meanwhile); then a new session of the same
// server and "Hello." in it, twice over.
import { existsSync, mkdirSync } from "node:fs";
import { OcSession, peerRecords, personEnv, S, setCell, sleep, waitFor } from "./lib";
const [person, label, directory, go] = process.argv.slice(2) as string[];
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
setCell(person, label);
const oc = await OcSession.open(directory, personEnv(person), `${S}/out/rec/${person}/${label}.jsonl`);
const say = (o: unknown): void => console.log(JSON.stringify(o));
const docs = (from: number): unknown => peerRecords(person, label).slice(from).filter((r) => r.caller === "conversation").map((r) => ({ at: r.at, bytes: r.bytes, docs: (r.marks as Record<string, number> | undefined)?.docs ?? 0 }));
let from = peerRecords(person, label).length;
say({ session: oc.id, typed: "Hello.", answered: (await oc.prompt("Hello.").catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`)).slice(0, 80) });
await sleep(2500);
say({ requests: docs(from) });
await waitFor(() => existsSync(go), 600_000, 300);
for (const round of [1, 2]) {
    const made = (await (await fetch(`${oc.url}/session`, { method: "POST", headers: { "content-type": "application/json" }, body: "{}" })).json()) as { id?: string };
    oc.id = made.id ?? oc.id;
    from = peerRecords(person, label).length;
    say({ round, session: oc.id, typed: "Hello.", answered: (await oc.prompt("Hello.").catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`)).slice(0, 80) });
    await sleep(4000);
    say({ requests: docs(from) });
}
say({ told: oc.told.map((t) => t.slice(0, 300)) });
await oc.quit();
process.exit(0);
