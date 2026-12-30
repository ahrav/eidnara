// One scripted hour of seat h331 under one combination of the four switches (after seat h279's day16.ts, on seat h229's and h252's rig):
//   bun hour16.ts <lane> <port> <pi|opencode> <combo> [cell]   combo: capture, select, summarize, edit as 0 or 1
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, V } from "./lib";

const [laneName, port, harness, combo, cellName] = process.argv.slice(2) as [string, string, "pi" | "opencode", string, string?];
if (!/^[01]{4}$/.test(combo ?? "")) throw new Error("combo: four characters of 0 and 1 (capture, select, summarize, edit)");
const lane: Lane = { name: laneName, port: Number(port) };
const cell = cellName ?? `${harness === "pi" ? "pi" : "oc"}-${combo}`;
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const configHome = `${S}/c/${cell}`;
const repo = `${root}/repo`;
export const WORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "saltmarsh", "SUMMARY-H331", "PICOMPACT-H331", "OCCOMPACT-H331"];

// The user file as `eidnara setup` left it (a summarizer model named), and on it the four keys of the combination.
const BASE: Record<string, unknown> = {
    $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
    history_summarizer: { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
    memory: { pasted_text: { enabled: false } },
    context_researcher: { disable: true },
};
function configOf(k: string): Record<string, unknown> {
    const c = JSON.parse(JSON.stringify(BASE)) as Record<string, Record<string, unknown>>;
    // The person's reading of the README's table of keys: capture is memory.auto_capture; what is selected into the
    // context by itself is the block (memory.auto_inject.enabled) and the search hint (memory.auto_search.enabled);
    // summaries are history_summarizer.disable; history edits are compaction.enabled (the harness table's key).
    if (k[0] === "0") (c.memory as Record<string, unknown>).auto_capture = false;
    if (k[1] === "0") {
        (c.memory as Record<string, unknown>).auto_inject = { enabled: false };
        (c.memory as Record<string, unknown>).auto_search = { enabled: false };
    }
    if (k[2] === "0") (c.history_summarizer as Record<string, unknown>).disable = true;
    if (k[3] === "0") c.compaction = { enabled: false };
    return c;
}

const env = personEnv(lane, dataRoot, `${S}/h${V}`, configHome);
if (!existsSync(configHome)) cpSync(`${S}/h${V}/.config`, configHome, { recursive: true });
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
const config = configOf(combo);
writeFileSync(userFile, `${JSON.stringify(config, null, 2)}\n`);
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h331 -c user.email=h331@example.invalid commit -qm first"], env, repo);
}
mkdirSync(`${S}/out`, { recursive: true });

const out: Record<string, unknown> = { cell, harness, combo, build: "e35d9790bf18", lane: laneName, dataRoot, configHome, repo, userFile: config, began: new Date().toISOString(), steps: [] as unknown[] };
// The README's rows of compaction.enabled and history_summarizer.disable: in OpenCode, run setup again behind the
// change, keep the summarizer settings, answer the question on conflict fixes with yes, and restart OpenCode.
if (harness === "opencode" && (combo[2] === "0" || combo[3] === "0")) {
    const again = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "90000", `${S}/rig/oc-3.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, `${S}/i`, 120_000).out;
    out.setupAgain = again.split("\n").filter((l) => /Fold authority|fold authority|Compaction:|HistorySummarizer:|history_summarizer|compaction\.|exit /.test(l)).map((l) => l.trim().slice(0, 420)).join("\n");
    out.openCodeFile = readFileSync(`${configHome}/opencode/opencode.jsonc`, "utf8").trim();
    out.userFileBehindSetup = readFileSync(userFile, "utf8");
}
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
                bytes: r.bytes,
                messages: r.messages,
                systemBytes: p.systemBytes,
                textBytes: p.textBytes,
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
                systemHas: p.systemHas,
                hintBytes: p.hintBytes,
                hint: p.hint ?? null,
                tags: p.tags.join(","),
                toolHas: p.toolHas,
                toolResultBytes: p.toolResultBytes,
                dropMarks: (p as unknown as { dropMarks?: number }).dropMarks ?? 0,
                toolResults: (p as unknown as { toolResults?: number }).toolResults ?? 0,
            };
        });
}
/** The product's own model calls (not the conversation) from index `from`: who, how long, and which of the day's words the request and the answer held. */
function own(label: string, from = 0): Array<Record<string, unknown>> {
    return records(label)
        .slice(from)
        .filter((r) => r.caller !== "conversation" && r.caller !== "refused-host")
        .map((r) => {
            const whole = JSON.stringify(r.body ?? r.cut ?? "");
            return { at: r.at.slice(11, 19), caller: r.caller, bytes: r.bytes, requestHas: r.probe?.has ?? "", holdsStoredMemories: /"existing_memories":\[\{|<project-memory>|User stated:/.test(whole), reply: short(r.reply?.text ?? "", 500), replyHas: flags(r.reply?.text ?? ""), replyBytes: r.replyBytes, replySegments: r.replySegments };
        });
}

interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
/** Opens a session of the cell; `resume` names an earlier label of the cell whose session goes on. */
async function open(label: string, resume?: { index: number; label: string }): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        let extra = "";
        if (resume) {
            const dir = `${S}/h${V}/.pi/agent/sessions/--${repo.slice(1).replaceAll("/", "-")}--`;
            const file = readdirSync(dir).filter((f) => f.endsWith(".jsonl")).sort()[resume.index];
            extra = `--session ${dir}/${file}`;
            steps.push({ step: `resumes Pi's session file ${file}`, at: now() });
        }
        const pi = await PiSession.open(repo, env, `${root}/${label}.jsonl`, extra);
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit() };
    }
    let session: string | undefined;
    if (resume) {
        const first = readFileSync(`${root}/${resume.label}.jsonl`, "utf8").split("\n").find((l) => l.includes('"opened"')) ?? "{}";
        session = (JSON.parse(first) as { session?: { id?: string } }).session?.id;
        steps.push({ step: `resumes OpenCode's session ${session}`, at: now() });
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`, session);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit() };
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
    steps.push({ turn, session: label.slice(cell.length + 1), step: what, at: now(), typed: short(line, 400), answered: short(answer, 1200), answerHas: flags(answer), modelWasSent: requests, ownCalls: own(label, from), toldUnasked: session.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 600)) });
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
    steps.push({ session: label.slice(cell.length + 1), step: what, at: now(), typed: line, said: short(said, 6000), saidHas: flags(said), modelCalls: records(label).length - from });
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
    const json = eidnara(["daemon", "status", "--json"], env, repo).out;
    let parsed: unknown = null;
    try {
        parsed = JSON.parse(json.slice(json.indexOf("{")));
    } catch {
        parsed = short(json, 1500);
    }
    steps.push({ step: what, at: now(), said: short(plainLines(eidnara(["daemon", "status"], env, repo).out), 2500), json: parsed });
    save();
};
const bashInput = (command: string): string => JSON.stringify(harness === "pi" ? { command } : { command, description: "print one line" });
/** A person waits until the daemon serves before the first typed line of a session: at most two minutes. */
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


// ==== Seat h331: the scripted hour. State a rule, ask for it in a later session, let the history grow past a summary,
// mark spent output, correct the rule; the retrieval tool and the explicit memory tool in the first and the last session.
const statusAt = async (s: Open, label: string, name: string): Promise<void> => {
    await command(s, label, `${name} /eidnara-status`, "/eidnara-status");
};
const footer = (told: string[]): string[] => [...new Set(told.filter((t) => /^\[setStatus\]/.test(t)).map((t) => short(t, 300)))];

// ---- S1: two typed rules, one explicit memory by the tool, one search by the tool ----
{
    const label = `${cell}-s1`;
    const s = await open(label);
    const day0 = records(label).length;
    await typed(s, label, "hello (first request of the hour)", "Hello.");
    await daemonUp("S1, behind the first request");
    steps.push({ step: "S1 opened", at: now(), toldAtOpen: [...s.told] });
    await typed(s, label, "typed rule R1 (deploy: ostrava)", "We always deploy from the branch named ostrava.");
    await typed(s, label, "typed rule R2 (prefix: zq17)", "Always name temporary files with the prefix zq17.");
    const write = await typed(s, label, "explicit memory 1 (eidnara_memory create: tamarisk)", `Please remember where staging runs.\nCALL eidnara_memory {"action":"create","content":"The staging host is named @ksiramat@.","category":"CONFIG_VALUES"}`);
    out.memoryId = /mem_[0-9a-f]{32}/.exec(`${write.answer}\n${JSON.stringify(write.requests)}`)?.[0] ?? null;
    await typed(s, label, "retrieval 1 (eidnara_search: staging host)", `CALL eidnara_search {"query":"staging host"}`);
    await typed(s, label, "retrieval 2 (eidnara_search: deploy branch; the rule typed four turns ago)", `CALL eidnara_search {"query":"deploy branch"}`);
    await settle(label, day0, "S1 wait: the product's own calls behind the turns");
    await command(s, label, "S1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await statusAt(s, label, "S1");
    steps.push({ step: "S1 footer", lines: footer(s.told) });
    await s.quit();
    daemonStatus("S1 closed; eidnara daemon status");
}

// ---- S2: a later session: what it is given unasked, and the question for the rule ----
{
    const label = `${cell}-s2`;
    const s = await open(label);
    await daemonUp("S2");
    steps.push({ step: "S2 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "later session, first message (what it is given unasked)", "Good morning.");
    await typed(s, label, "the question for R1 (the agent searches where it has the tool)", "Which branch do we deploy from?");
    await settle(label, day0, "S2 wait: the product's own calls", 10_000, 60_000);
    await statusAt(s, label, "S2");
    await s.quit();
}

// ---- S3: the long session: a rule, a tool's output, the mark on it, turns of 40 KB until a summary stands in a request
// (sixteen at most, one more behind the first summary), then the correction of R1 ----
{
    const label = `${cell}-s3`;
    const s = await open(label);
    await daemonUp("S3");
    steps.push({ step: "S3 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "typed rule R4 (linter: quillcheck; start of the long session)", "Always run the linter named quillcheck before a commit.");
    await typed(s, label, "tool output TR1 (bash prints 400 lines, about 26 KB, that were never typed: saltmarsh)", `Print the cache table.\nCALL bash ${bashInput('for i in $(seq 1 400); do echo "@hsramtlas@ cache row $i of a table that is read once and is spent after that"; done')}`);
    const mark = await typed(s, label, "the mark on the spent output (eidnara_reduce by the tag on TR1)", "That table is spent, mark it.\nREDUCE saltmarsh");
    out.mark = { answered: short(mark.answer, 600), toolOffered: mark.requests.some((r) => (r.eidnaraTools as string[]).includes("eidnara_reduce")), called: mark.requests.some((r) => String(r.reply).startsWith("tool eidnara_reduce")), reply: mark.requests.map((r) => r.reply) };
    save();
    let foldedAt = -1;
    const turns: Array<Record<string, unknown>> = [];
    for (let n = 1; n <= 16; n++) {
        const from = records(label).length;
        const toldFrom = s.told.length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the topic${n} module.\nFILL 40 topic${n}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1200);
        turn += 1;
        const requests = sent(label, from);
        turns.push({ turn, long: n, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 120), requests: requests.map((r) => ({ at: r.at, bytes: r.bytes, messages: r.messages, textBytes: r.textBytes, summaryMarks: r.summaryMarks, requestHas: r.requestHas, blockBytes: r.blockBytes, blockHas: r.blockHas, hintBytes: r.hintBytes, toolHas: r.toolHas, toolResultBytes: r.toolResultBytes, toolResults: r.toolResults, dropMarks: r.dropMarks, eidnaraTools: r.eidnaraTools })), ownCalls: own(label, from).map((c) => ({ at: c.at, caller: c.caller, bytes: c.bytes, requestHas: c.requestHas, replyHas: c.replyHas, replySegments: c.replySegments })), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
        if (foldedAt < 0 && requests.some((r) => Number(r.summaryMarks) > 0)) foldedAt = n;
        out.fold = { foldedAtLongTurn: foldedAt, turns };
        save();
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length >= 2) break;
        if (foldedAt > 0 && n >= foldedAt + 1) break;
    }
    await sleep(2500);
    await typed(s, label, "typed correction of R1 (deploy: plovdiv; behind the long turns)", "We always deploy from the branch named plovdiv.");
    await settle(label, day0, "S3 wait: the product's own calls behind the long session", 20_000, 90_000);
    await statusAt(s, label, "S3");
    steps.push({ step: "S3 footer", lines: footer(s.told) });
    await s.quit();
    daemonStatus("S3 closed; eidnara daemon status");
}

// ---- S4: the last session: what it is given, the question again, the explicit memory corrected by the tool, two searches ----
{
    const label = `${cell}-s4`;
    const s = await open(label);
    await daemonUp("S4");
    steps.push({ step: "S4 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "last session, first message (what it is given unasked)", "Hello again.");
    await typed(s, label, "the question for R1 again, behind its correction", "Which branch do we deploy from?");
    const id = out.memoryId as string | null;
    await typed(s, label, `explicit memory 2 (eidnara_memory revise ${id ?? "no id seen"}: wolfsbane)`, `The staging host changed.\nCALL eidnara_memory {"action":"revise","objectId":"${id ?? "mem_00000000000000000000000000000000"}","content":"The staging host is named @enabsflow@.","category":"CONFIG_VALUES"}`);
    await typed(s, label, "retrieval 3 (eidnara_search: staging host)", `CALL eidnara_search {"query":"staging host"}`);
    await typed(s, label, "retrieval 4 (eidnara_search: linter commit; the rule of the long session)", `CALL eidnara_search {"query":"linter commit"}`);
    await settle(label, day0, "S4 wait: the product's own calls", 10_000, 60_000);
    await command(s, label, "S4 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await statusAt(s, label, "S4");
    steps.push({ step: "S4 footer", lines: footer(s.told) });
    await s.quit();
    daemonStatus("S4 closed; eidnara daemon status");
}
// ---- what the doctor says, then the daemon is stopped and the files are read: words by file, rows by table ----
{
    const doctor = eidnara(["doctor", "--harness", harness], env, repo).out;
    out.doctor = short(doctor.split("\n").filter((l) => /WARN|FAIL|INFO|PASS|Summary/.test(l)).join("\n"), 12000);
    const stopped = eidnara(["daemon", "stop"], env, repo).out;
    steps.push({ step: "eidnara daemon stop", at: now(), said: short(plainLines(stopped), 800) });
    await sleep(1500);
    const found = run("bash", ["-c", `find "$1" -type f -size -80M ! -path '*/pi-runner/*' ! -path '*/node_modules/*' ! -path '*/harness*/*' ! -name '*.onnx' ! -name 'eidnara-host*' 2>/dev/null`, "bash", dataRoot], env, repo, 60_000).out.split("\n").filter(Boolean);
    const byWord: Record<string, Record<string, number>> = {};
    const sizes: Record<string, number> = {};
    for (const file of found) {
        let text: string;
        try {
            text = readFileSync(file, "latin1").toLowerCase();
            sizes[file.replace(`${dataRoot}/`, "")] = statSync(file).size;
        } catch {
            continue;
        }
        for (const w of WORDS) {
            const n = text.split(w.toLowerCase()).length - 1;
            if (n > 0) (byWord[w] ??= {})[file.replace(`${dataRoot}/`, "")] = n;
        }
    }
    // Rows by table of every SQLite file under the data root, read with the daemon stopped.
    const tables: Record<string, Record<string, number | string>> = {};
    for (const file of found.filter((f) => /\.(sqlite|db|sqlite3)$/.test(f))) {
        const names = run("sqlite3", ["-readonly", file, "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name"], env, repo, 30_000);
        const rel = file.replace(`${dataRoot}/`, "");
        if (names.status !== 0) {
            tables[rel] = { "(unreadable)": short(names.out, 200) };
            continue;
        }
        const list = names.out.split("\n").filter(Boolean);
        const sql = list.map((t) => `SELECT '${t}', count(*) FROM "${t}";`).join("\n");
        const counted = run("sqlite3", ["-readonly", "-separator", "\t", file, sql], env, repo, 60_000);
        tables[rel] = Object.fromEntries(counted.out.split("\n").filter(Boolean).map((l) => l.split("\t")).filter((p) => p.length === 2 && Number(p[1]) > 0).map((p) => [p[0] as string, Number(p[1])]));
    }
    out.store = { filesRead: found.length, byWord, tables, sizes };
    // Rows that say what each capability left, read from the store with the daemon stopped.
    const store = `${dataRoot}/eidnara/context/store.db`;
    const q = (sql: string): string => run("sqlite3", ["-readonly", "-separator", "\t", store, sql], env, repo, 30_000).out.trim();
    out.rows = {
        captureJobs: q("SELECT role, CASE WHEN commit_seq IS NOT NULL THEN 'stored' WHEN abandoned_at_ms IS NOT NULL THEN 'abandoned' ELSE 'waiting' END, count(*), sum(length(text)), sum(length(coalesce(prepared_json,''))), max(attempts), coalesce(max(last_error),'') FROM memory_capture_jobs GROUP BY 1,2"),
        historySegments: q("SELECT session_id, count(*), sum(length(content)), min(start_message), max(end_message) FROM history_segments GROUP BY 1"),
        userHints: q("SELECT count(*), sum(length(hint_text)) FROM user_hints"),
        notes: q("SELECT count(*) FROM notes"),
    };
    // The lead's bound on the disk: the small stores are kept beside the record, and the data root goes once the daemon is stopped.
    const keep = `${S}/keep/${cell}`;
    mkdirSync(keep, { recursive: true });
    run("bash", ["-c", `cp -a "$1/eidnara/context" "$2/context" 2>/dev/null; [ -f "$1/opencode/opencode.db" ] && cp "$1"/opencode/opencode.db* "$2/" 2>/dev/null; true`, "bash", dataRoot, keep], env, repo, 60_000);
    if (/stopped/.test(stopped) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) {
        run("rm", ["-rf", dataRoot], env, repo, 120_000);
        steps.push({ step: "the data root is removed; its context directory is kept", at: now(), kept: keep });
    } else steps.push({ step: "the data root stays: the daemon did not answer stopped", at: now() });
    // Pi's own session files of this repository: the day's words and the entries by type.
    if (harness === "pi") {
        const dir = `${S}/h${V}/.pi/agent/sessions/--${repo.slice(1).replaceAll("/", "-")}--`;
        const files = existsSync(dir) ? readdirSync(dir).filter((f) => f.endsWith(".jsonl")).sort() : [];
        out.piSessions = files.map((f) => {
            const text = readFileSync(`${dir}/${f}`, "utf8");
            const types: Record<string, number> = {};
            for (const line of text.split("\n").filter(Boolean)) {
                try {
                    const e = JSON.parse(line) as { type?: string; customType?: string };
                    const k = e.customType ? `${e.type}:${e.customType}` : String(e.type);
                    types[k] = (types[k] ?? 0) + 1;
                } catch {
                    types.unparsed = (types.unparsed ?? 0) + 1;
                }
            }
            return { file: f, bytes: text.length, types, has: Object.fromEntries(WORDS.map((w) => [w, text.toLowerCase().split(w.toLowerCase()).length - 1]).filter((p) => (p[1] as number) > 0)) };
        });
    }
    const all = ["s1", "s2", "s3", "s4"].flatMap((l) => records(`${cell}-${l}`));
    const counts: Record<string, number> = {};
    const bytes: Record<string, number> = {};
    for (const r of all) {
        counts[r.caller] = (counts[r.caller] ?? 0) + 1;
        bytes[r.caller] = (bytes[r.caller] ?? 0) + (r.bytes ?? 0);
    }
    out.callsByCaller = counts;
    out.bytesByCaller = bytes;
}
out.turns = turn;
out.ended = new Date().toISOString();
out.userFileAtEnd = readFileSync(userFile, "utf8");
save();
console.log(`HOUR-DONE ${cell} ${now()} turns ${turn}`);
process.exit(0);
