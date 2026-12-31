// One scripted hour of seat h410 on one host (after seat h331's hour16.ts, on the rig of seats h229, h252 and h279):
//   bun hour.ts <lane> <port> <cell>
// A cell is a person with one harness release, a HOME, a data root and a repository of their own. The person does the
// README's steps for the harness (register, doctor, setup at a terminal), then the hour: two typed rules, one explicit
// memory, two searches; a later session; a long session with a tool's output, the mark on it, turns of 40 KB until a
// summary stands in a request, the correction; a last session. Then the doctor, the stop, and the rows of the store.
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep } from "./lib";

export const CELLS: Record<string, { harness: "pi" | "opencode"; bins: string[]; setup: string; what: string; own?: Record<string, unknown>; cure?: string; node?: string }> = {
    "pi12": { harness: "pi", bins: ["p12"], setup: "steps-pi-no.json", what: "Pi 1.12.0 under Node.js 24.24.0: a pinned release (the control)" },
    "pi10": { harness: "pi", bins: ["p10"], setup: "steps-pi-no.json", what: "Pi 1.10.0 under Node.js 24.24.0: a pinned release" },
    "pi11": { harness: "pi", bins: ["p11"], setup: "steps-pi-no.json", what: "Pi 1.11.0 under Node.js 24.24.0: a pinned release" },
    "pi12-node": { harness: "pi", bins: ["p12"], setup: "steps-pi-no.json", node: "/data/tsw/tmp/h410.rwXr/node-x/bin", what: "Pi 1.12.0 under a Node.js 24.24.0 whose file is another one than nodejs.org's (the worker's own copy with one byte behind its end); setup's fetch answered no" },
    "pi91-no": { harness: "pi", bins: ["p91"], setup: "steps-pi-no.json", what: "Pi 1.9.1: inside the README's range, not pinned; setup's fetch answered no" },
    "pi91-yes": { harness: "pi", bins: ["p91"], setup: "steps-pi-yes.json", what: "Pi 1.9.1; setup's fetch answered yes behind a proxy that refuses the registry" },
    "pi80-no": { harness: "pi", bins: ["p80"], setup: "steps-pi-no.json", what: "Pi 1.8.0: the README's lowest release; setup's fetch answered no" },
    "oc196": { harness: "opencode", bins: ["o196"], setup: "oc-choose.json", what: "OpenCode 1.19.6: the pinned release (the control)" },
    "oc196x": { harness: "opencode", bins: ["o196x"], setup: "oc-choose.json", what: "OpenCode 1.19.6 whose file is another one than the release's (one byte of the ELF header's padding changed): another build of the same release" },
    "oc195": { harness: "opencode", bins: ["o195"], setup: "oc-other.json", what: "OpenCode 1.19.5: another release; setup's first question (Continue with setup anyway?) answered yes" },
    "oc195-stop": { harness: "opencode", bins: ["o195"], setup: "oc-stop.json", what: "OpenCode 1.19.5; setup's first question answered with Enter, its default no" },
    "pi12-off": { harness: "pi", bins: ["p12"], setup: "steps-pi-no.json", own: { compaction: { enabled: false, edits: true } }, what: "Pi 1.12.0 (pinned), with compaction.enabled false and compaction.edits true in the person's file: the control of pi91-off" },
    "pi91-off": { harness: "pi", bins: ["p91"], setup: "steps-pi-no.json", own: { compaction: { enabled: false, edits: true } }, what: "Pi 1.9.1, fetch answered no; then the README's own way: compaction.enabled false and compaction.edits true in the person's file" },
    "oc195-cure": { harness: "opencode", bins: ["o195"], setup: "oc-other.json", own: { compaction: { enabled: false } }, cure: "doctor", what: "OpenCode 1.19.5; then the session notice's own steps: compaction.enabled false in eidnara.jsonc and eidnara doctor --harness opencode --force" },
    "oc195-off": { harness: "opencode", bins: ["o195"], setup: "oc-other.json", own: { compaction: { enabled: false, edits: true } }, what: "OpenCode 1.19.5; then compaction.enabled false and compaction.edits true in the person's file, and setup run again as the README's row says" },
};
const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
// A cell's name can end in -w (the long session goes on to thirty long turns, past the model's window) and -r<n> (a repeat).
const WINDOW = /-w(-r\d+)?$/.test(cell);
const LONG = WINDOW ? 30 : 12;
const spec = CELLS[cell.replace(/-r\d+$/, "").replace(/-w$/, "")];
if (!spec) throw new Error(`cell: one of ${Object.keys(CELLS).join(", ")}, with -r<n> behind it for a repeat`);
const harness = spec.harness;
const lane: Lane = { name: laneName, port: Number(port) };
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const home = `${S}/h/${cell}`;
const repo = `${root}/repo`;
const outDir = `${S}/out/${cell}`;
export const WORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "saltmarsh", "SUMMARY-H410", "PICOMPACT-H410", "OCCOMPACT-H410"];

const env = personEnv(lane, cell, spec.bins, spec.node);
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(outDir, { recursive: true });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h410 -c user.email=h410@example.invalid commit -qm first"], env, repo);
}
const userFile = `${home}/.config/eidnara/eidnara.jsonc`;
const out: Record<string, unknown> = { cell, what: spec.what, harness, build: "3e3647d13c31", lane: laneName, dataRoot, home, repo, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 2500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");
const lines = (text: string): string => text.split("\n").map((l) => l.trimEnd()).filter((l) => l.trim().length > 0 && !/^[│└┌├╮╯╭╰─ ]*$/.test(l)).join("\n");

// ==== The README's steps for the harness, as the person does them before the first session; every screen is kept whole. ====
{
    setCell(lane, `${cell}-setup`);
    const versionOf = run(harness === "pi" ? "pi" : "opencode", ["--version"], env, `${S}/i`, 60_000).out.trim();
    out.harnessVersion = versionOf;
    if (harness === "pi") {
        const install = run("pi", ["install", `${S}/i/node_modules/@eidnara/pi`], env, `${S}/i`, 120_000);
        writeFileSync(`${outDir}/1-pi-install.txt`, install.out);
        const doctor = run("eidnara", ["doctor", "--harness", "pi", "--force"], env, `${S}/i`, 120_000);
        writeFileSync(`${outDir}/2-doctor-force.txt`, doctor.out);
        steps.push({ step: "README: pi install; eidnara doctor --harness pi --force", at: now(), piInstall: lines(install.out), doctorWarnsAndFails: lines(doctor.out).split("\n").filter((l) => /WARN|FAIL|Summary/.test(l)).join("\n") });
    }
    const began = Date.now();
    const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/${spec.setup}`, "--", "eidnara", "setup", "--harness", harness], env, `${S}/i`, 300_000);
    writeFileSync(`${outDir}/3-setup.txt`, setup.out);
    const said = lines(setup.out);
    out.setup = {
        ms: Date.now() - began,
        exit: /--- exit .*/.exec(setup.out)?.[0] ?? "",
        asksToFetch: /Fetch Pi [\d.]+ and Node\.js [\d.]+ from the registry/.test(setup.out),
        lastLines: short(said.split("\n").filter((l) => /▲|Without a Pi|did not come|are there for|next Pi session|HistorySummarizer:|Fold authority|fold authority|Compaction|copy|release|Done|Start a/.test(l)).map((l) => l.trim().slice(0, 900)).join("\n"), 6000),
    };
    const after = run("eidnara", ["doctor", "--harness", harness], env, repo, 120_000);
    writeFileSync(`${outDir}/4-doctor-after-setup.txt`, after.out);
    out.doctorAfterSetup = short(lines(after.out).split("\n").filter((l) => /WARN|FAIL|Summary|own Pi calls|copy|release/.test(l)).map((l) => l.trim()).join("\n"), 8000);
    out.userFileAfterSetup = existsSync(userFile) ? readFileSync(userFile, "utf8") : "(no user file)";
    if (spec.own) {
        // The person's own change of the file that setup wrote, and for OpenCode the README's second setup behind it.
        const file = JSON.parse(readFileSync(userFile, "utf8").split("\n").filter((l) => !l.trim().startsWith("//")).join("\n")) as Record<string, unknown>;
        writeFileSync(userFile, `${JSON.stringify({ ...file, ...spec.own }, null, 2)}\n`);
        if (harness === "opencode" && spec.cure === "doctor") {
            const forced = run("eidnara", ["doctor", "--harness", "opencode", "--force"], env, repo, 120_000);
            writeFileSync(`${outDir}/5-doctor-force.txt`, forced.out);
            out.doctorForce = short(lines(forced.out).split("\n").filter((l) => /WARN|FAIL|Summary|Repair|changed|Fold authority|Compaction|compaction\./.test(l)).map((l) => l.trim().slice(0, 600)).join("\n"), 5000);
        } else if (harness === "opencode") {
            const again = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "120000", `${S}/rig/${spec.bins[0] === "o195" ? "oc-again-other.json" : "oc-again.json"}`, "--", "eidnara", "setup", "--harness", "opencode"], env, `${S}/i`, 200_000);
            writeFileSync(`${outDir}/5-setup-again.txt`, again.out);
            out.setupAgain = short(lines(again.out).split("\n").filter((l) => /▲|Fold authority|fold authority|Compaction|compaction\.|HistorySummarizer:|exit /.test(l)).map((l) => l.trim().slice(0, 600)).join("\n"), 5000);
        }
        out.userFileBehindOwnChange = readFileSync(userFile, "utf8");
        const third = run("eidnara", ["doctor", "--harness", harness], env, repo, 120_000);
        writeFileSync(`${outDir}/6-doctor-behind-own-change.txt`, third.out);
    }
    if (harness === "opencode") out.openCodeFile = existsSync(`${home}/.config/opencode/opencode.jsonc`) ? readFileSync(`${home}/.config/opencode/opencode.jsonc`, "utf8").trim() : "(no opencode.jsonc)";
    out.dataRootAfterSetup = run("bash", ["-c", `cd "$1" && find . -maxdepth 3 | head -60`, "bash", dataRoot], env, repo).out.trim();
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
