// Seat h303: the ten sessions. bun talk.ts <person>   (p1: Pi, sessions 1..5, sentences 1..20; o1: OpenCode, 21..40)
// Each session: four marked sentences typed one a message and read for memory, one search by the agent's tool for each
// (asked by the sentence's ordinary thing, without the made-up word), filler turns until a summary of Eidnara's stands
// in a request, the status and the list. Session 5 types its last two sentences while the scripted model refuses the
// reading for memory, so that they wait.
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { homeOf, now, OcSession, peerDir, peerRecords, personEnv, PiSession, S, setCell, sleep, waitFor } from "./lib";
import { marker, ofSession, sentence, THINGS } from "./words";

const person = process.argv[2] as string;
const only = process.argv[3] ? Number(process.argv[3]) : 0;
const harness = person.startsWith("p") ? "pi" : "opencode";
const env = personEnv(person);
const repo = `${homeOf(person)}/work/shop`;
const rec = `${S}/out/rec/${person}`;
mkdirSync(rec, { recursive: true });
const out: Record<string, unknown> = { person, harness, began: new Date().toISOString(), sessions: {} as Record<string, unknown>, steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/talk-${person}${only ? `-s${only}` : ""}.json`, JSON.stringify(out, null, 1));
const short = (t: string, n = 1500): string => (t.length > n ? `${t.slice(0, n)} [cut at ${n} of ${t.length}]` : t);

export interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; ref: string; id: string }
export async function open(label: string): Promise<Open> {
    setCell(person, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${rec}/${label}.jsonl`);
        const state = (await pi.rpc("get_state")) as { data?: { sessionFile?: string; sessionId?: string } };
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit(), ref: state.data?.sessionFile ?? "", id: state.data?.sessionId ?? "" };
    }
    const oc = await OcSession.open(repo, env, `${rec}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), ref: oc.id, id: oc.id };
}
async function typed(s: Open, label: string, what: string, line: string): Promise<string> {
    const toldFrom = s.told.length;
    let answer: string;
    try {
        answer = await s.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    await sleep(300);
    steps.push({ step: what, at: now(), typed: short(line, 200), answered: short(answer, 200), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
    save();
    return answer;
}
async function command(s: Open, what: string, line: string): Promise<string> {
    let said: string;
    try {
        said = await s.command(line);
    } catch (error) {
        said = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    steps.push({ step: what, at: now(), typed: line, said: short(said, 9000) });
    save();
    return said;
}
/** Waits until the scripted extractor has named a memory for each of the sentences. */
async function captured(labels: string[], numbers: number[], timeoutMs = 120_000): Promise<number> {
    const have = (): number => {
        const text = labels.flatMap((l) => peerRecords(person, l)).filter((r) => r.caller === "memory_capture").map((r) => r.reply?.text ?? "").join("\n");
        return numbers.filter((n) => text.includes(`"content":"${sentence(n)}`)).length;
    };
    await waitFor(() => have() === numbers.length, timeoutMs, 500);
    await sleep(2500);
    steps.push({ step: `wait: sentences ${numbers.join(",")} read for memory`, at: now(), extractorNamed: have(), of: numbers.length });
    save();
    return have();
}

const allLabels: string[] = [];
rmSync(`${peerDir(person)}/failcapture`, { force: true });
for (let k = 1; k <= 5; k++) {
    if (only && only !== k) continue;
    const label = `talk-s${k}`;
    allLabels.push(label);
    const numbers = ofSession(person, k);
    const s = await open(label);
    (out.sessions as Record<string, unknown>)[`s${k}`] = { ref: s.ref, id: s.id, sentences: numbers };
    steps.push({ step: `S${k} opened`, at: now(), ref: s.ref, toldAtOpen: [...s.told] });
    await typed(s, label, `S${k} hello`, "Hello.");
    const held = k === 5 ? numbers.slice(2) : [];
    for (const n of numbers) {
        if (held.length > 0 && n === held[0]) {
            await captured(allLabels, numbers.slice(0, 2));
            writeFileSync(`${peerDir(person)}/failcapture`, "1");
        }
        await typed(s, label, `S${k} sentence ${n}`, sentence(n));
    }
    if (held.length === 0) await captured(allLabels, numbers);
    for (const n of numbers.filter((x) => !held.includes(x))) await typed(s, label, `S${k} search for sentence ${n}`, `CALL eidnara_search {"query":"${THINGS[n - 1]} profile before a merge"}`);
    let foldedAt = -1;
    const turns: Array<Record<string, unknown>> = [];
    for (let turn = 1; turn <= 24; turn++) {
        const from = peerRecords(person, label).length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the topic${turn} module.\nFILL 48 topic${turn}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1000);
        const all = peerRecords(person, label).slice(from);
        const requests = all.filter((r) => r.caller === "conversation");
        turns.push({ turn, at: now(), answerChars: answer.length, requests: requests.map((r) => ({ bytes: r.bytes, messages: r.messages, summaries: r.marks?.summary ?? 0 })), summarizerCalls: all.filter((r) => r.caller === "history_summarizer").length });
        if (foldedAt < 0 && requests.some((r) => (r.marks?.summary ?? 0) > 0)) foldedAt = turn;
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => Number(t.answerChars) < 400).length >= 3) break;
        if (foldedAt > 0 && turn >= foldedAt + 1) break;
    }
    steps.push({ step: `S${k} filler until a summary stands in a request`, at: now(), foldedAtTurn: foldedAt, turns });
    await command(s, `S${k} /eidnara-status`, "/eidnara-status");
    await command(s, `S${k} /eidnara-memory-mark list`, "/eidnara-memory-mark list");
    await s.quit();
    steps.push({ step: `S${k} closed`, at: now() });
    save();
}
out.ended = new Date().toISOString();
out.failcaptureStands = existsSync(`${peerDir(person)}/failcapture`);
save();
console.log(`TALK-DONE ${person} ${now()}`);
process.exit(0);
