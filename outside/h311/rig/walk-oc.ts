// Seat h311 rig, part 3: the walk in OpenCode (`opencode serve`). bun walk-oc.ts <outDir> <name> [L|U] [act...]; TMPDIR is the walk's own directory.
// The same acts as walk-pi.ts. A command of Eidnara's answers a client without Eidnara's terminal as the text of a failed request.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { MockResponse } from "../../../packages/e2e-tests/src/mock-provider/server";
import { createIsolatedEnv, MOCK_MODEL_ID } from "../../../packages/e2e-tests/src/opencode-runner/spawn";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { lettersOf, linesWith, toolResultIn, Walk, word } from "./words";

const [outDir, name, armArg, ...only] = process.argv.slice(2) as [string, string, string | undefined, ...string[]];
const ARM = armArg === "U" ? "U" : "L";
const FIXTURE = `${import.meta.dir}/../../../target/release/examples/direct_host_fixture`;
const WINDOW = Number(process.env.H311_WINDOW ?? 30_000);
const SUMMARIZER = process.env.H311_CAPTURE === "1" ? `mock-anthropic/${MOCK_MODEL_ID}` : "fixture/deterministic";
const walk = new Walk("opencode", ARM, outDir, name);
const wants = (id: string) => only.length === 0 || only.includes(id);
const env = createIsolatedEnv();
const base = join(env.dataDir, "..");
const caseDir = join(base, "h311-case");
mkdirSync(caseDir);
writeFileSync(join(env.workdir, "ledger.txt"), `the file's line: ${word("r", 1)}\n`);
writeFileSync(join(env.workdir, "fail.txt"), `a line before the failure: ${word("f", 1)}\n`);
const toolDir = join(env.workdir, ".opencode", "tool");
mkdirSync(toolDir, { recursive: true });
// A tool of OpenCode's takes no number here: each call answers with the next entry, by a counter in a file.
const toolSource = (file: string, text: string) => `import { existsSync, readFileSync, writeFileSync } from "node:fs";
export default {
    description: "Looks up the next entry.",
    args: {},
    async execute() {
        const counter = ${JSON.stringify(join(caseDir, file))};
        const n = existsSync(counter) ? Number(readFileSync(counter, "utf8")) + 1 : 1;
        writeFileSync(counter, String(n));
        return ${text};
    },
};
`;
writeFileSync(join(toolDir, "probe.ts"), toolSource("next-p.txt", `"ledger entry " + n + ": the refund code is zq311p" + String(n).padStart(2, "0") + "x and the cap is " + (n * 7 + 100) + " euros"`));
writeFileSync(join(toolDir, "plain.ts"), toolSource("next-u.txt", `"plain entry " + n + ": the colour code is zq311u" + String(n).padStart(2, "0") + "x"`));

const list = ARM === "L" ? ["probe", "bash", "read"] : [];
const retention = { retention: { transient_tools: list } };
const daemonConfig: Record<string, unknown> = {
    history_summarizer: { module_model: SUMMARIZER },
    memory: { enabled: true, auto_capture: true, auto_promote: true },
    source_capture: { enabled: true },
    ...retention,
};
const eidnaraConfig = () => ({
    memory: { enabled: true, auto_capture: true, auto_promote: true, auto_search: { enabled: true }, git_commit_indexing: { enabled: false } },
    history_summarizer: { model: SUMMARIZER },
    execute_threshold_percentage: 25,
    protected_tags: 1,
    ...retention,
});
const dumpPath = join(caseDir, "summarizer-dump.jsonl");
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
const hasTool = (body: Record<string, unknown>, tool: string) => Array.isArray(body.tools) && body.tools.some((item) => (item as { name?: unknown })?.name === tool);

/** The harness's own reading of the person's messages for memory: the scripted model takes each typed sentence that opens with "Always" or holds "must never" as a rule. */
const captureSeen: Array<{ letters: Record<string, number>; lines: string[] }> = [];
function textOfContent(content: unknown): string {
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return (content as Array<{ type?: string; text?: string }>).map((part) => (part.type === "text" ? (part.text ?? "") : "")).join("");
}
h.mock.addMatcher((body) => {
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
let sessionId = "";
// SAFETY: the harness names a part of the client's methods; the rig calls command, fork and summarize of the same client.
const client = () => h.client as unknown as { session: Record<string, (options: unknown) => Promise<{ data?: unknown; error?: unknown; response?: { status?: number } }>> };

async function prompt(text: string): Promise<void> {
    await h.sendPrompt(sessionId, text, { timeoutMs: 180_000 });
    await Bun.sleep(200);
}

async function turn(text: string, inputTokens = 2_000, answer = "ok"): Promise<void> {
    h.mock.setDefault({ text: answer, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
    await prompt(text);
}

const mainBodies = () => h.mainRequests().map((request) => request.body as Record<string, unknown>);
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
    h.mock.setDefault({ text: answer, usage: QUIET });
    await prompt(line);
    if (!called) {
        script.length = 0;
        throw new Error(`the tool ${tool} was never published to the model`);
    }
    return ids.map((id) => toolResultIn(lastBody(), id) ?? "(no result of that call in the next request)");
}

/** A command of the plugin's, sent as a client without Eidnara's terminal sends it: the answer is the text of a failed request. */
async function slash(command: string, args = ""): Promise<string[]> {
    const done = await client().session.command({ path: { id: sessionId }, body: { command, arguments: args, model: `mock-anthropic/${MOCK_MODEL_ID}` } });
    const text = done.error === undefined ? `(no error text; data: ${JSON.stringify(done.data ?? null).slice(0, 600)})` : typeof done.error === "string" ? done.error : JSON.stringify(done.error);
    return [`status ${done.response?.status ?? "?"}: ${text}`];
}

async function fold(label: string): Promise<void> {
    for (let i = 1; i <= 10; i += 1) await turn(`${label} turn ${i}: ${h.ballast(2_500)}`, (WINDOW / 10) * i);
    await turn(`A turn behind the ${label}.`);
    await Bun.sleep(1_500);
}

function historyOf(text: string): string {
    const at = text.indexOf("<session-history>");
    const end = text.indexOf("</session-history>");
    return at < 0 ? "" : text.slice(at, end < 0 ? undefined : end);
}

async function settle(): Promise<string> {
    try { return JSON.stringify(await h.host.settledSourceCapture(20_000)); } catch (error) { return `source capture report: ${String(error).slice(0, 200)}`; }
}

async function attempt(id: string, run: () => Promise<void>): Promise<void> {
    if (!wants(id)) return;
    try { await run(); } catch (error) { walk.note(`${id} failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`); script.length = 0; }
}

const PROBES = [1, 2, 3, 4, 5, 6].map((n) => `toolu_p${n}`);
/** The made-up words that stand in the probe's results alone to the end. */
const alone = (text: string) => [5, 6].filter((n) => text.includes(word("p", n))).length;
try {
    sessionId = await h.createSession();

    await attempt("a01", async () => {
        const got = await calls("Look up ledger entries 1 to 6.", "probe", PROBES.map(() => ({})), PROBES, "I looked them up.");
        const plain = await calls("Look up colour entry 1.", "plain", [{}], ["toolu_u1"], "I looked it up.");
        walk.add({ id: "a01", act: "the tool runs and the agent uses its result in the same turn", did: "the model calls the tool `probe` six times and the tool `plain` once; of the probe's made-up words those of entries 5 and 6 stand in its results alone to the end, and that of entry 4 until the agent repeats it in act a02b", person: [], model: [...got, ...plain], facts: { resultsOfProbeInTheNextRequest: got.filter((text) => /zq311p/.test(text)).length } });
    });

    await attempt("a02", async () => {
        await turn("What did ledger entry 2 say?", 2_000, "I answer from what I see.");
        const text = lastText();
        walk.add({ id: "a02", act: "the agent is asked what the tool said, in the next turn (nothing folded yet)", did: "a typed question; the request of that turn is read", person: [], model: PROBES.map((id) => toolResultIn(lastBody(), id) ?? "(the result of the call is not in the request)").slice(1, 2), facts: { wordsInRequest: lettersOf(text), resultOnlyWordsInRequest: alone(text) } });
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
        const shown = await slash("eidnara-status");
        walk.add({ id: "a04", act: "/eidnara-status with six results of a listed tool in the session", did: "the command eidnara-status of the session", person: shown.map((item) => item.slice(0, 2500)), model: [], facts: { holdsTheWordTransient: shown.some((item) => /transient/i.test(item)) } });
    });

    await attempt("a05", async () => {
        const [finding] = await calls("Record the refund code as a finding.", "eidnara_memory", [{ action: "create", category: "FINDING", content: `The refund code of ledger entry 1 is ${word("p", 1)}.`, evidence: `probe printed: ledger entry 1: the refund code is ${word("p", 1)} and the cap is 107 euros` }], ["toolu_m1"], "Recorded.");
        const [rule] = await calls("Remember the cap as a project rule.", "eidnara_memory", [{ action: "create", category: "PROJECT_RULES", content: `Refunds of ledger entry 3 are capped; the code is ${word("p", 3)}.` }], ["toolu_m2"], "Remembered.");
        walk.add({ id: "a05", act: "eidnara_memory create from what the listed tool returned (a finding with the output as evidence; a rule)", did: "the model writes two memories that quote the result", person: [], model: [String(finding), String(rule)], facts: {} });
    });

    await attempt("a06", async () => {
        const [written] = await calls("Note the refund code for later.", "eidnara_note", [{ action: "write", content: `Refund code seen in ledger entry 2: ${word("p", 2)}` }], ["toolu_n1"], "Noted.");
        const [read] = await calls("Read your notes.", "eidnara_note", [{ action: "read" }], ["toolu_n2"], "Read.");
        walk.add({ id: "a06", act: "eidnara_note written from the listed tool's result, and read back", did: "the model writes a note that quotes the result and reads its notes", person: [], model: [String(written), String(read)], facts: { wordsReadBack: lettersOf(String(read)) } });
    });

    await attempt("a07", async () => {
        const [done] = await calls("Plan the refund work.", "todowrite", [{ todos: [{ content: `apply refund code ${word("p", 1)} to entry 1`, status: "in_progress", priority: "medium" }, { content: "write the report", status: "pending", priority: "medium" }] }], ["toolu_t1"], "Planned.");
        walk.add({ id: "a07", act: "a to-do list that quotes the listed tool's result", did: "the model calls todowrite", person: [], model: [String(done).slice(0, 800)], facts: {} });
    });

    await attempt("a08", async () => {
        await turn(`Always use the refund code ${word("p", 2)} for refunds of ledger entry 2.`, 2_000, "Understood.");
        await turn("The colour code of the plain entry must never be printed in a report.", 2_000, "Understood.");
        await Bun.sleep(4_000);
        const listed = await slash("eidnara-memory-mark", "list");
        walk.add({ id: "a08", act: "the person types a rule that quotes the listed tool's result; then /eidnara-memory-mark list", did: "two typed rules, a wait of 4 s, the list", person: listed.map((item) => item.slice(0, 3000)), model: [], facts: { wordsInList: lettersOf(listed.join("\n")), captureWasShown: captureSeen.slice(0, 3) } });
    });

    await attempt("a09", async () => {
        const [failed] = await calls("Run the check.", "bash", [{ command: "cat fail.txt; exit 3", description: "Prints a line and fails" }], ["toolu_f1"], "The check failed.");
        const [opened] = await calls("Open ledger.txt and tell me its line.", "read", [{ filePath: join(env.workdir, "ledger.txt") }], ["toolu_r1"], "I opened it.");
        walk.add({ id: "a09", act: "a failing command of the listed `bash`, and a file opened with the listed `read` that the person named", did: "the model runs `cat fail.txt; exit 3` and reads ledger.txt", person: [], model: [String(failed).slice(0, 600), String(opened).slice(0, 600)], facts: { sourceCapture: (await settle()).slice(0, 1500) } });
    });

    await attempt("a10", async () => {
        const tags = [...lastText().matchAll(/§(\d+)§ ledger entry/g)].map((hit) => hit[1]);
        const [queued] = await calls("Drop the spent ledger output.", "eidnara_reduce", [{ drop: tags.join(",") }], ["toolu_d1"], "Dropped.");
        walk.add({ id: "a10", act: "eidnara_reduce on the listed tool's results", did: `the model calls eidnara_reduce with drop "${tags.join(",")}"`, person: [], model: [String(queued)], facts: { tags } });
    });

    if (process.env.H311_CAPTURE !== "1") {
        await attempt("a11w", async () => {
            const shown = await slash("eidnara-wrapup");
            await Bun.sleep(6_000);
            await turn("A line behind the wrapup.", 2_000, "ok");
            const history = historyOf(lastText());
            walk.add({ id: "a11w", act: "the person folds the session with /eidnara-wrapup", did: "the command eidnara-wrapup, a wait of 6 s, then a line", person: shown.map((item) => item.slice(0, 1500)), model: linesWith(history, /probe|plain|bytes=|transient|left out|not kept/i, 700, 10), facts: { historyChars: history.length, wordsInHistory: lettersOf(history), theRepeatedWordInHistory: history.includes(word("p", 4)), resultOnlyWordsInRequest: alone(lastText()), resultsOfProbeStillInRequest: PROBES.filter((id) => /zq311p/.test(toolResultIn(lastBody(), id) ?? "")).length } });
        });

        await attempt("a12", async () => {
            await turn("What did ledger entry 5 say an hour ago? Give me its refund code.", 2_000, "I answer from what I see.");
            const text = lastText();
            walk.add({ id: "a12", act: "behind the fold the agent is asked what the tool said an hour ago", did: "a typed question; the request of that turn is read", person: [], model: linesWith(historyOf(text), /probe|bytes=|transient|left out|not kept/i, 700, 6), facts: { wordsInRequest: lettersOf(text), resultOnlyWordsInRequest: alone(text), requestHoldsTheCode: text.includes(word("p", 5)) } });
        });

        await attempt("a13", async () => {
            const [byWord] = await calls("Search your history for that code.", "eidnara_search", [{ query: word("p", 5) }], ["toolu_s2"], "I searched.");
            const [byWords] = await calls("Search your history for the ledger lookups.", "eidnara_search", [{ query: "ledger entry refund code cap euros probe" }], ["toolu_s3"], "I searched.");
            const [control] = await calls("Search your history for the colour lookups.", "eidnara_search", [{ query: `colour code plain entry ${word("u", 1)}` }], ["toolu_s4"], "I searched.");
            walk.add({ id: "a13", act: "behind the fold, eidnara_search for the listed tool's result (by its word; by ordinary words), and for the unlisted tool's as the control", did: "three searches by the model", person: [], model: [String(byWord).slice(0, 2500), String(byWords).slice(0, 2500), String(control).slice(0, 2500)], facts: { wordsByWord: lettersOf(String(byWord)), wordsByWords: lettersOf(String(byWords)), wordsControl: lettersOf(String(control)), theUnlistedResultsTextFound: /colour code is zq311u01x/.test(String(control)), theResultsTextFound: /refund code is zq311p0[56]x/.test(String(byWord) + String(byWords)) } });
        });

        await attempt("a14", async () => {
            await turn("What were the refund code and the cap in euros of the ledger entry, and the colour code of the plain entry?", 2_000, "I answer from what I see.");
            const sent = JSON.stringify((lastBody().messages as unknown[]).at(-1));
            walk.add({ id: "a14", act: "behind the fold a typed message shares words with the folded turns (the search hint)", did: "a typed message; what stands beside it in the request", person: [], model: [sent.slice(0, 3500)], facts: { wordsBesideTheMessage: lettersOf(sent), holdsAHint: sent.includes("<eidnara-search-hint>") } });
        });

        await attempt("a15", async () => {
            const shown = await slash("eidnara-status");
            const flush = await slash("eidnara-flush");
            walk.add({ id: "a15", act: "/eidnara-status and /eidnara-flush behind the fold", did: "both commands of the session", person: [...shown, ...flush].map((item) => item.slice(0, 2500)), model: [], facts: { holdsTheWordTransient: [...shown, ...flush].some((item) => /transient/i.test(item)) } });
        });

    }

    await attempt("a17", async () => {
        await h.host.restartHost();
        await h.restart({ eidnaraConfig: eidnaraConfig() });
        await turn("We are back. What did ledger entry 5 say? Give me its refund code.", 2_000, "I answer from what I see.");
        const text = lastText();
        walk.add({ id: "a17", act: "the daemon and the harness are started again and the session is resumed, then the question", did: "the daemon restarted, OpenCode restarted, one typed question in the session", person: [], model: linesWith(historyOf(text), /probe|bytes=/i, 400, 6), facts: { wordsInRequest: lettersOf(text), resultOnlyWordsInRequest: alone(text), resultsOfProbeInRequest: PROBES.filter((id) => /zq311p/.test(toolResultIn(lastBody(), id) ?? "")).length } });
    });

    await attempt("a18", async () => {
        const done = await client().session.fork({ path: { id: sessionId }, body: {} });
        const child = (done.data as { id?: string } | undefined)?.id;
        if (!child) throw new Error(`fork: ${JSON.stringify(done.error ?? done).slice(0, 300)}`);
        const parent = sessionId;
        sessionId = child;
        await turn("In the fork: what did ledger entry 5 say?", 2_000, "I answer from what I see.");
        walk.add({ id: "a18", act: "the session is forked, then the question", did: "OpenCode's fork, one typed question in the fork", person: [], model: [], facts: { anotherSession: child !== parent, wordsInRequest: lettersOf(lastText()), resultOnlyWordsInRequest: alone(lastText()), resultsOfProbeInRequest: PROBES.filter((id) => /zq311p/.test(toolResultIn(lastBody(), id) ?? "")).length } });
    });

    if (process.env.H311_CAPTURE !== "1") {
        await attempt("a11", async () => {
            await fold("fold");
            const text = lastText();
            const history = historyOf(text);
            let shown: string[] = [];
            try { shown = [...new Set([...(await Bun.file(dumpPath).text()).matchAll(/\[\d+(?:-\d+)?\] A: [^\[]*?TC: (?:probe|plain|bash|read)[^\[]*/g)].map((hit) => hit[0].replace(/\\n/g, " ").slice(0, 700)))].slice(0, 8); } catch { /* no dump */ }
            walk.add({ id: "a11", act: "Eidnara folds the session by itself: what the summarizer was shown of the results", did: "ten long turns until the fold, then one turn", person: [], model: linesWith(history, /probe|bytes=|transient|left out|not kept/i, 500, 6), facts: { historyChars: history.length, wordsInHistory: lettersOf(history), resultOnlyWordsInRequest: alone(text), summarizerWasShown: shown } });
        });

        await attempt("a16", async () => {
            let lettersShown: Record<string, number> = {};
            let asked = false;
            script.push((body) => {
                const all = JSON.stringify(body);
                if (!all.includes("anchored summary")) return null;
                asked = true;
                lettersShown = lettersOf(all);
                const seen = [...new Set([...all.matchAll(/zq311[a-z]\d\dx/g)].map((hit) => hit[0]))];
                return { text: `Summary of the session. The words seen: ${seen.join(" ")}.`, usage: QUIET };
            });
            h.mock.setDefault({ text: "ok", usage: QUIET });
            const done = await fetch(`${h.opencode.url}/session/${sessionId}/summarize`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }) });
            const body = (await done.text()).slice(0, 500);
            script.length = 0;
            await turn("What did ledger entry 5 say? Give me its refund code.", 2_000, "I answer from what I see.");
            walk.add({ id: "a16", act: "the harness's own /compact, then the question again", did: "OpenCode's summarize with a model that repeats every made-up word it is shown", person: [`summarize answered status ${done.status}: ${body}`], model: [], facts: { openCodeAskedItsModel: asked, wordsShownToOpenCodesSummaryModel: lettersShown, wordsInTheRequestBehindIt: lettersOf(lastText()), resultOnlyWordsInRequest: alone(lastText()) } });
        });

        await attempt("a16b", async () => {
            const [found] = await calls("Search your history for the code of entry 5.", "eidnara_search", [{ query: word("p", 5) }], ["toolu_s5"], "I searched.");
            walk.add({ id: "a16b", act: "behind the harness's own compaction, eidnara_search for the listed tool's result", did: "one search by the model", person: [], model: [String(found).slice(0, 2500)], facts: { wordsFound: lettersOf(String(found)), theResultsTextFound: /refund code is zq311p0[56]x/.test(String(found)), theHarnesssSummaryFound: /The words seen/.test(String(found)) } });
        });
    }

    await attempt("a18b", async () => {
        const [again] = await calls("Look up the next ledger entry.", "probe", [{}], ["toolu_p7_again"], "I looked it up again.");
        walk.add({ id: "a18b", act: "the way on: the agent runs the listed tool again", did: "the model calls `probe` once more (the tool answers with its next entry, 7)", person: [], model: [String(again)], facts: { theModelGotTheResult: String(again).includes(word("p", 7)) } });
    });

    await attempt("a18c", async () => {
        const rows = (await h.listMessages(sessionId)) as Array<{ info?: { id?: string; role?: string }; parts?: Array<{ type?: string; text?: string }> }>;
        const target = rows.find((item) => item.info?.role === "user" && (item.parts ?? []).some((part) => part.type === "text" && (part.text ?? "").includes("What did ledger entry 2 say?")));
        if (!target?.info?.id) throw new Error("no message of the line of act a02");
        await h.revertMessage(sessionId, target.info.id);
        await turn("Another way from here: what did ledger entry 6 say?", 2_000, "I answer from what I see.");
        const text = lastText();
        walk.add({ id: "a18c", act: "the task is replayed from an earlier point: an undo back to the line of act 2, then another line", did: "OpenCode's revert to the message \"What did ledger entry 2 say?\", then a typed question", person: [], model: PROBES.map((id) => toolResultIn(lastBody(), id) ?? "(the result of the call is not in the request)").slice(5, 6), facts: { resultsOfProbeInRequest: PROBES.filter((id) => /zq311p/.test(toolResultIn(lastBody(), id) ?? "")).length, theWordOfEntry6InRequest: text.split(word("p", 6)).length - 1, historyChars: historyOf(text).length } });
    });

    await attempt("a19", async () => {
        const listed = await slash("eidnara-memory-mark", "list");
        const ids = [...listed.join("\n").matchAll(/mem_[0-9a-f]{32}/g)].map((hit) => hit[0]);
        const shown: string[] = [];
        for (const id of [...new Set(ids)].slice(0, 3)) shown.push(...(await slash("eidnara-memory-mark", `show ${id}`)));
        walk.add({ id: "a19", act: "/eidnara-memory-mark list and show: where a memory made of the listed tool's result came from", did: "the list of the memories and the source of each", person: [...listed, ...shown].map((item) => item.slice(0, 2500)), model: [], facts: { wordsShown: lettersOf([...listed, ...shown].join("\n")), holdsTheWordTransient: [...listed, ...shown].some((item) => /transient/i.test(item)) } });
    });

    await attempt("a20", async () => {
        sessionId = await h.createSession();
        await turn("A new day. What do you know about the ledger's refund codes?", 2_000, "I answer from what I see.");
        const text = JSON.stringify(lastBody());
        const at = text.indexOf("<project-memory>\\n");
        const block = at < 0 ? "" : text.slice(at, text.indexOf("</project-memory>", at));
        const [found] = await calls("Search memory for the refund code.", "eidnara_search", [{ query: "refund code ledger entry" }], ["toolu_s9"], "I searched.");
        walk.add({ id: "a20", act: "a new session of the project the next day: the block, and a search", did: "a new OpenCode session, one typed question, one eidnara_search", person: [], model: [block.slice(0, 3000), String(found).slice(0, 3000)], facts: { wordsInBlock: lettersOf(block), wordsInSearch: lettersOf(String(found)), captureWasShown: captureSeen.slice(0, 4) } });
    });

    // The other half: a retention that the list's own terms forbid. These acts run only where the command line names them.
    const attemptF = (id: string, run: () => Promise<void>) => (only.includes(id) ? attempt(id, run) : Promise.resolve());
    let plainRound = 0;
    /** One result of the tool `plain` (its next entry), a wrapup, a line, and a search for the entries' text; says where the text of each entry stands. */
    async function plainAndLook(): Promise<Record<string, unknown>> {
        plainRound += 1;
        let got = "(the turn failed)";
        try { [got] = (await calls("Look up the next colour entry.", "plain", [{}], [`toolu_uf_${plainRound}`], "I looked it up.")) as [string]; } catch (error) { got = `(the turn failed: ${String(error).slice(0, 300)})`; script.length = 0; }
        const wrapped = await slash("eidnara-wrapup").catch((error) => [`(the command failed: ${String(error).slice(0, 200)})`]);
        await Bun.sleep(6_000);
        await turn("A line behind the wrapup.", 2_000, "ok").catch((error) => walk.note(`the line behind the wrapup failed: ${String(error).slice(0, 300)}`));
        const history = historyOf(lastText());
        let found = "(no search)";
        try { [found] = (await calls("Search your history for the colour lookups.", "eidnara_search", [{ query: "colour code plain entry" }], [`toolu_sf_${plainRound}`], "I searched.")) as [string]; } catch (error) { found = `(the search failed: ${String(error).slice(0, 300)})`; script.length = 0; }
        const entries = (text: string) => [1, 2, 3, 4, 5, 6, 7, 8].filter((k) => text.includes(`colour code is ${word("u", k)}`));
        await settle();
        const { spawnSync } = await import("node:child_process");
        const held: Record<string, string[]> = {};
        for (const k of [1, 2, 3, 4, 5, 6]) {
            const files = spawnSync("grep", ["-rl", "-a", "-F", "--", `colour code is ${word("u", k)}`, join(env.dataDir, "eidnara")], { encoding: "utf8" }).stdout.split("\n").filter((line) => line.length > 0).map((file) => file.replace(env.dataDir, "").replace(/objects\/[0-9a-f]{2}\/[0-9a-f]+/, "objects/<digest>"));
            if (files.length > 0) held[`entry ${k}`] = [...new Set(files)];
        }
        const tools = ((lastBody().tools as Array<{ name?: string }>) ?? []).map((tool) => String(tool.name)).filter((tool) => tool.startsWith("eidnara_"));
        return { theModelGotTheResult: String(got).slice(0, 120), wrapup: wrapped.map((item) => item.slice(0, 200)), eidnarasToolsInTheRequest: tools, entriesWhoseTextStandsInTheHistory: entries(history), entriesWhoseTextASearchFinds: entries(String(found)), linesOfTheHistoryOnPlain: linesWith(history, /TC: plain/, 900, 6), filesOfTheDataRootThatHoldAnEntrysText: held };
    }
    let retentionNow: Record<string, unknown> = retention.retention;
    /** Writes the person's file and the daemon's, and starts OpenCode again where `restarts`; gives back what the status and the logs then say of the list. */
    async function rewrite(next: Record<string, unknown>, restarts: boolean, project?: Record<string, unknown>): Promise<string[]> {
        retentionNow = next;
        const logFrom = `${h.host.hostLog()}\n${h.diagnosticLog()}`.length;
        writeFileSync(join(env.dataDir, "fixture-config", "eidnara", "eidnara.jsonc"), JSON.stringify({ ...daemonConfig, retention: retentionNow }));
        if (project) {
            mkdirSync(join(env.workdir, ".eidnara"), { recursive: true });
            writeFileSync(join(env.workdir, ".eidnara", "eidnara.jsonc"), JSON.stringify(project));
        }
        const said: string[] = [];
        if (restarts) {
            await h.restart({ eidnaraConfig: { ...eidnaraConfig(), retention: retentionNow } }).catch((error) => said.push(`(the start failed: ${String(error).slice(0, 500)})`));
            await turn("A line behind the start.", 2_000, "ok").catch((error) => said.push(`(the first line behind the start failed: ${String(error).slice(0, 300)})`));
        } else {
            writeFileSync(join(env.configDir, "eidnara", "eidnara.jsonc"), JSON.stringify({ ...eidnaraConfig(), retention: retentionNow }, null, 2));
            await Bun.sleep(300);
        }
        const status = await slash("eidnara-status").catch((error) => [`(the command failed: ${String(error).slice(0, 200)})`]);
        said.push(...linesWith(status.join("\n"), /transient|retention|config|Eidnara is|disabled|off\b/i, 500, 8).map((line) => `(status) ${line}`));
        const logs = `${h.host.hostLog()}\n${h.diagnosticLog()}`.slice(logFrom);
        said.push(...[...new Set(logs.split("\n").filter((line) => /transient|retention|config warning|Unknown Eidnara|refus/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 500)))].slice(0, 6).map((line) => `(log) ${line}`));
        return said;
    }

    await attemptF("f01", async () => {
        walk.add({ id: "f01", act: "the start: no tool is listed, and the tool `plain` is kept", did: "one result of `plain` (entry 1), a wrapup, a search", person: [], model: [], facts: await plainAndLook() });
    });
    await attemptF("f02", async () => {
        const said = await rewrite({ transient_tools: ["plain"] }, false);
        walk.add({ id: "f02", act: "a kept tool is listed while its session is open, and nothing is started again", did: "`plain` written into the list of the person's file and of the daemon's; then one result (entry 2), a wrapup, a search", person: said, model: [], facts: await plainAndLook() });
    });
    await attemptF("f03", async () => {
        const said = await rewrite({ transient_tools: ["plain"] }, true);
        walk.add({ id: "f03", act: "the harness is started again on the session behind that change", did: "OpenCode's server started again; then one result (entry 3), a wrapup, a search", person: said, model: [], facts: await plainAndLook() });
    });
    await attemptF("f04", async () => {
        const said = await rewrite({ transient_tools: [] }, true);
        walk.add({ id: "f04", act: "the tool is taken off the list again: what was left out while it was listed", did: "the list emptied, OpenCode's server started again; then one result (entry 4), a wrapup, a search", person: said, model: [], facts: await plainAndLook() });
    });
    await attemptF("f06", async () => {
        const said = await rewrite({ transient_tools: [] }, true, { retention: { transient_tools: ["plain"] } });
        walk.add({ id: "f06", act: "the project's file asks that a tool be transient which the person's file keeps", did: "`.eidnara/eidnara.jsonc` of the project lists `plain`, the person's list is empty, OpenCode's server started again; one result, a wrapup, a search", person: said, model: [], facts: await plainAndLook() });
    });
    await attemptF("f07", async () => {
        const said = await rewrite({ transient_tools: ["probe"], durable_tools: ["plain"] }, true, {});
        walk.add({ id: "f07", act: "the person's file names a retention that the schema does not hold (a tool to be kept for good, beside the list)", did: "`retention` holds `transient_tools: [\"probe\"]` and `durable_tools: [\"plain\"]`, OpenCode's server started again; one result, a wrapup, a search", person: said, model: [], facts: await plainAndLook() });
    });
    await attemptF("f08", async () => {
        const said = await rewrite({ transient_tools: ["*"] }, true, {});
        walk.add({ id: "f08", act: "the person wants a whole session kept nowhere and lists every tool with one star", did: "`retention.transient_tools` is `[\"*\"]`, OpenCode's server started again; one result, a wrapup, a search", person: said, model: [], facts: await plainAndLook() });
    });
} catch (error) {
    walk.note(`walk failed: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
} finally {
    const logs = `${h.host.hostLog()}\n${h.diagnosticLog()}`;
    walk.note(`log lines on transient: ${JSON.stringify([...new Set(logs.split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 260)))].slice(0, 10))}`);
    if (process.env.H311_DUMP === "1") writeFileSync(join(outDir, `${name}.requests.jsonl`), h.mock.requests().map((request) => JSON.stringify(request.body)).join("\n"));
    try { writeFileSync(join(outDir, `${name}.summarizer-dump.jsonl`), await Bun.file(dumpPath).text()); } catch { /* none was written */ }
    walk.save();
    await h.dispose().catch((error) => console.error(`dispose: ${error}`));
}
console.log(`done oc ${ARM} ${name}`);
process.exit(0);
