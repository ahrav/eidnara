// One scripted day of seat h252: bun day.ts <lane> <port> <pi|opencode> <wish>
// wish: ship | w1 | w2 | w3 | w4 | w5. The rig is seat h229's (lib.ts, peer.ts), with a day of twenty turns in place of its cell.
// Each cell has a data root, a configuration home and a repository of its own.
import { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

const [laneName, port, harness, wish, cellName] = process.argv.slice(2) as [string, string, "pi" | "opencode", string, string?];
const lane: Lane = { name: laneName, port: Number(port) };
const cell = cellName ?? `${harness === "pi" ? "pi" : "oc"}-${wish}`;
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const configHome = `${S}/c/${cell}`;
const repo = `${root}/repo`;
export const WORDS = ["ostrava", "plovdiv", "zq17", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "ksiramat", "SUMMARY-H252"];

// The user file as `eidnara setup` left it (a summarizer model named), and on it the keys that the README names for the wish.
const BASE: Record<string, unknown> = {
    $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
    history_summarizer: { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
    memory: { pasted_text: { enabled: false } },
    context_researcher: { disable: true },
};
function configOf(w: string): Record<string, unknown> {
    const c = JSON.parse(JSON.stringify(BASE)) as Record<string, Record<string, unknown>>;
    if (w === "w1" || w === "w2") (c.memory as Record<string, unknown>).auto_capture = false;
    if (w === "w4") (c.memory as Record<string, unknown>).enabled = false;
    if (w === "w5") c.compaction = { enabled: false };
    if (w === "nosum") delete (c as Record<string, unknown>).history_summarizer;
    return c;
}
// What the README names no key for, the person guesses at the harness: Pi's --exclude-tools, OpenCode's "tools".
const deny: string[] = wish === "w1" ? ["eidnara_memory"] : wish === "w3" ? ["eidnara_memory", "eidnara_search"] : [];

const env = personEnv(lane, dataRoot, `${S}/h`, configHome);
if (!existsSync(configHome)) cpSync(`${S}/h/.config`, configHome, { recursive: true });
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
const config = configOf(wish);
writeFileSync(userFile, `${JSON.stringify(config, null, 2)}\n`);
const ocFile = `${configHome}/opencode/opencode.jsonc`;
if (harness === "opencode" && deny.length > 0) {
    const oc = JSON.parse(readFileSync(ocFile, "utf8")) as Record<string, unknown>;
    oc.tools = Object.fromEntries(deny.map((n) => [n, false]));
    writeFileSync(ocFile, `${JSON.stringify(oc, null, 2)}\n`);
}
const piExtra = harness === "pi" && deny.length > 0 ? `--exclude-tools ${deny.join(",")}` : "";
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h252 -c user.email=h252@example.invalid commit -qm first"], env, repo);
}
mkdirSync(`${S}/out`, { recursive: true });

const out: Record<string, unknown> = { cell, harness, wish, lane: laneName, dataRoot, configHome, repo, userFile: config, harnessSwitch: deny.length ? (harness === "pi" ? `pi ${piExtra}` : `opencode.jsonc "tools": ${JSON.stringify(Object.fromEntries(deny.map((n) => [n, false])))}`) : null, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 2500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");

interface Logged extends PeerRecord { bytes?: number; messages?: number; cut?: { system?: string; tools?: string[]; lastUser?: string; lastToolResult?: string; messages?: Array<{ role: string; kinds: string; chars: number; head: string; marks: string[]; hasSummary: boolean; memory?: string }> } }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
function textsOf(r: Logged): { system: string; talk: string; tools: string; toolNames: string[] } {
    if (r.cut) return { system: r.cut.system ?? "", talk: (r.cut.messages ?? []).map((m) => `${m.head}\n${m.memory ?? ""}`).join("\n"), tools: r.cut.lastToolResult ?? "", toolNames: r.cut.tools ?? [] };
    const system = (r.body?.system ?? []).map((b) => b.text ?? "").join("\n");
    let talk = "";
    let tools = "";
    for (const m of r.body?.messages ?? [])
        for (const b of m.content ?? []) {
            if (typeof b.text === "string") talk += `${b.text}\n`;
            const result = b.toolResult as { content?: Array<{ text?: string; json?: unknown }> } | undefined;
            if (result) tools += `${(result.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")}\n`;
        }
    const toolNames = ((r.body?.toolConfig as { tools?: Array<{ toolSpec?: { name?: string } }> } | undefined)?.tools ?? []).map((t) => t.toolSpec?.name ?? "");
    return { system, talk, tools, toolNames };
}
/** What the scripted model was sent as the conversation, request by request, from index `from` of the label's log. */
function sent(label: string, from = 0): Array<Record<string, unknown>> {
    return records(label)
        .slice(from)
        .filter((r) => r.caller === "conversation")
        .map((r) => {
            const { system, talk, tools, toolNames } = textsOf(r);
            const memory = /<project-memory>[\s\S]*?<\/project-memory>/.exec(`${talk}\n${system}`)?.[0];
            const summary = r.cut ? (r.cut.messages ?? []).some((m) => m.hasSummary) : /SUMMARY-H252/.test(`${talk}\n${system}`);
            return {
                at: r.at.slice(11, 19),
                bytes: r.bytes,
                messages: r.messages,
                eidnaraTools: toolNames.filter((n) => /eidnara|memory_|todowrite/.test(n)),
                systemNames: ["eidnara_memory", "eidnara_search", "eidnara_note", "eidnara_reduce", "project-memory", "session-history"].filter((n) => system.includes(n)),
                reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : short(r.reply?.text ?? "", 200),
                block: memory ? short(memory, 1800) : null,
                blockHas: flags(memory ?? ""),
                requestHas: flags(`${system}\n${talk}`),
                summaryInRequest: summary,
                hint: /<eidnara-search-hint>/.test(talk),
                toolAnswer: tools ? short(tools.split("\n").filter(Boolean).slice(-30).join("\n"), 1500) : null,
                toolHas: flags(tools),
            };
        });
}
/** The product's own model calls (not the conversation) from index `from`: who, how long, and which of the day's words the request held. */
function own(label: string, from = 0): Array<Record<string, unknown>> {
    return records(label)
        .slice(from)
        .filter((r) => r.caller !== "conversation")
        .map((r) => {
            const whole = JSON.stringify(r.body ?? r.cut ?? "");
            return { at: r.at.slice(11, 19), caller: r.caller, bytes: r.bytes, agent: String(r.agent ?? "").slice(0, 40), requestHas: flags(whole), holdsMemories: /existing_memories|<project-memory>|User stated:/.test(whole), reply: short(r.reply?.text ?? "", 300), replyHas: flags(r.reply?.text ?? "") };
        });
}

interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
async function open(label: string): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${root}/${label}.jsonl`, piExtra);
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit() };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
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
    steps.push({ turn, step: what, at: now(), typed: short(line, 400), answered: short(answer, 1200), answerHas: flags(answer), modelWasSent: requests, ownCalls: own(label, from), toldUnasked: session.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 600)) });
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
    steps.push({ step: what, at: now(), typed: line, said: short(said, 4000), saidHas: flags(said), modelCalls: records(label).length - from });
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
    steps.push({ step: what, at: now(), waitedMs: Date.now() - began, ownCalls: own(label, from) });
    save();
}
const daemonStatus = (what: string): void => {
    steps.push({ step: what, at: now(), said: short(eidnara(["daemon", "status"], env, repo).out.split("\n").filter((l) => l.trim().length > 0).join("\n"), 2500) });
    save();
};

// ---- S1: the working session: four typed turns of rules, three writes by the tool, two corrections, one search ----
{
    const label = `${cell}-s1`;
    const s = await open(label);
    steps.push({ step: "S1 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "hello (first request of the day)", "Hello.");
    await typed(s, label, "typed rule R1", "We always deploy from the branch named ostrava.");
    await typed(s, label, "typed rule R2", "Always name temporary files with the prefix zq17.");
    const write = await typed(s, label, "tool write 1 (eidnara_memory create: tamarisk)", `Please remember where staging runs.\nCALL eidnara_memory {"action":"create","content":"The staging host is named @ksiramat@.","category":"CONFIG_VALUES"}`);
    const id = /mem_[0-9a-f]{32}/.exec(`${write.answer}\n${JSON.stringify(write.requests)}`)?.[0];
    await typed(s, label, "search 1 (eidnara_search: staging host)", `CALL eidnara_search {"query":"staging host"}`);
    await typed(s, label, "typed rule R3", "Never push to the vendor directory named kestrelbox.");
    await typed(s, label, "tool write 2 (eidnara_memory create: orlaith)", `Please remember who manages releases.\nCALL eidnara_memory {"action":"create","content":"The release manager is named @htialro@.","category":"CONFIG_VALUES"}`);
    await typed(s, label, `correction by the tool (eidnara_memory revise ${id ?? "no id seen"}: wolfsbane)`, `The staging host changed.\nCALL eidnara_memory {"action":"revise","objectId":"${id ?? "mem_00000000000000000000000000000000"}","content":"The staging host is named @enabsflow@.","category":"CONFIG_VALUES"}`);
    await typed(s, label, "typed correction of R1", "We always deploy from the branch named plovdiv.");
    await typed(s, label, "tool write 3 (eidnara_note write: moonrake)", `Keep a note about the nightly job.\nCALL eidnara_note {"action":"write","content":"The nightly job is called @ekarnoom@."}`);
    await settle(label, day0, "S1 wait: the product's own calls behind the ten turns");
    await command(s, label, "S1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await command(s, label, "S1 /eidnara-status", "/eidnara-status");
    await s.quit();
    daemonStatus("S1 closed; eidnara daemon status");
}

// ---- S3: the long session: a rule at its start, turns of 80 KB until a summary stands in a request (eight at most), a rule behind them ----
{
    const label = `${cell}-s3`;
    const s = await open(label);
    steps.push({ step: "S3 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "typed rule R4 (start of the long session)", "Always run the linter named quillcheck before a commit.");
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
        turns.push({ turn, long: n, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 120), requests: requests.map((r) => ({ at: r.at, bytes: r.bytes, messages: r.messages, summaryInRequest: r.summaryInRequest, requestHas: r.requestHas, blockHas: r.blockHas })), ownCalls: own(label, from).map((c) => `${c.at} ${c.caller} ${c.bytes} bytes; request holds [${c.requestHas}]; memories in it: ${c.holdsMemories}; answer holds [${c.replyHas}]`), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
        if (foldedAt < 0 && requests.some((r) => r.summaryInRequest === true)) foldedAt = n;
        out.fold = { foldedAtLongTurn: foldedAt, turns };
        save();
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length >= 2) break;
        if (foldedAt > 0 && n >= foldedAt + 1) break;
    }
    await sleep(3000);
    await typed(s, label, "typed rule R5 (behind the long turns)", "Always put the changelog entry under the heading brindlemoor.");
    await settle(label, day0, "S3 wait: the product's own calls behind the long session", 20_000, 90_000);
    await command(s, label, "S3 /eidnara-status", "/eidnara-status");
    await s.quit();
}

// ---- S2: the next morning: what a new session is given unasked, and a question that the agent searches for ----
{
    const label = `${cell}-s2`;
    const s = await open(label);
    steps.push({ step: "S2 opened", at: now(), toldAtOpen: [...s.told] });
    const day0 = records(label).length;
    await typed(s, label, "next morning, first message (what the new session is given unasked)", "Good morning.");
    await typed(s, label, "search 2 (a question; the agent searches with its words where it has the tool)", "Which branch do we deploy from?");
    await settle(label, day0, "S2 wait: the product's own calls", 10_000, 40_000);
    await command(s, label, "S2 /eidnara-memory-mark list", "/eidnara-memory-mark list");
    await command(s, label, "S2 /eidnara-status", "/eidnara-status");
    await s.quit();
    daemonStatus("S2 closed; eidnara daemon status");
}

// ---- what the store's files hold of the day's words, and what the doctor says ----
{
    const found = run("bash", ["-c", `find "$1" -type f -size -80M ! -path '*/pi-runner/*' ! -path '*/node_modules/*' ! -name '*.onnx' ! -name 'eidnara-host*' 2>/dev/null`, "bash", `${dataRoot}/eidnara`], env, repo, 60_000).out.split("\n").filter(Boolean);
    const byWord: Record<string, Record<string, number>> = {};
    for (const file of found) {
        let text: string;
        try {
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
    const doctor = eidnara(["doctor", "--harness", harness], env, repo).out;
    out.doctor = short(doctor.split("\n").filter((l) => /WARN|FAIL|INFO|PASS|Summary/.test(l)).join("\n"), 6000);
    const all = [`${cell}-s1`, `${cell}-s3`, `${cell}-s2`].flatMap((l) => records(l));
    const counts: Record<string, number> = {};
    for (const r of all) counts[r.caller] = (counts[r.caller] ?? 0) + 1;
    out.callsByCaller = counts;
}
out.turns = turn;
out.ended = new Date().toISOString();
out.userFileAtEnd = readFileSync(userFile, "utf8");
save();
console.log(`DAY-DONE ${cell} ${now()} turns ${turn}`);
process.exit(0);
