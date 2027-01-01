// Seat h498: one Pi session of a person over the rig of seats h303 and h457 (lib.ts, peer.ts).
// bun w.ts <label> <directory> [--session <file>] [--nowait] [--cmds "/a|/b"] [--gap <ms>] -- <sentence>...
// Types each sentence as a message of its own, waits (unless --nowait) until the scripted extractor has named each marked one,
// then types each command and prints what Pi told behind it. One JSON line a step on standard output.
import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { peerRecords, personEnv, PiSession, S, setCell, sleep, waitFor } from "./lib";

const argv = process.argv.slice(2);
const [label, directory] = argv as [string, string];
const dash = argv.indexOf("--");
const opts = argv.slice(2, dash < 0 ? argv.length : dash);
const sentences = dash < 0 ? [] : argv.slice(dash + 1);
const opt = (name: string): string | undefined => (opts.includes(name) ? opts[opts.indexOf(name) + 1] : undefined);
const person = process.env.WALK_PERSON ?? "p1";
const env = personEnv(person);
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
setCell(person, label);
const session = opt("--session");
const pi = await PiSession.open(directory, env, `${S}/out/rec/${person}/${label}.jsonl`, session ? `--session ${session}` : "");
const state = (await pi.rpc("get_state")) as { data?: { sessionFile?: string; sessionId?: string } };
await sleep(1500);
console.log(JSON.stringify({ label, at: new Date().toISOString(), opened: directory, file: state.data?.sessionFile, id: state.data?.sessionId, toldAtOpen: pi.told.filter((t) => !/^\[setStatus\]/.test(t)), statusAtOpen: pi.told.filter((t) => /^\[setStatus\]/.test(t)).slice(-3) }));
for (const sentence of sentences) {
    // A step that is no typed message: "@sleep <ms>" waits, "@sh <command>" runs a command of the seat's own shell.
    if (sentence.startsWith("@sleep ")) {
        await sleep(Number(sentence.slice(7)));
        continue;
    }
    if (sentence.startsWith("@sh ")) {
        const done = spawnSync("bash", ["-c", sentence.slice(4)], { encoding: "utf8" });
        console.log(JSON.stringify({ at: new Date().toISOString(), ran: sentence.slice(4), status: done.status, out: `${done.stdout}${done.stderr}`.slice(0, 300) }));
        continue;
    }
    await sleep(Number(opt("--gap") ?? "0"));
    let answer: string;
    try {
        answer = await pi.prompt(sentence);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    console.log(JSON.stringify({ at: new Date().toISOString(), typed: sentence, answered: answer.slice(0, 300) }));
}
const marked = sentences.filter((s) => /qvx\d\dzed/.test(s));
if (!opts.includes("--nowait") && marked.length > 0) {
    const named = (): number => {
        const text = peerRecords(person, label).filter((r) => r.caller === "memory_capture").map((r) => r.reply?.text ?? "").join("\n");
        return marked.filter((s) => text.includes(`"content":"${s}`)).length;
    };
    await waitFor(() => named() === marked.length, Number(opt("--waitms") ?? "90000"), 500);
    await sleep(3000);
    console.log(JSON.stringify({ extractorNamed: named(), of: marked.length }));
}
if (opt("--hold")) await sleep(Number(opt("--hold")));
for (const command of (opt("--cmds") ?? "").split("|").filter(Boolean)) {
    const said = (await pi.command(command, 5000)).join("\n");
    console.log(JSON.stringify({ at: new Date().toISOString(), command, said: said.slice(0, 6000) }));
}
console.log(JSON.stringify({ toldInAll: pi.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => t.slice(0, 600)), lastStatus: pi.told.filter((t) => /^\[setStatus\]/.test(t)).slice(-2) }));
await pi.quit();
process.exit(0);
