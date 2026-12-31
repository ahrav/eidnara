// One scripted hour of seat h410 on one host (after seat h331's hour16.ts, on the rig of seats h229, h252 and h279):
//   bun hour.ts <lane> <port> <cell>
// A cell is a person with one harness release, a HOME, a data root and a repository of their own. The person does the
// README's steps for the harness (register, doctor, setup at a terminal), then the hour: two typed rules, one explicit
// memory, two searches; a later session; a long session with a tool's output, the mark on it, turns of 40 KB until a
// summary stands in a request, the correction; a last session. Then the doctor, the stop, and the rows of the store.
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep } from "./lib";

export const CELLS: Record<string, { harness: "pi" | "opencode"; bins: string[]; setup: string; what: string; own?: Record<string, unknown> }> = {
    "pi12": { harness: "pi", bins: ["p12"], setup: "steps-pi-no.json", what: "Pi 1.12.0 under Node.js 24.24.0: a pinned release (the control)" },
    "pi91-no": { harness: "pi", bins: ["p91"], setup: "steps-pi-no.json", what: "Pi 1.9.1: inside the README's range, not pinned; setup's fetch answered no" },
    "pi91-yes": { harness: "pi", bins: ["p91"], setup: "steps-pi-yes.json", what: "Pi 1.9.1; setup's fetch answered yes behind a proxy that refuses the registry" },
    "pi80-no": { harness: "pi", bins: ["p80"], setup: "steps-pi-no.json", what: "Pi 1.8.0: the README's lowest release; setup's fetch answered no" },
    "oc196": { harness: "opencode", bins: ["o196"], setup: "oc-choose.json", what: "OpenCode 1.19.6: the pinned release (the control)" },
    "oc195": { harness: "opencode", bins: ["o195"], setup: "oc-other.json", what: "OpenCode 1.19.5: another release; setup's first question (Continue with setup anyway?) answered yes" },
    "oc195-stop": { harness: "opencode", bins: ["o195"], setup: "oc-stop.json", what: "OpenCode 1.19.5; setup's first question answered with Enter, its default no" },
    "pi12-off": { harness: "pi", bins: ["p12"], setup: "steps-pi-no.json", own: { compaction: { enabled: false, edits: true } }, what: "Pi 1.12.0 (pinned), with compaction.enabled false and compaction.edits true in the person's file: the control of pi91-off" },
    "pi91-off": { harness: "pi", bins: ["p91"], setup: "steps-pi-no.json", own: { compaction: { enabled: false, edits: true } }, what: "Pi 1.9.1, fetch answered no; then the README's own way: compaction.enabled false and compaction.edits true in the person's file" },
    "oc195-off": { harness: "opencode", bins: ["o195"], setup: "oc-other.json", own: { compaction: { enabled: false, edits: true } }, what: "OpenCode 1.19.5; then compaction.enabled false and compaction.edits true in the person's file, and setup run again as the README's row says" },
};
const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
// A cell's name can end in -w (the long session goes on to thirty long turns, past the model's window) and -r<n> (a repeat).
const WINDOW = /-w(-r\d+)?$/.test(cell);
const LONG = WINDOW ? 30 : 12;
const spec = CELLS[cell.replace(/-r\d+$/, "").replace(/-w$/, "").replace(/^ed-/, "")];
if (!spec) throw new Error(`cell: one of ${Object.keys(CELLS).join(", ")}, with -r<n> behind it for a repeat`);
const harness = spec.harness;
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
        if (harness === "opencode") {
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

interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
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


const BIG = /-r\d+$/.test(cell);
// The third form (cells that end in -r3): ten turns of 40 KB behind the mark, about two thirds of what the session may fill.
const TURNS = /-r[34]$/.test(cell) ? 10 : 4;
// The fourth form (cells that end in -r4): behind the ten turns no pause of 320 s, but six turns of 8 KB 30 s apart.
const PACE = /-r4$/.test(cell);
// ==== Seat h410: the edit alone. One session: a tool's output, the mark on it (eidnara_reduce), two turns at once, then
// the person is away for 320 s (longer than the default cache_ttl of five minutes), then two more turns. For each request:
// its bytes, the bytes of tool output in it, and whether the marked output still stands in it.
{
    const label = `${cell}-e1`;
    const s = await open(label);
    await typed(s, label, "hello", "Hello.");
    await daemonUp("behind the first request");
    steps.push({ step: "opened", at: now(), toldAtOpen: s.told.filter((t) => !/^\[setStatus\]/.test(t)) });
    await typed(s, label, "tool output TR1 (bash prints 400 lines, about 26 KB: saltmarsh)", `Print the cache table.\nCALL bash ${bashInput('for i in $(seq 1 400); do echo "@hsramtlas@ cache row $i of a table that is read once and is spent after that"; done')}`);
    const mark = await typed(s, label, "the mark on the spent output (eidnara_reduce by the tag on TR1)", "That table is spent, mark it.\nREDUCE saltmarsh");
    out.mark = { answered: short(mark.answer, 600), toolOffered: mark.requests.some((r) => (r.eidnaraTools as string[]).includes("eidnara_reduce")), called: mark.requests.some((r) => String(r.reply).startsWith("tool eidnara_reduce")) };
    const row = (r: Record<string, unknown>): string => `${r.at} ${r.bytes}b toolOutput=${r.toolResultBytes}b in ${r.toolResults} results, holds[${r.toolHas}] dropMarks=${r.dropMarks} summaries=${r.summaryMarks}`;
    const turns: string[] = [];
    const one = async (what: string, n: number): Promise<void> => {
        const t = await typed(s, label, what, `Tell me about the topic${n} module.\nFILL ${BIG && n <= TURNS ? 40 : 8} topic${n}`);
        for (const r of t.requests) turns.push(`${what}: ${row(r)}`);
        out.requests = turns;
        save();
    };
    await one("at once, turn 1", 1);
    await one("at once, turn 2", 2);
    if (BIG) for (let n = 3; n <= TURNS; n++) await one(`at once, turn ${n}`, n);
    await command(s, label, "status before the wait", "/eidnara-status");
    if (PACE) {
        for (let n = 1; n <= 6; n++) {
            await sleep(30_000);
            await one(`30 s apart, turn ${TURNS + n}`, TURNS + n);
        }
    } else {
        steps.push({ step: "the person is away for 320 s", at: now() });
        save();
        await sleep(320_000);
        await one(`320 s later, turn ${TURNS + 1}`, TURNS + 1);
        await one(`320 s later, turn ${TURNS + 2}`, TURNS + 2);
    }
    await command(s, label, "status at the end", "/eidnara-status");
    await s.quit();
    const stopped = eidnara(["daemon", "stop"], env, repo).out;
    steps.push({ step: "eidnara daemon stop", at: now(), said: short(plainLines(stopped), 400) });
    await sleep(1500);
    if (/stopped/.test(stopped) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) run("rm", ["-rf", dataRoot], env, repo, 120_000);
}
out.ended = new Date().toISOString();
save();
console.log(`EDIT-DONE ${cell} ${now()}`);
process.exit(0);
