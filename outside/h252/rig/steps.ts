// A run of typed steps on a cell of seat h252: bun steps.ts <lane> <port> <spec.json>
// spec: { cell, label, harness, config?, ocTools?, piExtra?, sessions: [{ open: "new" | "resume:s1", name, steps: [...] }], scan? }
// a step: { type, what } | { cmd } | { settle: [quietMs, maxMs] } | { sleep: ms } | { config: {...} } | { daemon: "status" | "stop" }
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep } from "./lib";

const [laneName, port, specFile] = process.argv.slice(2) as [string, string, string];
const spec = JSON.parse(readFileSync(specFile, "utf8")) as { cell: string; label: string; harness: "pi" | "opencode"; config?: Record<string, unknown>; ocTools?: Record<string, boolean> | null; piExtra?: string; words?: string[]; scan?: boolean; sessions: Array<{ open: string; name: string; steps: Array<Record<string, any>> }> };
const lane: Lane = { name: laneName, port: Number(port) };
const { cell, label: runLabel, harness } = spec;
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const configHome = `${S}/c/${cell}`;
const repo = `${root}/repo`;
const WORDS = spec.words ?? ["ostrava", "plovdiv", "zq17", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "ksiramat", "SUMMARY-H252", "vx77", "harrowgate", "juniperlake", "saltmarsh"];
const env = personEnv(lane, dataRoot, `${S}/h`, configHome);
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
const ocFile = `${configHome}/opencode/opencode.jsonc`;
const writeConfig = (config: Record<string, unknown>): void => writeFileSync(userFile, `${JSON.stringify(config, null, 2)}\n`);
if (!existsSync(configHome)) cpSync(`${S}/h/.config`, configHome, { recursive: true });
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h252 -c user.email=h252@example.invalid commit -qm first"], env, repo);
}
if ((spec as { project?: unknown }).project !== undefined) {
    mkdirSync(`${repo}/.eidnara`, { recursive: true });
    writeFileSync(`${repo}/.eidnara/eidnara.jsonc`, `${JSON.stringify((spec as { project?: unknown }).project, null, 2)}\n`);
}
if (spec.config) writeConfig(spec.config);
if (harness === "opencode" && spec.ocTools !== undefined) {
    const oc = JSON.parse(readFileSync(ocFile, "utf8")) as Record<string, unknown>;
    if (spec.ocTools === null) delete oc.tools;
    else oc.tools = spec.ocTools;
    writeFileSync(ocFile, `${JSON.stringify(oc, null, 2)}\n`);
}
mkdirSync(`${S}/out`, { recursive: true });
const out: Record<string, unknown> = { run: runLabel, cell, harness, lane: laneName, userFileAtStart: existsSync(userFile) ? JSON.parse(readFileSync(userFile, "utf8")) : null, ocTools: spec.ocTools, piExtra: spec.piExtra, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${runLabel}.json`, JSON.stringify(out, null, 1));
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
function sent(label: string, from = 0): Array<Record<string, unknown>> {
    return records(label)
        .slice(from)
        .filter((r) => r.caller === "conversation")
        .map((r) => {
            const { system, talk, tools, toolNames } = textsOf(r);
            const memory = /<project-memory>[\s\S]*?<\/project-memory>/.exec(`${talk}\n${system}`)?.[0];
            return { at: r.at.slice(11, 19), bytes: r.bytes, messages: r.messages, eidnaraTools: toolNames.filter((n) => /eidnara|memory_|todowrite/.test(n)), guidanceNames: ["eidnara_memory", "eidnara_search", "eidnara_note"].map((n) => `${n}:${system.split(n).length - 1}`).join(" "), reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : short(r.reply?.text ?? "", 200), block: memory ? short(memory, 1800) : null, blockHas: flags(memory ?? ""), requestHas: flags(`${system}\n${talk}`), summaryInRequest: r.cut ? (r.cut.messages ?? []).some((m) => m.hasSummary) : /SUMMARY-H252/.test(`${talk}\n${system}`), toolAnswer: tools ? short(tools.split("\n").filter(Boolean).slice(-40).join("\n"), 2500) : null, toolHas: flags(tools) };
        });
}
function own(label: string, from = 0): Array<Record<string, unknown>> {
    return records(label)
        .slice(from)
        .filter((r) => r.caller !== "conversation" && r.caller !== "refused-host")
        .map((r) => {
            const whole = JSON.stringify(r.body ?? r.cut ?? "");
            return { at: r.at.slice(11, 19), caller: r.caller, bytes: r.bytes, requestHas: flags(whole), holdsMemories: /"existing_memories":\[\{|<project-memory>|User stated:/.test(whole), reply: short(r.reply?.text ?? "", 400), replyHas: flags(r.reply?.text ?? "") };
        });
}

let lastBlock = "";
interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
const ORDER: Record<string, number> = { s1: 0, s3: 1, s2: 2 };
async function open(label: string, how: string): Promise<Open> {
    setCell(lane, label);
    const resume = /^resume:([\w-]+)$/.exec(how)?.[1];
    if (harness === "pi") {
        let extra = spec.piExtra ?? "";
        if (resume) {
            const dir = `${S}/h/.pi/agent/sessions/--${repo.slice(1).replaceAll("/", "-")}--`;
            const file = readdirSync(dir).filter((f) => f.endsWith(".jsonl")).sort()[/^\d+$/.test(resume) ? Number(resume) : (ORDER[resume] ?? 0)];
            extra += ` --session ${dir}/${file}`;
            steps.push({ step: `resumes Pi's session file ${file}`, at: now() });
        }
        const pi = await PiSession.open(repo, env, `${root}/${label}.jsonl`, extra);
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit() };
    }
    let session: string | undefined;
    if (resume) {
        const record = existsSync(`${root}/${runLabel}-${resume}.jsonl`) ? `${root}/${runLabel}-${resume}.jsonl` : `${root}/${cell}-${resume}.jsonl`;
        const first = readFileSync(record, "utf8").split("\n").find((l) => l.includes('"opened"')) ?? "{}";
        session = (JSON.parse(first) as { session?: { id?: string } }).session?.id;
        steps.push({ step: `resumes OpenCode's session ${session}`, at: now() });
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`, session);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit() };
}
for (const session of spec.sessions) {
    const label = `${runLabel}-${session.name}`;
    const s = await open(label, session.open);
    await sleep(1500);
    steps.push({ step: `${session.name} opened (${session.open})`, at: now(), toldAtOpen: s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 700)) });
    const day0 = records(label).length;
    for (const step of session.steps) {
        const from = records(label).length;
        const toldFrom = s.told.length;
        if (typeof step.type === "string") {
            // {{id:WORD}} stands for the id of the memory whose line in the last block seen holds WORD.
            step.type = step.type.replace(/\{\{id:(\w+)\}\}/g, (_m: string, w: string) => new RegExp(`(mem_[0-9a-f]{32})[^\\n]*${w}`).exec(lastBlock)?.[1] ?? "mem_00000000000000000000000000000000");
            let answer: string;
            try {
                answer = await s.prompt(step.type);
            } catch (error) {
                answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
            }
            await sleep(900);
            for (const r of sent(label, from)) if (typeof r.block === "string") lastBlock = r.block;
            steps.push({ session: session.name, step: step.what ?? "typed", at: now(), typed: short(step.type, 300), answered: short(answer, 2500), answerHas: flags(answer), modelWasSent: sent(label, from), ownCalls: own(label, from), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 700)) });
        } else if (typeof step.cmd === "string") {
            step.cmd = step.cmd.replace(/\{\{id:(\w+)\}\}/g, (_m: string, w: string) => new RegExp(`(mem_[0-9a-f]{32})[^\\n]*${w}`).exec(lastBlock)?.[1] ?? "mem_00000000000000000000000000000000");
            let said: string;
            try {
                said = await s.command(step.cmd);
            } catch (error) {
                said = `NO ANSWER: ${String(error).slice(0, 400)}`;
            }
            steps.push({ session: session.name, step: step.cmd, at: now(), said: short(said, 4500), saidHas: flags(said), modelCalls: records(label).length - from });
        } else if (Array.isArray(step.settle)) {
            const [quietMs, maxMs] = step.settle as [number, number];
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
            steps.push({ session: session.name, step: "wait: the product's own calls since the session opened", at: now(), waitedMs: Date.now() - began, ownCalls: own(label, day0), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 700)) });
        } else if (typeof step.sleep === "number") await sleep(step.sleep);
        else if (step.config) {
            writeConfig(step.config as Record<string, unknown>);
            steps.push({ session: session.name, step: "the person changes the user file", at: now(), userFile: step.config });
        } else if (step.project !== undefined) {
            mkdirSync(`${repo}/.eidnara`, { recursive: true });
            if (step.project === null) rmSync(`${repo}/.eidnara/eidnara.jsonc`, { force: true });
            else writeFileSync(`${repo}/.eidnara/eidnara.jsonc`, `${JSON.stringify(step.project, null, 2)}\n`);
            steps.push({ session: session.name, step: "the person changes the project's file .eidnara/eidnara.jsonc", at: now(), projectFile: step.project });
        } else if (typeof step.peerDelay === "number") {
            writeFileSync(`${S}/peer-${lane.name}/delay`, String(step.peerDelay));
            steps.push({ session: session.name, step: `the scripted extractor answers ${step.peerDelay} ms late from here on`, at: now() });
        } else if (typeof step.peerFlag === "string") {
            writeFileSync(`${S}/peer-${lane.name}/${step.peerFlag}`, "1");
            steps.push({ session: session.name, step: `the scripted model's flag ${step.peerFlag} is set`, at: now() });
        } else if (step.daemon) {
            steps.push({ session: session.name, step: `eidnara daemon ${step.daemon}`, at: now(), said: short(eidnara(["daemon", String(step.daemon)], env, repo).out.split("\n").filter((l) => /Daemon status|Capture|stopped|running/.test(l)).join("\n"), 1500) });
        }
        save();
    }
    await s.quit();
    steps.push({ step: `${session.name} closed`, at: now(), told: s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 700)) });
    save();
}
if (spec.scan !== false) {
    const found = run("bash", ["-c", `find "$1" -type f -size -80M ! -path '*/pi-runner/*' ! -path '*/node_modules/*' ! -name '*.onnx' ! -name 'eidnara-host*' 2>/dev/null`, "bash", `${dataRoot}/eidnara`], env, repo, 60_000).out.split("\n").filter(Boolean);
    const byWord: Record<string, string> = {};
    for (const w of WORDS) {
        const g: Record<string, number> = {};
        for (const file of found) {
            let text: string;
            try {
                text = readFileSync(file, "latin1").toLowerCase();
            } catch {
                continue;
            }
            const n = text.split(w.toLowerCase()).length - 1;
            const key = /store\.db/.test(file) ? "S" : /kernel\.sqlite/.test(file) ? "K" : /artifacts/.test(file) ? "A" : file.replace(`${dataRoot}/eidnara/`, "");
            if (n > 0) g[key] = (g[key] ?? 0) + n;
        }
        if (Object.keys(g).length) byWord[w] = Object.entries(g).map(([k, v]) => `${k}${v}`).join(" ");
    }
    out.store = byWord;
    out.daemonStatus = short(eidnara(["daemon", "status"], env, repo).out.split("\n").filter((l) => /Daemon status|Capture/.test(l)).join("\n"), 1200);
}
out.ended = new Date().toISOString();
out.userFileAtEnd = existsSync(userFile) ? readFileSync(userFile, "utf8") : null;
save();
console.log(`RUN-DONE ${runLabel} ${now()}`);
process.exit(0);
