// Seat h311 rig, part 2: the walk in Pi (RPC mode). bun walk-pi.ts <outDir> <name> [L|U]; TMPDIR is the walk's own directory.
// Arm L lists the tools `probe`, `bash` and `read` in retention.transient_tools; arm U lists none (the control).
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ballastProse } from "../../../packages/e2e-tests/src/ballast";
import { MockProvider, type MockResponse } from "../../../packages/e2e-tests/src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent, requireSuccessfulResponse } from "../../../packages/e2e-tests/src/pi-runner/rpc-client";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { userEidnaraConfigPath } from "../../../packages/e2e-tests/src/opencode-runner/spawn";
import { createPiIsolatedEnv, PI_CLI } from "../../../packages/e2e-tests/src/pi-runner/spawn";
import { writeUserFile } from "../../../packages/e2e-tests/src/user-file";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { lettersOf, linesWith, plainText, probeText, toolResultIn, Walk, word } from "./words";

const [outDir, name, armArg, ...only] = process.argv.slice(2) as [string, string, string | undefined, ...string[]];
const ARM = armArg === "U" ? "U" : "L";
const FIXTURE = `${import.meta.dir}/../../../target/release/examples/direct_host_fixture`;
const WINDOW = Number(process.env.H311_WINDOW ?? 30_000);
/** With H311_CAPTURE=1 the reading of typed messages for memory goes to the scripted model of the harness, and no fold is made: the fixture folds with its own model alone. */
const SUMMARIZER = process.env.H311_CAPTURE === "1" ? "anthropic/claude-haiku-4-5" : "fixture/deterministic";
const walk = new Walk("pi", ARM, outDir, name);
const wants = (id: string) => only.length === 0 || only.includes(id);
const env = createPiIsolatedEnv();
const base = env.baseDir;
const extDir = join(base, "h311-ext");
mkdirSync(extDir);
writeFileSync(join(env.workdir, "ledger.txt"), `the file's line: ${word("r", 1)}\n`);
writeFileSync(join(env.workdir, "fail.txt"), `a line before the failure: ${word("f", 1)}\n`);
writeFileSync(join(extDir, "package.json"), JSON.stringify({ name: "h311-ext", type: "module", pi: { extensions: ["./index.js"] } }));
writeFileSync(
    join(extDir, "index.js"),
    `export default function (pi) {
    pi.registerTool({
        name: "probe", label: "Probe", description: "Looks up one entry of the ledger service.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute(_id, params) { return { content: [{ type: "text", text: "ledger entry " + params.n + ": the refund code is zq311p" + String(params.n).padStart(2, "0") + "x and the cap is " + (params.n * 7 + 100) + " euros" }], details: {} }; },
    });
    pi.registerCommand("h311-tree", {
        description: "Go back to the entry that the argument names, with no summary.",
        handler: async (args, ctx) => {
            await ctx.waitForIdle();
            const result = await ctx.navigateTree(String(args).trim(), { summarize: false });
            ctx.ui.notify("h311-tree: " + JSON.stringify(result), "info");
        },
    });
    pi.registerTool({
        name: "plain", label: "Plain", description: "Looks up one entry of the colour service.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute(_id, params) { return { content: [{ type: "text", text: "plain entry " + params.n + ": the colour code is zq311u" + String(params.n).padStart(2, "0") + "x" }], details: {} }; },
    });
}
`,
);

/** The person's `retention` as the user's file holds it; the acts of the other half change it. */
let retentionNow: Record<string, unknown> = { transient_tools: ARM === "L" ? ["probe", "bash", "read"] : [] };
const retention = () => ({ retention: retentionNow });
const daemonConfig: Record<string, unknown> = {
    history_summarizer: { module_model: SUMMARIZER },
    memory: { enabled: true, auto_capture: true, auto_promote: true },
    source_capture: { enabled: true },
    ...retention(),
};
const dumpPath = join(base, "summarizer-dump.jsonl");
const dataDir = join(base, "host");
mkdirSync(dataDir);
const stack = await HermeticHostStack.start({ dataDir, fixtureBin: FIXTURE, daemonConfig, daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_DUMP: dumpPath } });
const mock = new MockProvider();
const { baseURL } = await mock.start();
const script: Array<(body: Record<string, unknown>) => MockResponse | null> = [];
mock.addMatcher((body) => {
    const next = script[0];
    const answer = next ? next(body as Record<string, unknown>) : null;
    if (answer) script.shift();
    return answer;
});
const QUIET = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 };
const hasTool = (body: Record<string, unknown>, tool: string) => Array.isArray(body.tools) && body.tools.some((item) => (item as { name?: unknown })?.name === tool);

/** The harness's own reading of the person's messages for memory: the scripted model takes each typed sentence that opens with "Always" or holds "must never" as a rule. */
const captureSeen: Array<{ letters: Record<string, number>; lines: string[] }> = [];
function textOfContent(content: unknown): string {
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return (content as Array<{ type?: string; text?: string }>).map((part) => (part.type === "text" ? (part.text ?? "") : "")).join("");
}
mock.addMatcher((body) => {
    const messages = ((body as Record<string, unknown>).messages ?? []) as Array<{ role: string; content: unknown }>;
    const last = textOfContent(messages.filter((message) => message.role === "user").at(-1)?.content);
    const system = JSON.stringify((body as Record<string, unknown>).system ?? "");
    if (!system.includes("Extract durable project memory") || !last.includes('"existing_memories"')) return null;
    captureSeen.push({ letters: lettersOf(last), lines: linesWith(last, /zq311|probe|bytes=|tool/i, 500, 20) });
    const parsed = JSON.parse(last.slice(last.indexOf("{"))) as { messages?: Array<{ id: string; role: string; text: string }> };
    const decisions = (parsed.messages ?? []).map((source) => {
        const rule = source.role === "user" && (/^Always /.test(source.text) || /must never/.test(source.text));
        return { message_id: source.id, memories: rule ? [{ category: "PROJECT_RULES", content: source.text, quote: source.text, speaker: "user" }] : [] };
    });
    return { text: JSON.stringify({ version: 1, decisions }), usage: { input_tokens: 50, output_tokens: 50, cache_creation_input_tokens: 0 } };
});

let rpc: PiRpcClient | undefined;
let sessionFile: string | undefined;
const ui: string[] = [];
const eidnaraConfig = () => ({
    memory: { enabled: true, auto_capture: true, auto_promote: true, auto_search: { enabled: true }, git_commit_indexing: { enabled: false } },
    history_summarizer: { model: SUMMARIZER },
    execute_threshold_percentage: 25,
    protected_tags: 1,
    host: { connection_file: stack.connectionFile },
    ...retention(),
});

async function startPi(options: { isFork?: boolean; fresh?: boolean } = {}): Promise<void> {
    rpc = new PiRpcClient({
        env,
        mockProviderURL: baseURL,
        eidnaraConfig: eidnaraConfig(),
        piSettingsExtra: { packages: [env.pluginDir, extDir], compaction: { enabled: false, keepRecentTokens: 300 } },
        modelContextLimit: WINDOW,
        command: PI_CLI ?? undefined,
        ...(sessionFile && !options.fresh ? { sessionFile, isFork: options.isFork } : {}),
    });
    await rpc.start();
    rpc.onEvent((event: PiRpcEvent) => {
        if (event.type !== "extension_ui_request") return;
        const text = [event.method, event.title, event.message, event.text, event.notifyType].filter((item) => typeof item === "string").join(" | ");
        if (event.method === "setStatus" || event.method === "setWidget" || event.method === "set_editor_text") {
            ui.push(`(${String(event.method)}) ${JSON.stringify(event).slice(0, 700)}`);
            return;
        }
        ui.push(text.length > 0 ? text : JSON.stringify(event).slice(0, 700));
    });
}

/** What a dialog of the plugin is answered with: the next answers, in order; with none left a dialog is cancelled. */
const dialogAnswers: Array<Record<string, unknown>> = [];
function answerDialogs(): void {
    rpc?.onEvent((event: PiRpcEvent) => {
        if (event.type !== "extension_ui_request") return;
        if (!["select", "confirm", "input", "editor"].includes(String(event.method))) return;
        ui.push(`(dialog ${String(event.method)}) ${JSON.stringify({ title: event.title, message: event.message, options: event.options, placeholder: event.placeholder }).slice(0, 3000)}`);
        const answer = dialogAnswers.shift() ?? { cancelled: true };
        // SAFETY: the client names no way to answer a dialog; the child's standard input takes the protocol's own line.
        const child = (rpc as unknown as { process: { child: { stdin: { write(line: string): void } } } }).process.child;
        child.stdin.write(`${JSON.stringify({ type: "extension_ui_response", id: event.id, ...answer })}\n`);
    });
}

async function command<T = unknown>(type: string, params: Record<string, unknown> = {}, timeoutMs = 120_000): Promise<T> {
    if (!rpc) throw new Error("Pi is not running");
    return requireSuccessfulResponse(await rpc.sendCommand<T>(type, params, { timeoutMs, label: type }));
}

async function refreshSession(): Promise<void> {
    const state = await command<{ sessionFile?: string; sessionId?: string }>("get_state");
    if (state.sessionFile) sessionFile = state.sessionFile;
}

/** One typed line and the turn behind it, to its end. */
async function prompt(text: string, timeoutMs = 180_000): Promise<void> {
    if (!rpc) throw new Error("Pi is not running");
    let started = false;
    const off = rpc.onEvent((event: PiRpcEvent) => { if (event.type === "agent_start") started = true; });
    const end = rpc.waitForEvent((event) => started && event.type === "agent_end", { timeoutMs, label: "agent_end" });
    try {
        await command("prompt", { message: text }, timeoutMs);
        await end;
    } catch (error) {
        void end.catch(() => undefined);
        throw new Error(`${String(error)}\n--- pi stderr ---\n${rpc.getStderr().slice(-1500)}`);
    } finally {
        off();
    }
    await Bun.sleep(200);
}

async function turn(text: string, inputTokens = 2_000, answer = "ok"): Promise<void> {
    mock.setDefault({ text: answer, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
    await prompt(text);
}

const mainBodies = () => mock.requests().map((request) => request.body as Record<string, unknown>).filter((body) => hasTool(body, "probe"));
const lastBody = () => mainBodies().at(-1) ?? {};
const lastText = () => JSON.stringify(lastBody().messages ?? []);

/** A turn in which the model calls `tool` once for each input and then answers; gives back what each call was answered with, as the model's next request holds it. */
async function calls(line: string, tool: string, inputs: Array<Record<string, unknown>>, ids: string[], answer: string): Promise<string[]> {
    let called = false;
    script.push((body) => {
        if (!hasTool(body, tool)) return null;
        called = true;
        return { content: inputs.map((input, index) => ({ type: "tool_use", id: ids[index] as string, name: tool, input })), stop_reason: "tool_use" as const, usage: QUIET };
    });
    mock.setDefault({ text: answer, usage: QUIET });
    await prompt(line);
    if (!called) {
        script.length = 0;
        throw new Error(`the tool ${tool} was never published to the model`);
    }
    return ids.map((id) => toolResultIn(lastBody(), id) ?? "(no result of that call in the next request)");
}

/** The texts of the entries that Eidnara's commands appended to the session, in order. */
async function statusEntries(): Promise<string[]> {
    const { entries } = await command<{ entries: Array<{ type: string; customType?: string; data?: { title?: string; text?: string } }> }>("get_entries");
    return entries.filter((entry) => entry.type === "custom" && entry.customType === "eidnara-status").map((entry) => `${entry.data?.title ?? ""}: ${entry.data?.text ?? ""}`);
}

/** A command of the plugin's that the person types, and every line that a surface showed for it. */
async function slash(line: string, waitMs = 2_500, answers: Array<Record<string, unknown>> = []): Promise<string[]> {
    const from = ui.length;
    const entriesFrom = (await statusEntries()).length;
    dialogAnswers.push(...answers);
    const done = await command<{ disposition?: string }>("prompt", { message: line }).catch((error) => ({ disposition: `failed: ${String(error).slice(0, 300)}` }));
    await Bun.sleep(waitMs);
    dialogAnswers.length = 0;
    const shown = ui.slice(from).filter((item) => !item.startsWith("(setStatus)") && !item.startsWith("(setWidget)"));
    // Some commands answer with an entry of their own in the session, which the terminal draws and RPC mode does not announce.
    const entries = (await statusEntries()).slice(entriesFrom).map((entry) => `(session entry) ${entry}`);
    shown.push(...entries);
    return shown.length > 0 ? shown : [`(no line shown; the prompt was ${done.disposition ?? "taken"})`];
}

/** Long turns until Eidnara has folded. */
async function fold(label: string): Promise<void> {
    for (let i = 1; i <= 10; i += 1) await turn(`${label} turn ${i}: ${ballastProse(2_500)}`, (WINDOW / 10) * i);
    await turn(`A turn behind the ${label}.`);
    await Bun.sleep(1_500);
}

function historyOf(text: string): string {
    const at = text.indexOf("<session-history>");
    const end = text.indexOf("</session-history>");
    return at < 0 ? "" : text.slice(at, end < 0 ? undefined : end);
}

async function settle(): Promise<string> {
    try { return JSON.stringify(await stack.settledSourceCapture(20_000)); } catch (error) { return `source capture report: ${String(error).slice(0, 200)}`; }
}

async function attempt(id: string, run: () => Promise<void>): Promise<void> {
    if (!wants(id)) return;
    try { await run(); } catch (error) { walk.note(`${id} failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`); script.length = 0; }
}

const PROBES = [1, 2, 3, 4, 5, 6].map((n) => `toolu_p${n}`);
/** The made-up words that stand in the probe's results alone: no answer, memory, note or typed line repeats them. */
const alone = (text: string) => [5, 6].filter((n) => text.includes(word("p", n))).length;
try {
    await awaitStore(stack, env.workdir);
    await startPi();
    answerDialogs();
    walk.note(`start: lines shown at the start of Pi: ${JSON.stringify(ui.filter((item) => !item.startsWith("(set")).slice(0, 12))}`);

    await attempt("a01", async () => {
        const got = await calls("Look up ledger entries 1 to 6.", "probe", [1, 2, 3, 4, 5, 6].map((n) => ({ n })), PROBES, "I looked them up.");
        const plain = await calls("Look up colour entry 1.", "plain", [{ n: 1 }], ["toolu_u1"], "I looked it up.");
        walk.add({ id: "a01", act: "the tool runs and the agent uses its result in the same turn", did: "the model calls the tool `probe` six times and the tool `plain` once; of the probe's made-up words those of entries 5 and 6 stand in its results alone to the end, and that of entry 4 until the agent repeats it in act a02b", person: [], model: [...got, ...plain], facts: { resultsOfProbeInTheNextRequest: got.filter((text) => /zq311p/.test(text)).length } });
    });
    await refreshSession();

    await attempt("a02", async () => {
        await turn("What did ledger entry 2 say?", 2_000, "I answer from what I see.");
        const text = lastText();
        walk.add({ id: "a02", act: "the agent is asked what the tool said, in the next turn (nothing folded yet)", did: "a typed question; the request of that turn is read", person: [], model: linesWith(toolResultIn(lastBody(), "toolu_p2") ?? "(the result of the call is not in the request)", /./), facts: { wordsInRequest: lettersOf(text), resultOnlyWordsInRequest: alone(text), tagAheadOfResult: (toolResultIn(lastBody(), "toolu_p2") ?? "").slice(0, 12) } });
    });

    await attempt("a02b", async () => {
        await turn("Summarize what ledger entry 4 said.", 2_000, `Ledger entry 4 said that the refund code is ${word("p", 4)} and the cap is 128 euros.`);
        walk.add({ id: "a02b", act: "the agent is asked for a summary of what the tool said, and its answer repeats the result", did: `a typed request; the scripted answer repeats the word ${word("p", 4)}, which stood in a result alone until then`, person: [], model: [], facts: {} });
    });

    await attempt("a03", async () => {
        const [answer] = await calls("Search your history for the refund code.", "eidnara_search", [{ query: `${word("p", 2)} refund code ledger entry` }], ["toolu_s1"], "I searched.");
        walk.add({ id: "a03", act: "eidnara_search for the tool's words, nothing folded yet", did: `the model calls eidnara_search with the query "${word("p", 2)} refund code ledger entry"`, person: [], model: [String(answer)], facts: { wordsInAnswer: lettersOf(String(answer)) } });
    });

    await attempt("a04", async () => {
        const shown = await slash("/eidnara-status");
        walk.add({ id: "a04", act: "/eidnara-status with three results of a listed tool in the session", did: "the person types /eidnara-status", person: shown.map((item) => item.slice(0, 2500)), model: [], facts: { holdsTheWordTransient: shown.some((item) => /transient/i.test(item)), linesOnTheTool: linesWith(shown.join("\n"), /transient|probe|left out|not kept/i) } });
    });

    await attempt("a05", async () => {
        const [finding] = await calls("Record the refund code as a finding.", "eidnara_memory", [{ action: "create", category: "FINDING", content: `The refund code of ledger entry 1 is ${word("p", 1)}.`, evidence: `probe(n=1) printed: ${probeText(1)}` }], ["toolu_m1"], "Recorded.");
        const [rule] = await calls("Remember the cap as a project rule.", "eidnara_memory", [{ action: "create", category: "PROJECT_RULES", content: `Refunds of ledger entry 3 are capped; the code is ${word("p", 3)}.` }], ["toolu_m2"], "Remembered.");
        walk.add({ id: "a05", act: "eidnara_memory create from what the listed tool returned (a finding with the output as evidence; a rule)", did: "the model writes two memories that quote the result", person: [], model: [String(finding), String(rule)], facts: {} });
    });

    await attempt("a06", async () => {
        const [written] = await calls("Note the refund code for later.", "eidnara_note", [{ action: "write", content: `Refund code seen in ledger entry 2: ${word("p", 2)}` }], ["toolu_n1"], "Noted.");
        const [read] = await calls("Read your notes.", "eidnara_note", [{ action: "read" }], ["toolu_n2"], "Read.");
        walk.add({ id: "a06", act: "eidnara_note written from the listed tool's result, and read back", did: "the model writes a note that quotes the result and reads its notes", person: [], model: [String(written), String(read)], facts: { wordsReadBack: lettersOf(String(read)) } });
    });

    await attempt("a07", async () => {
        const [done] = await calls("Plan the refund work.", "todowrite", [{ todos: [{ content: `apply refund code ${word("p", 1)} to entry 1`, status: "in_progress" }, { content: "write the report", status: "pending" }] }], ["toolu_t1"], "Planned.");
        walk.add({ id: "a07", act: "a to-do list that quotes the listed tool's result", did: "the model calls todowrite", person: [], model: [String(done)], facts: {} });
    });

    await attempt("a08", async () => {
        await turn(`Always use the refund code ${word("p", 2)} for refunds of ledger entry 2.`, 2_000, "Understood.");
        await turn("The colour code of the plain entry must never be printed in a report.", 2_000, "Understood.");
        await Bun.sleep(4_000);
        const listed = await slash("/eidnara-memory-mark list", 3_000);
        walk.add({ id: "a08", act: "the person types a rule that quotes the listed tool's result; then /eidnara-memory-mark list", did: "two typed rules, a wait of 4 s, the list", person: listed.map((item) => item.slice(0, 3000)), model: [], facts: { wordsInList: lettersOf(listed.join("\n")) } });
    });

    await attempt("a09", async () => {
        const [failed] = await calls("Run the check.", "bash", [{ command: "cat fail.txt; exit 3" }], ["toolu_f1"], "The check failed.");
        const [opened] = await calls("Open ledger.txt and tell me its line.", "read", [{ path: "ledger.txt" }], ["toolu_r1"], "I opened it.");
        walk.add({ id: "a09", act: "a failing command of the listed `bash`, and a file opened with the listed `read` that the person named", did: "the model runs `cat fail.txt; exit 3` and reads ledger.txt", person: [], model: [String(failed).slice(0, 600), String(opened).slice(0, 600)], facts: { sourceCapture: await settle() } });
    });

    await attempt("a10", async () => {
        const tags = [...lastText().matchAll(/§(\d+)§ ledger entry/g)].map((hit) => hit[1]);
        const [queued] = await calls("Drop the spent ledger output.", "eidnara_reduce", [{ drop: tags.join(",") }], ["toolu_d1"], "Dropped.");
        walk.add({ id: "a10", act: "eidnara_reduce on the listed tool's results", did: `the model calls eidnara_reduce with drop "${tags.join(",")}"`, person: [], model: [String(queued)], facts: { tags } });
    });


    await attempt("a10b", async () => {
        const flushed = await slash("/eidnara-flush");
        await turn("Go on with the refund work.", 2_000, "I go on.");
        const now = PROBES.map((id) => toolResultIn(lastBody(), id) ?? "(the result of the call is not in the request)");
        const plain = toolResultIn(lastBody(), "toolu_u1") ?? "(not in the request)";
        walk.add({ id: "a10b", act: "/eidnara-flush behind the drop: what stands in the request in the place of the dropped results", did: "the person types /eidnara-flush, then a line", person: flushed.map((item) => item.slice(0, 1200)), model: [...new Set(now)].map((item) => item.slice(0, 400)), facts: { resultOnlyWordsInRequest: alone(lastText()), theUnlistedResult: plain.slice(0, 200) } });
    });

    if (process.env.H311_CAPTURE !== "1") {
        await attempt("a11w", async () => {
            const shown = await slash("/eidnara-wrapup", 8_000, [{ confirmed: true }]);
            await turn("A line behind the wrapup.", 2_000, "ok");
            const history = historyOf(lastText());
            walk.add({ id: "a11w", act: "the person folds the session with /eidnara-wrapup", did: "the person types /eidnara-wrapup, then a line", person: shown.map((item) => item.slice(0, 1500)), model: linesWith(history, /probe|plain|bytes=|transient|left out|not kept/i, 700, 10), facts: { historyChars: history.length, wordsInHistory: lettersOf(history), theRepeatedWordInHistory: history.includes(word("p", 4)), resultOnlyWordsInRequest: alone(lastText()) } });
        });
    }
    if (process.env.H311_CAPTURE !== "1") {
        await attempt("a12", async () => {
            await turn("What did ledger entry 5 say an hour ago? Give me its refund code.", 2_000, "I answer from what I see.");
            const text = lastText();
            const user = JSON.stringify((lastBody().messages as unknown[]).at(-1)).slice(0, 3000);
            walk.add({ id: "a12", act: "behind the fold the agent is asked what the tool said an hour ago", did: "a typed question; the request of that turn is read", person: [], model: [...linesWith(historyOf(text), /probe|ledger|bytes=|transient|left out|not kept/i, 500, 12), `the typed message as sent: ${user}`], facts: { wordsInRequest: lettersOf(text), resultOnlyWordsInRequest: alone(text), requestHoldsTheCode: text.includes(word("p", 5)) } });
        });

        await attempt("a13", async () => {
            const [byWord] = await calls("Search your history for that code.", "eidnara_search", [{ query: word("p", 5) }], ["toolu_s2"], "I searched.");
            const [byWords] = await calls("Search your history for the ledger lookups.", "eidnara_search", [{ query: "ledger entry refund code cap euros probe" }], ["toolu_s3"], "I searched.");
            const [control] = await calls("Search your history for the colour lookups.", "eidnara_search", [{ query: `colour code plain entry ${word("u", 1)}` }], ["toolu_s4"], "I searched.");
            walk.add({ id: "a13", act: "behind the fold, eidnara_search for the listed tool's result (by its word; by ordinary words), and for the unlisted tool's as the control", did: "three searches by the model", person: [], model: [String(byWord).slice(0, 2500), String(byWords).slice(0, 2500), String(control).slice(0, 2500)], facts: { wordsByWord: lettersOf(String(byWord)), wordsByWords: lettersOf(String(byWords)), wordsControl: lettersOf(String(control)), theUnlistedResultsTextFound: /colour code is zq311u01x/.test(String(control)), theResultsTextFound: /refund code is zq311p0[56]x/.test(String(byWord) + String(byWords)), theUnlistedResultsTextFound: /colour code is zq311u01x/.test(String(control)) } });
        });

        await attempt("a14", async () => {
            await turn("What were the refund code and the cap in euros of the ledger entry, and the colour code of the plain entry?", 2_000, "I answer from what I see.");
            const sent = JSON.stringify((lastBody().messages as unknown[]).at(-1));
            walk.add({ id: "a14", act: "behind the fold a typed message shares words with the folded turns (the search hint)", did: "a typed message; what stands beside it in the request", person: [], model: [sent.slice(0, 3500)], facts: { wordsBesideTheMessage: lettersOf(sent), holdsAHint: sent.includes("<eidnara-search-hint>") } });
        });

        await attempt("a15", async () => {
            const shown = await slash("/eidnara-status");
            const flush = await slash("/eidnara-flush");
            walk.add({ id: "a15", act: "/eidnara-status and /eidnara-flush behind the fold", did: "the person types both", person: [...shown, ...flush].map((item) => item.slice(0, 2500)), model: [], facts: { holdsTheWordTransient: [...shown, ...flush].some((item) => /transient/i.test(item)) } });
        });

    }

    await attempt("a17", async () => {
        await refreshSession();
        await rpc?.shutdown();
        rpc = undefined;
        await stack.restartHost();
        await awaitStore(stack, env.workdir);
        const from = ui.length;
        await startPi();
        answerDialogs();
        await turn("We are back. What did ledger entry 5 say? Give me its refund code.", 2_000, "I answer from what I see.");
        const text = lastText();
        walk.add({ id: "a17", act: "the daemon and the harness are started again and the session is resumed, then the question", did: "Pi ended, the daemon restarted, Pi started on the session's file, one typed question", person: ui.slice(from).filter((item) => !item.startsWith("(set")).slice(0, 6), model: linesWith(historyOf(text), /probe|ledger|bytes=/i, 400, 6), facts: { wordsInRequest: lettersOf(text), resultOnlyWordsInRequest: alone(text), resultsOfProbeInRequest: PROBES.filter((id) => toolResultIn(lastBody(), id) !== undefined).length } });
    });

    await attempt("a18", async () => {
        const before = sessionFile;
        const done = await command<Record<string, unknown>>("clone");
        await refreshSession();
        await turn("In the fork: what did ledger entry 5 say?", 2_000, "I answer from what I see.");
        walk.add({ id: "a18", act: "the session is forked (Pi's clone), then the question", did: "clone, one typed question in the fork", person: [], model: [], facts: { clone: JSON.stringify(done).slice(0, 200), anotherFile: before !== sessionFile, wordsInRequest: lettersOf(lastText()), resultOnlyWordsInRequest: alone(lastText()) } });
    });

    if (process.env.H311_CAPTURE !== "1") {
        await attempt("a11", async () => {
            await fold("fold");
            const text = lastText();
            const history = historyOf(text);
            let shown: string[] = [];
            try { shown = [...new Set([...(await Bun.file(dumpPath).text()).matchAll(/\[\d+(?:-\d+)?\] A: [^\[]*?TC: (?:probe|plain|bash|read)[^\[]*/g)].map((hit) => hit[0].replace(/\\n/g, " ").slice(0, 700)))].slice(0, 8); } catch { /* no dump */ }
            walk.add({ id: "a11", act: "Eidnara folds the session: what the summarizer was shown of the results, and what the request then holds in their place", did: "ten long turns until the fold, then one turn", person: ui.filter((item) => /fold|summar|compact/i.test(item) && !item.startsWith("(set")).slice(-4), model: linesWith(history, /probe|plain|ledger|colour|bash|read |bytes=|transient|left out|not kept|zq311/i, 500, 30), facts: { historyChars: history.length, wordsInHistory: lettersOf(history), theRepeatedWordInHistory: history.includes(word("p", 4)), wordsInRequest: lettersOf(text), resultOnlyWordsInRequest: alone(text), resultsOfProbeStillInRequest: PROBES.filter((id) => toolResultIn(lastBody(), id) !== undefined).length, plainStillInRequest: toolResultIn(lastBody(), "toolu_u1") !== undefined, summarizerWasShown: shown } });
        });

        await attempt("a16", async () => {
            let lettersShown: Record<string, number> = {};
            script.push((body) => {
                if (Array.isArray(body.tools) && body.tools.length > 0) return null;
                const all = JSON.stringify(body);
                if (all.includes("Extract durable project memory")) return null;
                lettersShown = lettersOf(all);
                const seen = [...new Set([...all.matchAll(/zq311[a-z]\d\dx/g)].map((hit) => hit[0]))];
                return { text: `Summary of the session. The words seen: ${seen.join(" ")}.`, usage: QUIET };
            });
            const done = await command<Record<string, unknown>>("compact", {}, 120_000).catch((error) => ({ failed: String(error).slice(0, 400) }));
            script.length = 0;
            await turn("What did ledger entry 5 say? Give me its refund code.", 2_000, "I answer from what I see.");
            walk.add({ id: "a16", act: "the harness's own /compact, then the question again", did: "Pi's compact command with a model that repeats every made-up word it is shown", person: ui.filter((item) => /compact/i.test(item) && !item.startsWith("(set")).slice(-3), model: [JSON.stringify(done).slice(0, 600)], facts: { wordsShownToPisSummaryModel: lettersShown, wordsInTheRequestBehindIt: lettersOf(lastText()), resultOnlyWordsInRequest: alone(lastText()) } });
        });

        await attempt("a16b", async () => {
            const [found] = await calls("Search your history for the code of entry 5.", "eidnara_search", [{ query: word("p", 5) }], ["toolu_s5"], "I searched.");
            walk.add({ id: "a16b", act: "behind the harness's own compaction, eidnara_search for the listed tool's result", did: "one search by the model", person: [], model: [String(found).slice(0, 2500)], facts: { wordsFound: lettersOf(String(found)), theResultsTextFound: /refund code is zq311p0[56]x/.test(String(found)), theHarnesssSummaryFound: /The words seen/.test(String(found)) } });
        });
    }

    await attempt("a18b", async () => {
        const [again] = await calls("Look up ledger entry 5 once more.", "probe", [{ n: 5 }], ["toolu_p5_again"], "I looked it up again.");
        walk.add({ id: "a18b", act: "the way on: the agent runs the listed tool again", did: "the model calls `probe` for entry 5 once more", person: [], model: [String(again)], facts: { theModelGotTheResult: String(again).includes(word("p", 5)) } });
    });

    await attempt("a18c", async () => {
        const { entries } = await command<{ entries: Array<{ id: string; type: string; message?: { role?: string; content?: unknown } }> }>("get_entries");
        const target = entries.find((item) => item.type === "message" && item.message?.role === "user" && JSON.stringify(item.message.content ?? "").includes("What did ledger entry 2 say?"));
        if (!target) throw new Error("no entry of the line of act a02");
        const said = await slash(`/h311-tree ${target.id}`, 1_500);
        await turn("Another way from here: what did ledger entry 6 say?", 2_000, "I answer from what I see.");
        const text = lastText();
        walk.add({ id: "a18c", act: "the task is replayed from an earlier point: a step back in the tree to the line of act 2, then another line", did: "Pi's tree, back to the entry of \"What did ledger entry 2 say?\" with no summary, then a typed question", person: said.map((item) => item.slice(0, 300)), model: PROBES.map((id) => toolResultIn(lastBody(), id) ?? "(the result of the call is not in the request)").slice(5, 6), facts: { resultsOfProbeInRequest: PROBES.filter((id) => /zq311p/.test(toolResultIn(lastBody(), id) ?? "")).length, theWordOfEntry6InRequest: text.split(word("p", 6)).length - 1, historyChars: historyOf(text).length } });
    });

    await attempt("a19", async () => {
        const listed = await slash("/eidnara-memory-mark list", 3_000);
        const ids = [...listed.join("\n").matchAll(/mem_[0-9a-f]{32}/g)].map((hit) => hit[0]);
        const shown: string[] = [];
        for (const id of ids.slice(0, 3)) shown.push(...(await slash(`/eidnara-memory-mark show ${id}`, 3_000)));
        walk.add({ id: "a19", act: "/eidnara-memory-mark list and show: where a memory made of the listed tool's result came from", did: "the person lists the memories and asks for the source of each", person: [...listed, ...shown].map((item) => item.slice(0, 2500)), model: [], facts: { wordsShown: lettersOf([...listed, ...shown].join("\n")), holdsTheWordTransient: [...listed, ...shown].some((item) => /transient/i.test(item)) } });
    });

    await attempt("a20", async () => {
        await rpc?.shutdown();
        rpc = undefined;
        const from = ui.length;
        await startPi({ fresh: true });
        answerDialogs();
        await turn("A new day. What do you know about the ledger's refund codes?", 2_000, "I answer from what I see.");
        const text = JSON.stringify(lastBody().messages ?? []);
        const at = text.indexOf("<project-memory>\\n");
        const block = at < 0 ? "" : text.slice(at, text.indexOf("</project-memory>", at));
        const [found] = await calls("Search memory for the refund code.", "eidnara_search", [{ query: "refund code ledger entry" }], ["toolu_s9"], "I searched.");
        walk.add({ id: "a20", act: "a new session of the project the next day: the block, and a search", did: "a fresh Pi session, one typed question, one eidnara_search", person: ui.slice(from).filter((item) => !item.startsWith("(set")).slice(0, 6), model: [block.slice(0, 3000), String(found).slice(0, 3000)], facts: { wordsInBlock: lettersOf(block), wordsInRequest: lettersOf(text), resultOnlyWordsInRequest: alone(text), wordsInSearch: lettersOf(String(found)), captureWasShown: captureSeen } });
    });

    // The other half: a retention that the list's own terms forbid. These acts run only where the command line names them.
    const attemptF = (id: string, run: () => Promise<void>) => (only.includes(id) ? attempt(id, run) : Promise.resolve());
    let plainRound = 0;
    /** One result of the tool `plain` for entry `n`, a wrapup, a line, and a search for the entry's text; says where the text of each entry stands. */
    async function plainAndLook(n: number): Promise<Record<string, unknown>> {
        plainRound += 1;
        const [got] = await calls(`Look up colour entry ${n}.`, "plain", [{ n }], [`toolu_u${n}_${plainRound}`], "I looked it up.");
        await slash("/eidnara-wrapup", 6_000, [{ confirmed: true }]);
        await turn(`A line behind the wrapup of entry ${n}.`, 2_000, "ok");
        const history = historyOf(lastText());
        const [found] = await calls("Search your history for the colour lookups.", "eidnara_search", [{ query: "colour code plain entry" }], [`toolu_sf_${plainRound}`], "I searched.");
        const entries = (text: string) => [1, 2, 3, 4, 5, 6, 7, 8].filter((k) => text.includes(`colour code is ${word("u", k)}`));
        await settle();
        const { spawnSync } = await import("node:child_process");
        const held: Record<string, string[]> = {};
        for (const k of [1, 2, 3, 4, 5, 6]) {
            const files = spawnSync("grep", ["-rl", "-a", "-F", "--", `colour code is ${word("u", k)}`, dataDir], { encoding: "utf8" }).stdout.split("\n").filter((line) => line.length > 0).map((file) => file.replace(dataDir, "").replace(/objects\/[0-9a-f]{2}\/[0-9a-f]+/, "objects/<digest>"));
            if (files.length > 0) held[`entry ${k}`] = [...new Set(files)];
        }
        return { theModelGotTheResult: /colour code is zq311u/.test(String(got)), entriesWhoseTextStandsInTheHistory: entries(history), entriesWhoseTextASearchFinds: entries(String(found)), linesOfTheHistoryOnPlain: linesWith(history, /TC: plain/, 900, 6), filesOfTheDataRootThatHoldAnEntrysText: held };
    }
    /** Writes the person's file and the daemon's, and starts Pi again on the session where `restarts`. */
    async function rewrite(next: Record<string, unknown>, restarts: boolean, project?: Record<string, unknown>): Promise<string[]> {
        retentionNow = next;
        Object.assign(daemonConfig, retention());
        writeUserFile(join(dataDir, "fixture-config", "eidnara", "eidnara.jsonc"), JSON.stringify(daemonConfig));
        if (project) {
            mkdirSync(join(env.workdir, ".eidnara"), { recursive: true });
            writeFileSync(join(env.workdir, ".eidnara", "eidnara.jsonc"), JSON.stringify(project));
        }
        const from = ui.length;
        if (restarts) {
            await refreshSession();
            await rpc?.shutdown();
            rpc = undefined;
            await startPi();
            answerDialogs();
            await turn("A line behind the start.", 2_000, "ok");
        } else {
            // SAFETY: the runner's path of the person's file needs the fields that both runners' environments share.
            writeUserFile(userEidnaraConfigPath(env as unknown as Parameters<typeof userEidnaraConfigPath>[0]), JSON.stringify(eidnaraConfig(), null, 2));
            await Bun.sleep(300);
        }
        const log = stack.hostLog().split("\n").filter((line) => /transient|retention|config warning/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 400));
        return [...ui.slice(from).filter((item) => !item.startsWith("(set")).map((item) => item.slice(0, 900)), ...[...new Set(log)].slice(-3).map((line) => `(daemon log) ${line}`)];
    }

    await attemptF("f01", async () => {
        const facts = await plainAndLook(1);
        walk.add({ id: "f01", act: "the start: no tool is listed, and the tool `plain` is kept", did: "one result of `plain` (entry 1), a wrapup, a search", person: [], model: [], facts });
    });
    await attemptF("f02", async () => {
        const said = await rewrite({ transient_tools: ["plain"] }, false);
        const facts = await plainAndLook(2);
        walk.add({ id: "f02", act: "a kept tool is listed while its session is open, and nothing is started again", did: "`plain` written into the list of the person's file and of the daemon's; then one result (entry 2), a wrapup, a search", person: said, model: [], facts });
    });
    await attemptF("f03", async () => {
        const said = await rewrite({ transient_tools: ["plain"] }, true);
        const facts = await plainAndLook(3);
        walk.add({ id: "f03", act: "the harness is started again on the session behind that change", did: "Pi ended and started on the session's file; then one result (entry 3), a wrapup, a search", person: said, model: [], facts });
    });
    await attemptF("f04", async () => {
        const said = await rewrite({ transient_tools: [] }, true);
        const facts = await plainAndLook(4);
        walk.add({ id: "f04", act: "the tool is taken off the list again: what was left out while it was listed", did: "the list emptied, Pi started again on the session; then one result (entry 4), a wrapup, a search", person: said, model: [], facts });
    });
    await attemptF("f05", async () => {
        const said = await rewrite({ transient_tools: ["eidnara_memory", "eidnara_note", "eidnara_search"] }, true);
        const [made] = await calls("Remember the colour code.", "eidnara_memory", [{ action: "create", category: "CONFIG_VALUES", content: `The colour code of plain entry 4 is ${word("u", 4)}.` }], ["toolu_mf1"], "Remembered.");
        const [noted] = await calls("Note it too.", "eidnara_note", [{ action: "write", content: `Colour code of entry 4: ${word("u", 4)}` }], ["toolu_nf1"], "Noted.");
        await slash("/eidnara-wrapup", 6_000, [{ confirmed: true }]);
        await turn("A line behind the wrapup.", 2_000, "ok");
        const history = historyOf(lastText());
        const [found] = await calls("Search memory for the colour code.", "eidnara_search", [{ query: "colour code plain entry" }], ["toolu_sf9"], "I searched.");
        walk.add({ id: "f05", act: "Eidnara's own memory tools are listed as transient (a transient source asked to feed memory)", did: "`eidnara_memory`, `eidnara_note` and `eidnara_search` in the list, Pi started again; a memory and a note written, a wrapup, a search", person: said, model: [String(made).slice(0, 500), String(noted).slice(0, 200), ...linesWith(history, /TC: eidnara_(memory|note|search)/, 500, 4), String(found).slice(0, 1500)], facts: { theMemoryIsFound: String(found).includes(`The colour code of plain entry 4 is ${word("u", 4)}`) } });
    });
    await attemptF("f06", async () => {
        const said = await rewrite({ transient_tools: [] }, true, { retention: { transient_tools: ["plain"] } });
        const facts = await plainAndLook(6);
        walk.add({ id: "f06", act: "the project's file asks that a tool be transient which the person's file keeps", did: "`.eidnara/eidnara.jsonc` of the project lists `plain`, the person's list is empty, Pi started again; one result (entry 6), a wrapup, a search", person: said, model: [], facts });
    });
    /** The same as plainAndLook where Eidnara's tools may be gone: one result, one typed line, and what the daemon's store then holds of both. */
    async function plainAndStore(n: number, typed: string): Promise<Record<string, unknown>> {
        plainRound += 1;
        let got = "(the turn failed)";
        try { [got] = (await calls(`Look up colour entry ${n}.`, "plain", [{ n }], [`toolu_u${n}_${plainRound}`], "I looked it up.")) as [string]; } catch (error) { got = `(the turn failed: ${String(error).slice(0, 200)})`; script.length = 0; }
        try { await turn(typed, 2_000, "ok"); } catch (error) { walk.note(`the typed line failed: ${String(error).slice(0, 300)}`); }
        await Bun.sleep(1_500);
        const tools = ((lastBody().tools as Array<{ name?: string }>) ?? []).map((tool) => String(tool.name)).filter((tool) => tool.startsWith("eidnara_"));
        const { spawnSync } = await import("node:child_process");
        const grep = (needle: string) => spawnSync("grep", ["-rl", "-a", "-F", "--", needle, dataDir], { encoding: "utf8" }).stdout.split("\n").filter((line) => line.length > 0).map((file) => file.replace(dataDir, "<data root>"));
        return { theModelGotTheResult: /colour code is zq311u/.test(String(got)), eidnarasToolsInTheRequest: tools, filesOfTheDataRootThatHoldTheResultsWord: grep(word("u", n)), filesOfTheDataRootThatHoldTheTypedWord: grep(word("t", n)) };
    }
    await attemptF("f07", async () => {
        const said = await rewrite({ transient_tools: ["probe"], durable_tools: ["plain"] }, true, {}).catch((error) => [`(the start or its first line failed: ${String(error).slice(0, 600)})`]);
        const facts = await plainAndStore(7, `A typed line with the word ${word("t", 7)}.`);
        walk.add({ id: "f07", act: "the person's file names a retention that the schema does not hold (a tool to be kept for good, beside the list)", did: "`retention` holds `transient_tools: [\"probe\"]` and `durable_tools: [\"plain\"]`, Pi started again; one result (entry 7) and one typed line", person: [...said, `(pi's standard error) ${(rpc?.getStderr() ?? "").slice(-900)}`], model: [], facts });
    });
    await attemptF("f08", async () => {
        const said = await rewrite({ transient_tools: ["*"] }, true, {}).catch((error) => [`(the start or its first line failed: ${String(error).slice(0, 600)})`]);
        const facts = await plainAndStore(8, `A typed line with the word ${word("t", 8)}.`);
        walk.add({ id: "f08", act: "the person wants a whole session kept nowhere and lists every tool with one star", did: "`retention.transient_tools` is `[\"*\"]`, Pi started again; one result (entry 8) and one typed line", person: [...said, `(pi's standard error) ${(rpc?.getStderr() ?? "").slice(-900)}`], model: [], facts });
    });
    // ACTS-END
} catch (error) {
    walk.note(`walk failed: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
} finally {
    const log = stack.hostLog();
    walk.note(`daemon log lines on transient: ${JSON.stringify([...new Set(log.split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 260)))].slice(0, 10))}`);
    walk.note(`requests of the model in all: ${mock.requests().length}; ui lines in all: ${ui.length}`);
    writeFileSync(join(outDir, `${name}.ui.txt`), ui.join("\n---\n"));
    if (process.env.H311_DUMP === "1") writeFileSync(join(outDir, `${name}.requests.jsonl`), mock.requests().map((request) => JSON.stringify(request.body)).join("\n"));
    try { writeFileSync(join(outDir, `${name}.summarizer-dump.jsonl`), await Bun.file(dumpPath).text()); } catch { /* none was written */ }
    walk.save();
    await rpc?.shutdown().catch((error) => console.error(`pi: ${error}`));
    await mock.stop().catch(() => undefined);
    if (process.env.H311_KEEP === "1") {
        const { spawnSync } = await import("node:child_process");
        spawnSync("cp", ["-a", base, `${base}.kept`]);
    }
    await stack.stop().catch((error) => console.error(`stop: ${error}`));
}
console.log(`done pi ${ARM} ${name}`);
process.exit(0);
