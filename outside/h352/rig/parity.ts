// Seat h352: holds the handshake's lines against Read, record by record, through one server of the tool mode.
// bun parity.ts <eidnara-host> <versions-json> <principal> <opening chars> [<word to look for>]
// Starts the server as a host with tools alone does, reads `instructions`, and for each line `key@revision: text`
// calls `memory_read` with that pointer: the answer must be `content`, with no caution label, and its summary, with
// its white space as single spaces and `&`, `<`, `>` as entities, must equal the line's text. With a word, also
// says whether a line of the handshake holds it and how many results a `memory_find` for it names. FROM=block in the
// environment sets the second prototype's EIDNARA_TOOLS_OPENING_FROM for the server; a line then may hold a mark
// between its pointer and its colon.
import { spawn } from "node:child_process";

const S = "/data/tsw/tmp/h352.c4lbc3";
const [bin, versions, principal, opening, word] = process.argv.slice(2) as [string, string, string, string, string | undefined];
const dir = process.env.PROJ ?? `${S}/proj`;
const bind = `{"request_id":"launch","versions":${versions},"workspace":"ws-1","principal":"${principal}","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"${dir}","existing_project":true}`;
const env: Record<string, string> = { HOME: `${S}/h`, XDG_CONFIG_HOME: `${S}/h/.config`, XDG_DATA_HOME: `${S}/d`, TMPDIR: `${S}/t`, PATH: "/usr/bin:/bin" };
if (Number(opening) > 0) env.EIDNARA_TOOLS_OPENING_CHARS = opening;
if (process.env.FROM) env.EIDNARA_TOOLS_OPENING_FROM = process.env.FROM;
const child = spawn(bin, ["gateway", "--tools", bind], { env, stdio: ["pipe", "pipe", "pipe"] });
let out = "";
let log = "";
let exited: number | null | undefined;
child.stdout.on("data", (c: Buffer) => { out += c.toString(); });
child.stderr.on("data", (c: Buffer) => { log += c.toString(); });
child.once("exit", (code) => { exited = code; });
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
const answers = (): Array<{ id?: number; result?: Record<string, unknown>; error?: unknown }> => out.split("\n").filter(Boolean).map((l) => JSON.parse(l));
async function ask(id: number, method: string, params: unknown): Promise<Record<string, unknown> | undefined> {
    child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    for (const end = Date.now() + 15_000; Date.now() < end && exited === undefined; await sleep(5)) if (answers().some((a) => a.id === id)) break;
    return answers().find((a) => a.id === id)?.result;
}
const hello = await ask(1, "initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h352-parity", version: "0" } });
if (!hello) {
    console.log(JSON.stringify({ bound: false, status: exited, log: log.trim().split("\n").slice(0, 2) }));
    process.exit(0);
}
child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
const text = typeof hello.instructions === "string" ? hello.instructions : "";
const lines = text.split("\n").map((l) => /^(mem_[0-9a-f]+)@(\d+)(.*?): (.*)$/.exec(l)).filter(Boolean) as RegExpExecArray[];
const shape = (summary: string): string => summary.split(/\s+/).filter(Boolean).join(" ").replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
let id = 2;
const tally = { lines: lines.length, read_content: 0, equal_text: 0, with_label: 0, other: [] as string[] };
for (const line of lines) {
    const got = await ask(id++, "tools/call", { name: "memory_read", arguments: { source: "memory", key: line[1], revision: Number(line[2]) } });
    const answer = (got?.structuredContent ?? {}) as { outcome?: string; content?: { summary?: string }; provenance?: { label?: string; scope?: string } };
    if (answer.outcome === "content") tally.read_content += 1;
    else tally.other.push(`${line[1]}:${answer.outcome}`);
    if (answer.provenance?.label) tally.with_label += 1;
    if (answer.outcome === "content" && shape(answer.content?.summary ?? "") === line[4]) tally.equal_text += 1;
}
let looked: Record<string, unknown> = {};
if (word) {
    const found = await ask(id++, "tools/call", { name: "memory_find", arguments: { query: word, sources: ["memory"], limit: 8 } });
    const answer = (found?.structuredContent ?? {}) as { results?: Array<{ label?: string }>; sources?: Array<{ outcome?: string }> };
    looked = { word, in_handshake: text.split("\n").filter((l) => l.includes(word)).length, find_results: answer.results?.length ?? null, find_labels: (answer.results ?? []).map((r) => r.label ?? "none"), find_outcome: answer.sources?.[0]?.outcome };
}
child.stdin.end();
for (const end = Date.now() + 5_000; Date.now() < end && exited === undefined; await sleep(20));
const noted = log.split("\n").filter((l) => l.includes('"initialize"')).map((l) => JSON.parse(l).opening)[0];
console.log(JSON.stringify({ bound: true, chars: text.length, guidance_only: text.length > 0 && lines.length === 0, opening: noted, ...tally, ...looked }));
process.exit(0);
