// lib.ts: helpers of seat h227's lab, over the e2e package's own harness code of the tree under test
// (/data/tsw/checkout at the default branch's tip). After seat h187's lab (itself after h181's and h184's).
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync } from "node:fs";
import { join } from "node:path";
import { detectHarnessRuntimeSources, ensurePiInstall, writeHarnessRuntime } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { AWS_ENV, CREDENTIALS, isolateProviderEnv, MODEL, MODEL_REF, peerDiagnostics, startPeers, stopPeers } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { waitFor } from "/data/tsw/checkout/packages/e2e-tests/src/harness-primitives";
import { spawnOpencode } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import { PiRpcClient } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/rpc-client";
import { HermeticHostStack } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";

export { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF, waitFor, spawnOpencode, HermeticHostStack };

export const S = "/data/tsw/tmp/h227.VVhLF8";
export const FIXTURE = "/data/tsw/checkout/target/release/examples/direct_host_fixture";

export interface Capture {
    readonly category: string;
    readonly quote: string;
}

/** The daemon's user tier: source capture consented, the summarizer's model named. */
export const DAEMON_CONFIG = { history_summarizer: { module_model: MODEL_REF }, source_capture: { enabled: true } };

/** The peers and the harness runtime file, as the tip's `startBedrockProduct` makes them. */
export async function startProduct(): Promise<any> {
    const restoreEnv = isolateProviderEnv();
    const peers = await startPeers();
    const dir = mkdtempSync(join(S, "product-"));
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
        startHost: (dataDir: string, daemonConfig: Record<string, unknown> = DAEMON_CONFIG, fixtureBin = FIXTURE, extra: Record<string, unknown> = {}) =>
            HermeticHostStack.start({
                dataDir,
                fixtureBin,
                startTimeoutMs: 180_000,
                harnessRuntime,
                credentialSource: AWS_ENV,
                daemonConfig,
                ...extra,
            }),
    };
}

/** The scripted extractor's lines. */
export function setCaptures(ctx: any, captures: readonly Capture[]): void {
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

/** A directory that is a repository of its own, so that it is a workspace of its own. */
export function mkRepo(dir: string): string {
    if (!existsSync(join(dir, ".git"))) {
        mkdirSync(dir, { recursive: true });
        spawnSync("git", ["init", "-q", dir]);
    }
    return dir;
}

const MEMORY_ON = { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } };

/** Pi over its RPC mode with the plugin that `env` links, one process for each session. */
export function piTalk(peers: any, env: any, host: any): any {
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
                    memory: MEMORY_ON,
                    source_capture: { enabled: true },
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

/** An OpenCode server with the plugin, as the tip's standing-rules test starts it, with source capture consented. */
export async function startOpencode(ctx: any, env: any, host: any): Promise<any> {
    const { live, sentinel } = ctx.product.peers;
    return spawnOpencode({
        mockProviderURL: sentinel.http1Url,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: 30_000,
        bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: sentinel.http1Url },
        eidnaraConfig: {
            execute_threshold_percentage: 25,
            protected_tags: 1,
            history_summarizer: { model: MODEL_REF },
            memory: { auto_capture: true, auto_search: { enabled: false } },
            source_capture: { enabled: true },
        },
        extraEnv: AWS_ENV,
    } as any);
}

/** OpenCode's own server with the plugin, spoken to as its terminal does, for sessions of the directory `workdir`. */
export async function opencodeTalk(peers: any, workdir: string, host: any, opencode: any): Promise<any> {
    const { createOpencodeClient } = await import("/data/tsw/checkout/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    const client = createOpencodeClient({ baseUrl: opencode.url }) as any;
    let sessionId: string | undefined;
    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\nopencode stderr:\n${opencode.stderr().slice(-3_000)}\nhost log:\n${host.hostLog().slice(-6_000)}`;
    return {
        host,
        peer: peers.live,
        diagnostics,
        client,
        workdir,
        async open() {
            const { data } = await client.session.create({ query: { directory: workdir } });
            if (!data) throw new Error(`OpenCode began no session\n${diagnostics()}`);
            sessionId = data.id;
            return data.id as string;
        },
        use(id: string) {
            sessionId = id;
        },
        async prompt(text: string) {
            const { error } = await client.session.prompt({
                path: { id: sessionId },
                query: { directory: workdir },
                body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
            });
            if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${diagnostics()}`);
        },
        identity: (session: string) => ({ project_root: workdir, harness: "opencode", session }),
    };
}

/** Types each text in one new session of `talk`; with `wait`, waits until every message was read for memory. */
export async function typeAll(talk: any, texts: readonly string[], wait = true, waitMs = 300_000): Promise<any> {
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

/** The wire's `session.delete`, with the body that the OpenCode plugin sends (`module-transport.ts`). */
export async function wireDelete(host: any, identity: any, timeoutMs = 60_000): Promise<any> {
    const started = Date.now();
    try {
        const answer = await host.contextRequest(identity, { method: "session.delete", session_id: identity.session }, timeoutMs);
        return { answer, ms: Date.now() - started };
    } catch (error) {
        return { error: String(error).slice(0, 400), ms: Date.now() - started };
    }
}

/** Ends the daemon by SIGTERM, copies the stopped data root to `<S>/obs/<tag>/d` and starts the daemon again. */
export async function observe(ctx: any, tag: string, restart = true): Promise<any> {
    const out: Record<string, unknown> = {};
    const host = ctx.host as any;
    const started = Date.now();
    await host.terminateHost();
    out.stopMs = Date.now() - started;
    const target = join(S, "obs", tag);
    mkdirSync(target, { recursive: true });
    const copied = spawnSync("cp", ["-a", ctx.dataDir, join(target, "d")], { encoding: "utf8" });
    out.copy = `cp -a ${ctx.dataDir} ${join(target, "d")}: exit ${copied.status} ${copied.stderr.slice(0, 200)}`;
    if (restart) {
        const again = Date.now();
        await host.startHost();
        out.startMs = Date.now() - again;
    }
    return out;
}
