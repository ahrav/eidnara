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
for (const step of steps) {
    while (!over && Date.now() < deadline) {
        await Bun.sleep(50);
        if (Date.now() - heardAt < 400) continue;
        if (plain(output.slice(from)).includes(step.after)) break;
    }
    if (over || Date.now() >= deadline) break;
    from = output.length;
    child.terminal?.write(step.send.replaceAll("<ENTER>", "\r").replaceAll("<DOWN>", "\x1b[B").replaceAll("<UP>", "\x1b[A").replaceAll("<ESC>", "\x1b").replaceAll("<CTRL-C>", "\x03").replaceAll("<CTRL-D>", "\x04"));
}
while (!over && Date.now() < deadline) await Bun.sleep(100);
if (!over) child.kill("SIGKILL");
console.log(plain(output));
console.log(`--- exit ${over ? await child.exited : "killed at the time limit"}`);
child.terminal?.close();
