// Seat h573 (after seat h457): one Pi session of a person over the rig (lib.ts): bun walk.ts talk <label> <directory> <sentence>...
// types "Hello." and then each sentence as a message of its own, waits until the scripted extractor has named each,
// asks /eidnara-status and /eidnara-memory-mark list, and prints the session's file and id.
// bun walk.ts cmd <label> <directory> <command>: one session, one command of the product's, what Pi told behind it.
import { mkdirSync } from "node:fs";
import { peerRecords, personEnv, PiSession, S, setCell, sleep, waitFor } from "./lib";

const [mode, label, directory, ...rest] = process.argv.slice(2) as string[];
const person = process.env.WALK_PERSON ?? "p1";
const shim = process.env.WALK_CLOCK_OFFSET ? { LD_PRELOAD: `${S}/rig/clockshim.so`, H573_CLOCK_OFFSET_SECONDS: process.env.WALK_CLOCK_OFFSET } : {};
const env = { ...personEnv(person), ...shim };
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
setCell(person, label);
const pi = await PiSession.open(directory, env, `${S}/out/rec/${person}/${label}.jsonl`);
const state = (await pi.rpc("get_state")) as { data?: { sessionFile?: string; sessionId?: string } };
console.log(JSON.stringify({ opened: directory, file: state.data?.sessionFile, id: state.data?.sessionId, toldAtOpen: pi.told.filter((t) => !/^\[setStatus\]/.test(t)) }));
const say = async (line: string): Promise<void> => {
    let answer: string;
    try {
        answer = await pi.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    console.log(JSON.stringify({ typed: line, answered: answer.slice(0, 200) }));
};
if (mode === "talk") {
    await say("Hello.");
    for (const sentence of rest) {
        await sleep(Number(process.env.WALK_GAP_MS ?? "0"));
        await say(sentence);
    }
    const marked = rest.filter((sentence) => /qvx\d\dzed/.test(sentence));
    const named = (): number => {
        const text = peerRecords(person, label).filter((r) => r.caller === "memory_capture").map((r) => r.reply?.text ?? "").join("\n");
        return marked.filter((sentence) => text.includes(`"content":"${sentence}`)).length;
    };
    await waitFor(() => named() === marked.length, 120_000, 500);
    await sleep(3000);
    console.log(JSON.stringify({ extractorNamed: named(), of: marked.length }));
    for (const command of ["/eidnara-status", "/eidnara-memory-mark list"]) {
        const said = (await pi.command(command)).join("\n");
        console.log(JSON.stringify({ command, said: said.slice(0, 3000) }));
    }
} else if (mode === "call") {
    // One call of a tool by the scripted agent, as the person asks it: the tool's result as the model was sent it.
    await say(`CALL ${rest.join(" ")}`);
    await sleep(800);
    const sent = peerRecords(person, label).filter((r) => r.caller === "conversation").map((r) => JSON.stringify((r.body?.messages ?? []).flatMap((m) => (m.content ?? []).filter((b) => (b as { toolResult?: unknown }).toolResult)))).filter((t) => t.length > 2).at(-1) ?? "";
    console.log(JSON.stringify({ toolResultBytes: sent.length, toolResult: sent.slice(0, 2500) }));
} else {
    const said = (await pi.command(rest.join(" "), 6000)).join("\n");
    console.log(JSON.stringify({ command: rest.join(" "), said: said.slice(0, 6000) }));
}
console.log(JSON.stringify({ toldInAll: pi.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => t.slice(0, 400)) }));
await pi.quit();
process.exit(0);
