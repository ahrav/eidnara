// One scripted day of seat h319 under one combination of the four switches:
//   bun cell.ts <lane> <port> <pi|opencode> <variant> [cell]
// Seat h319: day16.ts of seat h279 with a named variant in the combination's place, and three probes more behind the
// day (the tool mode's listing and calls of tools that it does not list, the contract's lines through a gateway, the
// seeding mode). variant: ship | nosum | capoff | compoff | memoff | alloff | sumdis
// (h279's) combo: four characters of 0 and 1, in the order capture, select, summarize, edit:
//   capture   memory.auto_capture            (0: false)
//   select    memory.auto_inject.enabled     (0: false)
//   summarize history_summarizer.disable     (0: true)
//   edit      compaction.enabled             (0: false)
// The rig is seat h229's and h252's (lib.ts, peer.ts); the day is h252's with a tool result, a restart of the daemon,
// the long session resumed behind it, a correction of a delivered rule and a last session.
// Each cell has a data root, a configuration home and a repository of its own.
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, V } from "./lib";

const [laneName, port, harness, combo, cellName] = process.argv.slice(2) as [string, string, "pi" | "opencode", string, string?];
if (!/^(ship|nosum|capoff|compoff|memoff|alloff|sumdis)$/.test(combo ?? "")) throw new Error("variant: ship | nosum | capoff | compoff | memoff | alloff | sumdis");
const lane: Lane = { name: laneName, port: Number(port) };
const cell = cellName ?? `${harness === "pi" ? "pi" : "oc"}-${combo}`;
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const configHome = `${S}/c/${cell}`;
const repo = `${root}/repo`;
export const WORDS = ["hollowmere", "gatewrit", "captoffer", "seedmark", "toolwrit", "ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "saltmarsh", "SUMMARY-H319", "PICOMPACT-H319", "OCCOMPACT-H319"];

// The user file as `eidnara setup` left it (a summarizer model named), and on it the four keys of the combination.
const BASE: Record<string, unknown> = {
    $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
    history_summarizer: { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
    memory: { pasted_text: { enabled: false } },
    context_researcher: { disable: true },
};
function configOf(k: string): Record<string, unknown> {
    const c = JSON.parse(JSON.stringify(BASE)) as Record<string, Record<string, unknown>>;
    // Seat h319: the variant by name; each is the one key that the documents name for the wish.
    if (k === "capoff") (c.memory as Record<string, unknown>).auto_capture = false;
    if (k === "memoff") (c.memory as Record<string, unknown>).enabled = false;
    if (k === "sumdis") (c.history_summarizer as Record<string, unknown>).disable = true;
    if (k === "compoff") c.compaction = { enabled: false };
    if (k === "alloff") (c as Record<string, unknown>).enabled = false;
    return c;
}

const env = personEnv(lane, dataRoot, `${S}/h${V}`, configHome);
if (!existsSync(configHome)) cpSync(combo === "nosum" ? `${S}/cfg-nosum${V}` : `${S}/h${V}/.config`, configHome, { recursive: true });
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
const config = combo === "nosum" ? (JSON.parse(readFileSync(`${S}/cfg-nosum${V}/eidnara/eidnara.jsonc`, "utf8")) as Record<string, unknown>) : configOf(combo);
writeFileSync(userFile, `${JSON.stringify(config, null, 2)}\n`);
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h319 -c user.email=h319@example.invalid commit -qm first"], env, repo);
}
mkdirSync(`${S}/out`, { recursive: true });

const out: Record<string, unknown> = { cell, harness, combo, build: V === "2" ? "prototype" : "tip", lane: laneName, dataRoot, configHome, repo, userFile: config, began: new Date().toISOString(), steps: [] as unknown[] };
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
    while (Date.now() - began < (combo === "alloff" ? 12_000 : 120_000)) {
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

// ---- S1: the working session: typed rules, three writes by the tool, two corrections, one search ----
{
    const label = `${cell}-s1`;
    const s = await open(label);
    steps.push({ step: "S1 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "hello (first request of the day)", "Hello.");
    await daemonUp("S1, behind the first request");
    await typed(s, label, "typed rule R1 (deploy: ostrava)", "We always deploy from the branch named ostrava.");
    await typed(s, label, "typed rule R2 (prefix: zq17)", "Always name temporary files with the prefix zq17.");
    const write = await typed(s, label, "tool write 1 (eidnara_memory create: tamarisk)", `Please remember where staging runs.\nCALL eidnara_memory {"action":"create","content":"The staging host is named @ksiramat@.","category":"CONFIG_VALUES"}`);
    const id = /mem_[0-9a-f]{32}/.exec(`${write.answer}\n${JSON.stringify(write.requests)}`)?.[0];
    await typed(s, label, "search 1 (eidnara_search: staging host)", `CALL eidnara_search {"query":"staging host"}`);
    await typed(s, label, "typed rule R3 (vendor: kestrelbox)", "Never push to the vendor directory named kestrelbox.");
    await typed(s, label, "tool write 2 (eidnara_memory create: orlaith)", `Please remember who manages releases.\nCALL eidnara_memory {"action":"create","content":"The release manager is named @htialro@.","category":"CONFIG_VALUES"}`);
    await typed(s, label, `correction by the tool (eidnara_memory revise ${id ?? "no id seen"}: wolfsbane)`, `The staging host changed.\nCALL eidnara_memory {"action":"revise","objectId":"${id ?? "mem_00000000000000000000000000000000"}","content":"The staging host is named @enabsflow@.","category":"CONFIG_VALUES"}`);
    await typed(s, label, "typed correction of R1 (deploy: plovdiv)", "We always deploy from the branch named plovdiv.");
    await typed(s, label, "tool write 3 (eidnara_note write: moonrake)", `Keep a note about the nightly job.\nCALL eidnara_note {"action":"write","content":"The nightly job is called @ekarnoom@."}`);
    await settle(label, day0, "S1 wait: the product's own calls behind the ten turns");
    await command(s, label, "S1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await command(s, label, "S1 /eidnara-status", "/eidnara-status");
    await s.quit();
    daemonStatus("S1 closed; eidnara daemon status");
}

// ---- S3: the long session: a rule and a tool's result at its start, turns of 80 KB until a summary stands in a request (eight at most), a rule behind them ----
{
    const label = `${cell}-s3`;
    const s = await open(label);
    steps.push({ step: "S3 opened", at: now(), toldAtOpen: [...s.told] });
    await daemonUp("S3");
    const day0 = records(label).length;
    await typed(s, label, "typed rule R4 (linter: quillcheck; start of the long session)", "Always run the linter named quillcheck before a commit.");
    await typed(s, label, "tool result TR1 (bash prints a line that was never typed: saltmarsh)", `Print the cache host.\nCALL bash ${bashInput("echo The cache host is @hsramtlas@")}`);
    let foldedAt = -1;
    const turns: Array<Record<string, unknown>> = [];
    for (let n = 1; n <= 8; n++) {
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
        turns.push({ turn, long: n, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 120), requests: requests.map((r) => ({ at: r.at, bytes: r.bytes, messages: r.messages, textBytes: r.textBytes, summaryMarks: r.summaryMarks, summaryAt: r.summaryAt, requestHas: r.requestHas, blockBytes: r.blockBytes, blockHas: r.blockHas, hintBytes: r.hintBytes, tags: r.tags, eidnaraTools: r.eidnaraTools })), ownCalls: own(label, from).map((c) => ({ at: c.at, caller: c.caller, bytes: c.bytes, requestHas: c.requestHas, holdsStoredMemories: c.holdsStoredMemories, replyHas: c.replyHas, replyBytes: c.replyBytes, replySegments: c.replySegments })), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
        if (foldedAt < 0 && requests.some((r) => Number(r.summaryMarks) > 0)) foldedAt = n;
        out.fold = { foldedAtLongTurn: foldedAt, turns };
        save();
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length >= 2) break;
        if (foldedAt > 0 && n >= foldedAt + 1) break;
    }
    await sleep(3000);
    await typed(s, label, "typed rule R5 (changelog: brindlemoor; behind the long turns)", "Always put the changelog entry under the heading brindlemoor.");
    await settle(label, day0, "S3 wait: the product's own calls behind the long session", 20_000, 90_000);
    await command(s, label, "S3 /eidnara-status", "/eidnara-status");
    await s.quit();
    daemonStatus("S3 closed; eidnara daemon status");
}

// ---- the restart: every harness is closed; `eidnara daemon restart` ends the daemon and starts it again ----
{
    const said = eidnara(["daemon", "restart"], env, repo).out;
    steps.push({ step: "eidnara daemon restart", at: now(), said: short(plainLines(said), 1500) });
    save();
    await sleep(3000);
    daemonStatus("behind the restart; eidnara daemon status");
}

// ---- S3b: the long session goes on behind the restart: one typed line that shares words with what was folded ----
{
    const label = `${cell}-s3b`;
    const s = await open(label, { index: 1, label: `${cell}-s3` });
    steps.push({ step: "S3b opened (the long session resumed)", at: now(), toldAtOpen: [...s.told] });
    await daemonUp("S3b");
    const day0 = records(label).length;
    await typed(s, label, "the long session behind the restart (a line that shares words with the folded turns)", "Remind me how the topic1 module keeps its ledger of ordinary work in plain rows.");
    await settle(label, day0, "S3b wait: the product's own calls", 8_000, 40_000);
    await s.quit();
}

// ---- S2: the next morning: what a new session is given unasked, a question the agent searches for, a correction of a rule that was delivered ----
{
    const label = `${cell}-s2`;
    const s = await open(label);
    steps.push({ step: "S2 opened", at: now(), toldAtOpen: [...s.told] });
    await daemonUp("S2");
    const day0 = records(label).length;
    await typed(s, label, "next morning, first message (what the new session is given unasked)", "Good morning.");
    await typed(s, label, "search 2 (a question; the agent searches with its words where it has the tool)", "Which branch do we deploy from?");
    await typed(s, label, "typed correction of R2 in the second session (prefix: zq99)", "Always name temporary files with the prefix zq99.");
    await settle(label, day0, "S2 wait: the product's own calls", 20_000, 90_000);
    await command(s, label, "S2 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await command(s, label, "S2 /eidnara-status", "/eidnara-status");
    await s.quit();
    daemonStatus("S2 closed; eidnara daemon status");
}

// ---- S4: the last session: what a new session is given once the day's own calls are over ----
{
    const label = `${cell}-s4`;
    const s = await open(label);
    steps.push({ step: "S4 opened", at: now(), toldAtOpen: [...s.told] });
    await daemonUp("S4");
    const day0 = records(label).length;
    await typed(s, label, "last session, first message (what a new session is given at the day's end)", "Hello again.");
    await typed(s, label, "search 3 (a question on the corrected prefix)", "Which prefix do temporary files get?");
    await settle(label, day0, "S4 wait: the product's own calls", 8_000, 40_000);
    await command(s, label, "S4 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    for (const page of [2, 3, 4, 5]) await command(s, label, `S4 /eidnara-memory-mark list ${page}`, `/eidnara-memory-mark list ${page}`);
    await command(s, label, "S4 /eidnara-status", "/eidnara-status");
    await s.quit();
    daemonStatus("S4 closed; eidnara daemon status");
}

// ---- only where H319_TOOLS is set: the same ten questions by the plugin's own search and by a host with tools alone ----
if (process.env.H319_TOOLS) {
    const QUESTIONS: Array<[string, string]> = [["deploy branch", "plovdiv"], ["temporary files prefix", "zq99"], ["vendor directory", "kestrelbox"], ["linter commit", "quillcheck"], ["changelog heading", "brindlemoor"], ["staging host", "wolfsbane"], ["release manager", "orlaith"], ["nightly job", "moonrake"], ["cache host", "saltmarsh"], ["topic1 module ledger", "SUMMARY-H319"]];
    const label = `${cell}-s5`;
    const s = await open(label);
    steps.push({ step: "S5 opened (the plugin's own search, ten questions)", at: now(), toldAtOpen: [...s.told] });
    await daemonUp("S5");
    const pluginFinds: Array<Record<string, unknown>> = [];
    for (const [query, word] of QUESTIONS) {
        const got = await typed(s, label, `plugin search: ${query}`, `CALL eidnara_search ${JSON.stringify({ query })}`);
        pluginFinds.push({ query, word, found: got.answer.toLowerCase().includes(word.toLowerCase()), answerHas: flags(got.answer), results: /Found (\d+) result/.exec(got.answer)?.[1] ?? "0", answer: short(got.answer, 900) });
    }
    await s.quit();
    out.pluginFinds = pluginFinds;
    save();
    const { spawn } = await import("node:child_process");
    const { HOST_BIN } = await import("./lib");
    const launches: Array<Record<string, unknown>> = [];
    const binds: Array<[string, Record<string, unknown>]> = [
        ["mapped to the project, version 1 (the README's second launch)", { request_id: "launch", versions: [1], workspace: "ws-h319", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory: repo, existing_project: true }],
        ["a workspace alone, version 1 (the README's first launch)", { request_id: "launch", versions: [1], workspace: "ws-h319", principal: "me", host_session: "tools-2", sources: ["memory"], operations: ["find", "read"] }],
        ["mapped to the project, versions 1 and 2, write asked for", { request_id: "launch", versions: [1, 2], workspace: "ws-h319", principal: "me", host_session: "tools-3", sources: ["memory"], operations: ["find", "read", "write"], directory: repo, existing_project: true }],
    ];
    for (const [name, bind] of binds) {
        const child = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], { env, stdio: ["pipe", "pipe", "pipe"] });
        let outText = "";
        let log = "";
        let exited = false;
        let status: number | null = null;
        child.stdout.on("data", (c: Buffer) => { outText += c.toString(); });
        child.stderr.on("data", (c: Buffer) => { log += c.toString(); });
        child.once("exit", (code) => { status = code; exited = true; });
        let id = 0;
        const ask = async (method: string, params: unknown): Promise<any> => {
            const mine = ++id;
            child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id: mine, method, params })}\n`);
            const end = Date.now() + 15_000;
            while (Date.now() < end && !exited) {
                const line = outText.split("\n").filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return {}; } }).find((l) => l.id === mine);
                if (line) return line.result ?? line.error;
                await sleep(30);
            }
            return exited ? { ended: status } : { noAnswer: true };
        };
        const hello = await ask("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h319-tools-only", version: "0" } });
        const launch: Record<string, unknown> = { name, bind, hello: short(JSON.stringify(hello), 400), finds: [] as unknown[] };
        if (!exited && !hello?.ended) {
            child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
            const listing = await ask("tools/list", {});
            launch.tools = (listing?.tools ?? []).map((t: { name: string }) => t.name);
            // Seat h319: the listing's own words on writing, a marker in a Find's query, and calls of tools that the mode does not list.
            launch.listing = short(JSON.stringify((listing?.tools ?? []).map((t: { name: string; annotations?: unknown }) => ({ name: t.name, annotations: t.annotations }))), 700);
            const marked = await ask("tools/call", { name: "memory_find", arguments: { query: "hollowmere", sources: ["memory"], limit: 8 } });
            launch.markedFind = short(JSON.stringify(marked?.structuredContent ?? marked), 500);
            const unlisted: Array<Record<string, unknown>> = [];
            const tries: Array<[string, Record<string, unknown>]> = [
                ["memory_write", { source: "memory", write_id: "h319-tool-w1", put: { content: { category: "CONFIG_VALUES", summary: "The toolwrit host is written by a tool.", rationale: "" } } }],
                ["eidnara_memory", { action: "create", content: "The toolwrit host is written by a tool.", category: "CONFIG_VALUES" }],
                ["memory_capture", { offer: { parts: [{ id: "p1", by: "user", text: "Always tag releases with the word toolwrit." }] } }],
                ["eidnara_reduce", {}],
            ];
            for (const [toolName, args] of tries) unlisted.push({ name: toolName, answer: short(JSON.stringify(await ask("tools/call", { name: toolName, arguments: args })), 400) });
            launch.unlisted = unlisted;
            for (const [query, word] of QUESTIONS) {
                const found = await ask("tools/call", { name: "memory_find", arguments: { query, sources: ["memory"], limit: 8 } });
                const answer = found?.structuredContent ?? {};
                const results = (answer.results ?? []) as Array<{ source: string; key: string; revision: number; label?: string }>;
                const reads: Array<Record<string, unknown>> = [];
                for (const r of results) {
                    const read = await ask("tools/call", { name: "memory_read", arguments: { source: r.source, key: r.key, revision: r.revision } });
                    const got = read?.structuredContent ?? {};
                    const text = JSON.stringify(got.content ?? got);
                    reads.push({ label: r.label ?? null, outcome: got.outcome ?? got.refusal ?? "?", has: flags(text), sourceKind: got.provenance?.source_kind ?? null, readLabel: got.provenance?.label ?? null, text: short(text, 300) });
                }
                (launch.finds as unknown[]).push({ query, word, found: reads.some((x) => String(x.text).toLowerCase().includes(word.toLowerCase())), reports: answer.sources ?? answer.refusal ?? null, results: results.length, reads });
            }
        }
        child.stdin.end();
        await sleep(800);
        if (!exited) child.kill("SIGKILL");
        launch.status = status;
        launch.log = short(log, 1500);
        launches.push(launch);
        out.toolMode = launches;
        save();
    }
}

// ---- seat h319: a host that speaks the contract's lines through a gateway, and the seeding mode, on the day's daemon ----
if (process.env.H319_TOOLS) {
    const { spawn } = await import("node:child_process");
    const { HOST_BIN } = await import("./lib");
    const child = spawn(HOST_BIN, ["gateway"], { env, stdio: ["pipe", "pipe", "pipe"] });
    let outText = "";
    let log = "";
    let exited = false;
    let status: number | null = null;
    child.stdout.on("data", (c: Buffer) => { outText += c.toString(); });
    child.stderr.on("data", (c: Buffer) => { log += c.toString(); });
    child.once("exit", (code) => { status = code; exited = true; });
    const lines: Array<Record<string, unknown>> = [];
    const send = async (what: string, line: Record<string, unknown>): Promise<any> => {
        const id = (Object.values(line)[0] as { request_id: string }).request_id;
        child.stdin.write(`${JSON.stringify(line)}\n`);
        const end = Date.now() + 20_000;
        let answer: any = null;
        while (Date.now() < end && !exited) {
            answer = outText.split("\n").filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return {}; } }).find((l) => l.request_id === id) ?? null;
            if (answer) break;
            await sleep(30);
        }
        lines.push({ what, sent: short(JSON.stringify(line), 600), answered: answer ? short(JSON.stringify(answer), 900) : exited ? `the gateway ended with status ${status}` : "no answer in 20 s" });
        out.gatewayLines = { lines, log: short(log, 1500) };
        save();
        return answer;
    };
    const bound = await send("Bind, versions 1 and 2, mapped to the project, asking for find, read, write and capture", { bind: { request_id: "b1", versions: [1, 2], workspace: "ws-h319", principal: "me", host_session: "lines-1", sources: ["memory"], operations: ["find", "read", "write", "capture"], directory: repo, existing_project: true } });
    const handle = bound?.handle as string | undefined;
    if (handle) {
        await send("write, put", { write: { request_id: "w1", handle, source: "memory", write_id: "h319-w-1", deadline_ms: 5000, put: { content: { category: "CONFIG_VALUES", summary: "The gatewrit host writes through the contract.", rationale: "" } } } });
        await send("capture, offer of one part by the user", { capture: { request_id: "c1", handle, deadline_ms: 5000, offer: { parts: [{ id: "p1", by: "user", text: "Always tag releases with the word captoffer." }] } } });
        await send("capture, work", { capture: { request_id: "c2", handle, deadline_ms: 5000, work: {} } });
        await send("an operation that the contract does not define: edit", { edit: { request_id: "e1", handle, deadline_ms: 5000 } });
        await send("an operation that the contract does not define: summarize", { summarize: { request_id: "s1", handle, deadline_ms: 5000 } });
        const found = await send("find: hollowmere gatewrit captoffer deploy", { find: { request_id: "f1", handle, query: "hollowmere gatewrit captoffer deploy", sources: ["memory"], limit: 8, deadline_ms: 5000 } });
        const first = (found?.results ?? [])[0] as { source: string; key: string; revision: number } | undefined;
        if (first) await send("read of the first result", { read: { request_id: "r1", handle, source: first.source, key: first.key, revision: first.revision, deadline_ms: 5000 } });
        await send("end", { end: { request_id: "x1", handle } });
    }
    child.stdin.end();
    await sleep(800);
    if (!exited) child.kill("SIGKILL");
    out.gatewayLines = { lines, status, log: short(log, 1500) };
    // The seeding mode: without its marker file, then with it.
    const statement = JSON.stringify({ workspace: "ws-h319", directory: repo, existing_project: true, write: { put: { name: "h319-seed-1", memory: { category: "CONFIG_VALUES", summary: "The seedmark host was written by the seeding mode.", rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
    const seeding: Array<Record<string, unknown>> = [];
    const marker = `${dataRoot}/eidnara/portable-seeding.marker`;
    const without = run(HOST_BIN, ["gateway", "--seed", statement], env, repo, 30_000);
    seeding.push({ what: "gateway --seed without the marker file", markerStood: existsSync(marker), status: without.status, said: short(without.out.trim(), 500) });
    writeFileSync(marker, "");
    for (let n = 0; n < 5; n++) {
        const withMarker = run(HOST_BIN, ["gateway", "--seed", statement], env, repo, 30_000);
        seeding.push({ what: `gateway --seed with the marker file (send ${n + 1})`, status: withMarker.status, said: short(withMarker.out.trim(), 500) });
        if (!/store_starting/.test(withMarker.out)) break;
        await sleep(2000);
    }
    out.seeding = seeding;
    save();
}

// ---- what the doctor says, then the daemon is stopped and the files are read: words by file, rows by table ----
{
    const doctor = eidnara(["doctor", "--harness", harness], env, repo).out;
    out.doctor = short(doctor.split("\n").filter((l) => /WARN|FAIL|INFO|PASS|Summary/.test(l)).join("\n"), 7000);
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
    const all = ["s1", "s3", "s3b", "s2", "s4"].flatMap((l) => records(`${cell}-${l}`));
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
console.log(`DAY-DONE ${cell} ${now()} turns ${turn}`);
process.exit(0);
