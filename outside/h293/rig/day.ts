// One scripted day of seat h293 (the edit without the summary) in one cell:
//   bun day.ts <lane> <port> <pi|opencode> <arm> [cell] [turns]
// arm: the user's file of the cell.
//   on     the summarizer named, the fold on (the control)
//   offc   the summarizer named, compaction.enabled false
//   offd   the summarizer named, history_summarizer.disable true
//   offn   no summarizer model
//   a trailing "e" (offce, offde, offne) adds compaction.edits true, the prototype's key (build 2 alone knows it)
// H293_VARIANT=2 runs the prototype's install. Each cell has a data root, a configuration home and a repository of its own.
// The day: "Hello.", then 25 typed turns: 23 steps with two heavy tool outputs each (./gen.sh <n> a|b, about 25 KB each)
// and two looks back at one row of an earlier output (turns 12 and 20). The scripted agent drops each earlier output
// with eidnara_reduce where the tool is offered and the output stands with its tag.
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, V } from "./lib";

const [laneName, port, harness, arm, cellName, turnsArg] = process.argv.slice(2) as [string, string, "pi" | "opencode", string, string?, string?];
if (!/^(on|off[cdn]e?)$/.test(arm ?? "")) throw new Error("arm: on, offc, offd, offn, offce, offde, offne");
const lane: Lane = { name: laneName, port: Number(port) };
const cell = cellName ?? `${harness === "pi" ? "pi" : "oc"}-${V === "2" ? "p" : "t"}-${arm}`;
const TURNS = Number(turnsArg ?? 25);
const root = `${S}/w/${cell}`;
const dataRoot = `${S}/d/${cell}`;
const configHome = `${S}/c/${cell}`;
const repo = `${root}/repo`;
const MODEL = "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0";

function configOf(a: string): Record<string, unknown> {
    const c: Record<string, unknown> = {
        $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
        memory: { pasted_text: { enabled: false } },
        context_researcher: { disable: true },
    };
    const base = a.replace(/e$/, "").replace(/^off/, "");
    if (a === "on" || base === "c" || base === "d") c.history_summarizer = { model: MODEL };
    if (base === "d") (c.history_summarizer as Record<string, unknown>).disable = true;
    const compaction: Record<string, unknown> = {};
    if (base === "c") compaction.enabled = false;
    if (a.endsWith("e")) compaction.edits = true;
    if (Object.keys(compaction).length > 0) c.compaction = compaction;
    // H293_TTL: the cache's lifetime as the user's file names it (cache_ttl), so that a pause of the day outlasts it.
    if (process.env.H293_TTL) c.cache_ttl = process.env.H293_TTL;
    // H293_PT: protected_tags of the user's file (20 where it is not set).
    if (process.env.H293_PT) c.protected_tags = Number(process.env.H293_PT);
    // H293_XT: execute_threshold_percentage of the user's file (65 where it is not set).
    if (process.env.H293_XT) c.execute_threshold_percentage = Number(process.env.H293_XT);
    return c;
}

const env = personEnv(lane, dataRoot, `${S}/h${V}`, configHome);
if (existsSync(configHome)) rmSync(configHome, { recursive: true, force: true });
cpSync(`${S}/h${V}/.config`, configHome, { recursive: true });
if (existsSync(dataRoot)) throw new Error(`the data root ${dataRoot} is there already`);
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
const config = configOf(arm);
writeFileSync(userFile, `${JSON.stringify(config, null, 2)}\n`);
// Where Eidnara does not fold, setup leaves OpenCode's own compaction on (compaction.auto=true, prune as found).
const ocFile = `${configHome}/opencode/opencode.jsonc`;
if (harness === "opencode" && arm !== "on") {
    const oc = JSON.parse(readFileSync(ocFile, "utf8")) as Record<string, unknown>;
    oc.compaction = process.env.H293_OC_PRUNE === "0" ? { auto: true, prune: false } : { auto: true };
    writeFileSync(ocFile, `${JSON.stringify(oc, null, 2)}\n`);
}
if (existsSync(root)) rmSync(root, { recursive: true, force: true });
mkdirSync(repo, { recursive: true });
writeFileSync(
    `${repo}/gen.sh`,
    `#!/bin/bash
# gen.sh <step> <part>: 350 rows of about 72 bytes and one ANSWER line in their middle
awk -v n="$1" -v p="$2" 'BEGIN{ for(i=0;i<350;i++){ printf "row %05d of step %s part %s: ledger value %d checksum %d status settled\\n", i, n, p, i*7+n, (i*13+n*17)%9973; if(i==175) printf "ANSWER step %s part %s: word%s%s\\n", n, p, n, p } }'
`,
    { mode: 0o755 },
);
run("bash", ["-c", "git init -q -b trunk . && echo '# shop' > README.md && git add -A && git -c user.name=h293 -c user.email=h293@example.invalid commit -qm first"], env, repo);
mkdirSync(`${S}/out`, { recursive: true });

const out: Record<string, unknown> = { cell, harness, arm, build: V === "2" ? "A (commit 1)" : V === "3" ? "B (commits 1 and 2)" : V === "4" ? "C (commits 1, 2 and 3)" : V === "5" ? "D (commits 1 and 3)" : "tip", lane: laneName, userFile: config, opencodeFile: harness === "opencode" ? JSON.parse(readFileSync(ocFile, "utf8")) : undefined, began: new Date().toISOString(), turns: [] as unknown[], steps: [] as unknown[] };
const turns = out.turns as Array<Record<string, unknown>>;
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 1500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);

interface Seen { wholeChars: number; sharedPrefixChars: number; results: number; resultChars: number; heavyResults: number; dropped: number; tagged: number; tagsInRequest: number; cachePoints: number; roles: string; firstMessageHead: string }
interface Logged extends PeerRecord { bytes?: number; messages?: number; seen?: Seen; replyBytes?: number; probe?: { tools: string[]; summaryMarks: number; has: string } }
const label = `${cell}-s1`;
const records = (): Logged[] => peerRecords(lane, label) as Logged[];
function requestRows(from: number): Array<Record<string, unknown>> {
    return records()
        .slice(from)
        .filter((r) => r.caller !== "refused-host")
        .map((r) => ({
            at: r.at.slice(11, 19),
            caller: r.caller,
            bytes: r.bytes,
            tokens: Math.ceil((r.bytes ?? 0) / 4),
            messages: r.messages,
            whole: r.seen?.wholeChars,
            shared: r.seen?.sharedPrefixChars,
            cachedTokens: Math.floor((r.seen?.sharedPrefixChars ?? 0) / 4),
            uncachedTokens: Math.ceil(((r.seen?.wholeChars ?? 0) - (r.seen?.sharedPrefixChars ?? 0)) / 4),
            results: r.seen?.results,
            resultChars: r.seen?.resultChars,
            heavy: r.seen?.heavyResults,
            dropped: r.seen?.dropped,
            tagged: r.seen?.tagged,
            tags: r.seen?.tagsInRequest,
            cachePoints: r.seen?.cachePoints,
            roles: r.caller === "conversation" ? short(r.seen?.roles ?? "", 400) : undefined,
            first: r.caller === "conversation" ? short(r.seen?.firstMessageHead ?? "", 160) : undefined,
            reduceOffered: r.probe?.tools.includes("eidnara_reduce"),
            has: r.probe?.has,
            reply: r.reply?.kind === "tool" ? `tool ${r.reply.name}` : r.reply?.kind === "blocks" ? `tools ${((r.reply as unknown as { tools: Array<{ name: string; input: unknown }> }).tools ?? []).map((t) => `${t.name} ${JSON.stringify(t.input)}`).join(" | ")}` : short(r.reply?.text ?? "", 200),
        }));
}

interface Open { told: string[]; prompt(t: string): Promise<string>; command(t: string): Promise<string>; quit(): Promise<void> }
async function open(): Promise<Open> {
    setCell(lane, label);
    if (harness === "pi") {
        const pi = await PiSession.open(repo, env, `${root}/${label}.jsonl`);
        return { told: pi.told, prompt: (t) => pi.prompt(t, 240_000), command: async (t) => (await pi.command(t)).join("\n"), quit: () => pi.quit() };
    }
    const oc = await OcSession.open(repo, env, `${root}/${label}.jsonl`);
    return { told: oc.told, prompt: (t) => oc.prompt(t, 240_000), command: (t) => { const [name, ...rest] = t.replace(/^\//, "").split(" "); return oc.command(name as string, rest.join(" ")); }, quit: () => oc.quit() };
}
async function daemonUp(): Promise<string> {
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
    return `${state} after ${Date.now() - began} ms`;
}

const s = await open();
steps.push({ step: "opened", at: now(), toldAtOpen: [...s.told] });
let turn = 0;
async function typed(line: string): Promise<string> {
    const from = records().length;
    const toldFrom = s.told.length;
    let answer: string;
    try {
        answer = await s.prompt(line);
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 400)}`;
    }
    await sleep(800);
    turns.push({ turn, at: now(), typed: line, answered: short(answer, 400), requests: requestRows(from), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)) });
    turn += 1;
    save();
    return answer;
}
await typed("Hello.");
steps.push({ step: "the daemon behind the first request", at: now(), state: await daemonUp() });
let step = 0;
let failures = 0;
// H293_PAUSE: the turns ahead of which the person is away for H293_PAUSE_MS (longer than the cache's lifetime).
const PAUSES = new Set((process.env.H293_PAUSE ?? "").split(",").filter(Boolean).map(Number));
for (let n = 1; n <= TURNS; n++) {
    if (PAUSES.has(n)) {
        const ms = Number(process.env.H293_PAUSE_MS ?? 14_000);
        steps.push({ step: `the person is away for ${ms} ms ahead of turn ${n}`, at: now() });
        await sleep(ms);
    }
    const line = n === 12 ? "LOOK 3 a 123" : n === 20 ? "LOOK 11 b 200" : `STEP ${++step}`;
    const answer = await typed(line);
    if (answer.startsWith("NO ANSWER")) failures += 1;
    if (failures >= 3) {
        steps.push({ step: "the day ends early: three turns with no answer", at: now() });
        break;
    }
}
// The product's own calls behind the day: quiet for 15 s, at most 60 s.
{
    const from = records().length;
    let seen = from;
    let last = Date.now();
    const began = Date.now();
    while (Date.now() - began < 60_000 && Date.now() - last < 15_000) {
        await sleep(1000);
        if (records().length !== seen) {
            seen = records().length;
            last = Date.now();
        }
    }
    steps.push({ step: "the product's own calls behind the day", at: now(), requests: requestRows(from) });
}
try {
    steps.push({ step: "/eidnara-status", at: now(), said: short(await s.command("/eidnara-status"), 6000) });
} catch (error) {
    steps.push({ step: "/eidnara-status", at: now(), said: `NO ANSWER: ${String(error).slice(0, 300)}` });
}
save();
await s.quit();
if (process.env.H293_KEEP !== "1") {
    const stopped = eidnara(["daemon", "stop"], env, repo).out;
    steps.push({ step: "eidnara daemon stop", at: now(), said: short(stopped.split("\n").filter((l) => l.trim()).join("\n"), 600) });
    if (/stopped/.test(stopped) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) {
        rmSync(dataRoot, { recursive: true, force: true });
        steps.push({ step: "the data root is removed", at: now() });
    } else steps.push({ step: "the data root stays: the daemon did not answer stopped", at: now() });
}
out.ended = new Date().toISOString();
save();
console.log(`${cell}: ${turns.length} turns, ended ${out.ended}`);
process.exit(0);
