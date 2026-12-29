// Seat h253: the long session goes on for ten more filler turns with Eidnara on, so that the conversation without
// its summaries is longer than the scripted model takes (800,000 bytes). bun extend.ts <person>
import { readFileSync, writeFileSync } from "node:fs";
import { homeOf, now, OcSession, peerRecords, personEnv, PiSession, S, setCell, sleep } from "./lib";
const person = process.argv[2] as string;
const harness = person.startsWith("p") ? "pi" : "opencode";
const env = personEnv(person);
const repo = `${homeOf(person)}/work/shop`;
const week = JSON.parse(readFileSync(`${S}/out/week-${person}.json`, "utf8")) as { oldSession: string };
const label = "week-s2-more";
setCell(person, label);
const rec = `${S}/out/rec/${person}/${label}.jsonl`;
const turns: unknown[] = [];
let prompt: (t: string) => Promise<string>;
let quit: () => Promise<void>;
let told: string[];
if (harness === "pi") {
    const pi = await PiSession.open(repo, env, rec, `--session ${week.oldSession}`);
    prompt = (t) => pi.prompt(t);
    quit = () => pi.quit();
    told = pi.told;
} else {
    const oc = await OcSession.open(repo, env, rec, week.oldSession);
    prompt = (t) => oc.prompt(t);
    quit = () => oc.quit();
    told = oc.told;
}
for (let turn = 20; turn < 30; turn++) {
    const from = peerRecords(person, label).length;
    let answer: string;
    try {
        answer = await prompt(`Tell me about the topic${turn} module.\nFILL 48 topic${turn}`);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
    }
    await sleep(1200);
    const all = peerRecords(person, label).slice(from);
    turns.push({ turn, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 60), requests: all.filter((r) => r.caller === "conversation").map((r) => ({ bytes: r.bytes, messages: r.messages, marks: r.marks })), summarizerCalls: all.filter((r) => r.caller === "history_summarizer").length });
}
await sleep(2000);
await quit();
writeFileSync(`${S}/out/extend-${person}.json`, JSON.stringify({ person, turns, told: told.filter((t) => !/^\[setStatus\]/.test(t)) }, null, 1));
console.log(`EXTEND-DONE ${person} ${now()}`);
process.exit(0);
