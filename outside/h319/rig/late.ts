// Seat h319: what was typed before a summarizer model was named, behind the day on which one is named.
//   bun late.ts <lane> <port> <pi|opencode> [cell]
// Session 1 under the file that setup leaves when Enter alone answers its summarizer question: two rules typed.
// Then the person names a model in the user file (the key that setup writes), and opens two more sessions.
import { cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, V } from "./lib";

const [laneName, port, harness, cellName] = process.argv.slice(2) as [string, string, "pi" | "opencode", string?];
const lane: Lane = { name: laneName, port: Number(port) };
const cell = cellName ?? `${harness === "pi" ? "pi" : "oc"}-late`;
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const configHome = `${S}/c/${cell}`;
const repo = `${root}/repo`;
const WORDS = ["ostrava", "zq17", "kestrelbox", "quillcheck"];
const env = personEnv(lane, dataRoot, `${S}/h${V}`, configHome);
if (!existsSync(configHome)) cpSync(`${S}/cfg-nosum${V}`, configHome, { recursive: true });
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h319 -c user.email=h319@example.invalid commit -qm first"], env, repo);
}
mkdirSync(`${S}/out`, { recursive: true });
const out: Record<string, unknown> = { cell, harness, dataRoot, configHome, repo, userFileAtStart: readFileSync(userFile, "utf8"), began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 1500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const flags = (text: string): string => WORDS.filter((w) => text.toLowerCase().includes(w)).join(",");
interface Logged extends PeerRecord { bytes?: number; probe?: { blockBytes: number; block?: string; tools: string[]; has: string } }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
const summary = (label: string, from = 0): Record<string, unknown> => {
    const all = records(label).slice(from);
    const talk = all.filter((r) => r.caller === "conversation");
    const own = all.filter((r) => r.caller !== "conversation" && r.caller !== "refused-host" && r.caller !== "title");
    return {
        conversation: talk.map((r) => ({ at: r.at.slice(11, 19), blockBytes: r.probe?.blockBytes ?? 0, blockHas: flags(r.probe?.block ?? ""), block: short(r.probe?.block ?? "", 700) })),
        own: own.map((r) => ({ at: r.at.slice(11, 19), caller: r.caller, bytes: r.bytes, requestHas: r.probe?.has ?? "", reply: short(r.reply?.text ?? "", 400) })),
    };
};
interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
async function open(label: string): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${root}/${label}.jsonl`);
        return { told: pi.told, prompt: (t) => pi.prompt(t), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit() };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit() };
}
const status = (what: string): void => {
    const said = eidnara(["daemon", "status"], env, repo).out;
    steps.push({ step: what, at: now(), said: short(said.split("\n").filter((l) => /Daemon status|Capture/.test(l)).join("\n"), 900) });
    save();
};
const store = (what: string): void => {
    const q = (sql: string): string => run("sqlite3", ["-readonly", "-separator", "\t", `${dataRoot}/eidnara/context/store.db`, sql], env, repo, 30_000).out.trim();
    steps.push({ step: what, at: now(), captureJobs: q("SELECT role, CASE WHEN commit_seq IS NOT NULL THEN 'stored' WHEN abandoned_at_ms IS NOT NULL THEN 'abandoned' ELSE 'waiting' END, count(*), sum(length(text)) FROM memory_capture_jobs GROUP BY 1,2") });
    save();
};
async function session(label: string, what: string, lines: string[], waitMs: number): Promise<void> {
    const s = await open(`${cell}-${label}`);
    const told0 = [...s.told];
    for (const line of lines) {
        const from = records(`${cell}-${label}`).length;
        let answer: string;
        try {
            answer = await s.prompt(line);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1500);
        steps.push({ session: label, step: what, at: now(), typed: line, answered: short(answer, 300), ...summary(`${cell}-${label}`, from) });
        save();
    }
    await sleep(waitMs);
    steps.push({ session: label, step: `${what}: behind a wait of ${waitMs} ms, every call of the session`, at: now(), toldAtOpen: told0.filter((t) => !/^\[setStatus\]/.test(t)), told: s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)), ...summary(`${cell}-${label}`) });
    const list = await s.command("/eidnara-memory-mark list");
    steps.push({ session: label, step: "/eidnara-memory-mark list", at: now(), said: short(list, 1500), saidHas: flags(list) });
    const st = await s.command("/eidnara-status");
    steps.push({ session: label, step: "/eidnara-status", at: now(), said: short(st.replace(/[\s\S]*### Memory Project/, "### Memory Project").replace(/[\s\S]*\*\*Memory:\*\*/, "**Memory:**"), 1200) });
    save();
    await s.quit();
}

await session("s1", "no summarizer model is named: two rules typed", ["Hello.", "We always deploy from the branch named ostrava.", "Always name temporary files with the prefix zq17."], 15_000);
status("behind session 1: eidnara daemon status");
store("behind session 1: the capture queue's rows");
// The person names a model: the key that `eidnara setup` writes behind `Choose a summarizer model`.
if (harness === "opencode" && !process.env.H319_LATE_BY_FILE) {
    // In OpenCode the person names the model as the README says: `eidnara setup --harness opencode`, at a terminal.
    const setup = run("/usr/bin/bun", [`${S}/rig/tty.ts`, "180000", `${S}/rig/oc-name-model.json`, "--", "eidnara", "setup", "--harness", "opencode"], env, repo, 200_000).out;
    steps.push({ step: "the person names a summarizer model with eidnara setup --harness opencode", at: now(), said: short(setup.split("\n").filter((l) => /Fold authority|compaction\.auto|HistorySummarizer|Written|exit|No summarizer/.test(l)).join(" | "), 1500), userFile: readFileSync(userFile, "utf8"), openCodeFile: readFileSync(`${configHome}/opencode/opencode.jsonc`, "utf8") });
} else {
    const file = JSON.parse(readFileSync(userFile, "utf8")) as Record<string, unknown>;
    file.history_summarizer = { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" };
    writeFileSync(userFile, `${JSON.stringify(file, null, 2)}\n`);
    steps.push({ step: "the person names a summarizer model in the user file", at: now(), userFile: file });
}
const stopped = eidnara(["daemon", "stop"], env, repo).out;
steps.push({ step: "eidnara daemon stop (the harness is closed; the next session starts the daemon with the new file)", at: now(), said: short(stopped.split("\n").filter((l) => l.trim()).slice(0, 3).join(" | "), 300) });
await session("s2", "a model is named: a session that states one new rule", ["Good morning.", "Never push to the vendor directory named kestrelbox."], 40_000);
status("behind session 2: eidnara daemon status");
store("behind session 2: the capture queue's rows");
await session("s3", "a third session: what it is given unasked", ["Hello again."], 8_000);
store("behind session 3: the capture queue's rows");
const done = eidnara(["daemon", "stop"], env, repo).out;
steps.push({ step: "eidnara daemon stop", at: now(), said: short(done.split("\n").filter((l) => l.trim()).slice(0, 3).join(" | "), 300) });
if (/stopped/.test(done)) run("rm", ["-rf", dataRoot], env, repo, 120_000);
out.ended = new Date().toISOString();
save();
console.log(`LATE-DONE ${cell} ${now()}`);
process.exit(0);
