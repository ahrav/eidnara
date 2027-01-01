// mcp.ts: seat h507's client of the gateway's tool mode, in the place of a harness that can only call tools. It starts
// the README's launch (`<eidnara-host> gateway --tools '<bind>'`), speaks revision 2025-11-25 of the Model Context
// Protocol on the server's standard streams, and makes each call of a list, one at a time.
//
//   bun mcp.ts <eidnara-host> '<bind json>' '<json array of calls>' [extra launch arguments...]
//   (the calls can stand in a file, named as @<path>, where they are too long for a command line)
//
// A call is one of:
//   {"list": true}                                      prints the tools' names (and the whole listing with "whole": true)
//   {"label": "...", "name": "memory_write", "arguments": {...}}   one tools/call, printed whole
//   {"label": "...", "name": "...", "arguments": {...}, "drop": true}  the call is written and the server is killed
//                                                       at once, so its answer is never read (a dropped answer)
//   {"sleepMs": 500}                                    a pause
//   {"sh": "command"}                                   a shell step of the seat between two calls
// One JSON line an answer on standard output; the server's standard error and exit status are printed last.
import { spawn } from "node:child_process";

const [hostBin, bind, callsJson, ...extra] = process.argv.slice(2);
const child = spawn(hostBin, ["gateway", "--tools", bind, ...extra], { stdio: ["pipe", "pipe", "pipe"], env: process.env });
let stderr = "";
child.stderr.on("data", (chunk) => (stderr += String(chunk)));
let buffer = "";
const waiting = new Map<number, (value: any) => void>();
child.stdout.on("data", (chunk) => {
    buffer += String(chunk);
    for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
        const line = buffer.slice(0, at);
        buffer = buffer.slice(at + 1);
        if (!line.trim()) continue;
        const message = JSON.parse(line);
        waiting.get(message.id)?.(message);
        waiting.delete(message.id);
    }
});
let exited: number | null | undefined;
let signal: string | null = null;
const ended = new Promise<void>((resolve) =>
    child.on("exit", (code, sig) => {
        exited = code;
        signal = sig;
        for (const done of waiting.values()) done({ ended: code, signal: sig });
        resolve();
    }),
);
const canon = (value: any): string =>
    Array.isArray(value)
        ? `[${value.map(canon).join(",")}]`
        : value && typeof value === "object"
          ? `{${Object.keys(value).sort().map((key) => `${JSON.stringify(key)}:${canon(value[key])}`).join(",")}}`
          : JSON.stringify(value);
let nextId = 1;
const request = (method: string, params: unknown) =>
    new Promise<any>((resolve) => {
        const id = nextId++;
        waiting.set(id, resolve);
        if (exited !== undefined) return resolve({ ended: exited });
        child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
        setTimeout(() => resolve({ timedOut: method }), 20_000);
    });
const finish = async () => {
    if (exited === undefined) {
        child.stdin.end();
        await Promise.race([ended, new Promise((resolve) => setTimeout(resolve, 3000))]);
    }
    console.log(JSON.stringify({ exit: exited ?? null, signal, stderr: stderr.trim().split("\n") }));
    process.exit(0);
};
const hello = await request("initialize", {
    protocolVersion: "2025-11-25",
    capabilities: {},
    clientInfo: { name: "h507-tool-only-harness", version: "0" },
});
if (hello.ended !== undefined || hello.timedOut) {
    console.log(JSON.stringify({ launch: "no handshake", hello }));
    await finish();
}
console.log(JSON.stringify({ handshake: hello.result }));
child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
const callsText = callsJson.startsWith("@") ? await Bun.file(callsJson.slice(1)).text() : callsJson;
for (const call of JSON.parse(callsText) as Record<string, any>[]) {
    if (call.sleepMs) {
        await new Promise((resolve) => setTimeout(resolve, call.sleepMs));
        continue;
    }
    if (call.sh) {
        // A step of the seat's own between two calls, such as a change of the user file while the server runs.
        const done = Bun.spawnSync(["/bin/sh", "-c", call.sh]);
        console.log(JSON.stringify({ sh: call.sh, status: done.exitCode, out: String(done.stdout).trim() }));
        continue;
    }
    if (call.list) {
        const listed = await request("tools/list", {});
        console.log(
            JSON.stringify(call.whole ? { listing: listed.result } : { tools: listed.result?.tools?.map((t: any) => t.name) }),
        );
        continue;
    }
    if (call.drop) {
        const id = nextId++;
        child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method: "tools/call", params: { name: call.name, arguments: call.arguments } })}\n`);
        await new Promise((resolve) => setTimeout(resolve, call.afterMs ?? 0));
        child.kill("SIGKILL");
        await ended;
        console.log(JSON.stringify({ label: call.label, dropped: true, killedAfterMs: call.afterMs ?? 0, readBeforeKill: buffer }));
        break;
    }
    const answer = await request("tools/call", { name: call.name, arguments: call.arguments });
    const result = answer.result;
    console.log(
        JSON.stringify({
            label: call.label,
            isError: result?.isError,
            structuredContent: result?.structuredContent,
            firstTextEqualsStructured:
                result?.content?.[0]?.text !== undefined && result?.structuredContent !== undefined
                    ? canon(JSON.parse(result.content[0].text)) === canon(result.structuredContent)
                    : undefined,
            texts: result?.content?.slice(1).map((c: any) => c.text),
            error: answer.error,
            ended: answer.ended,
            timedOut: answer.timedOut,
        }),
    );
}
await finish();
