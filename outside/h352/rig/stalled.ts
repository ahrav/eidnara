// Seat h352: the handshake while the daemon does not answer. bun stalled.ts <eidnara-host> <opening chars> <block|own> <daemon pid> [<deadline ms>]
// Starts one server of the tool mode, awaits a `ping`'s answer so that the launch's Bind is done, stops the daemon that
// the seat itself started (SIGSTOP), sends `initialize` and takes the time to its answer, then lets the daemon go on
// (SIGCONT), whatever happened. Prints the milliseconds, the characters of `instructions` and the log's `opening`.
import { spawn } from "node:child_process";

const S = "/data/tsw/tmp/h352.c4lbc3";
const [bin, opening, from, pidArg, deadline] = process.argv.slice(2) as [string, string, string, string, string | undefined];
const pid = Number(pidArg);
const bind = `{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"${S}/proj","existing_project":true}`;
const env: Record<string, string> = { HOME: `${S}/h`, XDG_CONFIG_HOME: `${S}/h/.config`, XDG_DATA_HOME: `${S}/d`, TMPDIR: `${S}/t`, PATH: "/usr/bin:/bin" };
if (Number(opening) > 0) env.EIDNARA_TOOLS_OPENING_CHARS = opening;
if (from === "block") env.EIDNARA_TOOLS_OPENING_FROM = "block";
const args = ["gateway", "--tools", bind, ...(deadline ? ["--deadline-ms", deadline] : [])];
const child = spawn(bin, args, { env, stdio: ["pipe", "pipe", "pipe"] });
let out = "";
let log = "";
child.stdout.on("data", (c: Buffer) => { out += c.toString(); });
child.stderr.on("data", (c: Buffer) => { log += c.toString(); });
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
const answer = (id: number): { result?: { instructions?: string } } | undefined => out.split("\n").filter(Boolean).map((l) => JSON.parse(l)).find((a) => a.id === id);
async function ask(id: number, method: string, params: unknown, waitMs: number): Promise<number> {
    const t0 = performance.now();
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    for (const end = Date.now() + waitMs; Date.now() < end && !answer(id); await sleep(1));
    return performance.now() - t0;
}
await ask(1, "ping", undefined, 10_000);
let took = -1;
process.kill(pid, "SIGSTOP");
try {
    took = await ask(2, "initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h352-stalled", version: "0" } }, 12_000);
} finally {
    process.kill(pid, "SIGCONT");
}
const got = answer(2);
const noted = log.split("\n").filter((l) => l.includes('"initialize"')).map((l) => JSON.parse(l).opening)[0];
console.log(JSON.stringify({ opening, from, deadline_ms: deadline ?? "5000 (the default)", initialize_answered: got !== undefined, initialize_ms: Math.round(took * 10) / 10, instructions_chars: String(got?.result?.instructions ?? "").length, log_opening: noted ?? null }));
child.stdin.end();
await sleep(300);
process.exit(0);
