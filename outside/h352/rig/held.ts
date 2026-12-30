// Seat h352: one server of the tool mode held open across an act of the person's, to show what a handshake that is
// sent once still says behind a change. bun held.ts <eidnara-host> <opening chars> <word> <flag file> <call-json>...
// Reads `instructions` at the start, prints its lines that hold the word, waits until the flag file stands (at most
// 300 s), then sends each call and prints its answer's first 300 characters. No message asks for the handshake again:
// the protocol has none.
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";

const S = "/data/tsw/tmp/h352.c4lbc3";
const [bin, opening, word, flag, ...calls] = process.argv.slice(2) as [string, string, string, string, ...string[]];
const bind = `{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"${S}/proj","existing_project":true}`;
const env: Record<string, string> = { HOME: `${S}/h`, XDG_CONFIG_HOME: `${S}/h/.config`, XDG_DATA_HOME: `${S}/d`, TMPDIR: `${S}/t`, PATH: "/usr/bin:/bin", EIDNARA_TOOLS_OPENING_CHARS: opening };
const child = spawn(bin, ["gateway", "--tools", bind], { env, stdio: ["pipe", "pipe", "inherit"] });
let out = "";
child.stdout.on("data", (c: Buffer) => { out += c.toString(); });
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
const answers = (): Array<{ id?: number; result?: Record<string, unknown> }> => out.split("\n").filter(Boolean).map((l) => JSON.parse(l));
async function ask(id: number, method: string, params: unknown): Promise<Record<string, unknown> | undefined> {
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    for (const end = Date.now() + 15_000; Date.now() < end; await sleep(5)) if (answers().some((a) => a.id === id)) break;
    return answers().find((a) => a.id === id)?.result;
}
const stamp = (): string => new Date().toISOString().slice(11, 19);
const hello = await ask(1, "initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h352-held", version: "0" } });
child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
const lines = String(hello?.instructions ?? "").split("\n").filter((l) => l.includes(word));
console.log(`${stamp()} handshake lines that hold "${word}":`);
for (const line of lines) console.log(`  ${line}`);
for (const end = Date.now() + 300_000; Date.now() < end && !existsSync(flag); await sleep(200));
console.log(`${stamp()} the flag stands; the same server is asked:`);
let id = 2;
for (const call of calls) {
    const got = await ask(id++, "tools/call", JSON.parse(call));
    console.log(`  ${call.slice(0, 140)}\n    -> ${JSON.stringify(got?.structuredContent).slice(0, 420)}`);
}
child.stdin.end();
await sleep(300);
process.exit(0);
