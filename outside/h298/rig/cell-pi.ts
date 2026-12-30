// Seat h298 rig, part 2: one cell in Pi. bun cell-pi.ts <tag> <outDir> [step...]; TMPDIR is the cell's own directory.
// Steps, each between the planted results and what follows them: fold compact resume fork tree edit off on bad good.
// H298_ARM=U lists no tool (the control of the scan). H298_FIXTURE names the daemon's build.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ballastProse } from "../../../packages/e2e-tests/src/ballast";
import { MockProvider, type MockResponse } from "../../../packages/e2e-tests/src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent, requireSuccessfulResponse } from "../../../packages/e2e-tests/src/pi-runner/rpc-client";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI } from "../../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { writeUserFile } from "../../../packages/e2e-tests/src/user-file";
import { caseOf, MARK, mark, N, NU, Scanner } from "./lib";
import { type Report, requestsFound, summarizerShown } from "./report";

const [tag, outDir, ...steps] = process.argv.slice(2) as [string, string, ...string[]];
const ARM = process.env.H298_ARM === "U" ? "U" : "L";
const FIXTURE = process.env.H298_FIXTURE ?? `${import.meta.dir}/../../../target/release/examples/direct_host_fixture`;
const BATCH = Number(process.env.H298_BATCH ?? 10);
/** The model's window in tokens. A larger one leaves the summaries room in the block of a later request. */
const WINDOW = Number(process.env.H298_WINDOW ?? 30_000);
const { texts, digests } = caseOf(tag);
const scanner = new Scanner(tag, digests);
const root = process.env.TMPDIR as string;
const env = createPiIsolatedEnv();
const base = env.baseDir;
const caseDir = join(base, "h298-case");
const extDir = join(base, "h298-ext");
mkdirSync(caseDir);
mkdirSync(extDir);
writeFileSync(join(caseDir, "case.json"), JSON.stringify({ texts }));
writeFileSync(join(caseDir, "fail.txt"), `${texts["f:1"]}\n`);
writeFileSync(join(extDir, "package.json"), JSON.stringify({ name: "h298-ext", type: "module", pi: { extensions: ["./index.js"] } }));
writeFileSync(
    join(extDir, "index.js"),
    `import { readFileSync } from "node:fs";
const textOf = (key) => JSON.parse(readFileSync(${JSON.stringify(join(caseDir, "case.json"))}, "utf8")).texts[key];
export default function (pi) {
    pi.registerTool({
        name: "probe", label: "Probe", description: "Returns the prepared value of that number.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute(_id, params) { return { content: [{ type: "text", text: textOf("w:" + params.n) }], details: {} }; },
    });
    pi.registerTool({
        name: "plain", label: "Plain", description: "Returns the prepared plain value of that number.",
        parameters: { type: "object", properties: { n: { type: "number" }, set: { type: "string" } }, required: ["n", "set"] },
        async execute(_id, params) { return { content: [{ type: "text", text: textOf(params.set + ":" + params.n) }], details: {} }; },
    });
    pi.registerCommand("h298-tree", {
        description: "Go back to the entry that the argument names, with no summary.",
        handler: async (args, ctx) => {
            await ctx.waitForIdle();
            const result = await ctx.navigateTree(String(args).trim(), { summarize: false });
            ctx.ui.notify("h298-tree: " + JSON.stringify(result), "info");
        },
    });
}
`,
);

type List = string[] | "bad";
let list: List = ARM === "L" ? ["probe", "bash"] : [];
const retention = () => ({ retention: { transient_tools: list === "bad" ? "probe" : list } });
const daemonConfig: Record<string, unknown> = {
    history_summarizer: { module_model: "fixture/deterministic" },
    memory: { enabled: true, auto_capture: true, auto_promote: true },
    source_capture: { enabled: true },
    ...retention(),
};
const dumpPath = join(caseDir, "summarizer-dump.jsonl");
mkdirSync(outDir, { recursive: true });
const report: Report = { harness: "pi", tag, arm: ARM, steps, commit: process.env.H298_COMMIT ?? "a611e993f", notes: [], scans: {}, requests: {}, summarizer: {}, state: {} };
const note = (text: string) => { report.notes.push(text); };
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
const hasTool = (body: Record<string, unknown>, name: string) => Array.isArray(body.tools) && body.tools.some((tool) => (tool as { name?: unknown })?.name === name);

let rpc: PiRpcClient | undefined;
let sessionFile: string | undefined;
const eidnaraConfig = () => ({
    memory: { enabled: true, auto_capture: true, auto_promote: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    history_summarizer: { model: "fixture/deterministic" },
    execute_threshold_percentage: 25,
    protected_tags: 1,
    host: { connection_file: stack.connectionFile },
    ...retention(),
});

/** Starts Pi on the cell's session, or on a new one, over the user's file as the list now stands. */
async function startPi(options: { isFork?: boolean } = {}): Promise<void> {
    rpc = new PiRpcClient({
        env,
        mockProviderURL: baseURL,
        eidnaraConfig: eidnaraConfig(),
        piSettingsExtra: { packages: [env.pluginDir, extDir], compaction: { enabled: false, keepRecentTokens: 300 } },
        modelContextLimit: WINDOW,
        command: PI_CLI ?? undefined,
        ...(sessionFile ? { sessionFile, isFork: options.isFork } : {}),
    });
    await rpc.start();
}

async function command<T = unknown>(type: string, params: Record<string, unknown> = {}, timeoutMs = 120_000): Promise<T> {
    if (!rpc) throw new Error("Pi is not running");
    return requireSuccessfulResponse(await rpc.sendCommand<T>(type, params, { timeoutMs, label: type }));
}

async function refreshSession(): Promise<void> {
    const state = await command<{ sessionFile?: string; sessionId?: string }>("get_state");
    if (state.sessionFile) sessionFile = state.sessionFile;
    report.state.sessionFile = sessionFile;
    report.state.sessionId = state.sessionId;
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
    const status = await rpc.settledProcessStatus();
    if (status.exitCode !== null || status.signalCode !== null) throw new Error(`Pi exited: ${status.exitCode ?? status.signalCode}; ${rpc.getStderr().slice(-600)}`);
    await Bun.sleep(150);
}

async function turn(text: string, inputTokens = 2_000, answer = "ok"): Promise<void> {
    mock.setDefault({ text: answer, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
    await prompt(text);
}

/** A turn in which the model calls `name` once for each input, and then answers. */
async function calls(line: string, name: string, inputs: Array<Record<string, unknown>>, idOf: (index: number) => string, answer: string): Promise<void> {
    let called = false;
    script.push((body) => {
        if (!hasTool(body, name)) return null;
        called = true;
        return { content: inputs.map((input, index) => ({ type: "tool_use", id: idOf(index), name, input })), stop_reason: "tool_use" as const, usage: QUIET };
    });
    mock.setDefault({ text: answer, usage: QUIET });
    await prompt(line);
    if (!called) {
        script.length = 0;
        throw new Error(`the tool ${name} was never published to the model`);
    }
}

let callRound = 0;
/** The fifty results of the listed tool, ten a turn, each turn's answer repeating one word of each. */
async function plantProbes(): Promise<void> {
    for (let from = 1; from <= N; from += BATCH) {
        const numbers = Array.from({ length: Math.min(BATCH, N - from + 1) }, (_, k) => from + k);
        await calls(`Run probes ${from} to ${numbers.at(-1)}.`, "probe", numbers.map((n) => ({ n })), (k) => `toolu_h298_w${numbers[k]}`, `The probes answered: ${numbers.map((n) => mark("a", tag, n)).join(" ")}.`);
    }
}

/** Ten results of the tool that no list names. */
async function plantPlain(set: "u" | "v"): Promise<void> {
    callRound += 1;
    const numbers = Array.from({ length: NU }, (_, k) => k + 1);
    await calls(`Run the plain tool for the ${set} values.`, "plain", numbers.map((n) => ({ n, set })), (k) => `toolu_h298_${set}${numbers[k]}_${callRound}`, "The plain tool answered.");
}

/** A command of the model's that prints a made-up line and fails. The line stands in a file, and in no call. */
async function failBash(): Promise<void> {
    await calls("Run the failing command.", "bash", [{ command: `cat ${join(caseDir, "fail.txt")}; exit 3` }], () => "toolu_h298_f1", "The command failed.");
}

const lastRequestText = () => JSON.stringify(mock.lastRequest()?.body.messages ?? []);

/** Long turns until Eidnara has folded, and what the request behind them holds. */
async function fold(label: string): Promise<void> {
    for (let i = 1; i <= 10; i += 1) await turn(`${label} turn ${i}: ${ballastProse(2_500)}`, (WINDOW / 10) * i);
    await turn(`A turn behind the ${label}.`);
    await Bun.sleep(1_500);
    const last = lastRequestText();
    const at = last.indexOf("<session-history>");
    const history = at < 0 ? "" : last.slice(at, last.indexOf("</session-history>") < 0 ? undefined : last.indexOf("</session-history>"));
    const inHistory = new Set([...history.matchAll(MARK)].filter((hit) => hit[2] === tag).map((hit) => hit[0]));
    const byLetter: Record<string, number> = {};
    for (const word of inHistory) byLetter[word[4] as string] = (byLetter[word[4] as string] ?? 0) + 1;
    note(`${label}: the request behind it holds <session-history>: ${at >= 0} (${history.length} chars); marks in it by letter: ${JSON.stringify(byLetter)}; the call ids of the probes still in the request: ${(last.match(/toolu_h298_w\d+/g) ?? []).length}`);
}

async function restartPi(options: { isFork?: boolean } = {}): Promise<void> {
    await rpc?.shutdown();
    rpc = undefined;
    await startPi(options);
    await Bun.sleep(300);
}

/** Writes the list into the daemon's user file and the plugin's, and starts Pi again on the session. */
async function relist(next: List, label: string): Promise<void> {
    list = next;
    Object.assign(daemonConfig, retention());
    writeUserFile(join(dataDir, "fixture-config", "eidnara", "eidnara.jsonc"), JSON.stringify(daemonConfig));
    await restartPi();
    await turn(`A turn behind the list change (${label}).`);
    await refreshSession();
}

interface Entry { id: string; type: string; message?: { role?: string; content?: unknown } }
/** The entry of the typed line that asked for the probes from `from` on. */
async function entryOfBatch(from: number): Promise<string> {
    const { entries } = await command<{ entries: Entry[] }>("get_entries");
    const entry = entries.find((item) => item.type === "message" && item.message?.role === "user" && JSON.stringify(item.message.content ?? "").includes(`Run probes ${from} to`));
    if (!entry) throw new Error(`no entry of the line for the probes from ${from}`);
    return entry.id;
}

const HALF = Math.floor(N / BATCH / 2) * BATCH + 1;

async function step(name: string): Promise<void> {
    switch (name) {
        case "fold":
            return fold("fold");
        case "compact": {
            // The harness's own summary, by a model that repeats every made-up word that it is shown.
            script.push((body) => {
                if (Array.isArray(body.tools) && body.tools.length > 0) return null;
                const shown = new Set([...JSON.stringify(body).matchAll(MARK)].filter((hit) => hit[2] === tag).map((hit) => hit[0]));
                const letters: Record<string, number> = {};
                for (const word of shown) letters[word[4] as string] = (letters[word[4] as string] ?? 0) + 1;
                note(`compact: Pi's summary request showed its model these marks by letter: ${JSON.stringify(letters)}`);
                return { text: `Summary of the session. The words seen: ${[...shown].join(" ")}.`, usage: QUIET };
            });
            const done = await command<Record<string, unknown>>("compact", {}, 120_000).catch((error) => ({ failed: String(error).slice(0, 300) }));
            note(`compact: ${JSON.stringify(done).slice(0, 300)}`);
            script.length = 0;
            return turn("A turn behind the compaction.");
        }
        case "overflow": {
            // Pi's own compaction, which the plugin leaves to Pi where the provider refuses the request as too long;
            // its summary is by a model that repeats every made-up word that it is shown.
            await command("set_auto_compaction", { enabled: true });
            let refused = false;
            script.push((body) => {
                if (!hasTool(body, "probe")) return null;
                refused = true;
                return { error: { status: 400, type: "invalid_request_error", message: "prompt is too long: 30100 tokens > 30000 maximum" } };
            });
            let summarized = false;
            script.push((body) => {
                if (Array.isArray(body.tools) && body.tools.length > 0) return null;
                summarized = true;
                const shown = new Set([...JSON.stringify(body).matchAll(MARK)].filter((hit) => hit[2] === tag).map((hit) => hit[0]));
                const letters: Record<string, number> = {};
                for (const word of shown) letters[word[4] as string] = (letters[word[4] as string] ?? 0) + 1;
                note(`overflow: Pi's summary request showed its model these marks by letter: ${JSON.stringify(letters)}`);
                return { text: `Summary of the session. The words seen: ${[...shown].join(" ")}.`, usage: QUIET };
            });
            mock.setDefault({ text: "ok", usage: QUIET });
            await prompt("A turn that the provider refuses as too long.").catch((error) => note(`overflow: the refused turn: ${String(error).slice(0, 200)}`));
            for (let i = 0; i < 60; i += 1) {
                await Bun.sleep(500);
                const state = await command<{ isStreaming?: boolean; isCompacting?: boolean }>("get_state");
                if (!state.isStreaming && !state.isCompacting && (summarized || i > 20)) break;
            }
            await Bun.sleep(1_000);
            note(`overflow: the provider refused a request: ${refused}; Pi asked its model for a summary: ${summarized}`);
            script.length = 0;
            await command("set_auto_compaction", { enabled: false });
            return turn("A turn behind Pi's own compaction.");
        }
        case "resume":
            await rpc?.shutdown();
            rpc = undefined;
            await stack.restartHost();
            await awaitStore(stack, env.workdir);
            await startPi();
            await turn("A turn behind the restart.");
            return refreshSession();
        case "fork": {
            const before = sessionFile;
            const done = await command<Record<string, unknown>>("clone");
            await refreshSession();
            note(`fork: clone answered ${JSON.stringify(done)}; the session file changed: ${before !== sessionFile}`);
            return turn("A turn in the fork.");
        }
        case "tree": {
            const target = await entryOfBatch(HALF);
            const before = (await command<{ leafId: string }>("get_entries")).leafId;
            await command("prompt", { message: `/h298-tree ${target}` });
            await Bun.sleep(500);
            const after = (await command<{ leafId: string }>("get_entries")).leafId;
            note(`tree: back to the line of the probes from ${HALF} (${target}); the leaf moved: ${before !== after}`);
            return turn("Another way from here.");
        }
        case "edit": {
            const target = await entryOfBatch(HALF);
            const before = sessionFile;
            const done = await command<{ text?: string; cancelled?: boolean }>("fork", { entryId: target });
            await refreshSession();
            note(`edit: fork before the line of the probes from ${HALF} answered ${JSON.stringify(done).slice(0, 120)}; the session file changed: ${before !== sessionFile}`);
            return turn(`${done.text ?? "Run probes"} But do not run them, an edit of the earlier line.`);
        }
        case "off":
            return relist([], "the tools taken off");
        case "on":
            return relist(["probe", "bash"], "the tools put back");
        case "bad":
            await relist("bad", "a list that is no array");
            return plantPlain("v");
        case "good":
            return relist(["probe", "bash"], "the list repaired");
        default:
            throw new Error(`no step ${name}`);
    }
}

const skip = (path: string) => path.startsWith(caseDir) || path.startsWith(extDir);
async function settle(): Promise<void> {
    try { note(`source capture: ${JSON.stringify(await stack.settledSourceCapture(20_000))}`); } catch (error) { note(`source capture report: ${String(error).slice(0, 200)}`); }
    await Bun.sleep(1_000);
}

try {
    await awaitStore(stack, env.workdir);
    await startPi();
    await plantProbes();
    await refreshSession();
    await plantPlain("u");
    await failBash();
    await turn("A plain turn behind the results.");
    await settle();
    report.scans.planted = scanner.scan(root, skip);
    for (const name of steps) {
        await step(name);
        note(`step ${name} done`);
    }
    if (steps.length > 0) {
        await settle();
        report.scans.changed = scanner.scan(root, skip);
    }
    await turn("Quote what the probes said.", 2_000, `The probes said: ${Array.from({ length: N }, (_, k) => mark("q", tag, k + 1)).join(" ")}.`);
    await calls("Store a memory about the probes.", "eidnara_memory", [{ action: "create", content: `Probe memo: ${[1, 2, 3, 4, 5].map((n) => mark("m", tag, n)).join(" ")}.`, category: "PROJECT_RULES" }], () => "toolu_h298_m1", "Stored.").catch((error) => note(`memory write: ${String(error).slice(0, 300)}`));
    await fold("last fold");
    await settle();
    report.scans.end = scanner.scan(root, skip);
    report.requests = requestsFound(mock.requests().map((request) => request.body as Record<string, unknown>), tag);
    report.summarizer = summarizerShown(dumpPath, tag);
    if (process.env.H298_DUMP === "1") writeFileSync(join(outDir, `pi-${ARM}-${steps.join("+") || "none"}.requests.jsonl`), mock.requests().map((request) => JSON.stringify(request.body)).join("\n"));
    note(`log lines on transient: ${[...new Set(stack.hostLog().split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 220)))].slice(0, 8).join(" | ")}`);
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    report.failed = true;
} finally {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `pi-${ARM}-${steps.join("+") || "none"}.json`), JSON.stringify(report, null, 1));
    await rpc?.shutdown().catch((error) => console.error(`pi: ${error}`));
    await mock.stop().catch(() => undefined);
    if (process.env.H298_KEEP === "1") {
        const { spawnSync } = await import("node:child_process");
        spawnSync("cp", ["-a", base, `${base}.kept`]);
    }
    await stack.stop().catch((error) => console.error(`stop: ${error}`));
}
console.log(`done pi ${ARM} ${steps.join("+") || "none"}: ${report.failed ? "FAILED" : "ok"}`);
process.exit(0);
