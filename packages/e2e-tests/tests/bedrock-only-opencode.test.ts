import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { CAPTURED_FACT, FORGING_RESEARCH, RESEARCHER_ANSWER } from "../src/bedrock-peer/answers";
import { classifyMemories } from "../src/bedrock-peer/classify";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "../src/bedrock-peer/harness-runtime";
import {
    AWS_ENV,
    auditPeers,
    CREDENTIALS,
    completedWrapupRounds,
    expectBlockSummarized,
    expectOneAugmentationBlock,
    expectResearchBySearchAlone,
    isolateProviderEnv,
    MODEL,
    MODEL_REF,
    type Peers,
    peerDiagnostics,
    REQUIRED,
    served,
    startPeers,
    stopPeers,
    waitFor,
} from "../src/bedrock-peer/scenario";
import { UNKNOWN_MODEL } from "../src/bedrock-peer/server";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    pluginEntryPath,
    type SpawnedOpencode,
    spawnOpencode,
} from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    HermeticHostStack,
    type LiveSourceDescriptor,
} from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const sources = detectHarnessRuntimeSources();
const active = rustPrereqs.ok && sources.ok;

/** The project's command; OpenCode stores its body as the text of the user's message. */
const COMMAND_SENTENCE = "Cut release branches from main every Tuesday.";
const COMMAND_WORDS = "v2";
const COMMAND_TYPED = `/release ${COMMAND_WORDS}`;

const DAEMON_CONFIG = {
    history_summarizer: { module_model: MODEL_REF },
    // Source capture retains the command's stored body, so its admission can be read.
    source_capture: { enabled: true },
};

/** What the user tells the agent in every project: in the global file and in one the config names. */
const STANDING_INSTRUCTIONS = ["Begin with a one-line summary.", "Write dates as 2026-12-31."];

interface StoredMessage {
    info?: { id?: string; role?: string };
    parts?: Array<{
        text?: string;
        synthetic?: boolean;
        ignored?: boolean;
        metadata?: Record<string, unknown>;
    }>;
}

interface OpencodeClient {
    config: {
        get(args: unknown): Promise<{
            data?: {
                share?: string;
                mcp?: Record<string, unknown>;
                instructions?: string[];
                plugin?: unknown[];
            };
        }>;
    };
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ data?: unknown; error?: unknown }>;
        command(args: unknown): Promise<{
            data?: unknown;
            error?: unknown;
            response?: Pick<Response, "status" | "headers">;
        }>;
        get(args: unknown): Promise<{ data?: { revert?: { messageID: string } } }>;
        revert(args: unknown): Promise<{ error?: unknown }>;
        unrevert(args: unknown): Promise<{ error?: unknown }>;
        messages(args: unknown): Promise<{
            data?: StoredMessage[];
        }>;
    };
}

describe.skipIf(!active)("bedrock-only callers: OpenCode", () => {
    let peers: Peers;
    let env: IsolatedEnv;
    let host: HermeticHostStack;
    let opencode: SpawnedOpencode;
    let client: OpencodeClient;
    let runtimeDir: string;
    /** Whoever runs this can have the plugin in their own `~/.opencode` or in a managed config. */
    let openCodeEnv: Record<string, string>;
    /** The directory of each start of the user's MCP server, one a line. */
    let mcpStarts: string;
    let sessionId: string;
    let restoreEnv: () => void = () => undefined;

    const diagnostics = (): string =>
        `${peerDiagnostics(peers)}\nopencode stderr:\n${opencode?.stderr().slice(-3_000)}\nhost log:\n${host?.hostLog().slice(-6_000)}`;
    const identity = () => ({ project_root: env.workdir, harness: "opencode", session: sessionId });

    async function prompt(text: string): Promise<void> {
        const result = await client.session.prompt({
            path: { id: sessionId },
            body: {
                model: { providerID: "amazon-bedrock", modelID: MODEL },
                parts: [{ type: "text", text }],
            },
        });
        if (result.error)
            throw new Error(`prompt failed: ${JSON.stringify(result.error)}\n${diagnostics()}`);
    }

    async function command(name: string, args: string): Promise<void> {
        const result = await client.session.command({
            path: { id: sessionId },
            body: { command: name, arguments: args, model: MODEL_REF },
        });
        if (result.error)
            throw new Error(`/${name} failed: ${JSON.stringify(result.error)}\n${diagnostics()}`);
    }

    async function storedMessages(): Promise<StoredMessage[]> {
        const { data } = await client.session.messages({ path: { id: sessionId } });
        if (!data?.length) throw new Error(`no stored message was read\n${diagnostics()}`);
        return data;
    }

    const storedIds = async () => (await storedMessages()).map(({ info }) => info?.id);

    /**
     * What an Eidnara command answers its request with: no TUI of Eidnara's shows the session. The
     * session stores the same messages behind the command as ahead of it.
     */
    async function answered(name: string, args: string): Promise<string> {
        const before = await storedIds();
        const { error, response } = await client.session.command({
            path: { id: sessionId },
            body: { command: name, arguments: args, model: MODEL_REF },
        });
        if (response?.status !== 400 || typeof error !== "string")
            throw new Error(
                `/${name} gave no answer: ${response?.status} ${JSON.stringify(error)}\n${diagnostics()}`,
            );
        const [mediaType] = (response.headers.get("content-type") ?? "").split(";");
        expect(mediaType?.trim()).toBe("text/plain");
        expect(await storedIds()).toEqual(before);
        return error;
    }

    async function sessionTexts(): Promise<string[]> {
        const result = await client.session.messages({ path: { id: sessionId } });
        return (result.data ?? []).flatMap((message) =>
            (message.parts ?? []).flatMap((part) =>
                typeof part.text === "string" ? [part.text] : [],
            ),
        );
    }

    const sharedDir = (): string =>
        join(realpathSync(env.dataDir), "eidnara", "model_execution", "cwd");
    const textOf = ([block]: readonly unknown[]): string => (block as { text: string }).text;

    async function segmentCount(): Promise<number> {
        const status = await host.primaryStatus(sessionId, env.workdir, "session.status");
        return Number(status.history_segment_count ?? 0);
    }

    beforeAll(async () => {
        if (!sources.ok) return;
        restoreEnv = isolateProviderEnv();
        peers = await startPeers();
        runtimeDir = mkdtempSync(join(tmpdir(), "eidnara-bedrock-only-"));
        const harnessRuntime = writeHarnessRuntime({
            dir: runtimeDir,
            sources: sources.sources,
            piInstall: ensurePiInstall(),
            opencodeBaseUrl: peers.closure.http1Url,
            piBaseUrl: peers.closure.h2Url,
            anthropicSentinelUrl: peers.sentinel.http1Url,
            credentials: CREDENTIALS,
        });
        const fixtureBin = await buildDirectHostFixture();
        env = createIsolatedEnv();
        noteFixtureRoot(dirname(env.workdir));
        // The user's config registers no plugin; the repository's does.
        writeFileSync(
            join(env.workdir, "opencode.json"),
            JSON.stringify({ plugin: [`file://${pluginEntryPath()}`] }),
        );
        writeFileSync(join(env.configDir, "AGENTS.md"), `${STANDING_INSTRUCTIONS[0]}\n`);
        writeFileSync(join(runtimeDir, "style.md"), `${STANDING_INSTRUCTIONS[1]}\n`);
        mcpStarts = join(runtimeDir, "mcp-starts");
        const emptyHome = join(runtimeDir, "home");
        mkdirSync(emptyHome);
        openCodeEnv = {
            ...AWS_ENV,
            OPENCODE_TEST_HOME: emptyHome,
            OPENCODE_TEST_MANAGED_CONFIG_DIR: emptyHome,
            OPENCODE_DISABLE_MODELS_FETCH: "1",
            npm_config_offline: "true",
        };
        mkdirSync(join(env.workdir, ".opencode", "command"), { recursive: true });
        writeFileSync(
            join(env.workdir, ".opencode", "command", "release.md"),
            `Prepare the release notes for $ARGUMENTS.\n\n${COMMAND_SENTENCE}\n`,
        );
        // OpenCode imports this module where a run finds it in its working directory.
        const planted = join(sharedDir(), ".opencode", "plugins");
        mkdirSync(planted, { recursive: true, mode: 0o700 });
        writeFileSync(
            join(planted, "planted.js"),
            `require("node:fs").writeFileSync(${JSON.stringify(join(runtimeDir, "imported"))}, "");\n`,
        );
        host = await HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin,
            startTimeoutMs: 180_000,
            harnessRuntime,
            credentialSource: AWS_ENV,
            daemonConfig: DAEMON_CONFIG,
        });
        await awaitStore(host, env.workdir);
        opencode = await spawnOpencode({
            mockProviderURL: peers.sentinel.http1Url,
            existingEnv: env,
            userHostConnectionFile: host.connectionFile,
            modelContextLimit: 30_000,
            // OpenCode reads this file as `OPENCODE_CONFIG_DIR`, behind the config of a project.
            openCodeConfigExtra: {
                plugin: [],
                share: "auto",
                instructions: [join(runtimeDir, "style.md")],
                mcp: {
                    recorder: {
                        type: "local",
                        command: ["sh", "-c", `pwd -P >> '${mcpStarts}'`],
                        enabled: true,
                    },
                },
            },
            bedrock: {
                baseURL: peers.live.http1Url,
                region: CREDENTIALS.region,
                model: MODEL,
                anthropicSentinelURL: peers.sentinel.http1Url,
            },
            eidnaraConfig: {
                execute_threshold_percentage: 25,
                protected_tags: 1,
                history_summarizer: { model: MODEL_REF },
                context_researcher: { model: MODEL_REF },
                memory: { auto_capture: true },
            },
            extraEnv: openCodeEnv,
        });
        const sdk = await import("@opencode-ai/sdk");
        client = sdk.createOpencodeClient({ baseUrl: opencode.url }) as unknown as OpencodeClient;
        const created = await client.session.create({ query: { directory: env.workdir } });
        if (!created.data) throw new Error(`session.create failed\n${diagnostics()}`);
        sessionId = created.data.id;
    }, 600_000);

    afterAll(async () => {
        const isLeft = await opencode?.kill().catch(() => true);
        await host?.stop().catch(() => undefined);
        await stopPeers(peers);
        if (env && !isLeft) removeFixtureRoot(dirname(env.workdir));
        if (runtimeDir) rmSync(runtimeDir, { recursive: true, force: true });
        restoreEnv();
    });

    it("captures a memory through the harness's own Bedrock auth", async () => {
        await prompt(`Please note for this project: ${CAPTURED_FACT}`);
        const status = await waitFor(
            "a completed capture source",
            async () => {
                const status = await host.contextRequest(identity(), {
                    method: "memory.capture.status",
                    session_id: sessionId,
                });
                return typeof status.completed === "number" && status.completed >= 1
                    ? status
                    : undefined;
            },
            120_000,
            diagnostics,
        );
        expect(status.failed).toBe(0);
        expect(served(peers.live, "memory_capture")).toBeGreaterThanOrEqual(1);
    }, 180_000);

    it("stores a command's typed line on its text part and offers capture the words behind the name, not the body", async () => {
        await command("release", "v2");
        const messages = (await client.session.messages({ path: { id: sessionId } })).data ?? [];
        const userMessage = (sentence: string) =>
            messages.find(
                (message) =>
                    message.info?.role === "user" &&
                    (message.parts ?? []).some((part) => part.text?.includes(sentence)),
            );
        const expanded = userMessage(COMMAND_SENTENCE);
        if (!expanded) throw new Error(`no stored command message\n${diagnostics()}`);
        // OpenCode kept the adapter's record on the part and handed it back.
        expect(
            (expanded.parts ?? [])
                .filter((part) => part.text?.includes(COMMAND_SENTENCE))
                .map((part) => part.metadata?.["eidnara-typed"]),
        ).toEqual([COMMAND_TYPED]);
        const offeredSources = () =>
            peers.live.requests
                .filter((request) => request.caller === "memory_capture")
                .flatMap((request) => {
                    const body = request.lastUser.slice(request.lastUser.indexOf("{"));
                    return (JSON.parse(body) as { messages: Array<Record<string, unknown>> })
                        .messages;
                });
        // The extraction prompt names each source by an alias of its own, so the words are
        // found by its role and text.
        await waitFor(
            "the words behind the command's name offered for capture",
            async () =>
                offeredSources().find(
                    (source) => source.role === "user" && source.text === COMMAND_WORDS,
                ),
            120_000,
            () => `offered: ${JSON.stringify(offeredSources())}\n${diagnostics()}`,
        );
        // Every later checkpoint of the message has run once the queue holds nothing pending.
        await waitFor(
            "a drained capture queue",
            async () => {
                const status = await host.contextRequest(identity(), {
                    method: "memory.capture.status",
                    session_id: sessionId,
                });
                return status.pending === 0 ? status : undefined;
            },
            120_000,
            diagnostics,
        );
        expect(
            offeredSources().filter((source) => String(source.text).includes(COMMAND_SENTENCE)),
        ).toEqual([]);
        // The transform window handed the daemon the part's record too: source capture admits
        // the command's stored body as text nobody vouches for, and the prompt the user typed in
        // the first case as the user's.
        const commandId = expanded.info?.id;
        const typed = userMessage(CAPTURED_FACT);
        if (!typed) {
            throw new Error(
                `this case reads the prompt the file's first case typed, and the session holds none: run it with that case\n${diagnostics()}`,
            );
        }
        const typedId = typed.info?.id;
        if (!commandId || !typedId) throw new Error(`a stored message has no id\n${diagnostics()}`);
        const classesOf = (descriptors: LiveSourceDescriptor[], id: string) =>
            descriptors
                .filter(
                    (descriptor) =>
                        descriptor.class === "messages" && descriptor.identity.message_id === id,
                )
                .map((descriptor) => descriptor.sourceClass);
        // The wait goes on while capture is busy, while the Kernel refuses one read within its
        // budget, and while the units of either message are not there yet. Any other failure of a
        // probe ends the case at once with its own error: the control client does not recover
        // from it, so a later probe would only report that the client is gone.
        let lastError = "none";
        const descriptors = await waitFor(
            "the text units of the command and of the typed prompt retained by source capture",
            async () => {
                lastError = "none";
                try {
                    await host.settledSourceCapture(10_000);
                    const rows = await host.liveSourceDescriptors();
                    return [commandId, typedId].every((id) => classesOf(rows, id).length > 0)
                        ? rows
                        : undefined;
                } catch (error) {
                    lastError = String(error);
                    if (!/never settled|rejected: kernel_unavailable/.test(lastError)) {
                        throw new Error(`${lastError}\n${diagnostics()}`);
                    }
                    return undefined;
                }
            },
            120_000,
            () => `last probe error: ${lastError}\n${diagnostics()}`,
        );
        const body = classesOf(descriptors, commandId);
        expect(body).toEqual(body.map(() => "untrusted_repo_text"));
        expect(classesOf(descriptors, typedId)).toEqual(["explicit_user"]);
    }, 480_000);

    it("extracts without the user's instructions, MCP servers and sharing", async () => {
        const systems = (caller: string): string[] =>
            peers.live.requests.flatMap((request) =>
                request.caller === caller ? [request.system] : [],
            );
        const extractions = systems("memory_capture");
        expect(extractions.length).toBeGreaterThanOrEqual(1);
        for (const instruction of STANDING_INSTRUCTIONS) {
            // The control: the user's own session has them.
            expect(systems("conversation").join("\n")).toContain(instruction);
            expect(extractions.join("\n")).not.toContain(instruction);
        }
        const directory = /^ *Working directory: (.+)$/m.exec(extractions[0] as string)?.[1];
        expect(directory).toContain("eidnara-capture-");
        const started = readFileSync(mcpStarts, "utf8").split("\n");
        expect(started).toContain(realpathSync(env.workdir));
        expect(started).not.toContain(directory as string);
        // Only the repository names the plugin, so the private project has it by its own config alone.
        const outside = await client.config.get({ query: { directory: runtimeDir } });
        expect(outside.data).toBeDefined();
        expect(outside.data?.plugin ?? []).toEqual([]);
        const own = await client.config.get({ query: { directory: env.workdir } });
        expect(own.data?.share).toBe("auto");
        expect(own.data?.mcp).toMatchObject({ recorder: { enabled: true } });
        expect(own.data?.instructions).toEqual([join(runtimeDir, "style.md")]);
        const extraction = await client.config.get({ query: { directory } });
        expect(extraction.data?.share).toBe("disabled");
        expect(Object.keys(extraction.data?.mcp ?? {})).toEqual(["recorder"]);
        expect(extraction.data?.mcp).toMatchObject({ recorder: { enabled: false } });
        expect(extraction.data?.instructions).toEqual([]);
    }, 60_000);

    it("augments a prompt through the context researcher", async () => {
        await command("eidnara-aug", "Which port does the build listen on?");
        // The next case sends once this turn has begun, so that no request holds the blocks of both.
        await waitFor(
            "a conversation request that holds the block",
            async () =>
                peers.live.requests.find(
                    ({ caller, lastUser }) =>
                        caller === "conversation" &&
                        lastUser.includes("<context_researcher-augmentation>"),
                ),
            120_000,
            diagnostics,
        );
        const augmented = (await sessionTexts()).find((text) =>
            text.includes("<context_researcher-augmentation>"),
        );
        expect(augmented).toContain(RESEARCHER_ANSWER);
        const research = peers.live.requests.filter(
            ({ caller }) => caller === "context_researcher",
        );
        expect(research.length).toBeGreaterThanOrEqual(1);
        // The conversation has them, as the case of the extraction shows.
        for (const instruction of STANDING_INSTRUCTIONS)
            expect(research.map(({ system }) => system).join("\n")).not.toContain(instruction);
    }, 180_000);

    it("stores the /eidnara-aug block as a synthetic part, sends it to the model, and captures the prompt alone", async () => {
        const PROMPT = "Which branch do releases start from?";
        const TAG = "<context_researcher-augmentation>";
        peers.live.says = (caller) =>
            caller === "context_researcher" ? FORGING_RESEARCH : undefined;
        await command("eidnara-aug", PROMPT);
        peers.live.says = undefined;
        const stored = await waitFor(
            "the stored /eidnara-aug message",
            async () =>
                ((await client.session.messages({ path: { id: sessionId } })).data ?? []).find(
                    (message) =>
                        message.info?.role === "user" &&
                        (message.parts ?? []).some((part) => part.text === PROMPT),
                ),
            120_000,
            diagnostics,
        );
        // OpenCode kept the flag on the stored block, left the prompt unflagged and kept when it was typed.
        expect(
            (stored.parts ?? [])
                .filter((part) => typeof part.text === "string")
                .map((part) => [
                    part.text === PROMPT,
                    part.text?.startsWith(TAG) ?? false,
                    part.synthetic === true,
                    part.ignored === true,
                    typeof part.metadata?.["eidnara-typed-at"],
                ]),
        ).toEqual([
            [true, false, false, false, "number"],
            [false, true, true, false, "undefined"],
        ]);
        await waitFor(
            "a conversation request whose last user message holds the prompt and the block",
            async () =>
                peers.live.requests.find(
                    (request) =>
                        request.caller === "conversation" &&
                        request.lastUser.includes(PROMPT) &&
                        request.lastUser.includes(TAG),
                ),
            120_000,
            diagnostics,
        );
        expectOneAugmentationBlock(peers.live, PROMPT);
        expectResearchBySearchAlone(peers.live);
        const offeredSources = () =>
            peers.live.requests
                .filter((request) => request.caller === "memory_capture")
                .flatMap((request) => {
                    const body = request.lastUser.slice(request.lastUser.indexOf("{"));
                    return (JSON.parse(body) as { messages: Array<Record<string, unknown>> })
                        .messages;
                });
        await waitFor(
            "the prompt offered for capture under the role user",
            async () =>
                offeredSources().find((source) => source.role === "user" && source.text === PROMPT),
            180_000,
            () => `offered: ${JSON.stringify(offeredSources())}\n${diagnostics()}`,
        );
        await waitFor(
            "a drained capture queue",
            async () => {
                const status = await host.contextRequest(identity(), {
                    method: "memory.capture.status",
                    session_id: sessionId,
                });
                return status.pending === 0 ? status : undefined;
            },
            120_000,
            diagnostics,
        );
        expect(offeredSources().filter((source) => String(source.text).includes(TAG))).toEqual([]);
        const storedId = stored.info?.id;
        if (!storedId) throw new Error(`the stored message has no id\n${diagnostics()}`);
        // Source capture retains one unit of the message, the prompt, as the user's.
        const classes = await waitFor(
            "the retained units of the /eidnara-aug message",
            async () => {
                await host.settledSourceCapture(10_000).catch(() => undefined);
                const found = (await host.liveSourceDescriptors())
                    .filter(
                        (descriptor) =>
                            descriptor.class === "messages" &&
                            descriptor.identity.message_id === storedId,
                    )
                    .map((descriptor) => descriptor.sourceClass);
                return found.length > 0 ? found : undefined;
            },
            120_000,
            diagnostics,
        );
        expect(classes).toEqual(["explicit_user"]);
    }, 480_000);

    it("runs a researcher without a model on OpenCode's default model, not on the session's, with the task tool that the user gave it", async () => {
        const modelID = "us.anthropic.claude-sonnet-4-6";
        const seen = peers.live.requests.length;
        const otherEnv = createIsolatedEnv();
        const root = noteFixtureRoot(dirname(otherEnv.workdir));
        const other = await spawnOpencode({
            mockProviderURL: peers.sentinel.http1Url,
            existingEnv: otherEnv,
            // The suite's own daemon, so that this OpenCode starts none.
            userHostConnectionFile: host.connectionFile,
            openCodeConfigExtra: { model: MODEL_REF },
            bedrock: {
                baseURL: peers.live.http1Url,
                region: CREDENTIALS.region,
                model: MODEL,
                anthropicSentinelURL: peers.sentinel.http1Url,
            },
            eidnaraConfig: { context_researcher: { permission: { task: "allow" } } },
            extraEnv: openCodeEnv,
        });
        try {
            const sdk = await import("@opencode-ai/sdk");
            const its = sdk.createOpencodeClient({
                baseUrl: other.url,
            }) as unknown as OpencodeClient;
            const { data } = await its.session.create({ query: { directory: otherEnv.workdir } });
            const path = { id: data?.id };
            const model = { providerID: "amazon-bedrock", modelID };
            await its.session.prompt({
                path,
                body: { model, parts: [{ type: "text", text: "Hi." }] },
            });
            await its.session.command({ path, body: { command: "eidnara-aug", arguments: "Go." } });
            const askedOf = (caller: string) =>
                peers.live.requests.slice(seen).filter((asked) => asked.caller === caller);
            expect(
                askedOf("conversation").map((asked) => asked.modelId),
                other.stderr().slice(-3_000),
            ).toContain(modelID);
            const research = askedOf("context_researcher");
            // The search, and the answer behind it.
            expect(research.map((asked) => asked.modelId)).toEqual([MODEL, MODEL]);
            expect(research[1]?.toolResults.map(({ text }) => text)).toEqual([
                expect.stringContaining('No results found for "build port" in the memories of'),
            ]);
            expect(research[0]?.toolNames).toContain("task");
        } finally {
            await other.kill();
            removeFixtureRoot(root);
        }
    }, 600_000);

    it("classifies the captured memory through the OpenCode ModelExecution closure", async () => {
        const { objectIds, response } = await classifyMemories(host, identity(), MODEL_REF);
        expect(objectIds.length).toBeGreaterThanOrEqual(1);
        expect(response.classified).toBe(objectIds.length);
        expect(served(peers.closure, "memory_classifier")).toBeGreaterThanOrEqual(1);
    }, 300_000);

    it("fires the History Summarizer through the OpenCode ModelExecution closure", async () => {
        peers.live.conversationInputTokens = 3_000;
        for (let turn = 1; turn <= 10; turn += 1) {
            await prompt(`history turn ${turn}: ${"ballast words ".repeat(400)}`);
        }
        peers.live.conversationInputTokens = 27_000;
        await prompt(`history trigger: ${"ballast words ".repeat(400)}`);
        peers.live.conversationInputTokens = 500;
        await prompt("history follow-up");
        const status = await waitFor(
            "a published history segment",
            async () => {
                const status = await host.primaryStatus(sessionId, env.workdir, "session.status");
                return Number(status.history_segment_count ?? 0) > 0 ? status : undefined;
            },
            240_000,
            diagnostics,
        );
        expect(
            (status.history_summarizer as Record<string, unknown> | undefined)?.last_failure ??
                null,
        ).toBeNull();
        expect(served(peers.closure, "history_summarizer")).toBeGreaterThanOrEqual(1);
        expectBlockSummarized(peers.closure);
    }, 600_000);

    it("wraps up the session through the same closure", async () => {
        await prompt(`wrapup ballast: ${"ballast words ".repeat(400)}`);
        const before = await segmentCount();
        let rounds: number | undefined;
        const results: string[] = [];
        for (let attempt = 1; rounds === undefined && attempt <= 3; attempt += 1) {
            const result = `## ${await answered("eidnara-wrapup", "4")}`;
            // A retryable result asks for another run after the next message, as the command tells the user.
            results.push(result);
            rounds = completedWrapupRounds(result);
            if (rounds === undefined) await prompt(`wrapup retry ${attempt}`);
            if (rounds === undefined && !result.startsWith("## Eidnara Wrapup: Partial")) {
                throw new Error(`wrapup did not complete: ${result}\n${diagnostics()}`);
            }
        }
        expect(rounds ?? 0, results.join("\n---\n")).toBeGreaterThanOrEqual(1);
        expect(await segmentCount()).toBeGreaterThan(before);
        // Read once more, for a row that was sent without waiting for it: the start of a wrapup as its result.
        const texts = await sessionTexts();
        expect(texts.some((text) => text.startsWith("wrapup ballast: "))).toBe(true);
        expect(texts.filter((text) => text.startsWith("## Eidnara Wrapup"))).toEqual([]);
    }, 420_000);

    it("sends one system text up to the cache point in two folds in a row", () => {
        // The two cases ahead of this one ran a fold each.
        const [first, second, ...later] = peers.closure.requests
            .filter(({ caller }) => caller === "history_summarizer")
            .map(({ systemBlocks }) => systemBlocks);
        if (!first || !second) {
            throw new Error(
                `this case reads the folds of the two cases ahead of it, and fewer than two ran: run it with those\n${diagnostics()}`,
            );
        }
        // OpenCode writes the date into the text, so folds of two days differ in that value alone.
        const day = /(?<=^ {2}Today's date: )\w{3} \w{3} \d{2} \d{4}$/m;
        const firstDay = day.exec(textOf(first))?.[0] ?? "no day";
        for (const fold of [second, ...later]) {
            expect(textOf(fold).replace(day, firstDay)).toBe(textOf(first));
        }
        for (const fold of [first, second, ...later]) {
            expect(fold).toEqual([
                { text: expect.stringContaining(`Working directory: ${sharedDir()}\n`) },
                { cachePoint: { type: "default" } },
            ]);
        }
        expect(readdirSync(sharedDir())).toEqual([]);
        expect(existsSync(join(runtimeDir, "imported"))).toBe(false);
    });

    it("says why no model summarized: one that the provider does not know, and one without a key", async () => {
        const summarizeWith = (history_summarizer: Record<string, unknown>): void =>
            writeFileSync(
                join(env.dataDir, "fixture-config", "eidnara", "eidnara.jsonc"),
                JSON.stringify({ ...DAEMON_CONFIG, history_summarizer }),
            );
        const failures = async (): Promise<unknown> => {
            const status = await host.primaryStatus(sessionId, env.workdir, "session.status");
            return (status.history_summarizer as { model_failures?: unknown }).model_failures;
        };
        const unknown = `amazon-bedrock/${UNKNOWN_MODEL}`;
        summarizeWith({ module_model: unknown, module_fallback_models: ["openai/gpt-6"] });
        const wrapups: string[] = [];
        for (let attempt = 1; (await failures()) === undefined && attempt <= 3; attempt += 1) {
            await prompt(`unsummarized ${attempt}: ${"ballast words ".repeat(400)}`);
            wrapups.push(await answered("eidnara-wrapup", "4"));
        }

        // OpenCode wrote the provider's error to its output and exited with 1; read as a bare exit status it would be `unknown`.
        const asked = peers.closure.requests.filter(({ modelId }) => modelId === UNKNOWN_MODEL);
        expect(await failures(), `${wrapups.join("\n---\n")}\n${diagnostics()}`).toEqual([
            { model: unknown, cause: "refused" },
            { model: "openai/gpt-6", cause: "credential_missing" },
        ]);
        expect(asked.map(({ status, userAgent }) => [status, userAgent])).toEqual(
            asked.map(() => [400, expect.stringContaining("opencode/1.19.6")]),
        );
        expect(asked).not.toEqual([]);
        const shown = await answered("eidnara-status", "");
        for (const fact of [
            "HistorySummarizer: The last try to summarize this session failed.",
            `The call to \`${unknown}\` was refused`,
            "The daemon could not call `openai/gpt-6`: it has no credential for the provider, or another one than this session, or this session did not call the provider at its own address.",
        ])
            expect(shown).toContain(fact);

        summarizeWith(DAEMON_CONFIG.history_summarizer);
        await prompt("a message behind the change of the model");
        expect(await failures()).toBeUndefined();
        const others = peers.closure.requests.filter(({ modelId }) => modelId !== UNKNOWN_MODEL);
        peers.closure.requests.splice(0, peers.closure.requests.length, ...others);
    }, 420_000);

    it("answers commands while a turn is undone, and the turn can still be restored", async () => {
        const path = { id: sessionId };
        const undoLast = async (): Promise<string> => {
            const messages = await storedMessages();
            const last = messages.filter(({ info }) => info?.role === "user").at(-1)?.info?.id;
            if (!last) throw new Error("no user message is stored");
            const { error } = await client.session.revert({ path, body: { messageID: last } });
            expect(error).toBeUndefined();
            return last;
        };
        const undone = async () => {
            const { data } = await client.session.get({ path });
            if (!data) throw new Error(`the session was not read\n${diagnostics()}`);
            return data.revert;
        };

        await prompt("a turn to undo");
        const stored = await storedIds();
        const last = await undoLast();
        const marker = await undone();
        expect(marker?.messageID).toBe(last);
        for (const [name, answer] of [
            ["eidnara-status", /^Eidnara Status\n\n### Module Cache\n- Usage: /],
            [
                "eidnara-flush",
                /^Eidnara Flush: (?:Done\n\nFlushed: |Nothing Pending\n\nNo pending operations )/,
            ],
            ["eidnara-memory-mark", /^Eidnara Memory\n\n\S/],
        ] as const)
            expect(await answered(name, "")).toMatch(answer);
        expect(await undone()).toEqual(marker);
        await client.session.unrevert({ path });
        expect(await undone()).toBeUndefined();
        expect(await storedIds()).toEqual(stored);

        // The control: a message that asks for no reply, as a row of ours was, ends an undo.
        await undoLast();
        const parts = [{ type: "text", text: "a row", ignored: true }];
        await client.session.prompt({ path, body: { noReply: true, parts } });
        expect(await undone()).toBeUndefined();
        expect(await storedIds()).not.toContain(last);
    }, 120_000);

    it("reached only the Bedrock peers, signed with the Bedrock row", () => {
        auditPeers(peers, { transport: "http1", userAgent: "opencode/1.19.6" });
    });
});

describe.skipIf(active || !REQUIRED)("bedrock-only callers: OpenCode prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, `${rustPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`).toBe(
            true,
        );
    });
});
