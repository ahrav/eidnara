// Seat h230 (outside, explore, system): an interactive driver for tracing misses of memory by hand.
// Research harness. It stands on the seat's own branch and lands in no ticket's tree.
//
//   bun outside-h230/drive.ts <pi|opencode> <control-dir>
//
// One process holds the scripted model (the tree's loopback Bedrock peers), the daemon (the release
// `direct_host_fixture`), and the harness (Pi 1.10.0 over RPC, or `opencode serve` 1.19.6) with the built plugin.
// It then serves commands: each file `<control-dir>/in/<name>.json` is one command, and its answer is written to
// `<control-dir>/out/<name>.json`. The whole provider request behind a typed message goes to
// `<control-dir>/requests/`.

import { mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { BindIdentity } from "@eidnara/opencode/shared/host-client";
import { type Caller, type ConverseRequest, scriptedSummary } from "../src/bedrock-peer/answers";
import { detectHarnessRuntimeSources, ensurePiInstall, writeHarnessRuntime } from "../src/bedrock-peer/harness-runtime";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import { createIsolatedEnv, spawnOpencode } from "../src/opencode-runner/spawn";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const [harness, controlDir] = process.argv.slice(2);
if ((harness !== "pi" && harness !== "opencode") || !controlDir)
    throw new Error("usage: drive.ts <pi|opencode> <control-dir>");
for (const sub of ["in", "out", "requests"]) mkdirSync(join(controlDir, sub), { recursive: true });

// The scripted model. A rule is one sentence, "For <topic>, always use the value <five digits>.", and a correction
// is "For <topic>, use the value <five digits> from now on, not <five digits>.". A question is
// "Which value do we use for <topic>?", and the model answers it from the request alone.
const script = {
    /** Topics whose rule the extraction leaves out: the model's plan dropped it. */
    drop: new Set<string>(),
    /** Topics whose correction the extraction returns as a rule of its own, with no `replaces`. */
    noReplace: new Set<string>(),
    /** Topics whose rule the conversation model does not follow though the request holds it. */
    ignore: new Set<string>(),
    /** Topics whose sentences a summary of the history leaves out. */
    lossy: new Set<string>(),
    /** The most characters a summary keeps of one message, or 0 for the whole of it, as the tree's script has it. */
    summaryChars: 0,
    /** Budget of the block and other user settings of the sessions this process opens. */
    config: JSON.parse(process.env.H230_CONFIG ?? "{}") as Record<string, unknown>,
};
const RULE = /For (\w+), (?:always )?use the value ([^\s.]+)[^.\n]*\./g;
const QUESTION = /Which value do we use for (\w+)\?/;

interface Existing {
    id: string;
    category: string;
    content: string;
    can_replace: boolean;
}
function extraction(prompt: string): string {
    let parsed: { messages?: Array<{ id: string; role: string; text: string }>; existing_memories?: Existing[] } = {};
    try {
        parsed = JSON.parse(prompt.slice(prompt.indexOf("{")));
    } catch {
        parsed = {};
    }
    const existing = parsed.existing_memories ?? [];
    return JSON.stringify({
        version: 1,
        decisions: (parsed.messages ?? []).map((source) => ({
            message_id: source.id,
            memories:
                source.role !== "user"
                    ? []
                    : [...source.text.matchAll(RULE)].flatMap(([sentence, topic]) => {
                          if (script.drop.has(topic as string)) return [];
                          const base = {
                              category: "PROJECT_RULES",
                              content: sentence,
                              quote: sentence,
                              speaker: "user",
                              lifetime: "lasting",
                          };
                          const target = sentence.includes("from now on")
                              ? existing.find((e) => e.can_replace && e.content.includes(`For ${topic},`))
                              : undefined;
                          return target && !script.noReplace.has(topic as string)
                              ? [{ ...base, replaces: target.id }]
                              : [base];
                      }),
        })),
    });
}

/** The last `<project-memory>` block of a request, or the empty text. */
function memoryBlock(request: ConverseRequest): string {
    const text = `${request.system}\n${request.messages}`;
    const end = text.lastIndexOf("</project-memory>");
    const start = text.lastIndexOf("<project-memory>", end);
    return end < 0 || start < 0 ? "" : text.slice(start, end + "</project-memory>".length);
}

function conversation(request: ConverseRequest): string | undefined {
    if (request.system.includes("You are a title generator")) return undefined;
    const topic = QUESTION.exec(request.lastUser)?.[1];
    if (!topic) return "ok.";
    if (script.ignore.has(topic)) return `The value for ${topic} is 99999.`;
    const named = new RegExp(`For ${topic}, (?:always )?use the value ([^\\s.]+)`);
    const found = named.exec(memoryBlock(request)) ?? named.exec(`${request.system}\n${request.messages}`);
    return found ? `The value for ${topic} is ${found[1]}.` : `No stored value for ${topic}. Using 00000.`;
}

interface Session {
    readonly name: string;
    readonly id: string;
    readonly directory: string;
    /** What the harness told the person in this session since it was last read. */
    told: string[];
    prompt(text: string): Promise<void>;
    command(text: string): Promise<void>;
    close(): Promise<void>;
}

// The daemon reads `memory.injection_budget_tokens` from its own user file, which the fixture writes from
// `daemonConfig`: H230_DAEMON_CONFIG holds what this run adds to it.
let harnessRuntime: string | undefined;
const product = await startBedrockProduct((dir, peers) => {
    const detected = detectHarnessRuntimeSources();
    if (!detected.ok) throw new Error(detected.reason);
    harnessRuntime = writeHarnessRuntime({
        dir,
        sources: detected.sources,
        piInstall: ensurePiInstall(),
        opencodeBaseUrl: peers.closure.http1Url,
        piBaseUrl: peers.closure.h2Url,
        anthropicSentinelUrl: peers.sentinel.http1Url,
        credentials: CREDENTIALS,
    });
    return harnessRuntime;
});
const startHost = (dataDir: string, fixtureBin: string): Promise<HermeticHostStack> =>
    HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 180_000,
        harnessRuntime,
        credentialSource: AWS_ENV,
        daemonConfig: {
            history_summarizer: { module_model: MODEL_REF },
            ...(JSON.parse(process.env.H230_DAEMON_CONFIG ?? "{}") as Record<string, unknown>),
        },
    });
const peer = product.peers.live;
const closure = product.peers.closure;
const answers: Array<{ at: number; lastUser: string; answer: string }> = [];
const captureLog: Array<{ prompt: string; answer: string }> = [];
peer.says = (caller: Caller, request: ConverseRequest) => {
    if (caller === "memory_capture") {
        const answer = extraction(request.lastUser);
        captureLog.push({ prompt: request.lastUser.slice(request.lastUser.indexOf("{")), answer });
        return answer;
    }
    if (caller !== "conversation") return undefined;
    const said = conversation(request);
    if (said !== undefined) answers.push({ at: peer.requests.length, lastUser: request.lastUser.slice(-300), answer: said });
    return said;
};
/** A summary that leaves out each sentence on a topic of `script.lossy`, as a model's summary can. */
const summaries = (caller: Caller, request: ConverseRequest): string | undefined => {
    if (caller !== "history_summarizer") return undefined;
    let summary = scriptedSummary(request.messages);
    if (summary === undefined) return undefined;
    // A summary that is shorter than what it covers, as a model's is: each message cut to its first characters.
    if (script.summaryChars > 0) {
        const cut = (joined: string): string =>
            joined
                .split("; ")
                .map((piece) => piece.slice(0, script.summaryChars))
                .join("; ");
        summary = summary.replace(
            /<p1>([\s\S]*?)<\/p1><p2>[\s\S]*?<\/p2>/g,
            (_whole, first: string) => `<p1>${cut(first)}</p1><p2>${cut(first)}</p2>`,
        );
    }
    for (const topic of script.lossy)
        summary = summary.replace(new RegExp(`For ${topic}, [^.;<]*\\.`, "g"), "(a remark)");
    return summary;
};
closure.says = summaries;

const fixture = await buildDirectHostFixture();
const baseConfig = (): Record<string, unknown> => ({
    execute_threshold_percentage: 25,
    history_summarizer: { model: MODEL_REF },
    ...script.config,
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
        ...((script.config.memory as Record<string, unknown> | undefined) ?? {}),
    },
});
const sessions = new Map<string, Session>();
let host: HermeticHostStack;
let open: (name: string, directory?: string) => Promise<Session>;
let facts: Record<string, unknown>;
let stopHarness: () => Promise<void> = async () => undefined;

if (harness === "pi") {
    const env = createPiIsolatedEnv();
    const dataDir = mkdtempSync(join(tmpdir(), "h230-pi-"));
    host = await startHost(dataDir, fixture);
    facts = { harness, env, dataDir, connectionFile: host.connectionFile };
    open = async (name, directory = env.workdir) => {
        mkdirSync(directory, { recursive: true });
        const rpc = new PiRpcClient({
            mockProviderURL: product.peers.sentinel.http1Url,
            env: { ...env, workdir: directory },
            modelContextLimit: 30_000,
            bedrock: {
                baseUrl: peer.h2Url,
                model: MODEL,
                env: AWS_ENV,
                anthropicSentinelUrl: product.peers.sentinel.http1Url,
            },
            eidnaraConfig: { host: { connection_file: host.connectionFile }, ...baseConfig() },
        });
        const told: string[] = [];
        rpc.onEvent((event) => {
            if (event.type !== "extension_ui_request") return;
            const { method, message, title, text, statusKey, statusText } = event as Record<string, unknown>;
            if (method === "setStatus") told.push(`[footer ${String(statusKey)}] ${String(statusText ?? "(cleared)")}`);
            else told.push(`[${String(method)}] ${String(message ?? title ?? text ?? JSON.stringify(event).slice(0, 400))}`);
        });
        await rpc.start();
        const { data } = await rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>("get_state");
        if (typeof data?.sessionId !== "string") throw new Error("Pi began no session");
        const session: Session = {
            name,
            id: data.sessionId,
            directory,
            told,
            async prompt(text) {
                const timeoutMs = 180_000;
                const end = rpc.waitForEvent((event) => event.type === "agent_end", { timeoutMs, label: "agent_end" });
                const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs });
                if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}`);
                await end;
            },
            async command(text) {
                await rpc.sendCommand("prompt", { message: text }, { timeoutMs: 30_000 }).catch((error) => {
                    told.push(`(command failed: ${String(error)})`);
                });
                await Bun.sleep(2_500);
            },
            close: () => rpc.shutdown(),
        };
        (session as unknown as { sessionFile?: string }).sessionFile = data.sessionFile;
        return session;
    };
} else {
    interface OpencodeClient {
        session: {
            create(args: unknown): Promise<{ data?: { id: string } }>;
            prompt(args: unknown): Promise<{ error?: unknown }>;
            command(args: unknown): Promise<{ data?: unknown; error?: unknown }>;
        };
        event: {
            subscribe(args: unknown): Promise<{
                stream: AsyncIterable<{ type?: string; properties?: Record<string, unknown> }>;
            }>;
        };
    }
    const env = createIsolatedEnv();
    host = await startHost(env.dataDir, fixture);
    const opencode = await spawnOpencode({
        mockProviderURL: product.peers.sentinel.http1Url,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: 30_000,
        bedrock: {
            baseURL: peer.http1Url,
            region: CREDENTIALS.region,
            model: MODEL,
            anthropicSentinelURL: product.peers.sentinel.http1Url,
        },
        eidnaraConfig: { protected_tags: 1, ...baseConfig() },
        extraEnv: AWS_ENV,
    });
    facts = { harness, env, dataDir: env.dataDir, connectionFile: host.connectionFile, url: opencode.url };
    const { createOpencodeClient } = await import("@opencode-ai/sdk");
    const client = createOpencodeClient({ baseUrl: opencode.url }) as unknown as OpencodeClient;
    const toasts: string[] = [];
    const ended = new AbortController();
    const watched = new Set<string>();
    const watch = async (directory: string): Promise<void> => {
        if (watched.has(directory)) return;
        watched.add(directory);
        try {
            const events = await client.event.subscribe({ query: { directory }, signal: ended.signal });
            void (async () => {
                for await (const { type, properties } of events.stream)
                    if (type === "tui.toast.show")
                        toasts.push(`[toast] ${String(properties?.title ?? "")}: ${String(properties?.message ?? "")}`);
            })().catch(() => undefined);
        } catch (error) {
            toasts.push(`(no event stream: ${String(error)})`);
        }
    };
    stopHarness = async () => {
        ended.abort();
        await opencode.kill().catch(() => undefined);
    };
    open = async (name, directory = env.workdir) => {
        mkdirSync(directory, { recursive: true });
        await watch(directory);
        const query = { directory };
        const { data } = await client.session.create({ query });
        if (!data) throw new Error("OpenCode began no session");
        const id = data.id;
        const session: Session = {
            name,
            id,
            directory,
            // One server shows its notices to every session: they are read where they are asked for.
            get told() {
                return toasts;
            },
            set told(_value: string[]) {
                toasts.length = 0;
            },
            async prompt(text) {
                const { error } = await client.session.prompt({
                    path: { id },
                    query,
                    body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
                });
                if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}`);
            },
            async command(text) {
                const [command, ...rest] = text.replace(/^\//, "").split(" ");
                const answered = await client.session
                    .command({ path: { id }, query, body: { command, arguments: rest.join(" ") } })
                    .catch((error: unknown) => ({ error: String(error) }));
                toasts.push(`[command answer] ${JSON.stringify(answered)}`);
                await Bun.sleep(1_500);
            },
            close: async () => undefined,
        };
        return session;
    };
}

const identity = (session: Session): BindIdentity => ({
    project_root: session.directory,
    harness: harness as "pi" | "opencode",
    session: session.id,
});
const need = (name: unknown): Session => {
    const session = sessions.get(String(name));
    if (!session) throw new Error(`no session named ${String(name)}`);
    return session;
};
const captureStatus = (session: Session): Promise<Record<string, unknown>> =>
    host.contextRequest(identity(session), { method: "memory.capture.status", session_id: session.id });
const takeTold = (session: Session): string[] => {
    const told = [...session.told];
    session.told.length = 0;
    return told;
};

type Command = Record<string, unknown> & { op: string };
async function run(name: string, command: Command): Promise<unknown> {
    switch (command.op) {
        case "facts":
            return { ...facts, sessions: [...sessions.values()].map(({ name, id, directory }) => ({ name, id, directory })) };
        case "script": {
            for (const key of ["drop", "noReplace", "ignore", "lossy"] as const)
                if (Array.isArray(command[key])) script[key] = new Set(command[key] as string[]);
            if (command.config) script.config = command.config as Record<string, unknown>;
            if (typeof command.pressure === "number") peer.conversationInputTokens = command.pressure;
            if (typeof command.summaryChars === "number") script.summaryChars = command.summaryChars;
            return { drop: [...script.drop], noReplace: [...script.noReplace], ignore: [...script.ignore], lossy: [...script.lossy], config: script.config, pressure: peer.conversationInputTokens };
        }
        case "open": {
            const base = (facts.env as { workdir: string }).workdir;
            const session = await open(String(command.name), command.sub ? join(base, String(command.sub)) : base);
            sessions.set(session.name, session);
            return { name: session.name, id: session.id, directory: session.directory };
        }
        case "close":
            await need(command.s).close();
            return { closed: command.s };
        case "many": {
            const session = need(command.s);
            for (const text of command.texts as string[]) await session.prompt(text);
            return { typed: (command.texts as string[]).length };
        }
        case "say": {
            const session = need(command.s);
            const before = peer.requests.length;
            const said = answers.length;
            const text = String(command.text);
            await session.prompt(text);
            const mine = peer.requests
                .slice(before)
                .filter(({ caller, request }) => caller === "conversation" && request !== undefined && !request.system.includes("You are a title generator") && request.lastUser.includes(text.slice(0, 200)));
            const last = mine.at(-1)?.request;
            const file = join(controlDir, "requests", `${name}.json`);
            if (last) writeFileSync(file, JSON.stringify(last, null, 1));
            return {
                answer: answers.slice(said).at(-1)?.answer ?? null,
                providerRequests: mine.length,
                requestFile: last ? file : null,
                requestBytes: last ? last.system.length + last.messages.length : 0,
                block: last ? memoryBlock(last) : null,
                hasHistory: last ? last.messages.includes("<session-history>") : false,
                told: command.quiet ? undefined : takeTold(session),
            };
        }
        case "cmd": {
            const session = need(command.s);
            session.told.length = 0;
            await session.command(String(command.text));
            return { told: takeTold(session) };
        }
        case "told":
            return { told: takeTold(need(command.s)) };
        case "status": {
            const session = need(command.s);
            return {
                capture: await captureStatus(session),
                session: await host.contextRequest(identity(session), { method: "session.status", session_id: session.id }),
            };
        }
        case "settle": {
            const session = need(command.s);
            const from = Date.now();
            let last: Record<string, unknown> = {};
            let quiet = 0;
            while (Date.now() - from < Number(command.ms ?? 60_000)) {
                last = await captureStatus(session);
                if (Number(last.pending) === 0 && Number(last.prepared) === 0) quiet += 1;
                else quiet = 0;
                if (quiet >= 3) return { settled: true, waitedMs: Date.now() - from, status: last };
                await Bun.sleep(400);
            }
            return { settled: false, waitedMs: Date.now() - from, status: last };
        }
        case "waitfold": {
            const session = need(command.s);
            const from = Date.now();
            while (Date.now() - from < Number(command.ms ?? 240_000)) {
                const status = await host.contextRequest(identity(session), { method: "session.status", session_id: session.id });
                if (Number(status.history_segment_count ?? 0) > 0) return { folded: true, waitedMs: Date.now() - from, segments: status.history_segment_count };
                await Bun.sleep(500);
            }
            return { folded: false, waitedMs: Date.now() - from };
        }
        case "route": {
            const session = need(command.s);
            return host.contextRequest(identity(session), {
                session_id: session.id,
                project_root: session.directory,
                ...(command.body as Record<string, unknown>),
            });
        }
        case "captures": {
            // What the extraction was asked and what it answered: the scripted model's own record, no product record.
            const file = join(controlDir, "captures.json");
            writeFileSync(file, JSON.stringify(captureLog, null, 1));
            return { file, calls: captureLog.length };
        }
        case "hostlog": {
            writeFileSync(join(controlDir, "host.log"), host.hostLog());
            writeFileSync(join(controlDir, "host-file.log"), host.logFile());
            return { hostLog: join(controlDir, "host.log"), hostFileLog: join(controlDir, "host-file.log"), peerRequests: peer.requests.length, closureRequests: closure.requests.length, callers: peer.callers().reduce<Record<string, number>>((n, c) => ({ ...n, [c]: (n[c] ?? 0) + 1 }), {}) };
        }
        default:
            throw new Error(`unknown op ${command.op}`);
    }
}

writeFileSync(join(controlDir, "ready.json"), JSON.stringify(facts, null, 1));
const done = new Set<string>();
let stopped = false;
while (!stopped) {
    const waiting = readdirSync(join(controlDir, "in")).filter((file) => file.endsWith(".json") && !done.has(file)).sort();
    for (const file of waiting) {
        done.add(file);
        const from = Date.now();
        let answer: unknown;
        try {
            const command = JSON.parse(readFileSync(join(controlDir, "in", file), "utf8")) as Command;
            if (command.op === "stop") {
                stopped = true;
                answer = { stopped: true };
            } else answer = await run(file.replace(/\.json$/, ""), command);
        } catch (error) {
            answer = { error: error instanceof Error ? `${error.message}\n${error.stack ?? ""}`.slice(0, 3_000) : String(error) };
        }
        writeFileSync(join(controlDir, "out", file), JSON.stringify({ ms: Date.now() - from, answer }, null, 1));
        if (stopped) break;
    }
    if (!stopped) await Bun.sleep(120);
}
for (const session of sessions.values()) await session.close().catch(() => undefined);
await stopHarness().catch(() => undefined);
writeFileSync(join(controlDir, "host.log"), host.hostLog());
await host.stop().catch(() => undefined);
await product.stop().catch(() => undefined);
process.exit(0);
