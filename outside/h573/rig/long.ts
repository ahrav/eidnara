// Seat h573: one Pi session that stays open across the removal recipe. bun long.ts <person> <label> <directory> <go file>
// It types "Hello.", waits until <go file> stands (the recipe is done meanwhile by other processes), and then types filler turns
// (the scripted model answers 48 KB each) until a summary of Eidnara's stands in a request and two turns more, at most 30.
// One line a turn: the request's size, the summaries in it, whether it carries a <project-docs> block.
import { existsSync, mkdirSync } from "node:fs";
import { peerRecords, personEnv, PiSession, S, setCell, sleep, waitFor } from "./lib";
const [person, label, directory, go] = process.argv.slice(2) as string[];
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
setCell(person, label);
const pi = await PiSession.open(directory, personEnv(person), `${S}/out/rec/${person}/${label}.jsonl`);
const say = (o: unknown): void => console.log(JSON.stringify(o));
say({ opened: directory, at: new Date().toISOString() });
say({ typed: "Hello.", answered: (await pi.prompt("Hello.").catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`)).slice(0, 80) });
await waitFor(() => existsSync(go), 900_000, 500);
say({ go: existsSync(go), at: new Date().toISOString() });
let folded = -1;
for (let turn = 1; turn <= 30; turn++) {
    const from = peerRecords(person, label).length;
    const answer = await pi.prompt(`Tell me about the topic${turn} module.\nFILL 48 topic${turn}`).catch((e) => `NO ANSWER: ${String(e).slice(0, 200)}`);
    await sleep(1200);
    const all = peerRecords(person, label).slice(from);
    const requests = all.filter((r) => r.caller === "conversation");
    say({ turn, at: new Date().toISOString().slice(11, 19), answerChars: answer.length, requests: requests.map((r) => ({ bytes: r.bytes, summaries: r.marks?.summary ?? 0, docs: (r.marks as Record<string, number> | undefined)?.docs ?? 0, doc: (r.marks as Record<string, number> | undefined)?.doc ?? 0 })), summarizerCalls: all.filter((r) => r.caller === "history_summarizer").length });
    if (folded < 0 && requests.some((r) => (r.marks?.summary ?? 0) > 0)) folded = turn;
    if (folded > 0 && turn >= folded + 2) break;
}
say({ foldedAtTurn: folded, told: pi.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => t.slice(0, 300)) });
await pi.quit();
process.exit(0);
