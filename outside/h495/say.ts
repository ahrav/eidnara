// Seat h495: sends the Finds of a file through one gateway on a version 2 binding and prints each line and its answer
// word for word, the handle left out. A line of the file is a Find's body without its handle.
// Run: bun say.ts <program> <file of Finds> [NAME=VALUE ...]
import { readFileSync } from "node:fs";

const [program, file, ...rest] = process.argv.slice(2);
if (!program || !file) throw new Error("usage: bun say.ts <program> <file of Finds> [NAME=VALUE ...]");
const home = "/home/tsw/research/outside";
const scratch = readFileSync(`${home}/scratch-path`, "utf8").trim();
const extra = Object.fromEntries(rest.map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const env = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: `${scratch}/d1`, ...extra };
const child = Bun.spawn([program, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const decoder = new TextDecoder();
const reader = child.stdout.getReader();
let pending = "";
async function ask(line: string): Promise<string> {
    child.stdin.write(`${line}\n`);
    await child.stdin.flush();
    for (;;) {
        const at = pending.indexOf("\n");
        if (at >= 0) {
            const got = pending.slice(0, at);
            pending = pending.slice(at + 1);
            return got;
        }
        const more = await reader.read();
        if (more.done) throw new Error("the gateway's output ended");
        pending += decoder.decode(more.value, { stream: true });
    }
}
const bound = JSON.parse(await ask(JSON.stringify({ bind: { request_id: "b1", versions: [2], workspace: "ws-h495", principal: "h495", host_session: "h495-say", sources: ["memory", "host_records"], operations: ["find", "read"] } })));
for (const body of readFileSync(file, "utf8").trim().split("\n")) {
    const line = JSON.stringify({ find: { handle: bound.handle, ...JSON.parse(body) } });
    const got = await ask(line);
    console.log(`> ${line.replaceAll(bound.handle, "(handle)")}`);
    console.log(`< ${got.replaceAll(bound.handle, "(handle)")}`);
}
child.stdin.end();
await child.exited;
