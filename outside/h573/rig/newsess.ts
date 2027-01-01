// Seat h573: the recipe with Pi's own `/new` in place of a new Pi. bun newsess.ts <person> <label> <directory> <go file>
// One Pi process: "Hello." in its first session; a wait until <go file> stands (the list is emptied meanwhile); then Pi's RPC command
// new_session (what `/new` does) and "Hello." in the new session, twice over, each in a session of its own.
import { existsSync, mkdirSync } from "node:fs";
import { peerRecords, personEnv, PiSession, S, setCell, sleep, waitFor } from "./lib";
const [person, label, directory, go] = process.argv.slice(2) as string[];
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
setCell(person, label);
const pi = await PiSession.open(directory, personEnv(person), `${S}/out/rec/${person}/${label}.jsonl`);
const say = (o: unknown): void => console.log(JSON.stringify(o));
const id = async (): Promise<string> => String(((await pi.rpc("get_state")) as { data?: { sessionId?: string } }).data?.sessionId ?? "");
say({ session: await id(), typed: "Hello.", answered: (await pi.prompt("Hello.").catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`)).slice(0, 80) });
await waitFor(() => existsSync(go), 600_000, 300);
for (const round of [1, 2]) {
    const made = await pi.rpc("new_session").catch((e) => ({ error: String(e).slice(0, 200) }));
    say({ round, new_session: JSON.stringify(made).slice(0, 200), session: await id() });
    const from = peerRecords(person, label).length;
    say({ typed: "Hello.", answered: (await pi.prompt("Hello.").catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`)).slice(0, 80) });
    await sleep(2500);
    say({ requests: peerRecords(person, label).slice(from).filter((r) => r.caller === "conversation").map((r) => ({ bytes: r.bytes, docs: (r.marks as Record<string, number> | undefined)?.docs ?? 0 })) });
    await sleep(4000);
}
say({ told: pi.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => t.slice(0, 300)) });
await pi.quit();
process.exit(0);
