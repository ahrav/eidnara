// Seat h331: one switch turned while a session is open: H331_TO=<combo> bun flip16.ts <lane> <port> <pi|opencode> <from combo> <cell>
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


// ==== Seat h331: one switch is turned while a session is open. H331_TO names the combination the user file is changed to.
// Phase A: a session under the first file. Phase B: the file is changed, the session stays open. Phase C: the harness is
// started anew, the daemon runs on. Phase D: `eidnara daemon restart`, then the harness once more.
const to = process.env.H331_TO as string;
if (!/^[01]{4}$/.test(to ?? "")) throw new Error("H331_TO: four characters of 0 and 1");
out.to = to;
const look = async (s: Open, label: string, name: string): Promise<void> => {
    await command(s, label, `${name} /eidnara-status`, "/eidnara-status");
    await command(s, label, `${name} /eidnara-memory-mark list`, "/eidnara-memory-mark list");
    steps.push({ step: `${name} footer`, lines: [...new Set(s.told.filter((t) => /^\[setStatus\]/.test(t)).map((t) => short(t, 300)))].slice(-6) });
};
{
    const label = `${cell}-s1`;
    const s = await open(label);
    const day0 = records(label).length;
    await typed(s, label, "A hello (first request)", "Hello.");
    await daemonUp("S1, behind the first request");
    steps.push({ step: "S1 opened", at: now(), toldAtOpen: [...s.told] });
    await typed(s, label, "A typed rule R1 (deploy: ostrava)", "We always deploy from the branch named ostrava.");
    await typed(s, label, "A a turn behind R1", "Good.");
    await settle(label, day0, "A wait: the product's own calls", 12_000, 60_000);
    await look(s, label, "A");
    // The person changes her file while the session is open.
    writeFileSync(userFile, `${JSON.stringify(configOf(to), null, 2)}\n`);
    steps.push({ step: `the user file is changed from ${combo} to ${to}; the session stays open`, at: now(), file: configOf(to) });
    save();
    await sleep(4000);
    const dayB = records(label).length;
    await typed(s, label, "B typed rule R2 (prefix: zq17; the open session behind the change)", "Always name temporary files with the prefix zq17.");
    await typed(s, label, "B a turn behind R2", "Good.");
    await settle(label, dayB, "B wait: the product's own calls", 12_000, 60_000);
    await look(s, label, "B");
    await s.quit();
}
// The README's rows of compaction.enabled and history_summarizer.disable, for OpenCode: setup again behind the change.
if (harness === "opencode" && (combo[2] !== to[2] || combo[3] !== to[3])) {
    const again = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "90000", `${S}/rig/oc-3.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, `${S}/i`, 120_000).out;
    out.setupBehindChange = again.split("\n").filter((l) => /Fold authority|fold authority|Compaction:|HistorySummarizer:|history_summarizer|compaction\.|exit /.test(l)).map((l) => l.trim().slice(0, 420)).join("\n");
    out.openCodeFileBehindChange = readFileSync(`${configHome}/opencode/opencode.jsonc`, "utf8").trim();
    steps.push({ step: "eidnara setup --harness opencode behind the change (the README's step)", at: now() });
}
{
    const label = `${cell}-s2`;
    const s = await open(label);
    await daemonUp("S2");
    steps.push({ step: "S2 opened (the harness started anew; the daemon runs on)", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "C first message of a new session", "Good morning.");
    await typed(s, label, "C typed rule R3 (vendor: kestrelbox)", "Never push to the vendor directory named kestrelbox.");
    await typed(s, label, "C a turn behind R3", "Good.");
    await settle(label, day0, "C wait: the product's own calls", 12_000, 60_000);
    await look(s, label, "C");
    await s.quit();
}
{
    const said = eidnara(["daemon", "restart"], env, repo).out;
    steps.push({ step: "eidnara daemon restart", at: now(), said: short(plainLines(said), 1200) });
    await sleep(3000);
    const label = `${cell}-s3`;
    const s = await open(label);
    await daemonUp("S3");
    steps.push({ step: "S3 opened (behind eidnara daemon restart)", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "D first message of a new session", "Hello again.");
    await typed(s, label, "D typed rule R4 (linter: quillcheck)", "Always run the linter named quillcheck before a commit.");
    await typed(s, label, "D a turn behind R4", "Good.");
    await settle(label, day0, "D wait: the product's own calls", 12_000, 60_000);
    await look(s, label, "D");
    await s.quit();
}
{
    const doctor = eidnara(["doctor", "--harness", harness], env, repo).out;
    out.doctor = short(doctor.split("\n").filter((l) => l.trim().length > 1).join("\n"), 12000);
    const stopped = eidnara(["daemon", "stop"], env, repo).out;
    steps.push({ step: "eidnara daemon stop", at: now(), said: short(plainLines(stopped), 800) });
    await sleep(1500);
    const store = `${dataRoot}/eidnara/context/store.db`;
    const q = (sql: string): string => run("sqlite3", ["-readonly", "-separator", "\t", store, sql], env, repo, 30_000).out.trim();
    out.rows = { captureJobs: q("SELECT role, CASE WHEN commit_seq IS NOT NULL THEN 'stored' WHEN abandoned_at_ms IS NOT NULL THEN 'abandoned' ELSE 'waiting' END, count(*), sum(length(text)) FROM memory_capture_jobs GROUP BY 1,2") };
    const all = ["s1", "s2", "s3"].flatMap((l) => records(`${cell}-${l}`));
    const counts: Record<string, number> = {};
    for (const r of all) counts[r.caller] = (counts[r.caller] ?? 0) + 1;
    out.callsByCaller = counts;
    if (/stopped/.test(stopped) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) run("rm", ["-rf", dataRoot], env, repo, 120_000);
}
out.ended = new Date().toISOString();
save();
console.log(`FLIP-DONE ${cell} ${now()}`);
process.exit(0);
