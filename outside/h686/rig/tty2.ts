// Runs a command at a pseudo terminal and types scripted keys: bun tty2.ts <timeoutMs> <steps.json> -- cmd args...
// steps.json: [{"after": "text that must stand on the screen since the last key", "send": "keys"}]
// Seat h686: tty.ts of the seats h229 and h319 for a terminal that never falls quiet (a spinner): a step goes on once
// its text has stood for 1.5 s, quiet or not. Prints all that stood on the screen, without escape sequences.
import { readFileSync } from "node:fs";
const [timeoutArg, stepsFile, dash, ...command] = process.argv.slice(2);
if (dash !== "--") throw new Error("usage: bun tty2.ts <timeoutMs> <steps.json> -- cmd args...");
const steps = JSON.parse(readFileSync(stepsFile as string, "utf8")) as Array<{ after: string; send: string }>;
const plain = (t: string): string => t.replace(/\x1b\][^\x07\x1b]*(\x07|\x1b\\)/g, "").replace(/\x1b\[[0-9;?<>=]*[A-Za-z~]/g, "\n").replace(/\x1b[()][A-Z0-9]/g, "").replace(/\x1b[=>78]/g, "").replaceAll("\r", "\n");
let output = "";
const decoder = new TextDecoder();
const child = Bun.spawn(command, {
    env: { ...process.env, TERM: "xterm-256color" },
    terminal: { cols: 200, rows: 60, data(_t, bytes) { output += decoder.decode(bytes, { stream: true }); } },
});
let over = false;
void child.exited.then(() => { over = true; });
const deadline = Date.now() + Number(timeoutArg);
let from = 0;
for (const step of steps) {
    let since = 0;
    while (!over && Date.now() < deadline) {
        await Bun.sleep(100);
        const stands = plain(output.slice(from)).replace(/\n/g, "").includes(step.after);
        if (!stands) { since = 0; continue; }
        if (since === 0) since = Date.now();
        if (Date.now() - since >= 1500) break;
    }
    if (over || Date.now() >= deadline) break;
    from = output.length;
    child.terminal?.write(step.send.replaceAll("<ENTER>", "\r").replaceAll("<DOWN>", "\x1b[B").replaceAll("<UP>", "\x1b[A").replaceAll("<ESC>", "\x1b").replaceAll("<CTRL-C>", "\x03").replaceAll("<CTRL-D>", "\x04"));
}
while (!over && Date.now() < deadline) await Bun.sleep(100);
if (!over) child.kill("SIGKILL");
const lines = plain(output).split("\n").map((l) => l.trimEnd()).filter((l) => l.trim().length > 0);
const seen = new Set<string>();
console.log(lines.filter((l) => (seen.has(l) ? false : (seen.add(l), true))).join("\n"));
console.log(`--- exit ${over ? await child.exited : "killed at the time limit"}`);
child.terminal?.close();
