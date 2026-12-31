// After seat h410's tty.ts (branch eid-outside/eid-1/outside-h410-usability), unchanged below this line.
// Runs a command at a pseudo terminal and types scripted keys: bun tty.ts <timeoutMs> <steps.json> -- cmd args...
// steps.json: [{"after": "text that must stand on the screen since the last key", "send": "keys"}]
// Prints all that stood on the screen, without cursor and colour sequences.
import { readFileSync } from "node:fs";
const [timeoutArg, stepsFile, dash, ...command] = process.argv.slice(2);
if (dash !== "--") throw new Error("usage: bun tty.ts <timeoutMs> <steps.json> -- cmd args...");
const steps = JSON.parse(readFileSync(stepsFile as string, "utf8")) as Array<{ after: string; send: string }>;
const plain = (t: string): string => t.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "").replaceAll("\r", "");
let output = "";
let heardAt = Date.now();
const decoder = new TextDecoder();
const child = Bun.spawn(command, {
    env: { ...process.env, TERM: "xterm-256color" },
    terminal: { cols: 200, rows: 60, data(_t, bytes) { output += decoder.decode(bytes, { stream: true }); heardAt = Date.now(); } },
});
let over = false;
void child.exited.then(() => { over = true; });
const deadline = Date.now() + Number(timeoutArg);
let from = 0;
// Seat h410: a question that this run of the command does not ask is passed over once the next step's text stands on the screen.
for (const [at, step] of steps.entries()) {
    let passed = false;
    while (!over && Date.now() < deadline) {
        await Bun.sleep(50);
        if (Date.now() - heardAt < 400) continue;
        const screen = plain(output.slice(from));
        if (screen.includes(step.after)) break;
        const next = steps[at + 1];
        if (next && next.after !== "?" && screen.includes(next.after)) {
            passed = true;
            break;
        }
    }
    if (over || Date.now() >= deadline) break;
    if (passed) continue;
    // Seat h410: a step can wait before its keys, as a person who reads the screen does: {"wait": milliseconds}.
    const wait = Number((step as { wait?: number }).wait ?? 0);
    if (wait > 0) await Bun.sleep(wait);
    from = output.length;
    child.terminal?.write(step.send.replaceAll("<ENTER>", "\r").replaceAll("<DOWN>", "\x1b[B").replaceAll("<UP>", "\x1b[A").replaceAll("<ESC>", "\x1b").replaceAll("<CTRL-C>", "\x03").replaceAll("<CTRL-D>", "\x04"));
}
while (!over && Date.now() < deadline) await Bun.sleep(100);
if (!over) child.kill("SIGKILL");
console.log(plain(output));
console.log(`--- exit ${over ? await child.exited : "killed at the time limit"}`);
child.terminal?.close();
