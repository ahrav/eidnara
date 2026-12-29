// Seat h231: drive one `eidnara-host gateway` process as a host does: one request line, one answer line.
// usage: bun gw.ts <gateway program> [--quiet] <request line>...
// In a request line the text $H stands for the handle of the Bind that this process answered.
// Prints each request and its answer with the wall time of the answer in ms, and the count of request lines sent.
const args = process.argv.slice(2);
const program = args.shift();
if (!program) throw new Error("usage: bun gw.ts <gateway program> [--quiet] <request line>...");
let quiet = false;
if (args[0] === "--quiet") {
    quiet = true;
    args.shift();
}
const child = Bun.spawn([program, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const reader = child.stdout.getReader();
const decoder = new TextDecoder();
let pending = "";
async function line(): Promise<string> {
    for (;;) {
        const at = pending.indexOf("\n");
        if (at >= 0) {
            const text = pending.slice(0, at);
            pending = pending.slice(at + 1);
            return text;
        }
        const { value, done } = await reader.read();
        if (done) throw new Error(`gateway ended; left: ${pending}`);
        pending += decoder.decode(value, { stream: true });
    }
}
let handle = "";
let sent = 0;
for (const template of args) {
    const request = template.replaceAll("$H", handle);
    const started = performance.now();
    child.stdin.write(`${request}\n`);
    child.stdin.flush();
    sent += 1;
    const answer = await line();
    const ms = (performance.now() - started).toFixed(1);
    try {
        const parsed = JSON.parse(answer);
        if (typeof parsed.handle === "string") handle = parsed.handle;
    } catch {}
    const shown = handle ? answer.replaceAll(handle, "<handle>") : answer;
    if (!quiet) console.log(`> ${template}`);
    console.log(`< ${shown}  [${ms} ms]`);
}
child.stdin.end();
await child.exited;
console.log(`request lines sent: ${sent}; gateway exit ${child.exitCode}`);
