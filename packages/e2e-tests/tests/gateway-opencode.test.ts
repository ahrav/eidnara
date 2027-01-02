import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ballastProse } from "../src/ballast";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "../src/bedrock-peer/harness-runtime";
import {
    AWS_ENV,
    CREDENTIALS,
    isolateProviderEnv,
    MODEL_REF,
    type Peers,
    peerDiagnostics,
    REQUIRED,
    served,
    startPeers,
    stopPeers,
    waitFor,
} from "../src/bedrock-peer/scenario";
import { MockProvider } from "../src/mock-provider/server";
import {
    createIsolatedEnv,
    MOCK_MODEL_ID,
    type SpawnedOpencode,
    spawnOpencode,
} from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const sources = detectHarnessRuntimeSources();
const active = rustPrereqs.ok && sources.ok;

const MODEL = `mock-anthropic/${MOCK_MODEL_ID}`;
const WINDOW = 32_000;
/** Some thousand tokens each, so the threshold for a summary is passed well ahead of the last one. */
const MAX_TURNS = 40;
/** Longer than the daemon rests behind a summary that failed (`HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS`). */
const PAST_BACKOFF_MS = 61_000;

interface Client {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
        command(args: unknown): Promise<{ error?: unknown }>;
    };
}

/** What a start of OpenCode has beside the settings of the case. */
interface OwnSetup {
    /** The credentials that OpenCode keeps itself. */
    readonly stored?: object;
    /** Settings of OpenCode's own. */
    readonly settings?: Record<string, unknown>;
}

interface Session {
    readonly peers: Peers;
    /** Sends prompts until `isDone` holds, and fails where the last one did not bring it. */
    talk(what: string, isDone: () => Promise<boolean>): Promise<void>;
    prompt(text: string): Promise<void>;
    /** What `/eidnara-status` answers. */
    status(): Promise<string>;
    segments(): Promise<number>;
    readonly host: HermeticHostStack;
    /** Ends OpenCode and starts it on the same session, with what `own` has. */
    reopen(own: OwnSetup): Promise<void>;
    capture(): Promise<Record<string, unknown>>;
    diagnostics(): string;
}

/**
 * A session of the real OpenCode at a daemon with the session's own key for Bedrock, whose model summarizes. The daemon
 * answers a claim as the product does, unless `takesMoved` has it take that of a moved provider for a key like its own.
 * Its calls go to `peers.closure`, which stands for Bedrock's public address. The conversation runs on another provider,
 * so whatever `peers.live` or `peers.closure` gets is Eidnara's.
 */
async function withSession(
    { isMoved, takesMoved = false }: { isMoved: boolean; takesMoved?: boolean },
    body: (session: Session) => Promise<void>,
): Promise<void> {
    if (!sources.ok) throw new Error(sources.reason);
    const restoreEnv = isolateProviderEnv();
    const runtimeDir = mkdtempSync(join(tmpdir(), "eidnara-gateway-opencode-"));
    const mock = new MockProvider();
    const env = createIsolatedEnv();
    let peers: Peers | undefined;
    let host: HermeticHostStack | undefined;
    let opencode: SpawnedOpencode | undefined;
    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\nopencode stderr:\n${opencode?.stderr().slice(-3_000)}\nhost log:\n${host?.hostLog().slice(-6_000)}`;
    try {
        peers = await startPeers();
        const { baseURL } = await mock.start();
        // The size of what OpenCode sends is what the session has used of its window.
        mock.addMatcher(({ system, tools, messages }) => {
            const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
            return { text: "ok", usage: { input_tokens: Math.ceil(bytes / 4), output_tokens: 10 } };
        });
        const memory = { auto_capture: isMoved };
        host = await HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 180_000,
            harnessRuntime: writeHarnessRuntime({
                dir: runtimeDir,
                sources: sources.sources,
                piInstall: ensurePiInstall(),
                opencodeBaseUrl: peers.closure.http1Url,
                piBaseUrl: peers.closure.h2Url,
                anthropicSentinelUrl: peers.sentinel.http1Url,
                credentials: CREDENTIALS,
            }),
            credentialSource: AWS_ENV,
            daemonEnv: takesMoved ? {} : { EIDNARA_FIXTURE_MOVED_CLAIMS_DIFFER: "1" },
            daemonConfig: { history_summarizer: { module_model: MODEL_REF }, memory },
        });
        await awaitStore(host, env.workdir);
        const gateway = {
            "amazon-bedrock": {
                options: { baseURL: peers.live.http1Url, region: CREDENTIALS.region },
            },
        };
        const sdk = await import("@opencode-ai/sdk");
        const running = host;
        const open = async ({ stored = {}, settings = {} }: OwnSetup): Promise<Client> => {
            await opencode?.kill();
            const auth = join(env.dataDir, "opencode", "auth.json");
            mkdirSync(join(env.dataDir, "opencode"), { recursive: true });
            writeFileSync(auth, JSON.stringify(stored), { mode: 0o600 });
            opencode = await spawnOpencode({
                mockProviderURL: baseURL,
                existingEnv: env,
                userHostConnectionFile: running.connectionFile,
                modelContextLimit: WINDOW,
                openCodeConfigExtra: {
                    small_model: MODEL,
                    ...(isMoved ? { provider: gateway } : {}),
                    ...settings,
                },
                eidnaraConfig: {
                    execute_threshold_percentage: 65,
                    history_summarizer: { model: MODEL_REF },
                    memory,
                },
                extraEnv: AWS_ENV,
            });
            return sdk.createOpencodeClient({ baseUrl: opencode.url }) as unknown as Client;
        };
        let client = await open({});
        const created = await client.session.create({ query: { directory: env.workdir } });
        if (!created.data) throw new Error(`session.create failed\n${diagnostics()}`);
        const sessionId = created.data.id;
        const identity = { project_root: env.workdir, harness: "opencode", session: sessionId };
        const prompt = async (text: string): Promise<void> => {
            const { error } = await client.session.prompt({
                path: { id: sessionId },
                body: {
                    model: { providerID: "mock-anthropic", modelID: MOCK_MODEL_ID },
                    parts: [{ type: "text", text }],
                },
            });
            if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${diagnostics()}`);
        };
        await body({
            peers,
            host: running,
            diagnostics,
            prompt,
            async reopen(own) {
                client = await open(own);
            },
            async talk(what, isDone) {
                for (let turn = 1; turn <= MAX_TURNS; turn += 1) {
                    await prompt(`Fact ${turn}: ${ballastProse(1_000)}`);
                    if (await isDone()) return;
                }
                throw new Error(`${MAX_TURNS} prompts did not bring ${what}\n${diagnostics()}`);
            },
            async status() {
                // No terminal of Eidnara's shows the session, so the command's request has the answer.
                const { error } = await client.session.command({
                    path: { id: sessionId },
                    body: { command: "eidnara-status", arguments: "", model: MODEL },
                });
                if (typeof error !== "string")
                    throw new Error(`no status: ${JSON.stringify(error)}\n${diagnostics()}`);
                return error;
            },
            async segments() {
                const status = await running.primaryStatus(
                    sessionId,
                    env.workdir,
                    "session.status",
                );
                return Number(status.history_segment_count ?? 0);
            },
            capture: () =>
                running.contextRequest(identity, {
                    method: "memory.capture.status",
                    session_id: sessionId,
                }),
        });
    } finally {
        await opencode?.kill().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await mock.stop().catch(() => undefined);
        await stopPeers(peers);
        rmSync(runtimeDir, { recursive: true, force: true });
        restoreEnv();
    }
}

describe.skipIf(!active)("a gateway for the summarizer's provider: OpenCode", () => {
    // The control: with the same key and Bedrock at its own address the daemon makes the call that the other case waits
    // for in vain. Capture is off here, since OpenCode itself would read the messages, at that address.
    it("is needed for nothing where the session calls the provider at its own address", async () => {
        await withSession({ isMoved: false }, async (session) => {
            const { peers, diagnostics } = session;
            await session.talk(
                "a summary",
                async () => served(peers.closure, "history_summarizer") > 0,
            );
            await waitFor(
                "a stored summary",
                async () => ((await session.segments()) > 0 ? true : undefined),
                120_000,
                diagnostics,
            );
            expect(await session.status()).not.toContain("sends the calls to amazon-bedrock");
            expect(peers.sentinel.requests).toEqual([]);
        });
    }, 600_000);

    // The run that was cut waits, and the daemon asks for it again at a pass of the session. Bedrock is switched
    // off in OpenCode there, and the provider of the conversation has an address of its own, at which Bedrock's models could
    // be served. So the plugin states nothing of Bedrock, and the host refuses the call, though the claim is its own. Behind
    // that a key that OpenCode stores for Bedrock refuses none.
    it("behind a start of the daemon under a summary, no model is asked until a session states where it calls the provider", async () => {
        await withSession({ isMoved: false }, async (session) => {
            const { peers, host } = session;
            const asked = () => peers.closure.requests.length;
            let isCut = false;
            const cut = (async () => {
                while (served(peers.closure, "history_summarizer") === 0) await Bun.sleep(3);
                await host.crashHost();
                isCut = true;
            })();
            const talk = session.talk("a summary to cut", async () => isCut);
            await Promise.race([cut, talk]);
            await talk.catch((error) => {
                if (!isCut) throw error;
            });
            const before = asked();
            await host.restartHost();
            await session.reopen({ settings: { disabled_providers: ["amazon-bedrock"] } });
            await session.prompt("The daemon is back.");
            await Bun.sleep(PAST_BACKOFF_MS);
            await session.talk("the reason in the status", async () =>
                (await session.status()).includes(
                    "cannot tell that this session calls amazon-bedrock",
                ),
            );
            expect(asked(), session.diagnostics()).toBe(before);
            await session.reopen({
                stored: { "amazon-bedrock": { type: "api", key: "made-up-stored" } },
            });
            await Bun.sleep(PAST_BACKOFF_MS);
            await session.talk("the summary", async () => asked() > before);
            expect(peers.sentinel.requests).toEqual([]);
        });
    }, 600_000);

    // The control for the queue: the session is that of the next case, and the daemon's answer to its claim alone is
    // another. What is typed is queued then, and OpenCode reads it at the gateway.
    it("is what the queue goes by: a daemon that takes the claim keeps what is typed", async () => {
        await withSession({ isMoved: true, takesMoved: true }, async (session) => {
            const { peers, diagnostics } = session;
            await session.prompt("Use port 4321 for the staging deploys of this project.");
            const kept = await waitFor(
                "a message in the queue",
                async () => {
                    const { pending, completed } = await session.capture();
                    return Number(pending) + Number(completed) || undefined;
                },
                60_000,
                diagnostics,
            );
            expect(kept).toBeGreaterThan(0);
            await waitFor(
                "OpenCode's reading of it at the gateway",
                async () => (served(peers.live, "memory_capture") > 0 ? true : undefined),
                60_000,
                diagnostics,
            );
        });
    }, 600_000);

    it("keeps the session's text from the provider's own address, and the user reads why", async () => {
        await withSession({ isMoved: true }, async (session) => {
            const { peers } = session;
            const place = new URL(peers.live.http1Url).host;
            const told = `Your configuration sends the calls to amazon-bedrock to ${place}`;
            // The status says so behind the first summary that the daemon did not make.
            await session.talk("the reason in the status", async () =>
                (await session.status()).includes(told),
            );
            expect(await session.status()).toContain("type /compact");
            await session.prompt("One more, behind the refused summary.");
            // Capture offers a message once the turn is over.
            await Bun.sleep(2_000);
            expect(peers.closure.requests, session.diagnostics()).toEqual([]);
            expect(peers.sentinel.requests).toEqual([]);
            // Nothing is queued, so OpenCode has nothing to read at the gateway either.
            expect(await session.capture()).toMatchObject({
                pending: 0,
                prepared: 0,
                completed: 0,
                failed: 0,
            });
            expect(peers.live.requests, session.diagnostics()).toEqual([]);
            expect(await session.segments()).toBe(0);
        });
    }, 600_000);
});

describe.skipIf(active || !REQUIRED)("a gateway in OpenCode: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, `${rustPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`).toBe(
            true,
        );
    });
});
