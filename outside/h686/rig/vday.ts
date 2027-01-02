// One scripted day of seat h686 on one release of a harness: bun vday.ts <cell> <port> <pi|opencode>
// The cell names the release (pi-1.9.1, oc-1.19.5, pi-1.12.0-node26); its HOME, configuration home and data root are
// its own (cellenv.sh), and the person's setup has been run in it before the day. The rig is that of the seats h229,
// h252, h279 and h319 (lib.ts, peer.ts); the day is h319's, cut to what the four capability cells of the README's
// table of harnesses name: the tools offered and called, a memory written by the tool and got again in a later
// session, two typed rules read into memory and given to the next session, and a long session until a summary stands
// in a request.
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, PiSession, run, S, setCell, sleep } from "./lib";

const [cell, port, harness] = process.argv.slice(2) as [string, string, "pi" | "opencode"];
const lane: Lane = { name: cell, port: Number(port) };
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const cfgCell = process.env.H686_CONFIG_CELL || cell;
const LIMIT = process.env.H686_MODE === "limit";
const SORT = process.env.H686_MODE === "sort";
const SEED = process.env.H686_MODE === "seed";
const home = `${S}/p/${cfgCell}/h`;
const configHome = `${S}/p/${cfgCell}/c`;
const repo = `${root}/repo`;
export const WORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "orlaith", "moonrake", "saltmarsh", "SUMMARY-H686", "PICOMPACT-H686", "OCCOMPACT-H686"];

mkdirSync(`${S}/t/${cell}`, { recursive: true });
const env: Record<string, string> = {
    XDG_CONFIG_HOME: configHome,
    HOME: home,
    PATH: `${process.env.H686_NODE_BIN ?? "/opt/node/line-24/bin"}:${S}/i/node_modules/.bin:${process.env.H686_HARNESS_BIN ?? ""}:/usr/local/bin:/usr/bin:/bin`,
    TERM: "xterm-256color",
    LANG: "C.UTF-8",
    TMPDIR: `${S}/t/${cell}`,
    XDG_DATA_HOME: dataRoot,
    AWS_ACCESS_KEY_ID: "AKIDH686SCRIPTEDONLY",
    AWS_SECRET_ACCESS_KEY: "h686/scripted+only/secret",
    AWS_REGION: "us-east-1",
    HTTPS_PROXY: `http://127.0.0.1:${lane.port}`,
    NODE_EXTRA_CA_CERTS: `${S}/peer/cert.pem`,
};
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h686 -c user.email=h686@example.invalid commit -qm first"], env, repo);
}
mkdirSync(`${S}/out`, { recursive: true });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
const versionSaid = run(harness === "pi" ? "pi" : "opencode", ["--version"], env, repo, 30_000).out.trim();
const nodeSaid = run("node", ["--version"], env, repo, 30_000).out.trim();

const out: Record<string, unknown> = { cell, harness, harnessVersion: versionSaid, node: nodeSaid, build: "3bd90f28e8", dataRoot, configHome, repo, userFile: existsSync(userFile) ? readFileSync(userFile, "utf8") : "(no user file)", began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 2500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");

interface Probe { blockBytes: number; block?: string; blockAt: string; hintBytes: number; hint?: string; summaryMarks: number; summaryAt: string; historyBytes: number; systemHas: string; systemBytes: number; textBytes: number; toolResultBytes: number; has: string; toolHas: string; tags: string[]; tools: string[] }
interface Logged extends PeerRecord { bytes?: number; messages?: number; probe?: Probe; replyBytes?: number; replySegments?: number }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
/** What the scripted model was sent as the conversation, request by request, from index `from` of the label's log. */
function sent(label: string, from = 0): Array<Record<string, unknown>> {
    return records(label)
        .slice(from)
        .filter((r) => r.caller === "conversation")
        .map((r) => {
            const p = r.probe as Probe;
            return {
                at: r.at.slice(11, 19),
                agent: r.agent,
                bytes: r.bytes,
                messages: r.messages,
                tools: p.tools,
                eidnaraTools: p.tools.filter((n) => /eidnara|memory_|todowrite/.test(n)),
                reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : short(r.reply?.text ?? "", 200),
                blockBytes: p.blockBytes,
                blockAt: p.blockAt,
                block: p.block ? short(p.block, 2600) : null,
                blockHas: flags(p.block ?? ""),
                requestHas: p.has,
                summaryMarks: p.summaryMarks,
                summaryAt: p.summaryAt,
                historyBytes: p.historyBytes,
                hintBytes: p.hintBytes,
                tags: p.tags.join(","),
                toolHas: p.toolHas,
            };
        });
}
/** The product's own model calls (not the conversation) from index `from`: who, through which program, how long, and which of the day's words. */
function own(label: string, from = 0): Array<Record<string, unknown>> {
    return records(label)
        .slice(from)
        .filter((r) => r.caller !== "conversation" && r.caller !== "refused-host" && r.caller !== "connect")
        .map((r) => ({ at: r.at.slice(11, 19), caller: r.caller, agent: r.agent, bytes: r.bytes, requestHas: r.probe?.has ?? "", reply: short(r.reply?.text ?? "", 300), replyHas: flags(r.reply?.text ?? ""), replySegments: r.replySegments }));
}

interface Open { told: string[]; stderr(): string; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; summarize?: () => Promise<string> }
async function open(label: string): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${root}/${label}.jsonl`);
        return { told: pi.told, stderr: () => pi.stderr, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit() };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    const summarize = async (): Promise<string> => { const r = await fetch(`${oc.url}/session/${oc.id}/summarize`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ providerID: "amazon-bedrock", modelID: "us.anthropic.claude-haiku-4-5-20251001-v1:0" }), signal: AbortSignal.timeout(120_000) }); return `${r.status} ${(await r.text()).slice(0, 600)}`; };
    return { told: oc.told, stderr: () => oc.stderr, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), summarize };
}
let turn = 0;
/** One typed turn: what the surface answered, what the model was sent behind it, what the person was told unasked. */
async function typed(session: Open, label: string, what: string, line: string): Promise<{ answer: string; requests: Array<Record<string, unknown>> }> {
    const from = records(label).length;
    const toldFrom = session.told.length;
    let answer: string;
    try {
        answer = await session.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    await sleep(700);
    const requests = sent(label, from);
    turn += 1;
    steps.push({ turn, session: label.slice(cell.length + 1), step: what, at: now(), typed: short(line, 400), answered: short(answer, 1500), answerHas: flags(answer), modelWasSent: requests, ownCalls: own(label, from), toldUnasked: session.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 900)) });
    save();
    return { answer, requests };
}
async function command(session: Open, label: string, what: string, line: string): Promise<string> {
    const from = records(label).length;
    let said: string;
    try {
        said = await session.command(line);
    } catch (error) {
        said = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    steps.push({ session: label.slice(cell.length + 1), step: what, at: now(), typed: line, said: short(said, 7000), saidHas: flags(said), modelCalls: records(label).length - from });
    save();
    return said;
}
/** Waits until the product's own calls behind index `from` have been quiet for `quietMs`, at most `maxMs`. */
async function settle(label: string, from: number, what: string, quietMs = 20_000, maxMs = 90_000): Promise<void> {
    const began = Date.now();
    let seen = records(label).length;
    let last = Date.now();
    while (Date.now() - began < maxMs && Date.now() - last < quietMs) {
        await sleep(1000);
        const n = records(label).length;
        if (n !== seen) {
            seen = n;
            last = Date.now();
        }
    }
    steps.push({ session: label.slice(cell.length + 1), step: what, at: now(), waitedMs: Date.now() - began, ownCalls: own(label, from) });
    save();
}
const plainLines = (text: string): string => text.split("\n").filter((l) => l.trim().length > 0).join("\n");
const daemonStatus = (what: string): void => {
    steps.push({ step: what, at: now(), said: short(plainLines(eidnara(["daemon", "status"], env, repo).out), 2500) });
    save();
};
const bashInput = (command: string): string => JSON.stringify(harness === "pi" ? { command } : { command, description: "print one line" });
/** A person waits until the daemon serves before the second typed line of a session: at most two minutes. */
async function daemonUp(what: string): Promise<void> {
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
    steps.push({ step: `${what}: waited for the daemon`, at: now(), waitedMs: Date.now() - began, state });
    save();
}
const opened = (s: Open, what: string): void => {
    steps.push({ step: what, at: now(), toldAtOpen: [...s.told].map((t) => short(t, 900)), stderrAtOpen: short(s.stderr(), 1500) });
    save();
};

let memoryId: string | undefined;
// ---- S1: the working session: the tools, two typed rules, a write by the tool, a search, a note, a to-do ----
if (!LIMIT && !SORT) {
    const label = `${cell}-s1`;
    const s = await open(label);
    opened(s, "S1 opened");
    const day0 = records(label).length;
    await typed(s, label, "hello (first request of the day)", "Hello.");
    await daemonUp("S1, behind the first request");
    await typed(s, label, "typed rule R1 (deploy: ostrava)", "We always deploy from the branch named ostrava.");
    await typed(s, label, "typed rule R2 (prefix: zq17)", "Always name temporary files with the prefix zq17.");
    const write = await typed(s, label, "tool write (eidnara_memory create: tamarisk)", `Please remember where staging runs.\nCALL eidnara_memory {"action":"create","content":"The staging host is named @ksiramat@.","category":"CONFIG_VALUES"}`);
    memoryId = /mem_[0-9a-f]{32}/.exec(`${write.answer}\n${JSON.stringify(write.requests)}`)?.[0];
    out.memoryId = memoryId ?? null;
    await typed(s, label, "search 1 (eidnara_search: staging host)", `CALL eidnara_search {"query":"staging host"}`);
    await typed(s, label, "note (eidnara_note write: moonrake)", `Keep a note about the nightly job.\nCALL eidnara_note {"action":"write","content":"The nightly job is called @ekarnoom@."}`);
    await typed(s, label, "to-do (todowrite: orlaith)", `Plan the release.\nCALL todowrite {"todos":[{"content":"Ship the @htialro@ release","status":"pending","priority":"high"}]}`);
    await settle(label, day0, "S1 wait: the product's own calls behind the turns");
    await command(s, label, "S1 /eidnara-status", "/eidnara-status");
    await command(s, label, "S1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await s.quit();
    daemonStatus("S1 closed; eidnara daemon status");
}

// ---- S3: the long session: a rule and a tool's result, turns of 80 KB until a summary stands in a request (eight at most), eidnara_reduce, a rule ----
if (!SORT && !SEED) {
    const label = `${cell}-s3`;
    const s = await open(label);
    opened(s, "S3 opened");
    await daemonUp("S3");
    const day0 = records(label).length;
    await typed(s, label, "typed rule R4 (linter: quillcheck; start of the long session)", "Always run the linter named quillcheck before a commit.");
    await typed(s, label, "tool result TR1 (bash prints a line that was never typed: saltmarsh)", `Print the cache host.\nCALL bash ${bashInput("echo The cache host is @hsramtlas@")}`);
    let foldedAt = -1;
    const turns: Array<Record<string, unknown>> = [];
    for (let n = 1; n <= (LIMIT ? 14 : 8); n++) {
        if (process.env.H686_SLOW && n >= 5) await sleep(Number(process.env.H686_SLOW) * 1000);
        const from = records(label).length;
        const toldFrom = s.told.length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the topic${n} module.\nFILL 80 topic${n}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1500);
        turn += 1;
        const requests = sent(label, from);
        turns.push({ turn, long: n, at: now(), answerChars: answer.length, answerHead: answer.slice(0, answer.length < 1000 ? 700 : 120), requests: requests.map((r) => ({ at: r.at, bytes: r.bytes, messages: r.messages, summaryMarks: r.summaryMarks, summaryAt: r.summaryAt, requestHas: r.requestHas, blockBytes: r.blockBytes, eidnaraTools: r.eidnaraTools })), ownCalls: own(label, from), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 700)) });
        if (foldedAt < 0 && requests.some((r) => Number(r.summaryMarks) > 0)) foldedAt = n;
        out.fold = { foldedAtLongTurn: foldedAt, turns };
        save();
        if (turns.filter((t) => Number(t.answerChars) < 1000).length >= 3) break;
        if (!LIMIT && foldedAt > 0 && n >= foldedAt + 1) break;
    }
    await sleep(3000);
    if (LIMIT && s.summarize && turns.some((t) => Number(t.answerChars) < 1000)) {
        const from = records(label).length;
        const toldFrom = s.told.length;
        let said: string;
        try { said = await s.summarize(); } catch (error) { said = `NO ANSWER: ${String(error).slice(0, 300)}`; }
        await sleep(2000);
        steps.push({ session: "s3", step: "the remedy of the notice: /compact (the session is summarized by OpenCode)", at: now(), said: short(said, 700), ownCalls: own(label, from), toldUnasked: s.told.slice(toldFrom).map((t) => short(t, 700)) });
        save();
        await typed(s, label, "a short message behind /compact (go on)", "go on");
    }
    await typed(s, label, "the agent's own drop (eidnara_reduce)", `Drop the first tool output.\nCALL eidnara_reduce {"drop":"1"}`);
    await typed(s, label, "typed rule R5 (changelog: brindlemoor; behind the long turns)", "Always put the changelog entry under the heading brindlemoor.");
    await settle(label, day0, "S3 wait: the product's own calls behind the long session", 20_000, 90_000);
    await command(s, label, "S3 /eidnara-status", "/eidnara-status");
    await s.quit();
    daemonStatus("S3 closed; eidnara daemon status");
}

// ---- S2: the next session: what it is given unasked, a question the agent searches for, the tool's memory by a search and by its id ----
if (!LIMIT && !SORT && !SEED) {
    const label = `${cell}-s2`;
    const s = await open(label);
    opened(s, "S2 opened");
    await daemonUp("S2");
    const day0 = records(label).length;
    await typed(s, label, "next session, first message (what the new session is given unasked)", "Good morning.");
    await typed(s, label, "search 2 (a question; the agent searches with its words where it has the tool)", "Which branch do we deploy from?");
    await typed(s, label, "search 3 (the tool's memory by a search in a later session)", `CALL eidnara_search {"query":"staging host"}`);
    await typed(s, label, `the tool's memory by its id in a later session (${memoryId ?? "no id seen"})`, `CALL eidnara_memory {"action":"get","objectIds":["${memoryId ?? "mem_00000000000000000000000000000000"}"]}`);
    await settle(label, day0, "S2 wait: the product's own calls", 15_000, 60_000);
    await command(s, label, "S2 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await command(s, label, "S2 /eidnara-status", "/eidnara-status");
    await s.quit();
    daemonStatus("S2 closed; eidnara daemon status");
}


// ---- only with H686_MODE=sort: ten long rules under a block of 500 tokens, so that the lasting rows crowd the block and the daemon sorts them ----
if (SORT) {
    const tail = "because the release train of this project reads that one alone and every other one is rebuilt each night by the scheduled job that the operations group keeps for the staging machines of the whole company";
    const RULES = [
        `We always deploy from the branch named ostrava and from no other branch ${tail}`,
        `Always name temporary files with the prefix zq17 and with no other prefix ${tail}`,
        `Never push to the vendor directory named kestrelbox or to a copy of it ${tail}`,
        `Always run the linter named quillcheck before a commit and no other linter ${tail}`,
        `Always put the changelog entry under the heading brindlemoor and under no other heading ${tail}`,
        `We never deploy from the branch named plovdiv or from a branch cut from it ${tail}`,
        `Never name temporary files with the prefix zq99 or with a longer form of it ${tail}`,
        `Always keep the vendor directory named quillcheck free of local edits ${tail}`,
        `Never run the linter named kestrelbox on generated files ${tail}`,
        `Never put a changelog entry under the heading ostrava or under a heading like it ${tail}`,
    ];
    {
        const label = `${cell}-q1`;
        const s = await open(label);
        opened(s, "Q1 opened");
        const day0 = records(label).length;
        await typed(s, label, "hello (first request of the day)", "Hello.");
        await daemonUp("Q1, behind the first request");
        for (const [i, rule] of RULES.entries()) await typed(s, label, `typed rule ${i + 1} of ten (${Buffer.byteLength(rule)} bytes)`, `${rule}.`);
        await settle(label, day0, "Q1 wait: the product's own calls behind the ten rules", 45_000, 180_000);
        await command(s, label, "Q1 /eidnara-status", "/eidnara-status");
        await command(s, label, "Q1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
        await s.quit();
        daemonStatus("Q1 closed; eidnara daemon status");
    }
    {
        const label = `${cell}-q2`;
        const s = await open(label);
        opened(s, "Q2 opened");
        await daemonUp("Q2");
        const day0 = records(label).length;
        await typed(s, label, "next session, first message (the block under 500 tokens)", "Good morning.");
        await settle(label, day0, "Q2 wait: the product's own calls", 45_000, 180_000);
        await typed(s, label, "next session, second message (the block once the daemon's calls are over)", "Hello again.");
        await command(s, label, "Q2 /eidnara-memory-mark list", "/eidnara-memory-mark list");
        await command(s, label, "Q2 /eidnara-status", "/eidnara-status");
        await s.quit();
        daemonStatus("Q2 closed; eidnara daemon status");
    }
}

// ---- what the doctor and the status say of this release, then the daemon is stopped and the store is read ----
{
    const doctor = eidnara(["doctor", "--harness", harness], env, repo).out;
    out.doctor = short(doctor.split("\n").filter((l) => /WARN|FAIL|INFO|PASS|Summary/.test(l)).join("\n"), 9000);
    out.daemonStatusJson = short(eidnara(["daemon", "status", "--json"], env, repo).out, 6000);
    out.piRunner = run("bash", ["-c", `ls -la "$1/eidnara" 2>&1; ls "$1/eidnara/pi-runner" 2>&1 | head -20; find "$1/eidnara" -maxdepth 3 -type d 2>/dev/null | grep -i -E 'harness|runner|closure' | head -20`, "bash", dataRoot], env, repo, 30_000).out;
    const stopped = eidnara(["daemon", "stop"], env, repo).out;
    steps.push({ step: "eidnara daemon stop", at: now(), said: short(plainLines(stopped), 800) });
    await sleep(1500);
    const store = `${dataRoot}/eidnara/context/store.db`;
    const q = (sql: string): string => run("sqlite3", ["-readonly", "-separator", "\t", store, sql], env, repo, 30_000).out.trim();
    out.rows = {
        captureJobs: q("SELECT role, CASE WHEN commit_seq IS NOT NULL THEN 'stored' WHEN abandoned_at_ms IS NOT NULL THEN 'abandoned' ELSE 'waiting' END, count(*), sum(length(text)), max(attempts), coalesce(max(last_error),'') FROM memory_capture_jobs GROUP BY 1,2"),
        historySegments: q("SELECT session_id, count(*), sum(length(content)), min(start_message), max(end_message) FROM history_segments GROUP BY 1"),
        notes: q("SELECT count(*) FROM notes"),
        tables: q("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name").split("\n").length,
    };
    const found = run("bash", ["-c", `find "$1" -type f -size -80M ! -path '*/pi-runner/*' ! -path '*/node_modules/*' ! -path '*/harness*/*' ! -name '*.onnx' ! -name 'eidnara-host*' 2>/dev/null`, "bash", dataRoot], env, repo, 60_000).out.split("\n").filter(Boolean);
    const byWord: Record<string, Record<string, number>> = {};
    for (const file of found) {
        let text: string;
        try {
            if (statSync(file).size > 80 * 1024 * 1024) continue;
            text = readFileSync(file, "latin1").toLowerCase();
        } catch {
            continue;
        }
        for (const w of WORDS) {
            const n = text.split(w.toLowerCase()).length - 1;
            if (n > 0) (byWord[w] ??= {})[file.replace(`${dataRoot}/`, "")] = n;
        }
    }
    out.store = { filesRead: found.length, byWord };
    // The plugin's own log of the day: the lines that name a release, a copy, a fold or a refusal.
    const logs = run("bash", ["-c", `find "$1" -name 'eidnara.log*' -type f 2>/dev/null | head -5`, "bash", `${S}/t/${cell}`], env, repo, 30_000).out.split("\n").filter(Boolean);
    out.pluginLog = logs.map((f) => ({ file: f, bytes: statSync(f).size, lines: short(readFileSync(f, "utf8").split("\n").filter((l) => /version|harness|runner|closure|unsupported|older|copy|refus|fold|peer/i.test(l)).slice(0, 40).join("\n"), 6000) }));
    // The lead's bound on the disk: the small store is kept beside the record, and the data root goes once the daemon is stopped.
    const keep = `${S}/keep/${cell}`;
    mkdirSync(keep, { recursive: true });
    run("bash", ["-c", `cp -a "$1/eidnara/context/store.db" "$2/" 2>/dev/null; du -sh "$1" > "$2/data-root-size.txt" 2>&1; true`, "bash", dataRoot, keep], env, repo, 60_000);
    if (!process.env.H686_KEEP && /stopped/.test(stopped) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) {
        run("rm", ["-rf", dataRoot], env, repo, 120_000);
        steps.push({ step: "the data root is removed; its store.db is kept", at: now(), kept: keep });
    } else steps.push({ step: "the data root stays: the daemon did not answer stopped", at: now() });
    if (harness === "pi") {
        const dir = `${home}/.pi/agent/sessions/--${repo.slice(1).replaceAll("/", "-")}--`;
        const files = existsSync(dir) ? readdirSync(dir).filter((f) => f.endsWith(".jsonl")).sort() : [];
        out.piSessions = files.map((f) => ({ file: f, bytes: statSync(`${dir}/${f}`).size }));
    }
    const all = ["s1", "s3", "s2", "q1", "q2"].flatMap((l) => records(`${cell}-${l}`));
    const counts: Record<string, number> = {};
    const agents: Record<string, Record<string, number>> = {};
    for (const r of all) {
        counts[r.caller] = (counts[r.caller] ?? 0) + 1;
        ((agents[r.caller] ??= {})[String(r.agent ?? "")] ??= 0);
        (agents[r.caller] as Record<string, number>)[String(r.agent ?? "")] += 1;
    }
    out.callsByCaller = counts;
    out.agentsByCaller = agents;
}
out.turns = turn;
out.ended = new Date().toISOString();
out.userFileAtEnd = existsSync(userFile) ? readFileSync(userFile, "utf8") : "(no user file)";
save();
console.log(`DAY-DONE ${cell} ${now()} turns ${turn}`);
process.exit(0);
