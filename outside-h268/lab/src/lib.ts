// lib.ts: helpers of seat h268's lab steps, over the e2e package's own harness code of the tip's tree (after seat
// h200's lab, which stood on h187's, h184's and h181's). The models are loopback peers of this lab (peer.ts).
import { mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources, ensurePiInstall, writeHarnessRuntime } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { AWS_ENV, CREDENTIALS, isolateProviderEnv, MODEL, MODEL_REF, peerDiagnostics, startPeers, stopPeers } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { waitFor } from "/data/tsw/checkout/packages/e2e-tests/src/harness-primitives";
import { spawnOpencode } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import { PiRpcClient } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/rpc-client";
import { HermeticHostStack } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";
import { H268Peer, PeerLog } from "./peer.ts";

export { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF, waitFor, spawnOpencode, HermeticHostStack, PiRpcClient, H268Peer, PeerLog, peerDiagnostics };

import { ALL_SUBJECTS as SUBJECTS } from "./plan.ts";

/**
 * The scripted extractor. Of a user message of one line it quotes the whole text where that text is one rule
 * ("Always ...") or one correction ("No, always ..."); a correction names the stored rule of the same subject it
 * changes. Of an assistant message that says back the handbook's line it keeps that line as an observation.
 */
export function extractorAnswer(prompt: string): string {
    let parsed: { messages?: any[]; existing_memories?: any[] } = {};
    try {
        parsed = JSON.parse(prompt.slice(prompt.indexOf("{")));
    } catch {
        parsed = {};
    }
    const existing = parsed.existing_memories ?? [];
    const used = new Set<string>();
    const decisions = (parsed.messages ?? []).map((source) => {
        const text = String(source.text ?? "").trim();
        const memories: any[] = [];
        if (source.role === "user" && !text.includes("\n")) {
            if (text.startsWith("Always ")) {
                memories.push({ category: "PROJECT_RULES", content: text, quote: text, speaker: "user", lifetime: "lasting" });
            } else if (text.startsWith("No, always ")) {
                const subject = SUBJECTS.find((candidate) => text.includes(candidate));
                const targets = existing.filter(
                    (memory) => subject !== undefined && memory.can_replace !== false && !used.has(memory.id) && String(memory.content ?? "").includes(subject),
                );
                const target = targets.find((memory) => memory.user_statement === true) ?? targets[0];
                const memory: any = { category: "PROJECT_RULES", content: text, quote: text, speaker: "user", lifetime: "lasting" };
                if (target) {
                    memory.replaces = target.id;
                    used.add(target.id);
                }
                memories.push(memory);
            }
        } else if (source.role !== "user") {
            // The handbook line is kept once, from the reply to the file read alone (not from a search that shows it again).
            const line = text.startsWith("It says: Ops handbook, section") ? /Ops handbook, section \d+: [^.\n]*\./.exec(text)?.[0] : undefined;
            if (line) memories.push({ category: "CONFIG_VALUES", content: line, quote: line });
        }
        return { message_id: source.id, memories };
    });
    return JSON.stringify({ version: 1, decisions });
}

export const REVIEW_MARK = "You check whether the stored statements of a coding project still hold";

/** The scripted session review: the typed line "... is closed on Sundays." narrows the rule that names the same word. */
export function reviewerAnswer(prompt: string): string {
    let parsed: { statements?: any[]; messages?: any[] } = {};
    try {
        parsed = JSON.parse(prompt.slice(prompt.indexOf("{")));
    } catch {
        parsed = {};
    }
    const changes: any[] = [];
    for (const message of parsed.messages ?? []) {
        const text = String(message.text ?? "").trim();
        const word = /^The (\S+) (?:relay|volume) is closed on Sundays\.$/.exec(text)?.[1];
        if (!word) continue;
        const statement = (parsed.statements ?? []).find((candidate) => String(candidate.text ?? "").includes(word) && String(candidate.text ?? "").includes("lways"));
        if (statement) changes.push({ statement: statement.id, effect: "narrowed", message: message.id, sentence: text, speaker: "user", confidence: "high" });
    }
    return JSON.stringify({ changes });
}

/** The peers and the harness runtime file, as the tip's `startBedrockProduct` makes them. */
export async function startProduct(): Promise<any> {
    const restoreEnv = isolateProviderEnv();
    const labels = ["live", "closure", "sentinel"];
    const peers: any = await startPeers(() => {
        const peer = new H268Peer(CREDENTIALS);
        peer.label = labels.shift() ?? "extra";
        peer.says = (caller: string, request: any) => {
            if (caller === "memory_capture") return extractorAnswer(request.lastUser);
            if (String(request.system ?? "").includes(REVIEW_MARK)) return reviewerAnswer(request.lastUser);
            return undefined;
        };
        return peer as any;
    });
    const dir = mkdtempSync(join(tmpdir(), "h268-product-"));
    const detected = detectHarnessRuntimeSources();
    if (!detected.ok) throw new Error(detected.reason);
    const harnessRuntime = writeHarnessRuntime({
        dir,
        sources: detected.sources,
        piInstall: ensurePiInstall(),
        opencodeBaseUrl: peers.closure.http1Url,
        piBaseUrl: peers.closure.h2Url,
        anthropicSentinelUrl: peers.sentinel.http1Url,
        credentials: CREDENTIALS,
    });
    return {
        peers,
        harnessRuntime,
        stop: async () => {
            await stopPeers(peers);
            restoreEnv();
        },
        startHost: (dataDir: string, fixtureBin: string, daemonConfig: Record<string, unknown> = {}) =>
            HermeticHostStack.start({
                dataDir,
                fixtureBin,
                startTimeoutMs: 180_000,
                harnessRuntime,
                credentialSource: AWS_ENV,
                ...(process.env.H268_SEARCH_MANIFEST ? { productionSearchManifest: process.env.H268_SEARCH_MANIFEST } : {}),
                daemonConfig: { history_summarizer: { module_model: MODEL_REF }, ...daemonConfig },
            } as any),
    };
}

export function mkPiEnv(base: string, workdir: string): any {
    const env = {
        baseDir: base,
        configDir: join(base, "config"),
        dataDir: join(base, "data"),
        cacheDir: join(base, "cache"),
        workdir,
        agentDir: join(base, ".pi", "agent"),
        pluginDir: join(base, ".pi", "agent", "extensions", "eidnara-pi"),
    };
    for (const dir of [env.configDir, env.dataDir, env.cacheDir, workdir, join(env.agentDir, "extensions")]) mkdirSync(dir, { recursive: true });
    return env;
}

export function mkOcEnv(base: string, dataDir: string, workdir: string): any {
    mkdirSync(base, { recursive: true, mode: 0o700 });
    const env = { configDir: join(base, "config"), dataDir, cacheDir: join(base, "cache"), workdir };
    for (const dir of [env.configDir, env.dataDir, env.cacheDir, workdir]) mkdirSync(dir, { recursive: true });
    return env;
}

const MEMORY_ON = { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } };
/** The user-tier keys of the day beside memory: the session review, which also turns the store of sources on. */
export const USER_EXTRA: Record<string, unknown> = JSON.parse(process.env.H268_USER_EXTRA || "{}");

// Pi over its RPC mode with the plugin that `env` links, one process for each session. `said` keeps what Pi shows
// the person beside the conversation: notices, and the entries that Eidnara's commands append.
export function piTalk(peers: any, env: any, host: any, memory: Record<string, unknown> = MEMORY_ON, extra: Record<string, unknown> = USER_EXTRA): any {
    let rpc: any;
    const said: string[] = [];
    const diagnostics = (): string => `${peerDiagnostics(peers)}\npi stderr:\n${rpc?.getStderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    const close = async (): Promise<void> => {
        await rpc?.shutdown();
        rpc = undefined;
    };
    return {
        host,
        peer: peers.live,
        said,
        diagnostics,
        close,
        stderr: () => String(rpc?.getStderr() ?? ""),
        async open(sessionFile?: string) {
            await close();
            rpc = new PiRpcClient({
                ...(sessionFile ? { sessionFile } : {}),
                mockProviderURL: peers.sentinel.http1Url,
                env,
                modelContextLimit: 30_000,
                bedrock: { baseUrl: peers.live.h2Url, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: peers.sentinel.http1Url },
                eidnaraConfig: {
                    host: { connection_file: host.connectionFile },
                    execute_threshold_percentage: 25,
                    history_summarizer: { model: MODEL_REF },
                    memory,
                    ...extra,
                },
            } as any);
            rpc.onEvent((event: any) => {
                if (event.type === "extension_ui_request" && event.method === "notify") said.push(`[notify ${event.notifyType}] ${event.message}`);
                else if (event.type === "extension_ui_request" && event.method !== "setStatus") said.push(`[ui ${event.method}] ${JSON.stringify(event).slice(0, 1500)}`);
                else if (event.type === "entry_appended" && event.entry?.customType?.startsWith("eidnara")) said.push(`[entry ${event.entry.data?.title}] ${event.entry.data?.text}`);
            });
            await rpc.start();
            const { data } = await rpc.sendCommand("get_state");
            if (typeof data?.sessionId !== "string") throw new Error(`Pi began no session\n${diagnostics()}`);
            return data.sessionId as string;
        },
        async prompt(text: string) {
            if (!rpc) throw new Error("no session is open");
            const timeoutMs = 180_000;
            const end = rpc.waitForEvent((event: any) => event.type === "agent_end", { timeoutMs, label: "agent_end" });
            const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs });
            if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}\n${diagnostics()}`);
            await end;
        },
        // A command of Eidnara's: no agent turn follows, so nothing is waited for but the answer's settling.
        async command(line: string, settleMs = 2500) {
            if (!rpc) throw new Error("no session is open");
            const from = said.length;
            said.push(`> ${line}`);
            const response = await rpc.sendCommand("prompt", { message: line }, { timeoutMs: 60_000 });
            await Bun.sleep(settleMs);
            return { response: JSON.stringify(response.data ?? response).slice(0, 300), said: said.slice(from) };
        },
        identity: (session: string) => ({ project_root: env.workdir, harness: "pi", session }),
    };
}

// An OpenCode server with the plugin, as the tip's bedrock tests start it.
export async function startOpencode(ctx: any, env: any, host: any, memory: Record<string, unknown> = { auto_capture: true, auto_search: { enabled: false } }): Promise<any> {
    const { live, sentinel } = ctx.product.peers;
    return spawnOpencode({
        mockProviderURL: sentinel.http1Url,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: 30_000,
        bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: sentinel.http1Url },
        eidnaraConfig: { execute_threshold_percentage: 25, protected_tags: 1, history_summarizer: { model: MODEL_REF }, memory, ...USER_EXTRA },
        extraEnv: AWS_ENV,
    } as any);
}

// OpenCode's own server with the plugin that its config names, spoken to as its terminal does.
export async function opencodeTalk(peers: any, env: any, host: any, opencode: any): Promise<any> {
    const { createOpencodeClient } = await import("/data/tsw/checkout/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    const client = createOpencodeClient({ baseUrl: opencode.url }) as any;
    let sessionId: string | undefined;
    const diagnostics = (): string => `${peerDiagnostics(peers)}\nopencode stderr:\n${opencode.stderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    return {
        host,
        peer: peers.live,
        diagnostics,
        client,
        stderr: () => String(opencode.stderr()),
        use(id: string) {
            sessionId = id;
        },
        async open() {
            const { data } = await client.session.create({ query: { directory: env.workdir } });
            if (!data) throw new Error(`OpenCode began no session\n${diagnostics()}`);
            sessionId = data.id;
            return data.id as string;
        },
        async prompt(text: string) {
            const { error } = await client.session.prompt({
                path: { id: sessionId },
                body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
            });
            if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${diagnostics()}`);
        },
        // A command of Eidnara's through OpenCode's API: a client other than the terminal gets the answer as the
        // text of a failed request, as the README says.
        async command(name: string, args: string) {
            const { error, response } = await client.session.command({ path: { id: sessionId }, body: { command: name, arguments: args, model: `amazon-bedrock/${MODEL}` } });
            return `${response?.status} ${typeof error === "string" ? error : JSON.stringify(error)}`;
        },
        identity: (session: string) => ({ project_root: env.workdir, harness: "opencode", session }),
    };
}

export const captureStatus = (talk: any, sessionId: string) => talk.host.contextRequest(talk.identity(sessionId), { method: "memory.capture.status", session_id: sessionId });

// Waits until no message of the session waits to be read for memory.
export async function settled(talk: any, sessionId: string, waitMs = 300_000): Promise<any> {
    return waitFor(
        "each message read for memory",
        async () => {
            const status = await captureStatus(talk, sessionId);
            return status.pending === 0 ? status : undefined;
        },
        waitMs,
        talk.diagnostics,
    );
}

// Every row that `kernel.read` serves the explicit-search surface, ungated, for `identity`.
export async function kernelRows(host: any, identity: any): Promise<any[]> {
    const read = await host.contextRequest(identity, {
        method: "kernel.read",
        session_id: identity.session,
        project_root: identity.project_root,
        surface: "explicit_search",
        gated: false,
    });
    return (read.rows ?? []) as any[];
}
