// Runs a command at a pseudo terminal and types scripted keys: bun tty3.ts <timeoutMs> <steps.json> <raw.txt> -- cmd args...
// steps.json: [{"after": "text" | ["one of these"], "send": "keys", "maxMs": 20000}]
// Seat h686: tty2.ts with three changes for a harness's own terminal: the text of a step is compared without
// white space (a terminal places words by cursor moves), a step goes on at the latest `maxMs` behind its begin, and
// all that the terminal drew is written to <raw.txt>, one line a cursor move, with the second of each key sent.
// Prints the lines that stood on the screen, each once, in the order of their first appearance.
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
const [timeoutArg, stepsFile, rawFile, dash, ...command] = process.argv.slice(2);
if (dash !== "--") throw new Error("usage: bun tty3.ts <timeoutMs> <steps.json> <raw.txt> -- cmd args...");
const steps = JSON.parse(readFileSync(stepsFile as string, "utf8")) as Array<{ after: string | string[]; send: string; maxMs?: number }>;
const plain = (t: string): string => t.replace(/\x1b\][^\x07\x1b]*(\x07|\x1b\\)/g, "").replace(/\x1b\[[0-9;?<>=:]*[A-Za-z~]/g, "\n").replace(/\x1b[()][A-Z0-9]/g, "").replace(/\x1b[=>78]/g, "").replaceAll("\r", "\n");
const bare = (t: string): string => t.replace(/\s+/g, "");
let output = "";
let written = 0;
const decoder = new TextDecoder();
writeFileSync(rawFile as string, "");
const flush = (mark?: string): void => {
    const text = plain(output.slice(written)).split("\n").map((l) => l.trimEnd()).filter((l) => l.trim().length > 0).join("\n");
    written = output.length;
    appendFileSync(rawFile as string, `${text}\n${mark ? `\n##### ${new Date().toISOString().slice(11, 19)} ${mark}\n` : ""}`);
};
const child = Bun.spawn(command, {
    env: { ...process.env, TERM: "xterm-256color" },
    terminal: { cols: 200, rows: 60, data(_t, bytes) { output += decoder.decode(bytes, { stream: true }); } },
});
let over = false;
void child.exited.then(() => { over = true; });
const deadline = Date.now() + Number(timeoutArg);
let from = 0;
for (const [index, step] of steps.entries()) {
    let since = 0;
    const began = Date.now();
    const wanted = (Array.isArray(step.after) ? step.after : [step.after]).map(bare);
    let how = "stood";
    while (!over && Date.now() < deadline) {
        await Bun.sleep(100);
        if (step.maxMs !== undefined && Date.now() - began >= step.maxMs) { how = `not seen in ${step.maxMs} ms`; break; }
        const screen = bare(plain(output.slice(from)));
        const stands = wanted.some((w) => screen.includes(w));
        if (!stands) { since = 0; continue; }
        if (since === 0) since = Date.now();
        if (Date.now() - since >= 1500) break;
    }
    if (over || Date.now() >= deadline) break;
    flush(`step ${index + 1}: ${JSON.stringify(step.after)} ${how}; keys sent: ${JSON.stringify(step.send)}`);
    from = output.length;
    child.terminal?.write(step.send.replaceAll("<ENTER>", "\r").replaceAll("<DOWN>", "\x1b[B").replaceAll("<UP>", "\x1b[A").replaceAll("<ESC>", "\x1b").replaceAll("<CTRL-C>", "\x03").replaceAll("<CTRL-D>", "\x04"));
}
while (!over && Date.now() < deadline) await Bun.sleep(100);
if (!over) child.kill("SIGKILL");
flush(`the end: ${over ? `exit ${await child.exited}` : "killed at the time limit"}`);
const lines = plain(output).split("\n").map((l) => l.trimEnd()).filter((l) => l.trim().length > 0);
const seen = new Set<string>();
console.log(lines.filter((l) => (seen.has(l) ? false : (seen.add(l), true))).join("\n"));
console.log(`--- exit ${over ? await child.exited : "killed at the time limit"}`);
child.terminal?.close();
