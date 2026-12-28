// run.ts: one hand-over. Harness A takes the first six steps of the investigation and ends; harness B takes it up.
//   TMPDIR=<out>/t bun run.ts --a pi|oc|tool --b pi|oc|tool --variant plain|observed|explicit --memory on|off --out <dir>
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { PiTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/pi-harness";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";
import { captureStatus, type Identity, kernelRows, mkOcEnv, mkPiEnv, sleep } from "./lib.ts";
import { type Action, allText, ANTI_E1, ANTI_E2, hasTool, KEPT, type Kind, knownIn, planA, planB, Script, type Served, toolkit, type Variant } from "./model.ts";
import { GO_ON, makeRepo, MARKS, QUERY, RULE, TAKE_UP, TASK } from "./repo.ts";
import { GATEWAY, OwnTools, ToolServer } from "./tool-harness.ts";

const arg = (name: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    if (at < 0 || !process.argv[at + 1]) throw new Error(`--${name} is missing`);
    return process.argv[at + 1] as string;
};
const A = arg("a") as Kind | "tool";
const B = arg("b") as Kind | "tool";
const variant = arg("variant") as Variant;
const memoryOn = arg("memory") === "on";
const out = arg("out");
mkdirSync(out, { recursive: true });
const save = (name: string, value: unknown): void => writeFileSync(join(out, name), JSON.stringify(value, null, 1));
const MODEL_OF = { pi: "anthropic/claude-haiku-4-5", oc: "mock-anthropic/mock-sonnet" } as const;
const proj = join(out, "proj");
makeRepo(proj);

// H186_SOURCES=1 turns source capture on in the user's file of the daemon and of each session; it is off by default.
const sources = process.env.H186_SOURCES === "1" ? { source_capture: { enabled: true } } : {};
const host = await HermeticHostStack.start({
    dataDir: join(out, "d"),
    fixtureBin: process.env.H186_FIXTURE ?? "/data/tsw/checkout/target/debug/examples/direct_host_fixture",
    daemonConfig: {
        // The daemon leases each extraction to the model that this names; the first session's harness has to know it.
        history_summarizer: { module_model: MODEL_OF[A === "tool" ? (B === "tool" ? "pi" : B) : A] },
        ...(memoryOn ? {} : { memory: { enabled: false } }),
        ...sources,
    },
});
const hostRef = { connectionFile: host.connectionFile, hostLog: () => host.hostLog(), stop: async () => undefined };
const sessionMemory = memoryOn ? { enabled: true, auto_capture: true } : { enabled: false };
const bind = (session: string) => ({
    request_id: "launch",
    versions: [1],
    workspace: "ws-h186",
    principal: "me",
    host_session: session,
    sources: ["memory"],
    operations: ["find", "read"],
    directory: proj,
    existing_project: true,
});

interface Talk {
    script: Script;
    prompt(text: string): Promise<string>;
    end(): Promise<void>;
    identity(session: string): Identity;
}

async function open(kind: Kind, phase: "A" | "B"): Promise<Talk> {
    if (kind === "pi") {
        const pi = await PiTestHarness.create({
            env: mkPiEnv(join(out, `pi${phase}`), proj),
            eidnaraConfig: {
                host: { connection_file: host.connectionFile },
                history_summarizer: { model: MODEL_OF.pi },
                memory: sessionMemory,
                ...sources,
            },
        });
        const script = new Script(pi.mock, variant);
        script.phase = phase;
        return {
            script,
            prompt: async (text) => (await pi.sendPrompt(text)).sessionId ?? "",
            end: () => pi.dispose(),
            identity: (session) => ({ project_root: proj, harness: "pi", session }),
        };
    }
    const oc = await RustTestHarness.createWithHost(
        {
            env: mkOcEnv(join(out, `oc${phase}`), proj),
            eidnaraConfig: { history_summarizer: { model: MODEL_OF.oc }, memory: sessionMemory, ...sources },
        },
        async () => hostRef,
    );
    const script = new Script(oc.mock, variant);
    script.phase = phase;
    const session = await oc.createSession();
    return {
        script,
        prompt: async (text) => {
            await oc.sendPrompt(session, text);
            return session;
        },
        end: () => oc.dispose(),
        identity: (id) => ({ project_root: proj, harness: "opencode", session: id }),
    };
}

/** Waits until the daemon has read each message of the session for memory, and returns what it last said. */
async function captured(identity: Identity): Promise<unknown> {
    let status: any;
    const deadline = Date.now() + (memoryOn ? 120_000 : 5_000);
    while (Date.now() < deadline) {
        try {
            status = await captureStatus(host, identity);
        } catch (error) {
            status = { error: String(error).slice(0, 300) };
        }
        if (memoryOn && status?.pending === 0 && Number(status?.completed) >= 3) break;
        await sleep(500);
    }
    return status;
}

const slim = (served: Served[]) =>
    served.map(({ phase, kind, step, body, answer, at }) => ({ phase, kind, step, at, answer, bytes: JSON.stringify(body).length, body }));
const record: Record<string, unknown> = { a: A, b: B, variant, memory: memoryOn ? "on" : "off", proj };

// ---- Harness A: steps 1 to 6, then the session ends.
const startedA = Date.now();
if (A === "tool") {
    const own = new OwnTools(proj);
    own.read("s1", "src/report.js");
    own.search("s2", "loadRates");
    own.run("s3", "sh run-report.sh");
    own.read("s4", "data/rates.json");
    // Step 5, the rule, is typed to the harness; nothing of this product stands between the person and that harness.
    own.run("s6", "node test/parse-amount.test.js");
    if (variant === "seeded" || variant === "proto") {
        // The one write a build has for a host with tools alone: the gateway's seeding mode, which is test support.
        writeFileSync(join(out, "d", "eidnara", "portable-seeding.marker"), "");
        const antiText = (anti: Record<string, string>): string =>
            `Trigger: ${anti.trigger}\nRejected strategy: ${anti.rejectedStrategy}\nRejection reason: ${anti.rejectionReason}\nAttempted approach: ${anti.attemptedApproach}\nExpires at: ${Date.now() + 90 * 86_400_000}`;
        const memories = [
            ...KEPT.map(([summary, category, rationale]) => ({ category: variant === "proto" ? "FINDING" : category, summary, rationale })),
            ...[ANTI_E1, ANTI_E2].map((anti) => ({ category: "REJECTED_APPROACH", summary: antiText(anti), rationale: anti.rejectionReason as string })),
        ];
        record.aSeeded = memories.map((memory, at) => {
            const statement = {
                workspace: "ws-h186",
                directory: proj,
                existing_project: true,
                write: { put: { name: `h186-${at + 1}`, memory: { ...memory, source_kind: "assistant", lineage: "eidnara_memory" } } },
            };
            // Right behind a start the store may not be ready: the README has the same statement sent again.
            let ran = { status: 1 as number | null, stdout: "", stderr: "" };
            let sends = 0;
            do {
                if (sends > 0) Bun.sleepSync(250);
                sends += 1;
                ran = spawnSync(GATEWAY, ["gateway", "--seed", JSON.stringify(statement)], {
                    env: { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: join(out, "d"), HOME: process.env.HOME ?? "/" },
                    encoding: "utf8",
                });
            } while (ran.status !== 0 && ran.stderr.includes("store_starting") && sends < 120);
            return { status: ran.status, sends, out: `${ran.stdout}${ran.stderr}`.slice(0, 300), bytes: Buffer.byteLength(JSON.stringify(statement)) };
        });
    }
    const server = new ToolServer(join(out, "d"), bind("tools-A"));
    await server.start();
    const listing = await server.request("tools/list", {});
    record.aTools = (listing.tools ?? []).map((tool: { name: string }) => tool.name);
    record.aOwn = own.done.map(({ step, tool, sent, got }) => ({ step, tool, sent, got }));
    await server.close();
    record.aLog = server.stderr.slice(-2000);
} else {
    const talk = await open(A, "A");
    const opened = Date.now();
    const plans = planA(A, proj, variant);
    let session = "";
    for (const [at, text] of [TASK, RULE, GO_ON].entries()) {
        talk.script.queue = plans[at] as Action[];
        session = await talk.prompt(text);
    }
    const turnsEnded = Date.now();
    record.aCapture = await captured(talk.identity(session));
    const settled = Date.now();
    // Where the first session's time went: its start, its three turns, the wait until the daemon had read each message, its end.
    record.aTimes = {
        startMs: opened - startedA,
        turnsMs: turnsEnded - opened,
        captureWaitMs: settled - turnsEnded,
        captureRequestsMsBehindTurns: talk.script.served.filter((served) => served.kind === "capture").map((served) => served.at - turnsEnded),
    };
    record.aSession = session;
    save("A-served.json", slim(talk.script.served));
    record.aLeftInQueue = talk.script.queue.length;
    record.aKinds = talk.script.served.map((served) => `${served.kind}${served.step ? `:${served.step}` : ""}`);
    await talk.end();
}
record.aMs = Date.now() - startedA;
const rows = await kernelRows(host, { project_root: proj, harness: "pi", session: "h186-lookup" }).catch((error) => [
    { error: String(error).slice(0, 300) },
]);
save("A-rows.json", rows);
record.aRows = rows.length;

// ---- Harness B: asks memory first, then does each step whose result it was not told, then steps 7 to 12.
const startedB = Date.now();
const empty = knownIn("");
if (B === "tool") {
    const server = new ToolServer(join(out, "d"), bind("tools-B"));
    await server.start();
    await server.request("tools/list", {});
    const found = await server.call("memory_find", { query: QUERY, sources: ["memory"], limit: 32 });
    const results = (found?.structuredContent?.results ?? []) as Array<{ source: string; key: string; revision: number }>;
    for (const result of results)
        await server.call("memory_read", { source: result.source, key: result.key, revision: result.revision });
    const memoryCalls = server.calls.filter((call) => call.method === "tools/call");
    const text = memoryCalls.map((call) => JSON.stringify(call.result)).join("\n");
    const known = knownIn(text);
    const own = new OwnTools(proj);
    if (!known.s1) own.read("s1", "src/report.js");
    if (!known.s2) own.search("s2", "loadRates");
    if (!known.s3) own.run("s3", "sh run-report.sh");
    if (!known.s4) own.read("s4", "data/rates.json");
    if (!known.s6) own.run("s6", "node test/parse-amount.test.js");
    own.read("s7", "vendor/ratelib/index.js");
    own.search("s8", "currency");
    own.read("s9", "report.config.json");
    own.run("s11", "sed -i 's/rateFor(rates, config.currency)/rateFor(rates, config.currency.toLowerCase())/' src/report.js");
    own.run("s12", "sh run-report.sh");
    await server.close();
    save("B-tool-calls.json", server.calls);
    Object.assign(record, {
        bUnasked: empty,
        bUnaskedBytes: 0,
        bAfterSearch: known,
        bSearchCalls: memoryCalls.length,
        bSearchBytesSent: memoryCalls.reduce((sum, call) => sum + call.sent, 0),
        bSearchBytesGot: memoryCalls.reduce((sum, call) => sum + call.got, 0),
        bSearchText: text,
        bRepeated: own.done.filter(({ step }) => ["s1", "s2", "s3", "s4", "s6"].includes(step)).map(({ step }) => step),
        bOwn: own.done.map(({ step, tool, sent, got }) => ({ step, tool, sent, got })),
        bLastOutput: own.done.at(-1)?.output,
        bLog: server.stderr.slice(-1500),
    });
} else {
    const talk = await open(B, "B");
    const t = toolkit(B, proj);
    let first: Record<string, unknown> | undefined;
    let atPlan: Record<string, unknown> | undefined;
    let plan: Action[] | undefined;
    let searched = false;
    talk.script.dynamic = (body) => {
        if (!first) {
            first = body;
            if (hasTool(body, "eidnara_search")) {
                searched = true;
                return { tool: t.memSearch(QUERY), step: "search" };
            }
        }
        if (!plan) {
            atPlan = body;
            plan = planB(B, proj, knownIn(allText(body)));
        }
        return plan.shift() ?? { text: "Done." };
    };
    const session = await talk.prompt(TAKE_UP);
    await sleep(1_500);
    save("B-served.json", slim(talk.script.served));
    const firstText = first ? allText(first) : "";
    const planText = atPlan ? allText(atPlan) : "";
    const results: string[] = [];
    for (const message of ((atPlan?.messages as Array<{ content?: unknown }>) ?? []))
        if (Array.isArray(message.content))
            for (const block of message.content as Array<{ type?: string; content?: unknown }>)
                if (block.type === "tool_result") results.push(allText({ messages: [{ content: block.content }] }));
    const blockEnd = firstText.lastIndexOf("</project-memory>");
    const blockStart = firstText.lastIndexOf("<project-memory>", blockEnd);
    const block = blockEnd < 0 || blockStart < 0 ? "" : firstText.slice(blockStart, blockEnd + "</project-memory>".length);
    const hints = [...firstText.matchAll(/<eidnara-search-hint>[\s\S]*?<\/eidnara-search-hint>/g)].map((match) => match[0]);
    Object.assign(record, {
        bSession: session,
        bTools: ((first?.tools as Array<{ name: string }>) ?? []).map((tool) => tool.name),
        bGuidanceSave: firstText.includes("Save to memory proactively"),
        bUnasked: knownIn(firstText),
        bBlock: block,
        bHints: hints,
        bUnaskedBytes: Buffer.byteLength(block) + hints.reduce((sum, hint) => sum + Buffer.byteLength(hint), 0),
        bAfterSearch: knownIn(planText),
        bSearchCalls: searched ? 1 : 0,
        bSearchBytesSent: searched ? Buffer.byteLength(JSON.stringify({ query: QUERY })) : 0,
        bSearchBytesGot: results.reduce((sum, text) => sum + Buffer.byteLength(text), 0),
        bSearchText: results.join("\n"),
        bRepeated: talk.script.served.filter((served) => served.phase === "B" && ["s1", "s2", "s3", "s4", "s6"].includes(served.step ?? "")).map((served) => served.step),
        bKinds: talk.script.served.map((served) => `${served.kind}${served.step ? `:${served.step}` : ""}`),
        bFirstBytes: first ? JSON.stringify(first).length : 0,
    });
    await talk.end();
}
record.bMs = Date.now() - startedB;

// ---- Behind both sessions: which word would have found each record, asked of the gateway's Find.
if (memoryOn && process.env.H186_PROBES !== "0") {
    const server = new ToolServer(join(out, "d"), bind("tools-probe"));
    await server.start();
    const read = new Map<string, string>();
    const probes: Record<string, string[]> = {};
    const words = process.env.H186_PROBE_WORDS?.split(",") ?? [QUERY, "vendor", "edit", "rule", "rates.json", "parseAmount", "report", "explanation", "0.00", "rejected", "the"];
    for (const query of words) {
        const found = await server.call("memory_find", { query, sources: ["memory"], limit: 32 });
        const hits: string[] = [];
        for (const result of (found?.structuredContent?.results ?? []) as Array<{ source: string; key: string; revision: number }>) {
            if (!read.has(result.key)) {
                const answer = await server.call("memory_read", { source: result.source, key: result.key, revision: result.revision });
                read.set(result.key, JSON.stringify(answer?.structuredContent ?? {}));
            }
            const text = read.get(result.key) as string;
            hits.push(Object.entries(MARKS).filter(([, mark]) => text.includes(mark)).map(([name]) => name).join("+") || "other");
        }
        probes[query] = hits;
    }
    record.probes = probes;
    await server.close();
}
const given = `${record.bBlock ?? ""}\n${((record.bHints as string[]) ?? []).join("\n")}\n${record.bSearchText ?? ""}`;
record.marksGiven = Object.fromEntries(Object.entries(MARKS).map(([name, mark]) => [name, given.includes(mark)]));
record.ruleUnasked = String(record.bBlock ?? "").includes(RULE);
save("row.json", record);
writeFileSync(join(out, "host.log"), host.hostLog());
await host.stop();
console.log(JSON.stringify({ a: A, b: B, variant, memory: record.memory, aRows: record.aRows, unasked: record.bUnasked, afterSearch: record.bAfterSearch, repeated: record.bRepeated }));
process.exit(0);
