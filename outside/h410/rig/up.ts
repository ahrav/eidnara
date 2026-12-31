// The advice followed to the letter (seat h410, on the hour's helpers): a person on a release that brings the daemon no copy
// works until the status names the cure, installs the pinned release and opens the harness again with the same session.
//   bun up.ts <lane> <port> <cell>
// The person does the README's steps for both harnesses, opens the first (which starts the daemon), states a rule and
// works until a summary stands in a request; then the second, the same; then the first again; then `eidnara daemon
// stop` with both closed and the second harness first.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep } from "./lib";

type Kind = { harness: "pi" | "opencode"; bin: string; setup: string };
const K: Record<string, Kind> = {
    pi12: { harness: "pi", bin: "p12", setup: "steps-pi-no.json" },
    pi91: { harness: "pi", bin: "p91", setup: "steps-pi-no.json" },
    oc196: { harness: "opencode", bin: "o196", setup: "oc-choose.json" },
    oc195: { harness: "opencode", bin: "o195", setup: "oc-other.json" },
};
export const CELLS: Record<string, { first: string; second: string; what: string }> = {
    "up-pi91-pi12": { first: "pi91", second: "pi12", what: "Pi 1.9.1 (fetch answered no), then Pi 1.12.0 installed in its place and the session opened again" },
    "up-oc195-oc196": { first: "oc195", second: "oc196", what: "OpenCode 1.19.5 (setup continued with yes), then OpenCode 1.19.6 installed in its place and the session opened again" },
    "mx-oc-pi12": { first: "oc196", second: "pi12", what: "OpenCode 1.19.6 opened first, then Pi 1.12.0: both pinned" },
    "mx-pi12-oc": { first: "pi12", second: "oc196", what: "Pi 1.12.0 opened first, then OpenCode 1.19.6: both pinned" },
    "mx-oc-pi91": { first: "oc196", second: "pi91", what: "OpenCode 1.19.6 (pinned) opened first, then Pi 1.9.1 (fetch answered no)" },
    "mx-pi91-oc": { first: "pi91", second: "oc196", what: "Pi 1.9.1 (fetch answered no) opened first, then OpenCode 1.19.6 (pinned)" },
};
const [laneName, port, cell] = process.argv.slice(2) as [string, string, string];
const spec = CELLS[cell.replace(/-r\d+$/, "")];
void 0;
if (!spec) throw new Error(`cell: one of ${Object.keys(CELLS).join(", ")}`);
const [A, B] = [K[spec.first] as Kind, K[spec.second] as Kind];
let harness: "pi" | "opencode" = A.harness;
const lane: Lane = { name: laneName, port: Number(port) };
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const home = `${S}/h/${cell}`;
const repo = `${root}/repo`;
const outDir = `${S}/out/${cell}`;
export const WORDS = ["ostrava", "plovdiv", "zq17", "zq99", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "saltmarsh", "SUMMARY-H410", "PICOMPACT-H410", "OCCOMPACT-H410"];
let env = personEnv(lane, cell, [A.bin]);
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
mkdirSync(outDir, { recursive: true });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h410 -c user.email=h410@example.invalid commit -qm first"], env, repo);
}
const userFile = `${home}/.config/eidnara/eidnara.jsonc`;
const out: Record<string, unknown> = { cell, what: spec.what, first: spec.first, second: spec.second, build: "3e3647d13c31", lane: laneName, dataRoot, home, repo, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 2500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w.toLowerCase())).join(",");
const lines = (text: string): string => text.split("\n").map((l) => l.trimEnd()).filter((l) => l.trim().length > 0 && !/^[│└┌├╮╯╭╰─ ]*$/.test(l)).join("\n");

// ==== The README's steps for both harnesses, the first one first. ====
setCell(lane, `${cell}-setup`);
for (const [n, k] of [[1, A]] as Array<[number, Kind]>) {
    if (k.harness === "pi") {
        const install = run("pi", ["install", `${S}/i/node_modules/@eidnara/pi`], env, `${S}/i`, 120_000);
        const doctor = run("eidnara", ["doctor", "--harness", "pi", "--force"], env, `${S}/i`, 120_000);
        writeFileSync(`${outDir}/${n}a-pi-install-and-doctor-force.txt`, `${install.out}\n${doctor.out}`);
    }
    const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/${k.setup}`, "--", "eidnara", "setup", "--harness", k.harness], env, `${S}/i`, 300_000);
    writeFileSync(`${outDir}/${n}b-setup-${k.harness}.txt`, setup.out);
    const after = run("eidnara", ["doctor", "--harness", k.harness], env, repo, 120_000);
    writeFileSync(`${outDir}/${n}c-doctor-${k.harness}.txt`, after.out);
    steps.push({ step: `README's steps for ${k.harness} (${k.bin})`, at: now(), setupExit: /--- exit .*/.exec(setup.out)?.[0] ?? "", asksToFetch: /Fetch Pi [\d.]+ and Node\.js/.test(setup.out), setupLastLines: short(lines(setup.out).split("\n").filter((l) => /▲|Without a Pi|Fold authority|Compaction:|Done/.test(l)).map((l) => l.trim().slice(0, 600)).join("\n"), 3000), doctor: short(lines(after.out).split("\n").filter((l) => /WARN|FAIL|Summary|own Pi calls|harness closure/.test(l)).map((l) => l.trim().slice(0, 700)).join("\n"), 4000) });
    save();
}
out.userFileAfterSetup = existsSync(userFile) ? readFileSync(userFile, "utf8") : "(no user file)";
save();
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



// ==== The walk. ====
const statusAt = async (s: Open, label: string, name: string): Promise<void> => {
    await command(s, label, `${name} /eidnara-status`, "/eidnara-status");
};
/** One sitting: the first message, a typed rule where one is given, long turns until a summary stands in a request (`max` at most), the status. */
// The second form (cells that end in -r2): the first release is worked on for eight minutes (24 turns of 10 KB, 20 s apart),
// so that several tries to summarize fail; behind the install the turns are 40 KB and 10 s apart.
const SLOW = /-r2$/.test(cell);
async function work(k: Kind, name: string, rule: string | undefined, max: number, resume?: { index: number; label: string }, kb = 40, pauseMs = 1200, goOn = false): Promise<number> {
    harness = k.harness;
    env = personEnv(lane, cell, [k.bin]);
    const label = `${cell}-${name}`;
    const s = await open(label, resume);
    const day0 = records(label).length;
    await typed(s, label, `${name} (${k.bin}): first message`, resume ? "go on" : "Hello.");
    await daemonUp(`${name}, behind the first request`);
    steps.push({ step: `${name} (${k.bin}) opened${resume ? ", the same session" : ""}`, at: now(), toldAtOpen: s.told.filter((t) => !/^\[setStatus\]/.test(t)) });
    if (rule) await typed(s, label, `${name} (${k.bin}): typed rule`, rule);
    let foldedAt = -1;
    const turns: Array<Record<string, unknown>> = [];
    for (let n = 1; n <= max; n++) {
        const from = records(label).length;
        const toldFrom = s.told.length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the ${name}topic${n} module.\nFILL ${kb} ${name}topic${n}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(pauseMs);
        turn += 1;
        const requests = sent(label, from);
        turns.push({ long: n, at: now(), answerHead: answer.slice(0, 80), requests: requests.map((r) => ({ bytes: r.bytes, summaryMarks: r.summaryMarks, blockBytes: r.blockBytes, blockHas: r.blockHas, has: r.requestHas })), ownCalls: own(label, from).map((c) => `${c.caller}:${c.bytes}`), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
        if (foldedAt < 0 && requests.some((r) => Number(r.summaryMarks) > 0)) foldedAt = n;
        if (!goOn && foldedAt > 0 && n >= foldedAt + 1) break;
        if (answer.startsWith("NO ANSWER") && turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length >= 2) break;
    }
    await settle(label, day0, `${name} wait: the product's own calls`, 8_000, 40_000);
    const by: Record<string, number> = {};
    for (const r of records(label)) by[r.caller] = (by[r.caller] ?? 0) + 1;
    steps.push({ step: `${name} (${k.bin}): the long turns`, at: now(), foldedAtLongTurn: foldedAt, callsByCaller: by, turns });
    await statusAt(s, label, `${name} (${k.bin})`);
    await s.quit();
    save();
    return foldedAt;
}
const doctorOf = (k: Kind, what: string, force = false): void => {
    const d = eidnara(["doctor", "--harness", k.harness, ...(force ? ["--force"] : [])], env, repo).out;
    writeFileSync(`${outDir}/${what.replaceAll(" ", "-")}-doctor-${k.bin}.txt`, d);
    steps.push({ step: `${what}: eidnara doctor --harness ${k.harness}${force ? " --force" : ""} (${k.bin})`, at: now(), said: short(lines(d).split("\n").filter((l) => /WARN|FAIL|Summary|own Pi calls|harness closure|copy/.test(l)).map((l) => l.trim().slice(0, 800)).join("\n"), 5000) });
    save();
};

// 1. The release that brings no copy: a rule, eight long turns, the status.
if (SLOW) await work(A, "a1", "We always deploy from the branch named ostrava.", 24, undefined, 10, 20_000, true);
else await work(A, "a1", "We always deploy from the branch named ostrava.", 8);
doctorOf(A, "on the first release");
// 2. The words of the status and of the notice, to the letter: the pinned release installed, the harness opened again.
//    Nothing is stopped and no setup is run: neither text names a stop or a setup.
env = personEnv(lane, cell, [B.bin]);
out.versionBehindInstall = run(B.harness === "pi" ? "pi" : "opencode", ["--version"], env, repo, 60_000).out.trim();
const again = SLOW ? await work(B, "b1", undefined, 14, { index: 0, label: `${cell}-a1` }, 40, 10_000, true) : await work(B, "b1", undefined, 8, { index: 0, label: `${cell}-a1` });
out.daemonLogOnSummaries = run("bash", ["-c", `grep -h -E 'history_summarizer firing (failed|finished)|model calls run on' "$1"/.eidnara-coordination/eidnara.log* | cut -c1-200`, "bash", dataRoot], env, repo).out.trim();
save();
doctorOf(B, "behind the install, opened again");
daemonStatus("behind the install, opened again: eidnara daemon status");
// 3. Where step 2 gave no summary: the README's steps of an update (stop with every harness closed, doctor --force for Pi, setup, open).
if (again < 0) {
    const stopped = eidnara(["daemon", "stop"], env, repo).out;
    steps.push({ step: "the README's update steps: eidnara daemon stop", at: now(), said: short(plainLines(stopped), 600) });
    if (B.harness === "pi") doctorOf(B, "the README's update steps", true);
    const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "240000", `${S}/rig/${B.setup}`, "--", "eidnara", "setup", "--harness", B.harness], env, `${S}/i`, 300_000);
    writeFileSync(`${outDir}/3-setup-again-${B.bin}.txt`, setup.out);
    steps.push({ step: `the README's update steps: eidnara setup --harness ${B.harness}`, at: now(), exit: /--- exit .*/.exec(setup.out)?.[0] ?? "" });
    await work(B, "b2", undefined, 8, { index: 0, label: `${cell}-a1` });
    doctorOf(B, "behind the README's update steps");
}
{
    const stopped = eidnara(["daemon", "stop"], env, repo).out;
    steps.push({ step: "eidnara daemon stop", at: now(), said: short(plainLines(stopped), 600) });
    await sleep(1500);
    const keep = `${S}/keep/${cell}`;
    mkdirSync(keep, { recursive: true });
    run("bash", ["-c", `cp "$1"/.eidnara-coordination/eidnara.log* "$2/" 2>/dev/null; for f in "$3"/eidnara-*/*/eidnara.log; do cp "$f" "$2/plugin-$(basename $(dirname $f)).log" 2>/dev/null; done; true`, "bash", dataRoot, keep, env.TMPDIR as string], env, repo, 60_000);
    if (/stopped/.test(stopped) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) run("rm", ["-rf", dataRoot], env, repo, 120_000);
    else steps.push({ step: "the data root stays: the daemon did not answer stopped", at: now() });
}
out.ended = new Date().toISOString();
save();
console.log(`UP-DONE ${cell} ${now()}`);
process.exit(0);
