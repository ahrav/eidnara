// One cell of seat h229's walk: bun cell.ts <lane> <port> <pi|opencode> <variant> <phases> [suffix]
// variant: ship | nosum | memoff | capoff | compoff | sumdis | injoff | alloff   (the user's eidnara.jsonc of the cell)
// phases: letters of A (session 1: write, search, capture, correct), B (session 2: what the next session is given),
//         C (a long session until a fold), in the order given. suffix: a label behind the cell's name, as "-on".
// Each cell has a data root, a configuration home and a repository of its own; with a suffix the cell goes on with
// the data root and the repository that the cell of the same harness and the name in CELL_ROOT made.
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { eidnara, type Lane, now, OcSession, type PeerRecord, peerRecords, personEnv, PiSession, run, S, setCell, sleep, waitFor } from "./lib";

const [laneName, port, harness, variant, phases, suffix = ""] = process.argv.slice(2) as [string, string, "pi" | "opencode", string, string, string?];
const lane: Lane = { name: laneName, port: Number(port) };
const rootName = process.env.CELL_ROOT ?? `${harness === "pi" ? "pi" : "oc"}-${variant}`;
const cell = `${rootName}${suffix}`;
const root = `${S}/w/${rootName}`;
const dataRoot = `${S}/d/${rootName}`;
const configHome = `${S}/c/${rootName}`;
const repo = `${root}/repo`;

const BASE: Record<string, unknown> = {
    $schema: "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
    history_summarizer: { model: "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
    memory: { pasted_text: { enabled: false } },
    context_researcher: { disable: true },
};
function configOf(v: string): Record<string, unknown> {
    const c = JSON.parse(JSON.stringify(BASE)) as Record<string, Record<string, unknown>>;
    if (v === "nosum") return { $schema: BASE.$schema };
    if (v === "memoff") (c.memory as Record<string, unknown>).enabled = false;
    if (v === "capoff") (c.memory as Record<string, unknown>).auto_capture = false;
    if (v === "injoff") (c.memory as Record<string, unknown>).auto_inject = { enabled: false };
    if (v === "compoff") c.compaction = { enabled: false };
    if (v === "sumdis") (c.history_summarizer as Record<string, unknown>).disable = true;
    if (v === "alloff") (c as Record<string, unknown>).enabled = false;
    if (v === "asoff") (c.memory as Record<string, unknown>).auto_search = { enabled: false };
    return c;
}

const env = personEnv(lane, dataRoot, `${S}/h`, configHome);
if (!existsSync(configHome)) cpSync(`${S}/h/.config`, configHome, { recursive: true });
mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
const config = variant === "asis" ? (JSON.parse(readFileSync(userFile, "utf8")) as Record<string, unknown>) : configOf(variant);
if (variant !== "asis") writeFileSync(userFile, `${JSON.stringify(config, null, 2)}\n`);
if (!existsSync(`${repo}/.git`)) {
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h229 -c user.email=h229@example.invalid commit -qm first"], env, repo);
}
mkdirSync(`${S}/out`, { recursive: true });
// A project's own file, for the variants that the README gives a project: capture off, memory off.
const projectFile = `${repo}/.eidnara/eidnara.jsonc`;
const projectConfig = variant === "projcap" ? { memory: { auto_capture: false } } : variant === "projmem" ? { memory: { enabled: false } } : undefined;
if (projectConfig) {
    mkdirSync(`${repo}/.eidnara`, { recursive: true });
    writeFileSync(projectFile, `${JSON.stringify(projectConfig, null, 2)}\n`);
} else rmSync(projectFile, { force: true });

const out: Record<string, unknown> = { cell, harness, variant, phases, suffix, lane: laneName, dataRoot, configHome, repo, userFile: config, projectFile: projectConfig ?? null, began: new Date().toISOString(), steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/${cell}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 2500): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);
const flags = (text: string): string => `${/release branch/i.test(text) ? "R" : "-"}${/main branch/i.test(text) ? "M" : "-"}${/4242/.test(text) ? "P" : "-"}${/4343/.test(text) ? "Q" : "-"}${/hotfix branch/i.test(text) ? "H" : ""}${/nightly branch/i.test(text) ? "N" : ""}`;

interface Logged extends PeerRecord { bytes?: number; messages?: number; cut?: { system?: string; tools?: string[]; messages?: Array<{ role: string; kinds: string; chars: number; head: string; marks: string[]; hasSummary: boolean; memory?: string }> } }
const records = (label: string): Logged[] => peerRecords(lane, label) as Logged[];
function textsOf(r: Logged): { system: string; talk: string; tools: string; toolNames: string[] } {
    if (r.cut) return { system: r.cut.system ?? "", talk: (r.cut.messages ?? []).map((m) => `${m.head}\n${m.memory ?? ""}`).join("\n"), tools: (r.cut as { lastToolResult?: string }).lastToolResult ?? "", toolNames: r.cut.tools ?? [] };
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
            const summary = r.cut ? (r.cut.messages ?? []).some((m) => m.hasSummary) : /SUMMARY-H229/.test(`${talk}\n${system}`);
            return {
                at: r.at.slice(11, 19),
                bytes: r.bytes,
                messages: r.messages,
                eidnaraTools: toolNames.filter((n) => /eidnara|memory_|todowrite/.test(n)),
                reply: r.reply?.kind === "tool" ? `tool ${r.reply.name} ${JSON.stringify(r.reply.input)}` : short(r.reply?.text ?? "", 300),
                block: memory ? short(memory, 1800) : null,
                blockHas: flags(memory ?? ""),
                summaryInRequest: summary,
                lastTyped: short(r.cut ? String((r.cut as { lastUser?: string }).lastUser ?? "") : [...(r.body?.messages ?? [])].reverse().filter((m) => m.role === "user").map((m) => (m.content ?? []).map((b) => (typeof b.text === "string" ? b.text : "")).join("\n")).find((x) => x.length > 0) ?? "", 1500),
                toolAnswer: tools ? short(tools.split("\n").filter(Boolean).slice(-40).join("\n"), 1800) : null,
                toolHas: flags(tools),
            };
        });
}
const others = (label: string, from = 0): string[] => records(label).slice(from).filter((r) => r.caller !== "conversation").map((r) => `${r.at.slice(11, 19)} ${r.caller}${r.host ? ` ${r.host}` : ""}${r.agent ? ` [${String(r.agent).slice(0, 30)}]` : ""}: ${short(r.reply?.text ?? "", 500)}`);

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

/** One typed line: what the surface answered, what the model was sent behind it, what the person was told unasked. */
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
    steps.push({ step: what, at: now(), typed: short(line, 400), answered: short(answer, 1500), answerHas: flags(answer), modelWasSent: requests, toldUnasked: session.told.slice(toldFrom).map((t) => short(t, 600)) });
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
    steps.push({ step: what, at: now(), typed: line, said: short(said, 3500), saidHas: flags(said), modelCalls: records(label).length - from });
    save();
    return said;
}
/** Waits until the extractor was asked behind index `from` and has answered with a memory, or the time is over. */
async function captured(label: string, from: number, what: string, timeoutMs = 75_000): Promise<boolean> {
    const began = Date.now();
    const asked = (): Logged[] => records(label).slice(from).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change");
    const stored = await waitFor(() => asked().some((r) => /"memories":\[\{|"changes":\[\{/.test(r.reply?.text ?? "")), timeoutMs, 500);
    await sleep(2500);
    steps.push({ step: what, at: now(), extractorAsked: asked().length, extractorNamedAMemory: stored, waitedMs: Date.now() - began, extractorSaid: asked().map((r) => `${r.at.slice(11, 19)} ${r.caller}: ${short(r.reply?.text ?? "", 500)}`) });
    save();
    return stored;
}

const WRITE = `Please remember that the staging port is 4242.\nCALL eidnara_memory {"action":"create","content":"The staging port is 4242.","category":"CONFIG_VALUES"}`;
const IN_PASSING = "Please add a short line about testing to the README. By the way, we deploy from the release branch only, so keep main out of the release notes.";
const CORRECTION = "We deploy from the main branch only.";

for (const phase of phases) {
    if (phase === "A") {
        const label = `${cell}-s1`;
        const s = await open(label);
        steps.push({ step: "S1 opened", at: now(), toldAtOpen: [...s.told] });
        await typed(s, label, "S1 hello (first request)", "Hello.");
        await sleep(4000);
        await command(s, label, "S1 /eidnara-status", "/eidnara-status");
        const write = await typed(s, label, "S1 memory write: the agent stores a sentence on purpose (eidnara_memory create)", WRITE);
        const id = /mem_[0-9a-f]{32}/.exec(`${write.answer}\n${JSON.stringify(write.requests)}`)?.[0];
        await typed(s, label, "S1 tool access: the agent searches (eidnara_search) for the stored sentence", `CALL eidnara_search {"query":"staging port"}`);
        let from = records(label).length;
        await typed(s, label, "S1 automatic capture: a sentence typed in passing", IN_PASSING);
        await captured(label, from, "S1 wait: was the sentence read for memory with nothing asked");
        await command(s, label, "S1 /eidnara-memory-mark list (after the sentence in passing)", "/eidnara-memory-mark list");
        await typed(s, label, `S1 memory write: the agent corrects its sentence (eidnara_memory revise ${id ?? "no id seen"})`, `Correction: the staging port is 4343 now.\nCALL eidnara_memory {"action":"revise","objectId":"${id ?? "mem_00000000000000000000000000000000"}","content":"The staging port is 4343.","category":"CONFIG_VALUES"}`);
        from = records(label).length;
        await typed(s, label, "S1 the person corrects the captured sentence by stating the new rule", CORRECTION);
        await captured(label, from, "S1 wait: was the correction read for memory");
        await command(s, label, "S1 /eidnara-memory-mark list (after the correction)", "/eidnara-memory-mark list");
        await command(s, label, "S1 /eidnara-status (end)", "/eidnara-status");
        steps.push({ step: "S1 other model calls", at: now(), calls: others(label) });
        await s.quit();
        steps.push({ step: "S1 closed; eidnara daemon status", at: now(), said: short(eidnara(["daemon", "status"], env, repo).out.split("\n").filter((l) => /Daemon status|Capture|credentials/.test(l)).join("\n"), 900) });
        save();
    }
    if (phase === "B") {
        const label = `${cell}-s2`;
        const s = await open(label);
        steps.push({ step: "S2 opened", at: now(), toldAtOpen: [...s.told] });
        await typed(s, label, "S2 first message: what the next session is given unasked", "Good morning.");
        await typed(s, label, "S2 tool access: search for the agent's sentence", `CALL eidnara_search {"query":"staging port"}`);
        await typed(s, label, "S2 tool access: search for the captured sentence", `CALL eidnara_search {"query":"deploy branch"}`);
        await typed(s, label, "S2 a question in the person's words (the scripted agent searches with them)", "Which branch do we deploy from?");
        steps.push({ step: "S2 other model calls", at: now(), calls: others(label) });
        await s.quit();
        save();
    }
    if (phase === "N") {
        const label = `${cell}-n1`;
        const s = await open(label);
        steps.push({ step: "N1 opened", at: now(), toldAtOpen: [...s.told] });
        await typed(s, label, "N1 hello", "Hello.");
        await sleep(4000);
        const from = records(label).length;
        if (process.env.NEG === "colon") await typed(s, label, "N1 a rule behind a line that ends in a colon (the README: kept for search at most)", "One more thing:\n\nWe deploy from the nightly branch only.");
        else await typed(s, label, "N1 a rule as a list item (the README: kept for search at most)", "Notes for today:\n\n- we deploy from the hotfix branch only\n- lunch at noon");
        await captured(label, from, "N1 wait: was it read for memory", 40_000);
        await command(s, label, "N1 /eidnara-memory-mark list", "/eidnara-memory-mark list");
        steps.push({ step: "N1 other model calls", at: now(), calls: others(label) });
        await s.quit();
        const label2 = `${cell}-n2`;
        const s2 = await open(label2);
        await typed(s2, label2, "N2 next session, first message: what it is given unasked", "Good morning.");
        await typed(s2, label2, "N2 search for the list item", `CALL eidnara_search {"query":"deploy hotfix branch"}`);
        await typed(s2, label2, "N2 search for the sentence behind the colon", `CALL eidnara_search {"query":"deploy nightly branch"}`);
        await s2.quit();
        save();
    }
    if (phase === "C") {
        const label = `${cell}-s3`;
        const flag = `${S}/peer-${lane.name}/badsummary`;
        if (process.env.BAD_SUMMARY) writeFileSync(flag, "1");
        else rmSync(flag, { force: true });
        out.summarizerAnswersProse = Boolean(process.env.BAD_SUMMARY);
        const s = await open(label);
        steps.push({ step: "S3 opened", at: now(), toldAtOpen: [...s.told] });
        await typed(s, label, "S3 a rule at the start of the long session", "For this session: the ledger word is quartz.");
        let foldedAt = -1;
        const turns: Array<Record<string, unknown>> = [];
        const max = Number(process.env.FILL_TURNS ?? 26);
        for (let turn = 1; turn <= max; turn++) {
            const from = records(label).length;
            const toldFrom = s.told.length;
            let answer: string;
            try {
                answer = await s.prompt(`Tell me about the topic${turn} module.\nFILL ${process.env.FILL_KB ?? 48} topic${turn}`);
            } catch (error) {
                answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
            }
            await sleep(1500);
            const all = records(label);
            const requests = sent(label, from);
            const summarizer = all.slice(from).filter((r) => r.caller === "history_summarizer");
            turns.push({ turn, at: now(), answerChars: answer.length, answerHead: answer.slice(0, 80), requests: requests.map((r) => ({ at: r.at, bytes: r.bytes, messages: r.messages, summaryInRequest: r.summaryInRequest })), summarizerCalls: summarizer.map((r) => `${r.at.slice(11, 19)} ${r.bytes} bytes -> ${short(r.reply?.text ?? "", 160)}`), otherCalls: all.slice(from).filter((r) => r.caller !== "conversation" && r.caller !== "history_summarizer").map((r) => `${r.at.slice(11, 19)} ${r.caller}`), toldUnasked: s.told.slice(toldFrom).filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 500)), status: s.told.slice(toldFrom).filter((t) => /^\[setStatus\]/.test(t)).at(-1) });
            out.fold = { foldedAtTurn: foldedAt, turns };
            save();
            if (foldedAt < 0 && requests.some((r) => r.summaryInRequest === true)) foldedAt = turn;
            if (answer.startsWith("NO ANSWER") && turns.filter((t) => String(t.answerHead).startsWith("NO ANSWER")).length >= 3) break;
            if (foldedAt > 0 && turn >= foldedAt + 2) break;
        }
        out.fold = { foldedAtTurn: foldedAt, turns };
        await sleep(3000);
        await typed(s, label, "S3 a message that shares words with the folded history (is a search hint put beside it)", "Remind me of the ledger word for this session and of the topic1 module.");
        await typed(s, label, "S3 after the long part: a search for the first topic", `CALL eidnara_search {"query":"topic1 module ledger quartz"}`);
        await command(s, label, "S3 /eidnara-status (end)", "/eidnara-status");
        steps.push({ step: "S3 other model calls (not the conversation, not the summarizer)", at: now(), calls: others(label).filter((c) => !/history_summarizer/.test(c)).slice(0, 30) });
        await s.quit();
        rmSync(flag, { force: true });
        save();
    }
}
out.ended = new Date().toISOString();
out.userFileAtEnd = readFileSync(userFile, "utf8");
save();
console.log(`CELL-DONE ${cell} ${now()}`);
process.exit(0);
