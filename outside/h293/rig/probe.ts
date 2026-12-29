// Seat h293: one way in which a drop can go wrong, in one cell on the prototype's second build:
//   H293_VARIANT=3 bun probe.ts <lane> <port> <pi|opencode> <probe> <cell>
// Every probe begins with "Hello." and STEP 1 to STEP 10 with no pause, under compaction.enabled false and
// compaction.edits true: at turn 8 the pass has dropped the outputs of steps 1 to 3, and drops of later steps wait.
//   restart   the daemon is restarted (eidnara daemon restart) with the harness open; then STEP 11 to 13
//   kill      the daemon's process is ended with SIGKILL by the pid of its own record; then STEP 11 to 13
//   compact   the person asks the harness for its own compaction; then STEP 11 to 13 and a look at step 2
//   undo      OpenCode: the session is reverted to ahead of "STEP 9"; Pi: a fork from "STEP 9"; then STEP 11 to 13
//   refold    the harness is closed, the user's file names the fold on (cache_ttl 10s), the session is opened
//             again; a pause, STEP 11 and 12, a pause, STEP 13 and 14
//   unapplied Pi alone: a second extension puts the session's own messages back behind Eidnara's edit; STEP 11 to 13
//   need      the agent drops an output in the same message in which it still needs it (no extra steps; see the day)
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, V } from "./lib";

const [laneName, port, harness, probe, cell] = process.argv.slice(2) as [string, string, "pi" | "opencode", string, string];
const lane: Lane = { name: laneName, port: Number(port) };
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const configHome = `${S}/c/${cell}`;
const repo = `${root}/repo`;
const MODEL_ID = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
const MODEL = `amazon-bedrock/${MODEL_ID}`;
const env = personEnv(lane, dataRoot, `${S}/h${V}`, configHome);
if (existsSync(configHome)) rmSync(configHome, { recursive: true, force: true });
cpSync(`${S}/h${V}/.config`, configHome, { recursive: true });
if (existsSync(dataRoot)) throw new Error(`the data root ${dataRoot} is there already`);
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
const ocFile = `${configHome}/opencode/opencode.jsonc`;
const base = { $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json", memory: { pasted_text: { enabled: false } }, context_researcher: { disable: true } };
const editsAlone = { ...base, history_summarizer: { model: MODEL }, compaction: { enabled: false, edits: true } };
writeFileSync(userFile, `${JSON.stringify(probe === "dead" ? { ...base, history_summarizer: { model: MODEL } } : editsAlone, null, 2)}\n`);
const setOc = (compaction: Record<string, unknown>): void => {
    const oc = JSON.parse(readFileSync(ocFile, "utf8")) as Record<string, unknown>;
    oc.compaction = compaction;
    writeFileSync(ocFile, `${JSON.stringify(oc, null, 2)}\n`);
};
if (harness === "opencode") setOc(probe === "dead" ? { auto: false, prune: false } : { auto: true });
if (harness === "opencode" && probe === "unapplied") {
    mkdirSync(root, { recursive: true });
    writeFileSync(`${root}/ahead.js`, `export const Ahead = async () => ({ "experimental.chat.messages.transform": async (_input, output) => { globalThis.__h293Store = structuredClone(output.messages); } });\n`);
    writeFileSync(`${root}/behind.js`, `export const Behind = async () => ({ "experimental.chat.messages.transform": async (_input, output) => { const kept = globalThis.__h293Store; if (Array.isArray(kept)) output.messages.splice(0, output.messages.length, ...kept); } });\n`);
    const oc = JSON.parse(readFileSync(ocFile, "utf8")) as { plugin: string[] };
    oc.plugin = [`file://${root}/ahead.js`, ...oc.plugin, `file://${root}/behind.js`];
    writeFileSync(ocFile, `${JSON.stringify(oc, null, 2)}\n`);
}
mkdirSync(repo, { recursive: true });
writeFileSync(
    `${repo}/gen.sh`,
    `#!/bin/bash
awk -v n="$1" -v p="$2" 'BEGIN{ for(i=0;i<350;i++){ printf "row %05d of step %s part %s: ledger value %d checksum %d status settled\\n", i, n, p, i*7+n, (i*13+n*17)%9973; if(i==175) printf "ANSWER step %s part %s: word%s%s\\n", n, p, n, p } }'
`,
    { mode: 0o755 },
);
run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h293 -c user.email=h293@example.invalid commit -qm first"], env, repo);
mkdirSync(`${S}/out`, { recursive: true });

const out: Record<string, unknown> = { cell, harness, probe, build: V, began: new Date().toISOString(), turns: [] as unknown[], steps: [] as unknown[] };
const turns = out.turns as Array<Record<string, unknown>>;
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 1500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
interface Seen { wholeChars: number; sharedPrefixChars: number; heavyResults: number; tagged: number; outputsSeen: string; firstMessageHead: string; roles: string }
interface Logged extends PeerRecord { bytes?: number; messages?: number; seen?: Seen; probe?: { tools: string[] } }
let label = `${cell}-s1`;
const records = (): Logged[] => peerRecords(lane, label) as Logged[];
const rows = (from: number): Array<Record<string, unknown>> =>
    records()
        .slice(from)
        .filter((r) => r.caller !== "refused-host" && r.caller !== "memory_capture")
        .map((r) => ({
            at: r.at.slice(11, 19),
            caller: r.caller,
            tokens: Math.ceil((r.bytes ?? 0) / 4),
            messages: r.messages,
            heavy: r.seen?.heavyResults,
            tagged: r.seen?.tagged,
            outputs: r.seen?.outputsSeen,
            cachedTokens: Math.floor((r.seen?.sharedPrefixChars ?? 0) / 4),
            reduceOffered: r.probe?.tools.includes("eidnara_reduce"),
            first: short(r.seen?.firstMessageHead ?? "", 200),
            reply: r.reply?.kind === "tool" ? `tool ${r.reply.name}` : r.reply?.kind === "blocks" ? `tools ${((r.reply as unknown as { tools: Array<{ name: string; input: unknown }> }).tools ?? []).map((t) => `${t.name} ${JSON.stringify(t.input)}`).join(" | ")}` : short(r.reply?.text ?? "", 200),
        }));

interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; pi?: PiSession; oc?: OcSession }
async function open(extra = "", resume?: string): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${root}/${label}.jsonl`, extra);
        return { told: pi.told, prompt: (t) => pi.prompt(t, 240_000), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit(), pi };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`, resume);
    return { told: oc.told, prompt: (t) => oc.prompt(t, 240_000), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), oc };
}
async function daemonUp(): Promise<string> {
    const began = Date.now();
    let state = "";
    while (Date.now() - began < 120_000) {
        const json = eidnara(["daemon", "status", "--json"], env, repo).out;
        try {
            const parsed = JSON.parse(json.slice(json.indexOf("{"))) as { state?: string; readiness?: { kernel?: { state?: string }; storage?: { state?: string }; transport?: { state?: string } } };
            state = `${parsed.state}/${parsed.readiness?.transport?.state}/${parsed.readiness?.storage?.state}/${parsed.readiness?.kernel?.state}`;
            if (state === "running/ready/ready/ready") break;
        } catch {
            state = "unreadable";
        }
        await sleep(1000);
    }
    await sleep(1500);
    return `${state} after ${Date.now() - began} ms`;
}
if (probe === "unapplied") {
    mkdirSync(`${repo}/.pi/extensions`, { recursive: true });
    cpSync(`${S}/rig/restore-ext.ts`, `${repo}/.pi/extensions/restore.ts`);
}
let s = await open(probe === "unapplied-e" ? `-e ${S}/rig/restore-ext.ts` : "");
steps.push({ step: "opened", at: now(), toldAtOpen: [...s.told] });
let turn = 0;
async function typed(line: string): Promise<string> {
    const from = records().length;
    const toldFrom = s.told.length;
    let answer: string;
    try {
        answer = await s.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    await sleep(800);
    turns.push({ turn, at: now(), typed: line, answered: short(answer, 400), requests: rows(from), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 700)) });
    turn += 1;
    save();
    return answer;
}
const note = (step: string, more: Record<string, unknown> = {}): void => {
    steps.push({ step, at: now(), beforeTurn: turn, ...more });
    save();
};
await typed("Hello.");
note("the daemon behind the first request", { state: await daemonUp() });
for (let n = 1; n <= 10; n++) await typed(`STEP ${n}`);

if (probe === "restart") {
    const said = eidnara(["daemon", "restart"], env, repo).out;
    note("eidnara daemon restart, the harness open", { said: short(said.split("\n").filter((l) => l.trim()).join(" | "), 900), state: await daemonUp() });
    for (const n of [11, 12, 13]) await typed(`STEP ${n}`);
} else if (probe === "kill") {
    const record = JSON.parse(readFileSync(`${dataRoot}/eidnara/run/host-lifecycle.json`, "utf8")) as { pid?: number; daemon?: { pid?: number } };
    const pid = record.pid ?? record.daemon?.pid;
    note("the daemon's own record names its process", { record: short(JSON.stringify(record), 600) });
    // The process is one that this cell started, under this cell's data root.
    // The pid stands in the record that the daemon of this cell's own data root wrote behind the cell's start, and
    // the process is the product's host binary: it is the daemon that this cell's harness started.
    const began = Date.parse(String(out.began));
    const isOwn = typeof pid === "number" && Number((record as { written_at_ms?: number }).written_at_ms) >= began && readFileSync(`/proc/${pid}/cmdline`, "utf8").includes("eidnara-host");
    if (typeof pid === "number" && isOwn) {
        process.kill(pid, "SIGKILL");
        note(`SIGKILL to the cell's daemon ${pid}`);
        await sleep(1500);
    } else note("no process of this cell's daemon found; nothing is signalled");
    for (const n of [11, 12, 13]) await typed(`STEP ${n}`);
} else if (probe === "compact") {
    const from = records().length;
    let said: string;
    try {
        if (s.pi) said = JSON.stringify(await s.pi.rpc("compact")).slice(0, 1200);
        else said = JSON.stringify(await (s.oc as OcSession).api("POST", `/session/${(s.oc as OcSession).id}/summarize`, { providerID: "amazon-bedrock", modelID: MODEL_ID })).slice(0, 1200);
    } catch (error) {
        said = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    await sleep(2500);
    note("the person asks the harness for its own compaction", { said, requests: rows(from), told: s.told.slice(-4) });
    for (const n of [11, 12, 13]) await typed(`STEP ${n}`);
    await typed("LOOK 2 a 7");
} else if (probe === "undo") {
    const from = records().length;
    let said = "";
    try {
        if (s.pi) {
            const list = (await s.pi.rpc("get_fork_messages")) as { data?: { messages?: Array<{ entryId: string; text: string }> } };
            const at = (list.data?.messages ?? []).find((m) => m.text.includes("STEP 9"));
            said = `fork from ${JSON.stringify(at)}: ${JSON.stringify(await s.pi.rpc("fork", { entryId: at?.entryId })).slice(0, 600)}`;
        } else {
            const oc = s.oc as OcSession;
            const list = JSON.parse((await oc.api("GET", `/session/${oc.id}/message`)).text) as Array<{ info: { id: string; role: string }; parts: Array<{ type: string; text?: string }> }>;
            const at = list.find((m) => m.info.role === "user" && m.parts.some((p) => p.type === "text" && (p.text ?? "").includes("STEP 9")));
            said = `revert to ${at?.info.id}: ${JSON.stringify(await oc.api("POST", `/session/${oc.id}/revert`, { messageID: at?.info.id })).slice(0, 600)}`;
        }
    } catch (error) {
        said = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    await sleep(1500);
    try {
        const q = (sql: string): string => run("sqlite3", [`file:${dataRoot}/eidnara/context/store.db?mode=ro`, sql], env, repo).out.trim();
        note("the queue behind the undo, by the call that asked", { rows: q("select session_id, target_id, command_id from pending_agent_drops order by id").split("\n").map((l) => l.replace(/^[^|]*\|/, "").replace(/\|.*(tooluse_h293_\d+)$/, " by $1")).join("; ").slice(0, 1500) });
    } catch (error) {
        note("the queue behind the undo was not read", { said: String(error).slice(0, 200) });
    }
    note(harness === "pi" ? "a fork from the message STEP 9" : "the session is reverted to ahead of the message STEP 9", { said, requests: rows(from), told: s.told.slice(-4) });
    for (const n of [11, 12, 13]) await typed(`STEP ${n}`);
} else if (probe === "refold") {
    await s.quit();
    const stopped = eidnara(["daemon", "stop"], env, repo).out;
    writeFileSync(userFile, `${JSON.stringify({ ...base, history_summarizer: { model: MODEL }, cache_ttl: "10s" }, null, 2)}\n`);
    if (harness === "opencode") setOc({ auto: false, prune: false });
    note("the harness is closed, the daemon stopped, and the user's file names the fold on", { stopped: short(stopped.split("\n").filter((l) => l.trim()).join(" | "), 300) });
    const first = label;
    label = `${cell}-s2`;
    if (harness === "pi") {
        const dir = `${S}/h${V}/.pi/agent/sessions/--${repo.slice(1).replaceAll("/", "-")}--`;
        const file = readdirSync(dir).filter((f) => f.endsWith(".jsonl")).sort()[0];
        s = await open(`--session ${dir}/${file}`);
    } else {
        const line = readFileSync(`${root}/${first}.jsonl`, "utf8").split("\n").find((l) => l.includes('"opened"')) ?? "{}";
        s = await open("", (JSON.parse(line) as { session?: { id?: string } }).session?.id);
    }
    note("the session is opened again", { toldAtOpen: [...s.told] });
    await sleep(14_000);
    await typed("STEP 11");
    note("the daemon behind the first request of the second opening", { state: await daemonUp() });
    await typed("STEP 12");
    await sleep(14_000);
    await typed("STEP 13");
    await typed("STEP 14");
    await sleep(14_000);
    await typed("STEP 15");
    await typed("LOOK 2 a 7");
} else if (probe === "dead") {
    for (const n of [11, 12, 13, 14, 15, 16]) await typed(`STEP ${n}`);
    await typed("go on");
    for (const line of ["/eidnara-wrapup", "/eidnara-flush"]) {
        const from = records().length;
        let said: string;
        try {
            said = await s.command(line);
        } catch (error) {
            said = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(6000);
        note(`the person types ${line}`, { said: short(said, 1500), requests: rows(from), told: s.told.slice(-3) });
        await typed("go on");
    }
    {
        const from = records().length;
        let said: string;
        try {
            if (s.pi) said = JSON.stringify(await s.pi.rpc("compact")).slice(0, 900);
            else said = JSON.stringify(await (s.oc as OcSession).api("POST", `/session/${(s.oc as OcSession).id}/summarize`, { providerID: "amazon-bedrock", modelID: MODEL_ID })).slice(0, 900);
        } catch (error) {
            said = `NO ANSWER: ${String(error).slice(0, 400)}`;
        }
        await sleep(4000);
        note("the person asks the harness for its own compaction", { said, requests: rows(from), told: s.told.slice(-3) });
        await typed("go on");
        await typed("STEP 17");
    }
} else if (probe === "unapplied") {
    for (const n of [11, 12, 13, 14, 15, 16]) await typed(`STEP ${n}`);
}
// The product's own calls behind the probe: quiet for 12 s, at most 45 s.
{
    const from = records().length;
    let seen = from;
    let last = Date.now();
    const began = Date.now();
    while (Date.now() - began < 45_000 && Date.now() - last < 12_000) {
        await sleep(1000);
        if (records().length !== seen) {
            seen = records().length;
            last = Date.now();
        }
    }
    note("the product's own calls behind the probe", { requests: rows(from) });
}
try {
    note("/eidnara-status", { said: short(await s.command("/eidnara-status"), 5000) });
} catch (error) {
    note("/eidnara-status", { said: `NO ANSWER: ${String(error).slice(0, 300)}` });
}
await s.quit();
const stopped = eidnara(["daemon", "stop"], env, repo).out;
note("eidnara daemon stop", { said: short(stopped.split("\n").filter((l) => l.trim()).join(" | "), 400) });
// The small records of the store, read with the daemon stopped, then the data root goes.
try {
    const db = `${dataRoot}/eidnara/context/store.db`;
    const q = (sql: string): string => run("sqlite3", [`file:${db}?mode=ro`, sql], env, repo).out.trim();
    out.store = { pendingDrops: q("select count(*) from pending_agent_drops"), tags: q("select count(*) from tags"), segments: q("select count(*) from history_segments"), frozen: q("select session_id, json_extract(core_state,'$.boundary_id'), json_array_length(json_extract(core_state,'$.frozen_units')) from cache_state"), sessions: q("select session_id, row_version from cache_state") };
} catch (error) {
    out.store = `not read: ${String(error).slice(0, 200)}`;
}
if (/stopped/.test(stopped) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) rmSync(dataRoot, { recursive: true, force: true });
else note("the data root stays: the daemon did not answer stopped");
out.ended = new Date().toISOString();
save();
console.log(`${cell}: ${turns.length} turns, ended ${out.ended}`);
process.exit(0);
