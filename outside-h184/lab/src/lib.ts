// lib.ts: helpers of seat h184's lab steps, over the e2e package's own harness code of the tree named @REPO@.
// It imports only what stands in the e2e package at release 1 and at the tip alike.
import { mkdirSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources, ensurePiInstall, writeHarnessRuntime } from "@REPO@/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { AWS_ENV, CREDENTIALS, isolateProviderEnv, MODEL, MODEL_REF, peerDiagnostics, startPeers, stopPeers } from "@REPO@/packages/e2e-tests/src/bedrock-peer/scenario";
import { waitFor } from "@REPO@/packages/e2e-tests/src/harness-primitives";
import { spawnOpencode } from "@REPO@/packages/e2e-tests/src/opencode-runner/spawn";
import { PiRpcClient } from "@REPO@/packages/e2e-tests/src/pi-runner/rpc-client";
import { HermeticHostStack } from "@REPO@/packages/e2e-tests/src/rust-runner/hermetic-host";

export { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF, waitFor, spawnOpencode, HermeticHostStack };

export interface Capture {
    readonly category: string;
    readonly quote: string;
    readonly replacesContaining?: string;
    readonly lifetime?: string;
}

/** The peers and the harness runtime file, as the tip's `startBedrockProduct` makes them. */
export async function startProduct(): Promise<any> {
    const restoreEnv = isolateProviderEnv();
    const peers = await startPeers();
    const dir = mkdtempSync(join(tmpdir(), "h184-product-"));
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
                daemonConfig: { history_summarizer: { module_model: MODEL_REF }, ...daemonConfig },
            }),
    };
}

/** The scripted extractor's lines: the tip's peer takes them as `live.captures`, the patched release-1 tree as a global. */
export function setCaptures(ctx: any, captures: readonly Capture[]): void {
    (globalThis as any).__h184Captures = captures;
    ctx.product.peers.live.captures = captures.map(({ category, quote }) => ({ category, quote }));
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
    for (const dir of [env.configDir, env.dataDir, env.cacheDir, workdir, join(env.agentDir, "extensions")])
        mkdirSync(dir, { recursive: true });
    return env;
}

export function mkOcEnv(base: string, dataDir: string, workdir: string): any {
    mkdirSync(base, { recursive: true, mode: 0o700 });
    const env = { configDir: join(base, "config"), dataDir, cacheDir: join(base, "cache"), workdir };
    for (const dir of [env.configDir, env.dataDir, env.cacheDir, workdir]) mkdirSync(dir, { recursive: true });
    return env;
}

const MEMORY_ON = { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } };

/** Pi over its RPC mode with the plugin that `env` links, one process for each session. */
export function piTalk(peers: any, env: any, host: any, memory: Record<string, unknown> = MEMORY_ON): any {
    let rpc: any;
    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\npi stderr:\n${rpc?.getStderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    const close = async (): Promise<void> => {
        await rpc?.shutdown();
        rpc = undefined;
    };
    return {
        host,
        peer: peers.live,
        diagnostics,
        close,
        async open() {
            await close();
            rpc = new PiRpcClient({
                mockProviderURL: peers.sentinel.http1Url,
                env,
                modelContextLimit: 30_000,
                bedrock: { baseUrl: peers.live.h2Url, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: peers.sentinel.http1Url },
                eidnaraConfig: {
                    host: { connection_file: host.connectionFile },
                    execute_threshold_percentage: 25,
                    history_summarizer: { model: MODEL_REF },
                    memory,
                },
            } as any);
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
        identity: (session: string) => ({ project_root: env.workdir, harness: "pi", session }),
    };
}

/** An OpenCode server with the plugin, as h181's step 03 and the tip's bedrock tests start it. */
export async function startOpencode(ctx: any, env: any, host: any, memory: Record<string, unknown> = { auto_capture: true, auto_search: { enabled: false } }): Promise<any> {
    const { live, sentinel } = ctx.product.peers;
    return spawnOpencode({
        mockProviderURL: sentinel.http1Url,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: 30_000,
        bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: sentinel.http1Url },
        eidnaraConfig: { execute_threshold_percentage: 25, protected_tags: 1, history_summarizer: { model: MODEL_REF }, memory },
        extraEnv: AWS_ENV,
    } as any);
}

/** OpenCode's own server with the plugin that its config names, spoken to as its terminal does. */
export async function opencodeTalk(peers: any, env: any, host: any, opencode: any): Promise<any> {
    const { createOpencodeClient } = await import("@REPO@/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    const client = createOpencodeClient({ baseUrl: opencode.url }) as any;
    let sessionId: string | undefined;
    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\nopencode stderr:\n${opencode.stderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    return {
        host,
        peer: peers.live,
        diagnostics,
        client,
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
        identity: (session: string) => ({ project_root: env.workdir, harness: "opencode", session }),
    };
}

/** Types each text in one new session of `talk`; with `wait`, waits until every message was read for memory. */
export async function typeAll(talk: any, texts: readonly string[], wait = true, waitMs = 600_000): Promise<any> {
    const started = Date.now();
    const sessionId = await talk.open();
    const identity = talk.identity(sessionId);
    for (const text of texts) await talk.prompt(text);
    const typedMs = Date.now() - started;
    const read = () => talk.host.contextRequest(identity, { method: "memory.capture.status", session_id: sessionId });
    if (!wait) return { sessionId, status: await read().catch((error: unknown) => String(error)), typedMs };
    const status = await waitFor(
        "each message read for memory",
        async () => {
            const status = await read();
            if (Number(status.failed) > 0) throw new Error(`a message was not read: ${JSON.stringify(status)}`);
            return status.pending === 0 && Number(status.completed) >= texts.length ? status : undefined;
        },
        waitMs,
        talk.diagnostics,
    );
    return { sessionId, status, typedMs, ms: Date.now() - started };
}

/** Every row that `kernel.read` serves the explicit-search surface, ungated, for `identity`. */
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

/** The last `<project-memory>` block of the conversation request to the live peer whose last user text holds `needle`. */
export function blockOf(peers: any, needle: string): { found: boolean; block: string; rows: string[] } {
    const request = [...(peers.live.requests as any[])]
        .reverse()
        .find(
            ({ caller, request }) =>
                caller === "conversation" &&
                request !== undefined &&
                !request.system.includes("You are a title generator") &&
                request.lastUser.includes(needle),
        );
    if (!request) return { found: false, block: "", rows: [] };
    const text = `${request.request?.system ?? ""}\n${request.request?.messages ?? ""}`;
    const end = text.lastIndexOf("</project-memory>");
    const start = text.lastIndexOf("<project-memory>", end);
    const block = end < 0 || start < 0 ? "" : text.slice(start, end);
    return { found: true, block, rows: block.split("\n").filter((line) => /^\S+: /.test(line)) };
}
