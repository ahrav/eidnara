// A server whose first answer to a `put` is lost (seat h509, the lead's third question):
//   bun lossy.ts <state file> <eidnara-host> gateway --tools '<bind>'
// It passes every line between the harness and the real server. The first `tools/call` of `memory_write` with a `put`
// goes to the server, and when the server has answered it (so the write stands), the answer is written to the state
// file and not handed on: this process and the server end there, so the harness's call ends with no answer. Each
// later launch (the state file stands) passes everything.
import { spawn } from "node:child_process";
import { appendFileSync, existsSync, writeFileSync } from "node:fs";
const [state, bin, ...args] = process.argv.slice(2) as [string, string, ...string[]];
const child = spawn(bin, args, { stdio: ["pipe", "pipe", "inherit"] });
const armed = !existsSync(state);
let lostId: unknown;
const note = (o: Record<string, unknown>): void => appendFileSync(`${state}.log`, `${JSON.stringify({ at: new Date().toISOString(), pid: process.pid, armed, ...o })}\n`);
note({ launched: true });
const lines = (on: (line: string) => void): ((chunk: Buffer) => void) => {
    let buffer = "";
    return (chunk) => {
        buffer += chunk.toString("utf8");
        for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
            const line = buffer.slice(0, at);
            buffer = buffer.slice(at + 1);
            if (line.length > 0) on(line);
        }
    };
};
process.stdin.on(
    "data",
    lines((line) => {
        try {
            const m = JSON.parse(line);
            if (m.method === "tools/call") note({ call: m.params?.name, write_id: m.params?.arguments?.write_id, form: ["put", "correct", "retire"].find((f) => m.params?.arguments?.[f] !== undefined) });
            if (armed && lostId === undefined && m.method === "tools/call" && m.params?.name === "memory_write" && m.params?.arguments?.put !== undefined) lostId = m.id;
        } catch {
            /* passed on as it came */
        }
        child.stdin.write(`${line}\n`);
    }),
);
process.stdin.on("end", () => child.stdin.end());
child.stdout.on(
    "data",
    lines((line) => {
        let id: unknown = Symbol("none");
        let answer: unknown;
        try {
            const m = JSON.parse(line);
            id = m.id;
            answer = m.result?.structuredContent;
        } catch {
            /* passed on as it came */
        }
        if (lostId !== undefined && id === lostId) {
            writeFileSync(state, `${JSON.stringify({ at: new Date().toISOString(), lost: answer })}\n`);
            note({ lost: answer });
            child.kill("SIGKILL");
            process.exit(0);
        }
        process.stdout.write(`${line}\n`);
    }),
);
child.on("exit", (code) => process.exit(code ?? 0));
