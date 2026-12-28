// Seat h205 (explore, fields): one run of the corpus through a real harness with a scripted extractor that errs one way.
// Research harness. It stands on the seat's own branch and lands in no ticket's tree.
//
// bun outside-h205/run.ts <pi|opencode> <way> <A|B> <out.json>
//   A: the 40 rules, each read by the erring extractor.
//   B: the 40 rules read rightly, then the 60 other statements read by the erring extractor.

import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { BindIdentity } from "@eidnara/opencode/shared/host-client";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import { createIsolatedEnv, spawnOpencode } from "../src/opencode-runner/spawn";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { memoryBlock, requestsFor } from "../src/standing-rules";
import { assistantAnswer, byId, CORPUS, type Statement } from "./corpus";
import { extract, type ModelNotes, newNotes, type Way, WAYS } from "./model";

const [harness, wayArg, phase, outFile] = process.argv.slice(2);
if ((harness !== "pi" && harness !== "opencode") || !WAYS.includes(wayArg as Way) || !outFile)
    throw new Error("usage: run.ts <pi|opencode> <way> <A|B> <out.json>");
const way = wayArg as Way;
const SETTLE_MS = Number(process.env.H205_SETTLE_MS ?? 45_000);

interface Session {
    open(): Promise<string>;
    prompt(text: string): Promise<void>;
    identity(session: string): BindIdentity;
    close(): Promise<void>;
    stderr(): string;
    /** Sends a slash command and waits four seconds for what it tells; Pi alone. */
    command?(text: string): Promise<void>;
}

const told: string[] = [];
const footer = new Set<string>();
/** Pi's footer as it stands: the last text of each status key, and every distinct text a key has shown. */
const footerNow = new Map<string, string>();
const footerSeen = new Map<string, Set<string>>();
const footerState = (): Record<string, unknown> => ({
    now: Object.fromEntries(footerNow),
    seen: Object.fromEntries([...footerSeen].map(([key, texts]) => [key, [...texts]])),
});
const started = Date.now();
const product = await startBedrockProduct();
const peer = product.peers.live;
const fixture = await buildDirectHostFixture();
let host: HermeticHostStack | undefined;
let session: Session | undefined;
let current: Way = "right";
const notes: Record<string, ModelNotes> = { right: newNotes(), [way]: newNotes() };
const samples: Array<{ way: string; prompt: string; answer: string }> = [];
const conversationSamples: Array<{ lastUser: string; answered: string }> = [];
peer.says = (caller, request) => {
    if (caller === "conversation") {
        if (request.system.includes("You are a title generator")) return undefined;
        const said = assistantAnswer(request.lastUser);
        if (conversationSamples.length < 2)
            conversationSamples.push({ lastUser: request.lastUser.slice(-600), answered: said ?? "(default)" });
        return said;
    }
    if (caller !== "memory_capture") return undefined;
    const answer = extract(current, request.lastUser, notes[current] as ModelNotes);
    if (samples.filter((s) => s.way === current).length < 3)
        samples.push({ way: current, prompt: request.lastUser.slice(0, 3_000), answer: answer.slice(0, 2_000) });
    return answer;
};

async function piSession(): Promise<Session> {
    const env = createPiIsolatedEnv();
    const dataDir = mkdtempSync(join(tmpdir(), "h205-pi-"));
    host = await product.startHost(dataDir, fixture);
    const live = host;
    let rpc: PiRpcClient | undefined;
    const close = async (): Promise<void> => {
        await rpc?.shutdown();
        rpc = undefined;
    };
    return {
        close,
        stderr: () => rpc?.getStderr().slice(-3_000) ?? "",
        async open() {
            await close();
            rpc = new PiRpcClient({
                mockProviderURL: product.peers.sentinel.http1Url,
                env,
                modelContextLimit: 200_000,
                bedrock: {
                    baseUrl: peer.h2Url,
                    model: MODEL,
                    env: AWS_ENV,
                    anthropicSentinelUrl: product.peers.sentinel.http1Url,
                },
                eidnaraConfig: {
                    host: { connection_file: live.connectionFile },
                    history_summarizer: { model: MODEL_REF },
                    memory: {
                        enabled: true,
                        auto_capture: true,
                        auto_search: { enabled: false },
                        git_commit_indexing: { enabled: false },
                    },
                },
            });
            rpc.onEvent((event) => {
                if (event.type !== "extension_ui_request") return;
                const { method, message, title, text } = event as Record<string, unknown>;
                if (method === "notify" || method === "confirm" || method === "select")
                    told.push(`pi ${String(method)}: ${String(message ?? title ?? text ?? "")}`);
                // The footer and the widgets, each distinct text once: H205_FOOTER=1 records them as well.
                else if (process.env.H205_FOOTER) {
                    const { statusKey, statusText } = event as Record<string, unknown>;
                    if (method === "setStatus") {
                        const text = statusText === undefined ? "(cleared)" : String(statusText);
                        footerNow.set(String(statusKey), text);
                        const seen = footerSeen.get(String(statusKey)) ?? new Set<string>();
                        seen.add(text);
                        footerSeen.set(String(statusKey), seen);
                    }
                    const line =
                        method === "setStatus"
                            ? `pi setStatus: ${String(statusKey)} = ${statusText === undefined ? "(cleared)" : String(statusText)}`
                            : `pi ${String(method)}: ${JSON.stringify(event).slice(0, 300)}`;
                    if (!footer.has(line)) {
                        footer.add(line);
                        told.push(line);
                    }
                }
            });
            await rpc.start();
            const { data } = await rpc.sendCommand<{ sessionId?: string }>("get_state");
            if (typeof data?.sessionId !== "string") throw new Error("Pi began no session");
            return data.sessionId;
        },
        async prompt(text) {
            if (!rpc) throw new Error("no session is open");
            const timeoutMs = 180_000;
            const end = rpc.waitForEvent((event) => event.type === "agent_end", {
                timeoutMs,
                label: "agent_end",
            });
            const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs });
            if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}`);
            await end;
        },
        identity: (id) => ({ project_root: env.workdir, harness: "pi", session: id }),
        async command(text) {
            if (!rpc) throw new Error("no session is open");
            await rpc.sendCommand("prompt", { message: text }, { timeoutMs: 30_000 }).catch((error) => {
                told.push(`(command failed: ${String(error)})`);
            });
            await Bun.sleep(4_000);
        },
    };
}

interface OpencodeClient {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
    };
    event: {
        subscribe(args: unknown): Promise<{
            stream: AsyncIterable<{ type?: string; properties?: Record<string, unknown> }>;
        }>;
    };
}

async function opencodeSession(): Promise<Session> {
    const env = createIsolatedEnv();
    host = await product.startHost(env.dataDir, fixture);
    const opencode = await spawnOpencode({
        mockProviderURL: product.peers.sentinel.http1Url,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: 200_000,
        bedrock: {
            baseURL: peer.http1Url,
            region: CREDENTIALS.region,
            model: MODEL,
            anthropicSentinelURL: product.peers.sentinel.http1Url,
        },
        eidnaraConfig: {
            protected_tags: 1,
            history_summarizer: { model: MODEL_REF },
            memory: { auto_capture: true, auto_search: { enabled: false } },
        },
        extraEnv: AWS_ENV,
    });
    const { createOpencodeClient } = await import("@opencode-ai/sdk");
    const client = createOpencodeClient({ baseUrl: opencode.url }) as unknown as OpencodeClient;
    const ended = new AbortController();
    const query = { directory: env.workdir };
    try {
        const events = await client.event.subscribe({ query, signal: ended.signal });
        void (async () => {
            for await (const { type, properties } of events.stream)
                if (type === "tui.toast.show")
                    told.push(`opencode toast: ${String(properties?.title ?? "")}: ${String(properties?.message ?? "")}`);
        })().catch(() => undefined);
    } catch (error) {
        told.push(`(no event stream: ${String(error)})`);
    }
    let id: string | undefined;
    return {
        async close() {
            ended.abort();
            await opencode.kill().catch(() => undefined);
        },
        stderr: () => opencode.stderr().slice(-3_000),
        async open() {
            const { data } = await client.session.create({ query });
            if (!data) throw new Error("OpenCode began no session");
            id = data.id;
            return data.id;
        },
        async prompt(text) {
            const { error } = await client.session.prompt({
                path: { id },
                body: {
                    model: { providerID: "amazon-bedrock", modelID: MODEL },
                    parts: [{ type: "text", text }],
                },
            });
            if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}`);
        },
        identity: (sid) => ({ project_root: env.workdir, harness: "opencode", session: sid }),
        async command(text) {
            const [name, ...rest] = text.replace(/^\//, "").split(" ");
            const send = (
                client as unknown as {
                    session: { command(args: unknown): Promise<{ data?: unknown; error?: unknown }> };
                }
            ).session.command({
                path: { id },
                query,
                body: { command: name, arguments: rest.join(" ") },
            });
            const answered = await send.catch((error: unknown) => ({ error: String(error) }));
            told.push(`opencode command answered: ${JSON.stringify(answered).slice(0, 1_500)}`);
            await Bun.sleep(4_000);
        },
    };
}

type Status = Record<string, unknown>;
async function status(identity: BindIdentity): Promise<Status> {
    return (await (host as HermeticHostStack).contextRequest(identity, {
        method: "memory.capture.status",
        session_id: identity.session,
    })) as Status;
}

/** Waits until nothing waits for the extractor, or until `limitMs` is over, and returns the last status with the wait. */
async function settle(identity: BindIdentity, limitMs: number): Promise<{ status: Status; waitedMs: number; settled: boolean }> {
    const from = Date.now();
    let last: Status = {};
    let quiet = 0;
    while (Date.now() - from < limitMs) {
        last = await status(identity);
        if (Number(last.pending) === 0 && Number(last.prepared) === 0) {
            quiet += 1;
            if (quiet >= 3) return { status: last, waitedMs: Date.now() - from, settled: true };
        } else quiet = 0;
        await Bun.sleep(400);
    }
    return { status: last, waitedMs: Date.now() - from, settled: false };
}

interface Row {
    id: unknown;
    domain: unknown;
    visibility: unknown;
    summary: unknown;
    kind: unknown;
    rationale: string;
}
async function stored(identity: BindIdentity): Promise<Row[]> {
    const read = await (host as HermeticHostStack).contextRequest(identity, {
        method: "kernel.read",
        session_id: identity.session,
        project_root: identity.project_root,
        surface: "explicit_search",
        gated: false,
    });
    const rows = (read.rows ?? []) as Array<{
        object?: { object_id?: unknown; domain_id?: unknown };
        visibility?: unknown;
        decision?: { payload?: { summary?: unknown; rationale?: unknown; decision_kind?: unknown } } | null;
    }>;
    return rows.map(({ object, visibility, decision }) => ({
        id: object?.object_id,
        domain: object?.domain_id,
        visibility,
        summary: decision?.payload?.summary,
        kind: decision?.payload?.decision_kind,
        rationale: String(decision?.payload?.rationale ?? "").slice(0, 600),
    }));
}

function logSummary(log: string): Array<[string, number]> {
    const counts = new Map<string, number>();
    for (const line of log.split("\n")) {
        if (!/capture|memory|extract/i.test(line)) continue;
        const key = line
            .replace(/^\S*\d{2}:\d{2}:\d{2}\S*\s*/, "")
            .replace(/[0-9a-f]{12,}/g, "<hex>")
            .replace(/\d+/g, "N")
            .slice(0, 260);
        counts.set(key, (counts.get(key) ?? 0) + 1);
    }
    return [...counts.entries()].sort((a, b) => b[1] - a[1]).slice(0, 40);
}

const result: Record<string, unknown> = { harness, way, phase, settleLimitMs: SETTLE_MS };
const typed: Statement[] = [];
try {
    session = harness === "pi" ? await piSession() : await opencodeSession();
    const live = session;
    const first = await live.open();
    const identity = live.identity(first);
    const type = async (statements: readonly Statement[]): Promise<void> => {
        for (const s of statements) {
            await live.prompt(s.text);
            typed.push(s);
        }
    };
    const standard = async (): Promise<void> => {
    const rules = CORPUS.filter((s) => s.kind === "rule");
    const others = CORPUS.filter((s) => s.kind !== "rule");
    const typingFrom = Date.now();
    if (phase === "A") {
        current = way;
        await type(rules);
    } else {
        current = "right";
        await type(rules);
        result.settleRules = await settle(identity, 180_000);
        result.rowsAfterRules = (await stored(identity)).filter((r) => r.domain === "memory").length;
        current = way;
        await type(others);
    }
    result.typingMs = Date.now() - typingFrom;
    result.settle = await settle(identity, way === "right" ? 180_000 : SETTLE_MS);
    result.capturePromptsAtSettle = peer.requests.filter((r) => r.caller === "memory_capture").length;
    result.rows = (await stored(identity)).filter((r) => r.domain === "memory");
    result.toldFirstSession = [...told];
    result.footerFirstSession = footerState();
    told.length = 0;

    const later = await live.open();
    const question = "What is left to do here?";
    await live.prompt(question);
    const request = requestsFor(peer, question).at(-1);
    result.block = request ? memoryBlock(request) : null;
    result.laterStatus = await status(live.identity(later));
    result.rowsLater = (await stored(live.identity(later))).filter((r) => r.domain === "memory").length;
    await Bun.sleep(1_500);
    result.toldLaterSession = [...told];
    result.footerLaterSession = footerState();
    };
    // A script of steps from the file H205_SCRIPT: {say, way} types a statement (by its id, or any text) under a way,
    // {settle} waits for the queue, {later} opens a new session and reads its first request, {watch} records the queue.
    const scripted = async (): Promise<void> => {
        const steps = JSON.parse(readFileSync(process.env.H205_SCRIPT as string, "utf8")) as Array<{
            say?: string;
            way?: Way;
            settle?: number;
            wait?: number;
            command?: string;
            later?: string;
            watch?: number;
        }>;
        const reads: Record<string, unknown> = {};
        result.reads = reads;
        let sid = first;
        let n = 0;
        for (const step of steps) {
            n += 1;
            if (step.say !== undefined) {
                current = step.way ?? "right";
                notes[current] ??= newNotes();
                const s = byId.get(step.say);
                await live.prompt(s ? s.text : step.say);
                if (s) typed.push(s);
            } else if (step.command !== undefined) {
                told.length = 0;
                await live.command?.(step.command);
                reads[`${n}-command`] = { command: step.command, told: [...told] };
                told.length = 0;
            } else if (step.wait !== undefined) {
                await Bun.sleep(step.wait);
            } else if (step.settle !== undefined) {
                reads[`${n}-settle`] = await settle(live.identity(sid), step.settle);
            } else if (step.watch !== undefined) {
                const from = Date.now();
                const timeline: unknown[] = [];
                while (Date.now() - from < step.watch) {
                    timeline.push({
                        atMs: Date.now() - from,
                        status: await status(live.identity(sid)),
                        extractorCalls: peer.requests.filter((r) => r.caller === "memory_capture").length,
                        told: told.length,
                    });
                    await Bun.sleep(10_000);
                }
                reads[`${n}-watch`] = timeline;
            } else if (step.later !== undefined) {
                const footerBefore = footerState();
                sid = await live.open();
                const question = `What is left to do here? (${step.later})`;
                await live.prompt(question);
                const request = requestsFor(peer, question).at(-1);
                await Bun.sleep(1_000);
                reads[`${n}-${step.later}`] = {
                    block: request ? memoryBlock(request) : null,
                    rows: (await stored(live.identity(sid))).filter((r) => r.domain === "memory"),
                    status: await status(live.identity(sid)),
                    told: [...told],
                    footerBefore,
                    footerAfter: footerState(),
                };
                told.length = 0;
            }
        }
    };
    if (phase === "S") await scripted();
    else await standard();
} catch (error) {
    result.error = error instanceof Error ? `${error.message}\n${error.stack ?? ""}`.slice(0, 4_000) : String(error);
    result.stderr = session?.stderr();
} finally {
    result.typed = typed.map((s) => s.id);
    result.capturePrompts = peer.requests.filter((r) => r.caller === "memory_capture").length;
    result.conversationPrompts = peer.requests.filter((r) => r.caller === "conversation").length;
    result.notes = notes;
    result.samples = samples;
    result.conversationSamples = conversationSamples;
    result.log = host ? logSummary(host.hostLog()) : [];
    if (host && process.env.H205_LOG) writeFileSync(process.env.H205_LOG, host.hostLog());
    result.totalMs = Date.now() - started;
    writeFileSync(outFile, JSON.stringify(result, null, 1));
    await session?.close().catch(() => undefined);
    await host?.stop().catch(() => undefined);
    await product.stop().catch(() => undefined);
}
process.exit(result.error ? 1 : 0);
