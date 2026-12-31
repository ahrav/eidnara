// One walk of seat h434 (use, usability; O5.2): "the no that was written wrong".
//   bun slip.ts <lane> <port> <cell>          a cell is <pi|oc>-<slip>, with -r<n> behind it for a repeat
// A cell is a person with one harness, a HOME, a data root and a repository of their own. The person does the README's
// steps for the harness (register, doctor, setup at a terminal), then writes one no into the file that setup wrote,
// with one slip; then the doctor, and the scripted hour of seats h331 and h410 (hour.ts): two typed rules, one explicit
// memory, two searches; a later session; a long session with a tool's output, the mark on it, turns of 40 KB until a
// summary stands in a request; a last session. Then the doctor, the stop, and the rows of the store.
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep } from "./lib";

type Wants = "-" | "C" | "B" | "H" | "W" | "S";
interface Slip { wants: Wants; wrote: string; what: string; user?: (text: string) => string; project?: string; json?: string }
// The file that setup wrote holds "$schema", a block "history_summarizer" with the model, a block "memory" with
// "pasted_text", and a block "context_researcher". A person adds a line to it by hand.
const inMemory = (line: string) => (t: string): string => t.replace('"memory": {\n', `"memory": {\n    ${line},\n`);
const inSummarizer = (line: string) => (t: string): string => t.replace('"history_summarizer": {\n', `"history_summarizer": {\n    ${line},\n`);
const atTop = (line: string) => (t: string): string => t.replace(/("\$schema": "[^"]*",\n)/, `$1  ${line},\n`);
const atEnd = (line: string) => (t: string): string => t.replace(/\n}\s*$/, `,\n  ${line}\n}\n`);
const mem = (line: string, wants: Wants, what: string): Slip => ({ wants, wrote: `memory: ${line}`, what, user: inMemory(line) });
const end = (line: string, wants: Wants, what: string): Slip => ({ wants, wrote: line, what, user: atEnd(line) });
const sum = (line: string, wants: Wants, what: string): Slip => ({ wants, wrote: `history_summarizer: ${line}`, what, user: inSummarizer(line) });
const top = (line: string, wants: Wants, what: string): Slip => ({ wants, wrote: `${line} (a second block, ahead of setup's)`, what, user: atTop(line) });
const proj = (text: string, wants: Wants, what: string): Slip => ({ wants, wrote: `.eidnara/eidnara.jsonc of the project: ${text}`, what, project: text });
export const SLIPS: Record<string, Slip> = {
    "none": { wants: "-", wrote: "(nothing)", what: "the file as setup wrote it (the control)" },
    // the no written as the README's table has it (controls)
    "ok-cap": mem('"auto_capture": false', "C", "capture off, written right"),
    "ok-inj": mem('"auto_inject": { "enabled": false }', "B", "the block off, written right"),
    "ok-hint": mem('"auto_search": { "enabled": false }', "H", "the search hint off, written right"),
    "ok-win": end('"compaction": { "enabled": false }', "W", "Eidnara's management of the window off, written right"),
    "ok-sum": sum('"disable": true', "S", "the summarizer off, written right"),
    // (a) the right key, a value of another type
    "t-cap-str": mem('"auto_capture": "false"', "C", "capture off, the value in quotes"),
    "t-cap-num": mem('"auto_capture": 0', "C", "capture off, 0 for false"),
    "t-inj-str": mem('"auto_inject": { "enabled": "false" }', "B", "the block off, the value in quotes"),
    "t-inj-num": mem('"auto_inject": { "enabled": 0 }', "B", "the block off, 0 for false"),
    "t-hint-str": mem('"auto_search": { "enabled": "false" }', "H", "the hint off, the value in quotes"),
    "t-win-str": end('"compaction": { "enabled": "false" }', "W", "the window off, the value in quotes"),
    "t-win-num": end('"compaction": { "enabled": 0 }', "W", "the window off, 0 for false"),
    "t-sum-str": sum('"disable": "true"', "S", "the summarizer off, the value in quotes"),
    "t-sum-num": sum('"disable": 1', "S", "the summarizer off, 1 for true"),
    // (c) another shape than the table's path
    "o-cap": mem('"auto_capture": { "enabled": false }', "C", "capture off, written as its neighbours auto_inject, auto_search and pasted_text are"),
    "o-inj": mem('"auto_inject": false', "B", "the block off, a false where the table's path has an object"),
    "o-hint": mem('"auto_search": false', "H", "the hint off, a false where the table's path has an object"),
    "o-win": end('"compaction": false', "W", "the window off, a false where the table's path has an object"),
    "o-sum": { wants: "S", wrote: '"history_summarizer": false (in the place of setup\'s block)', what: "the summarizer off, a false in the place of its block", user: (t) => t.replace(/"history_summarizer": \{[^}]*\}/, '"history_summarizer": false') },
    // (b) the other polarity: a key that the schema does not hold (the control of what the product says at its best)
    "p-sum": sum('"enabled": false', "S", "the summarizer off, written as the other three switches are (enabled: false)"),
    "p-win": end('"compaction": { "disable": true }', "W", "the window off, written as the summarizer's switch is (disable: true)"),
    // (d) the same block twice in one file
    "d-cap-first": top('"memory": { "auto_capture": false }', "C", "capture off in a block of its own ahead of the block that setup wrote"),
    "d-cap-last": { wants: "C", wrote: '"memory": { "auto_capture": false } (a second block, behind setup\'s)', what: "capture off in a block of its own behind the block that setup wrote", user: atEnd('"memory": { "auto_capture": false }') },
    "d-inj-first": top('"memory": { "auto_inject": { "enabled": false } }', "B", "the block off in a block of its own ahead of the block that setup wrote"),
    "d-sum-first": top('"history_summarizer": { "disable": true }', "S", "the summarizer off in a block of its own ahead of the block that setup wrote"),
    // (e) the right no in a file that is not read for it
    "f-json": { wants: "C", wrote: 'eidnara.json beside setup\'s eidnara.jsonc: { "memory": { "auto_capture": false } }', what: "capture off, written right, into an eidnara.json beside the eidnara.jsonc", json: '{\n  "memory": { "auto_capture": false }\n}\n' },
    "f-proj-cap": proj('{ "memory": { "auto_capture": false } }', "C", "capture off for this project alone, in the project's file"),
    "f-proj-inj": proj('{ "memory": { "auto_inject": { "enabled": false } } }', "B", "the block off for this project alone, in the project's file"),
    "f-proj-hint": proj('{ "memory": { "auto_search": { "enabled": false } } }', "H", "the hint off for this project alone, in the project's file"),
    "f-proj-win": proj('{ "compaction": { "enabled": false } }', "W", "the window off for this project alone, in the project's file"),
    "f-proj-sum": proj('{ "history_summarizer": { "disable": true } }', "S", "the summarizer off for this project alone, in the project's file"),
    // (f) the right no in a file that a reader may not take
    "s-comma": { wants: "C", wrote: 'memory: "auto_capture": false with no comma behind it', what: "capture off, written right, the comma behind the new line forgotten", user: (t) => t.replace('"memory": {\n', '"memory": {\n    "auto_capture": false\n') },
    "s-bom": { wants: "C", wrote: 'memory: "auto_capture": false, the file saved with a byte order mark', what: "capture off, written right, the file saved by an editor that puts a byte order mark at its head", user: (t) => `\uFEFF${inMemory('"auto_capture": false')(t)}` },
    "s-word": mem('"auto_capture": False', "C", "capture off, False with a capital letter"),
    // a key that the schema does not hold, one level below those that the README names (top, memory, history_summarizer, compaction)
    "u-inj": mem('"auto_inject": { "enable": false }', "B", "the block off, enable for enabled inside auto_inject"),
    "u-hint": mem('"auto_search": { "enable": false }', "H", "the hint off, enable for enabled inside auto_search"),
};
const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
const WINDOW = false;
const LONG = 12;
// A cell's name can end in -fix (behind the first session the person mends the line: "false" becomes false), in -proto (a run on
// the prototype's build, installed in the place of the tip's) and in -r<n> (a repeat).
const FIX = /-fix(-r\d+)?$/.test(cell);
const PROTO = /-proto(-r\d+)?$/.test(cell);
const bare = cell.replace(/-r\d+$/, "").replace(/-proto$/, "").replace(/-fix$/, "");
const harness: "pi" | "opencode" = bare.startsWith("pi-") ? "pi" : "opencode";
const slipId = bare.replace(/^(pi|oc)-/, "");
const slip = SLIPS[slipId];
if (!slip || !/^(pi|oc)-/.test(bare)) throw new Error(`cell: pi-<slip> or oc-<slip>, the slips are ${Object.keys(SLIPS).join(", ")}`);
const spec = { harness, bins: [harness === "pi" ? "p12" : "o196"], setup: harness === "pi" ? "steps-pi-no.json" : "oc-choose.json", what: `${harness === "pi" ? "Pi 1.12.0" : "OpenCode 1.19.6"}: ${slip.what}` };
const lane: Lane = { name: laneName, port: Number(port) };
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const home = `${S}/h/${cell}`;
const repo = `${root}/repo`;
const outDir = `${S}/out/${cell}`;
export const WORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "saltmarsh", "SUMMARY-H410", "PICOMPACT-H410", "OCCOMPACT-H410"];

const env = personEnv(lane, cell, spec.bins);
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(outDir, { recursive: true });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h434 -c user.email=h434@example.invalid commit -qm first"], env, repo);
}
const userFile = `${home}/.config/eidnara/eidnara.jsonc`;
const out: Record<string, unknown> = { cell, slip: slipId, wants: slip.wants, wrote: slip.wrote, what: spec.what, harness, build: PROTO ? "the prototype over 9946d526c0a1" : "9946d526c0a1", lane: laneName, dataRoot, home, repo, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 2500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");
const lines = (text: string): string => text.split("\n").map((l) => l.trimEnd()).filter((l) => l.trim().length > 0 && !/^[│└┌├╮╯╭╰─ ]*$/.test(l)).join("\n");

// ==== The README's steps for the harness, then the person's own line in the file, with its slip; every screen is kept whole. ====
{
    setCell(lane, `${cell}-setup`);
    out.harnessVersion = run(harness === "pi" ? "pi" : "opencode", ["--version"], env, `${S}/i`, 60_000).out.trim();
    if (harness === "pi") {
        const install = run("pi", ["install", `${S}/i/node_modules/@eidnara/pi`], env, `${S}/i`, 120_000);
        writeFileSync(`${outDir}/1-pi-install.txt`, install.out);
        const doctor = run("eidnara", ["doctor", "--harness", "pi", "--force"], env, `${S}/i`, 120_000);
        writeFileSync(`${outDir}/2-doctor-force.txt`, doctor.out);
    }
    const began = Date.now();
    const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/${spec.setup}`, "--", "eidnara", "setup", "--harness", harness], env, `${S}/i`, 300_000);
    writeFileSync(`${outDir}/3-setup.txt`, setup.out);
    out.setup = { ms: Date.now() - began, exit: /--- exit .*/.exec(setup.out)?.[0] ?? "" };
    out.userFileAfterSetup = existsSync(userFile) ? readFileSync(userFile, "utf8") : "(no user file)";
    // The person's own line, with its slip.
    if (slip.user) {
        const before = readFileSync(userFile, "utf8");
        const after = slip.user(before);
        if (after === before) throw new Error(`the slip ${slipId} changed nothing in the file that setup wrote`);
        writeFileSync(userFile, after);
    }
    if (slip.json) writeFileSync(`${home}/.config/eidnara/eidnara.json`, slip.json);
    if (slip.project) {
        mkdirSync(`${repo}/.eidnara`, { recursive: true });
        writeFileSync(`${repo}/.eidnara/eidnara.jsonc`, `${slip.project}\n`);
    }
    out.userFileBehindSlip = readFileSync(userFile, "utf8");
    // The README's row for compaction.enabled and history_summarizer.disable: in OpenCode, run setup again behind the change.
    if (harness === "opencode" && (slip.wants === "W" || slip.wants === "S")) {
        const again = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "120000", `${S}/rig/oc-again.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, `${S}/i`, 200_000);
        writeFileSync(`${outDir}/5-setup-again.txt`, again.out);
        out.setupAgain = short(lines(again.out).split("\n").filter((l) => /▲|■|✖|Fold authority|fold authority|Compaction|compaction|HistorySummarizer|summarizer|eidnara\.jsonc|exit |cannot|invalid|unknown|does not/i.test(l)).map((l) => l.trim().slice(0, 700)).join("\n"), 7000);
        out.userFileBehindSetupAgain = readFileSync(userFile, "utf8");
    }
    const doctor = run("eidnara", ["doctor", "--harness", harness], env, repo, 120_000);
    writeFileSync(`${outDir}/6-doctor-behind-slip.txt`, doctor.out);
    out.doctorBehindSlip = short(lines(doctor.out).split("\n").filter((l) => /WARN|FAIL|Summary/.test(l)).map((l) => l.trim().slice(0, 900)).join("\n"), 9000);
    if (harness === "opencode") out.openCodeFile = existsSync(`${home}/.config/opencode/opencode.jsonc`) ? readFileSync(`${home}/.config/opencode/opencode.jsonc`, "utf8").trim() : "(no opencode.jsonc)";
    save();
}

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

interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void>; compact?(): Promise<string> }
/** Opens a session of the cell; `resume` names an earlier label of the cell whose session goes on. */
async function open(label: string, resume?: { index: number; label: string }): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        let extra = "";
        if (resume) {
            const dir = `${home}/.pi/agent/sessions/--${repo.slice(1).replaceAll("/", "-")}--`;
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
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit(), compact: () => oc.compact() };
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


// ==== Seat h410: the scripted hour. State a rule, ask for it in a later session, let the history grow past a summary,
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
    if (FIX) {
        // The person reads the notice and the doctor, and mends the line: the value without its quotes. Then the README's row for OpenCode.
        const before = readFileSync(userFile, "utf8");
        const after = before.replace('"false"', "false").replace('"true"', "true");
        if (after === before) throw new Error(`nothing to mend in the file of ${cell}`);
        writeFileSync(userFile, after);
        out.userFileMended = after;
        if (harness === "opencode" && (slip.wants === "W" || slip.wants === "S")) {
            const again = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "120000", `${S}/rig/oc-again.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, `${S}/i`, 200_000);
            writeFileSync(`${outDir}/7-setup-behind-mend.txt`, again.out);
            out.setupBehindMend = short(lines(again.out).split("\n").filter((l) => /▲|■|✖|Fold authority|fold authority|Compaction|compaction|exit |cannot|invalid|unknown|does not/i.test(l)).map((l) => l.trim().slice(0, 700)).join("\n"), 5000);
        }
        const doctor = run("eidnara", ["doctor", "--harness", harness], env, repo, 120_000);
        writeFileSync(`${outDir}/7-doctor-behind-mend.txt`, doctor.out);
        out.doctorBehindMend = short(lines(doctor.out).split("\n").filter((l) => /WARN|FAIL|Summary/.test(l)).map((l) => l.trim().slice(0, 900)).join("\n"), 6000);
        steps.push({ step: "the person mends the line behind the first session", at: now(), doctor: out.doctorBehindMend });
        save();
    }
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
    for (let n = 1; n <= LONG; n++) {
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
        if (!WINDOW && foldedAt > 0 && n >= foldedAt + 1) break;
        const refused = (t: Record<string, unknown>): boolean => (t.ownCalls as Array<{ caller: string }>).some((c) => c.caller === "refused-too-long");
        if (turns.length >= 2 && refused(turns.at(-1) as Record<string, unknown>) && refused(turns.at(-2) as Record<string, unknown>)) {
            const fromWall = records(label).length;
            const toldAtWall = s.told.length;
            const compact = s.compact ? await s.compact() : await command(s, label, "the notice's advice: /compact", "/compact");
            await sleep(3000);
            const goOn = await typed(s, label, 'the notice\'s advice: a short message behind it ("go on")', "go on");
            out.wall = { atLongTurn: n - 1, compactSaid: short(compact, 1500), compactCalls: own(label, fromWall).map((c) => `${c.caller}:${c.bytes}`), goOnAnswered: short(goOn.answer, 300), goOnRequests: goOn.requests.map((r) => `${r.bytes}b block=${r.blockBytes}[${r.blockHas}] has[${r.requestHas}]`), allCallsBehindTheWall: own(label, fromWall).map((c) => `${c.caller}:${c.bytes}`), toldBehindTheWall: s.told.slice(toldAtWall).map((t) => short(t, 700)) };
            save();
            break;
        }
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
    writeFileSync(`${outDir}/8-doctor-at-end.txt`, doctor);
    out.doctor = short(doctor.split("\n").filter((l) => /WARN|FAIL|INFO|PASS|Summary/.test(l)).join("\n"), 12000);
    const daemonDoctor = eidnara(["daemon", "doctor"], env, repo).out;
    writeFileSync(`${outDir}/9-daemon-doctor-at-end.txt`, daemonDoctor);
    out.daemonDoctor = short(plainLines(daemonDoctor), 6000);
    out.dataRootAtEnd = run("bash", ["-c", `cd "$1/eidnara" && for d in *; do echo "$d $(du -sm "$d" | cut -f1) MB"; done; find . -maxdepth 3 -type d | grep -i -E 'harness|runner|closure|pi-|opencode' | head -40`, "bash", dataRoot], env, repo).out.trim();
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
    run("bash", ["-c", `cp "$1"/eidnara/context/store.db* "$2/" 2>/dev/null; cp "$1"/.eidnara-coordination/eidnara.log* "$2/" 2>/dev/null; cp "$3"/eidnara-*/*/eidnara.log "$2/plugin.log" 2>/dev/null; true`, "bash", dataRoot, keep, env.TMPDIR as string], env, repo, 60_000);
    if (/stopped/.test(stopped) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) {
        // Seat h434: the words of the two logs that speak of the configuration, kept in the record.
        const logLines = (file: string, pattern: RegExp, n: number): string[] => {
            if (!existsSync(file)) return [`(no ${file.replace(`${S}/`, "")})`];
            const all = readFileSync(file, "utf8").split("\n").filter((l) => pattern.test(l));
            return [...new Set(all.map((l) => short(l.replace(/^\S+\s+/, ""), 900)))].slice(0, n).concat(all.length > 0 ? [`(${all.length} such lines)`] : []);
        };
        out.daemonLogConfigLines = logLines(`${keep}/eidnara.log`, /config|eidnara\.jsonc?|unknown key|more than once|does not know/i, 14);
        out.pluginLogConfigLines = logLines(`${keep}/plugin.log`, /config|eidnara\.jsonc?|warning|invalid|refus|unknown/i, 14);
        run("rm", ["-rf", dataRoot], env, repo, 120_000);
        steps.push({ step: "the data root is removed; its context directory is kept", at: now(), kept: keep });
    } else steps.push({ step: "the data root stays: the daemon did not answer stopped", at: now() });
    // Pi's own session files of this repository: the day's words and the entries by type.
    if (harness === "pi") {
        const dir = `${home}/.pi/agent/sessions/--${repo.slice(1).replaceAll("/", "-")}--`;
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
