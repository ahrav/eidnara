// Seat h498: one OpenCode session of a person over the rig of seat h303 (lib.ts: a server of OpenCode's own, its HTTP interface).
// bun ow.ts <label> <directory> [--session <id>] [--nowait] [--hold <ms>] [--cmds "eidnara-status|eidnara-memory-mark list"] -- <sentence>...
import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { OcSession, peerRecords, personEnv, S, setCell, sleep, waitFor } from "./lib";

const argv = process.argv.slice(2);
const [label, directory] = argv as [string, string];
const dash = argv.indexOf("--");
const opts = argv.slice(2, dash < 0 ? argv.length : dash);
const sentences = dash < 0 ? [] : argv.slice(dash + 1);
const opt = (name: string): string | undefined => (opts.includes(name) ? opts[opts.indexOf(name) + 1] : undefined);
const person = process.env.WALK_PERSON ?? "o1";
const env = personEnv(person);
mkdirSync(`${S}/out/rec/${person}`, { recursive: true });
setCell(person, label);
const oc = await OcSession.open(directory, env, `${S}/out/rec/${person}/${label}.jsonl`, opt("--session"));
await sleep(2000);
console.log(JSON.stringify({ label, at: new Date().toISOString(), opened: directory, id: oc.id, toldAtOpen: [...oc.told] }));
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
    let answer: string;
    try {
        answer = await oc.prompt(sentence);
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
    const [name, ...args] = command.split(" ");
    let said: string;
    try {
        said = await oc.command(name as string, args.join(" "));
    } catch (error) {
        said = `NO ANSWER: ${String(error).slice(0, 300)} :: exit ${oc.child.exitCode} signal ${oc.child.signalCode} :: stderr tail: ${oc.stderr.slice(-1500)}`;
    }
    console.log(JSON.stringify({ at: new Date().toISOString(), command, said: said.slice(0, 5000) }));
}
console.log(JSON.stringify({ toldInAll: oc.told.map((t) => t.slice(0, 700)) }));
await oc.quit();
process.exit(0);
