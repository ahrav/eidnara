// Seat h298 rig, part 4: one cell in OpenCode. bun cell-oc.ts <tag> <outDir> [step...]; TMPDIR is the cell's own directory.
// The same steps as cell-pi.ts. A step back in the tree is an undo and a redo here; an edit is an undo and another line.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { MockResponse } from "../../../packages/e2e-tests/src/mock-provider/server";
import { createIsolatedEnv, MOCK_MODEL_ID } from "../../../packages/e2e-tests/src/opencode-runner/spawn";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { writeUserFile } from "../../../packages/e2e-tests/src/user-file";
import { caseOf, MARK, mark, N, NU, Scanner } from "./lib";
import { lettersOf, type Report, requestsFound, summarizerShown } from "./report";

const [tag, outDir, ...steps] = process.argv.slice(2) as [string, string, ...string[]];
const ARM = process.env.H298_ARM === "U" ? "U" : "L";
const FIXTURE = process.env.H298_FIXTURE ?? `${import.meta.dir}/../../../target/release/examples/direct_host_fixture`;
const BATCH = Number(process.env.H298_BATCH ?? 10);
/** The model's window in tokens. A larger one leaves the summaries room in the block of a later request. */
const WINDOW = Number(process.env.H298_WINDOW ?? 30_000);
const { texts, digests } = caseOf(tag);
const scanner = new Scanner(tag, digests);
const root = process.env.TMPDIR as string;
const env = createIsolatedEnv();
const base = join(env.dataDir, "..");
const caseDir = join(base, "h298-case");
mkdirSync(caseDir);
writeFileSync(join(caseDir, "case.json"), JSON.stringify({ texts }));
const failPath = join(env.workdir, "h298-fail.txt");
writeFileSync(failPath, `${texts["f:1"]}\n`);
writeFileSync(join(caseDir, "plain-set.txt"), "u");
const toolDir = join(env.workdir, ".opencode", "tool");
mkdirSync(toolDir, { recursive: true });
// A tool of OpenCode's takes no number here: each call answers with the next value of its set, by a counter in a file.
const toolSource = (setOf: string) => `import { existsSync, readFileSync, writeFileSync } from "node:fs";
const DIR = ${JSON.stringify(caseDir)};
export default {
    description: "Returns the next prepared value.",
    args: {},
    async execute() {
        const set = ${setOf};
        const counter = DIR + "/next-" + set + ".txt";
        const n = existsSync(counter) ? Number(readFileSync(counter, "utf8")) + 1 : 1;
        writeFileSync(counter, String(n));
        return JSON.parse(readFileSync(DIR + "/case.json", "utf8")).texts[set + ":" + n] ?? "no value " + n;
    },
};
`;
writeFileSync(join(toolDir, "probe.ts"), toolSource(`"w"`));
writeFileSync(join(toolDir, "plain.ts"), toolSource(`readFileSync(DIR + "/plain-set.txt", "utf8").trim()`));

type List = string[] | "bad";
let list: List = ARM === "L" ? ["probe", "bash"] : [];
const retention = () => ({ retention: { transient_tools: list === "bad" ? "probe" : list } });
const daemonConfig: Record<string, unknown> = {
    history_summarizer: { module_model: "fixture/deterministic" },
    memory: { enabled: true, auto_capture: true, auto_promote: true },
    source_capture: { enabled: true },
    ...retention(),
};
const eidnaraConfig = () => ({
    memory: { enabled: true, auto_capture: true, auto_promote: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    history_summarizer: { model: "fixture/deterministic" },
    execute_threshold_percentage: 25,
    protected_tags: 1,
    ...retention(),
});
const dumpPath = join(caseDir, "summarizer-dump.jsonl");
mkdirSync(outDir, { recursive: true });
const report: Report = { harness: "oc", tag, arm: ARM, steps, commit: process.env.H298_COMMIT ?? "a611e993f", notes: [], scans: {}, requests: {}, summarizer: {}, state: {} };
const note = (text: string) => { report.notes.push(text); };
const h = await RustTestHarness.createWithHost({ env, modelContextLimit: WINDOW, eidnaraConfig: eidnaraConfig(), openCodeConfigExtra: { permission: { doom_loop: "allow", bash: "allow", external_directory: "allow" } } }, (e) =>
    HermeticHostStack.start({ dataDir: e.dataDir, fixtureBin: FIXTURE, daemonConfig, daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_DUMP: dumpPath } }),
);
const script: Array<(body: Record<string, unknown>) => MockResponse | null> = [];
h.mock.addMatcher((body) => {
    const next = script[0];
    const answer = next ? next(body as Record<string, unknown>) : null;
    if (answer) script.shift();
    return answer;
});
const QUIET = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 };
const hasTool = (body: Record<string, unknown>, name: string) => Array.isArray(body.tools) && body.tools.some((tool) => (tool as { name?: unknown })?.name === name);
let sessionId = "";
// SAFETY: the harness names a part of the client's methods; the rig calls fork and unrevert of the same client.
const client = () => h.client as unknown as { session: Record<string, (options: unknown) => Promise<{ data?: unknown; error?: unknown }>> };

async function prompt(text: string): Promise<void> {
    await h.sendPrompt(sessionId, text, { timeoutMs: Number(process.env.H298_TIMEOUT ?? 180_000) });
    await Bun.sleep(150);
}

async function turn(text: string, inputTokens = 2_000, answer = "ok"): Promise<void> {
    h.mock.setDefault({ text: answer, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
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
    h.mock.setDefault({ text: answer, usage: QUIET });
    await prompt(line);
    if (!called) {
        script.length = 0;
        throw new Error(`the tool ${name} was never published to the model`);
    }
}

let callRound = 0;
async function plantProbes(): Promise<void> {
    for (let from = 1; from <= N; from += BATCH) {
        const numbers = Array.from({ length: Math.min(BATCH, N - from + 1) }, (_, k) => from + k);
        await calls(`Run probes ${from} to ${numbers.at(-1)}.`, "probe", numbers.map((n) => ({ n })), (k) => `toolu_h298_w${numbers[k]}`, `The probes answered: ${numbers.map((n) => mark("a", tag, n)).join(" ")}.`);
    }
}

async function plantPlain(set: "u" | "v"): Promise<void> {
    callRound += 1;
    writeFileSync(join(caseDir, "plain-set.txt"), set);
    const numbers = Array.from({ length: NU }, (_, k) => k + 1);
    await calls(`Run the plain tool for the ${set} values.`, "plain", numbers.map((n) => ({ n, round: callRound })), (k) => `toolu_h298_${set}${numbers[k]}_${callRound}`, "The plain tool answered.");
}

async function failBash(): Promise<void> {
    await calls("Run the failing command.", "bash", [{ command: "cat h298-fail.txt; exit 3", description: "Prints a line and fails" }], () => "toolu_h298_f1", "The command failed.");
}

const lastMain = () => JSON.stringify(h.mainRequests().at(-1)?.body.messages ?? []);

async function fold(label: string): Promise<void> {
    for (let i = 1; i <= 10; i += 1) await turn(`${label} turn ${i}: ${h.ballast(2_500)}`, (WINDOW / 10) * i);
    await turn(`A turn behind the ${label}.`);
    await Bun.sleep(1_500);
    const last = lastMain();
    const at = last.indexOf("<session-history>");
    const end = last.indexOf("</session-history>");
    const history = at < 0 ? "" : last.slice(at, end < 0 ? undefined : end);
    note(`${label}: the request behind it holds <session-history>: ${at >= 0} (${history.length} chars); marks in it by letter: ${JSON.stringify(lettersOf(history, tag))}; the call ids of the probes still in the request: ${(last.match(/toolu_h298_w\d+/g) ?? []).length}`);
}

async function relist(next: List, label: string): Promise<void> {
    list = next;
    Object.assign(daemonConfig, retention());
    writeUserFile(join(env.dataDir, "fixture-config", "eidnara", "eidnara.jsonc"), JSON.stringify(daemonConfig));
    await h.restart({ eidnaraConfig: eidnaraConfig() });
    await turn(`A turn behind the list change (${label}).`);
}

interface Row { info?: { id?: string; role?: string }; parts?: Array<{ type?: string; text?: string }> }
/** The message of the typed line that asked for the probes from `from` on. */
async function messageOfBatch(from: number): Promise<string> {
    const rows = (await h.listMessages(sessionId)) as Row[];
    const row = rows.find((item) => item.info?.role === "user" && (item.parts ?? []).some((part) => part.type === "text" && (part.text ?? "").includes(`Run probes ${from} to`)));
    if (!row?.info?.id) throw new Error(`no message of the line for the probes from ${from}`);
    return row.info.id;
}

const HALF = Math.floor(N / BATCH / 2) * BATCH + 1;

async function step(name: string): Promise<void> {
    switch (name) {
        case "fold":
            return fold("fold");
        case "compact": {
            // OpenCode's own summary, by a model that repeats every made-up word that it is shown.
            script.push((body) => {
                const text = JSON.stringify(body);
                if (!text.includes("anchored summary")) return null;
                const shown = [...new Set([...text.matchAll(MARK)].filter((hit) => hit[2] === tag).map((hit) => hit[0]))];
                note(`compact: OpenCode's summary request showed its model these marks by letter: ${JSON.stringify(lettersOf(text, tag))}`);
                return { text: `Summary of the session. The words seen: ${shown.join(" ")}.`, usage: QUIET };
            });
            h.mock.setDefault({ text: "ok", usage: QUIET });
            const done = await fetch(`${h.opencode.url}/session/${sessionId}/summarize`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }) });
            note(`compact: summarize answered status ${done.status}; the summary request was seen: ${script.length === 0}`);
            script.length = 0;
            return turn("A turn behind the compaction.");
        }
        case "resume":
            await h.host.restartHost();
            await h.restart({ eidnaraConfig: eidnaraConfig() });
            return turn("A turn behind the restart.");
        case "fork": {
            const done = await client().session.fork({ path: { id: sessionId }, body: {} });
            const child = (done.data as { id?: string } | undefined)?.id;
            if (!child) throw new Error(`fork: ${JSON.stringify(done.error ?? done).slice(0, 300)}`);
            note(`fork: the child session is another: ${child !== sessionId}`);
            sessionId = child;
            return turn("A turn in the fork.");
        }
        case "tree": {
            const target = await messageOfBatch(HALF);
            await h.revertMessage(sessionId, target);
            const shown = ((await h.listMessages(sessionId)) as Row[]).length;
            const redo = await client().session.unrevert({ path: { id: sessionId } });
            note(`tree: undo to the line of the probes from ${HALF}, then redo; messages listed behind the undo: ${shown}; redo failed: ${redo.error !== undefined}`);
            return turn("A turn behind the undo and the redo.");
        }
        case "edit": {
            const target = await messageOfBatch(HALF);
            await h.revertMessage(sessionId, target);
            note(`edit: undo to the line of the probes from ${HALF}, and another line in its place`);
            return turn(`Run probes ${HALF} to ${HALF + BATCH - 1}. But do not run them, an edit of the earlier line.`);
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

const skip = (path: string) => path.startsWith(caseDir) || path.startsWith(toolDir) || path === failPath;
async function settle(): Promise<void> {
    try { note(`source capture: ${JSON.stringify(await h.host.settledSourceCapture(20_000))}`); } catch (error) { note(`source capture report: ${String(error).slice(0, 200)}`); }
    await Bun.sleep(1_000);
}

try {
    sessionId = await h.createSession();
    await plantProbes();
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
    report.state.sessionId = sessionId;
    report.state.counters = { w: readFileSync(join(caseDir, "next-w.txt"), "utf8") };
    report.requests = requestsFound(h.mainRequests().map((request) => request.body as Record<string, unknown>), tag);
    report.summarizer = summarizerShown(dumpPath, tag);
    if (process.env.H298_DUMP === "1") writeFileSync(join(outDir, `oc-${ARM}-${steps.join("+") || "none"}.requests.jsonl`), h.mock.requests().map((request) => JSON.stringify(request.body)).join("\n"));
    const logs = `${h.host.hostLog()}\n${h.diagnosticLog()}`;
    note(`log lines on transient: ${[...new Set(logs.split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 220)))].slice(0, 8).join(" | ")}`);
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    report.failed = true;
} finally {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `oc-${ARM}-${steps.join("+") || "none"}.json`), JSON.stringify(report, null, 1));
    if (process.env.H298_KEEP === "1") {
        const { spawnSync } = await import("node:child_process");
        spawnSync("cp", ["-a", base, `${base}.kept`]);
    }
    await h.dispose().catch((error) => console.error(`dispose: ${error}`));
}
console.log(`done oc ${ARM} ${steps.join("+") || "none"}: ${report.failed ? "FAILED" : "ok"}`);
process.exit(0);
