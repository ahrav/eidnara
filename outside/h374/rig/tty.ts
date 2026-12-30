// Runs a command at a pseudo terminal and types scripted keys (seat h374, after seat h352's tty.ts):
//   bun tty.ts <timeoutMs> <steps.json> -- cmd args...
// steps.json: [{"after": "text that must stand on the screen since the last key", "send": "keys", "wait": ms}]
// A step waits until its `after` text has stood on the screen since the last key and the screen has been quiet for
// 400 ms (a step with "now": true does not wait for either), then waits `wait` more milliseconds where it names them,
// then types `send`. Keys: <ENTER> <DOWN> <UP> <ESC>
// <CTRL-C> <CTRL-D> <CTRL-U> <TAB>, and <PASTE>text</PASTE> for a block that a terminal pastes (bracketed paste).
// Prints what stood on the screen behind each step, without cursor and colour sequences, at most 1,500 characters a
// step, and the exit status.
import { readFileSync } from "node:fs";
const [timeoutArg, stepsFile, dash, ...command] = process.argv.slice(2);
if (dash !== "--") throw new Error("usage: bun tty.ts <timeoutMs> <steps.json> -- cmd args...");
const steps = JSON.parse(readFileSync(stepsFile as string, "utf8")) as Array<{ after: string; send: string; wait?: number; now?: boolean }>;
const plain = (t: string): string => t.replace(/\x1b\[[0-9;?<>=]*[A-Za-z]/g, "").replace(/\x1b\][^\x07]*\x07/g, "").replace(/\x1b[()][A-Z0-9]/g, "").replaceAll("\r", "");
let output = "";
let heardAt = Date.now();
const decoder = new TextDecoder();
const child = Bun.spawn(command, {
    env: { ...process.env, TERM: "xterm-256color" },
    terminal: { cols: 160, rows: 50, data(_t, bytes) { output += decoder.decode(bytes, { stream: true }); heardAt = Date.now(); } },
});
let over = false;
void child.exited.then(() => { over = true; });
const deadline = Date.now() + Number(timeoutArg);
const keys = (s: string): string =>
    s.replaceAll("<ENTER>", "\r").replaceAll("<CTRL-U>", "\x15").replaceAll("<DOWN>", "\x1b[B").replaceAll("<UP>", "\x1b[A").replaceAll("<ESC>", "\x1b").replaceAll("<CTRL-C>", "\x03").replaceAll("<CTRL-D>", "\x04").replaceAll("<TAB>", "\t").replaceAll("<PASTE>", "\x1b[200~").replaceAll("</PASTE>", "\x1b[201~");
const squeeze = (t: string): string => t.split("\n").map((l) => l.trimEnd()).filter((l, i, a) => l !== "" || a[i - 1] !== "").join("\n");
let from = 0;
let n = 0;
for (const step of steps) {
    n++;
    while (!over && Date.now() < deadline) {
        await Bun.sleep(50);
        if (step.now) break;
        if (Date.now() - heardAt < 400) continue;
        if (plain(output.slice(from)).includes(step.after)) break;
    }
    const seen = squeeze(plain(output.slice(from)));
    console.log(`--- step ${n}: after ${JSON.stringify(step.after)} ${over ? "(the program ended)" : Date.now() >= deadline ? "(time limit)" : ""}\n${seen.slice(-1500)}`);
    if (over || Date.now() >= deadline) break;
    if (step.wait) await Bun.sleep(step.wait);
    from = output.length;
    // A long text is typed in pieces, as a terminal delivers it.
    const text = keys(step.send);
    for (let at = 0; at < text.length; at += 512) {
        child.terminal?.write(text.slice(at, at + 512));
        await Bun.sleep(20);
    }
}
while (!over && Date.now() < deadline) await Bun.sleep(100);
console.log(`--- the end\n${squeeze(plain(output.slice(from))).slice(-1500)}`);
if (!over) child.kill("SIGKILL");
console.log(`--- exit ${over ? await child.exited : "killed at the time limit"}`);
child.terminal?.close();
