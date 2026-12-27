/**
 * A gateway for the summarizer's provider at the installed packages of a release and the daemon that they start by
 * themselves. `gateway-opencode.test.ts` has the same case at the fixture, which takes the claim of a moved provider by a
 * switch of its own; the built daemon has none.
 *
 * Every process of a case runs behind a proxy of this file. It writes down each host of a model provider that somebody
 * wants to reach, and lets nobody through to it, so no call leaves this machine. All other traffic passes.
 *
 * `EIDNARA_E2E_UPDATE_TO` names the install of the release: the directory in which `npm install` of its tarballs ran.
 * `EIDNARA_E2E_BEFORE_GATEWAY` names one of a release from before the gateway counted, of which `eidnara-2026.12.27` is
 * the last. Its daemon makes the calls that the other cases wait for in vain, so it shows that the proxy sees them. It
 * runs the harnesses that it pins alone, so a tree that pins another Pi has no such control for Pi.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { existsSync, readFileSync, rmSync } from "node:fs";
import { createServer, connect as dial, type Server, type Socket } from "node:net";
import { dirname, join } from "node:path";
import { HostClient } from "@eidnara/opencode/shared/host-client";
import { ballastProse } from "../src/ballast";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
    pinnedOpencodeOnPath,
} from "../src/bedrock-peer/harness-runtime";
import { AWS_ENV, CREDENTIALS, isolateProviderEnv, MODEL_REF } from "../src/bedrock-peer/scenario";
import { BedrockPeer } from "../src/bedrock-peer/server";
import { waitFor } from "../src/harness-primitives";
import { MockProvider, type RequestMatcher } from "../src/mock-provider/server";
import {
    createIsolatedEnv,
    MOCK_MODEL_ID,
    type SpawnedOpencode,
    spawnOpencode,
} from "../src/opencode-runner/spawn";
import { PiTestHarness } from "../src/pi-harness";
import { childEnv, createPiIsolatedEnv, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { missingPayloadFiles, PayloadHost } from "../src/rust-runner/payload-host";
import { git } from "../src/source-corpus/materialize";

const RELEASE = process.env.EIDNARA_E2E_UPDATE_TO;
const BEFORE = process.env.EIDNARA_E2E_BEFORE_GATEWAY;

const CONVERSATION = `mock-anthropic/${MOCK_MODEL_ID}`;
/** Pi's runner calls Anthropic at the mock by `baseUrl` in models.json, so the mock is the gateway there. */
const PI_SUMMARIZER = "anthropic/claude-haiku-4-5";
const WINDOW = 32_000;
const MAX_TURNS = 40;
const CASE_MS = 900_000;
/** A first start copies the payload and opens new stores. */
const FIRST_START_MS = 300_000;
const RULE = "Use port 4321 for the staging deploys of this project.";

const PROVIDER_HOSTS =
    /(?:^|\.)(?:anthropic\.com|openai\.com|chatgpt\.com|googleapis\.com|amazonaws\.com(?:\.cn)?|api\.aws)$/;

/** The proxy that all processes of a case are given. */
class ProviderWatch {
    /** `host:port` of each provider's own that was asked for, in order. */
    readonly providers: string[] = [];
    /** The other hosts, for a red's text. */
    readonly others = new Set<string>();
    private readonly sockets = new Set<Socket>();
    private readonly server: Server = createServer((socket) => this.serve(socket));

    async start(): Promise<void> {
        await new Promise<void>((resolve, reject) => {
            this.server.once("error", reject);
            this.server.listen(0, "127.0.0.1", resolve);
        });
    }

    get env(): Record<string, string> {
        const address = this.server.address();
        if (address === null || typeof address === "string") throw new Error("the proxy is closed");
        const at = `http://127.0.0.1:${address.port}`;
        const direct = "127.0.0.1,localhost,::1";
        return { HTTPS_PROXY: at, https_proxy: at, NO_PROXY: direct, no_proxy: direct };
    }

    async stop(): Promise<void> {
        for (const socket of this.sockets) socket.destroy();
        await new Promise<void>((resolve) => this.server.close(() => resolve()));
    }

    private keep(socket: Socket): void {
        this.sockets.add(socket);
        socket.on("error", () => socket.destroy());
        socket.once("close", () => this.sockets.delete(socket));
    }

    private serve(client: Socket): void {
        this.keep(client);
        let head = Buffer.alloc(0);
        const read = (chunk: Buffer): void => {
            head = Buffer.concat([head, chunk]);
            const end = head.indexOf("\r\n\r\n");
            if (end < 0) return;
            client.off("data", read);
            const target = /^CONNECT (\S+):(\d+) /.exec(head.toString("latin1"));
            const host = target?.[1]?.toLowerCase() ?? "";
            const isProvider = PROVIDER_HOSTS.test(host);
            if (isProvider) this.providers.push(`${host}:${target?.[2]}`);
            else this.others.add(host || head.toString("latin1").split("\r\n", 1)[0] || "?");
            if (isProvider || target === null) {
                client.end("HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n");
                return;
            }
            const upstream = dial(Number(target[2]), host, () => {
                client.write("HTTP/1.1 200 Connection Established\r\n\r\n");
                upstream.write(head.subarray(end + 4));
                upstream.pipe(client);
                client.pipe(upstream);
            });
            this.keep(upstream);
            upstream.once("close", () => client.destroy());
            client.once("close", () => upstream.destroy());
        };
        client.on("data", read);
    }
}

interface Install {
    openCodeDir: string;
    piDir: string;
    payloadDir: string;
}

function installAt(directory: string): Install {
    const scope = [join(directory, "node_modules"), directory]
        .map((root) => join(root, "@eidnara"))
        .find((path) => existsSync(join(path, "opencode")));
    if (scope === undefined) throw new Error(`no @eidnara/opencode is installed in ${directory}`);
    const payloadDir = join(scope, "host-linux-x64-gnu");
    expect(missingPayloadFiles(payloadDir), payloadDir).toEqual([]);
    return { openCodeDir: join(scope, "opencode"), piDir: join(scope, "pi"), payloadDir };
}

/** The size of what the harness sends is what the session has used of its window. */
const answerBySize: RequestMatcher = ({ system, tools, messages }) => {
    const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
    return { text: "ok", usage: { input_tokens: Math.ceil(bytes / 4), output_tokens: 10 } };
};

interface Session {
    readonly proxy: ProviderWatch;
    /** The gateway's `host:port`, as a text for the user names it. */
    readonly place: string;
    prompt(text: string): Promise<void>;
    /** Sends prompts until `isDone` holds, and waits for it behind the last one. */
    talk(what: string, isDone: () => boolean | Promise<boolean>): Promise<void>;
    /** Asks the daemon on a route of this file's own. It speaks the wire of this tree, so ask no other release. */
    ask(method: "session.status" | "memory.capture.status"): Promise<Record<string, unknown>>;
    /** What `/eidnara-status` answers in the harness. The last call in Pi ends the session's process. */
    status(): Promise<string>;
    /** Model requests at the gateway that are not the conversation's. `undefined` where the two cannot be told apart. */
    besideTheConversation(): number | undefined;
    diagnostics(): string;
}

/** What the two harnesses share: the data root, the daemon that the harness starts there, and how to ask it. */
class Root {
    readonly env = createIsolatedEnv();
    readonly host: PayloadHost;
    /** Why the daemon last gave `ask` no answer, as while it opens its stores. */
    private refused = "";

    constructor(install: Install) {
        this.host = PayloadHost.startedByHarness(this.env.dataDir, install.payloadDir);
        git(this.env.workdir, ["init", "-q"]);
    }

    /** The daemon is stopped by its own release's launcher. One that does not confirm it keeps the root and fails. */
    async end(): Promise<void> {
        await this.host.stop();
        rmSync(dirname(this.env.dataDir), { recursive: true, force: true });
    }

    async ask(
        harness: "opencode" | "pi",
        session: string,
        method: string,
    ): Promise<Record<string, unknown>> {
        const identity = { project_root: this.env.workdir, harness, session };
        const { connectionFile } = this.host;
        const client = await HostClient.connect({
            connectionFile,
            identity,
            targetKind: "tool_provider",
        });
        try {
            const target = { kind: "tool_provider", module_id: "context" } as const;
            const route = await client.routeOpen(target, identity);
            const answer = await client.request(route, { method, session_id: session });
            await client.closeRoute(route).catch(() => undefined);
            this.refused = "";
            return answer as Record<string, unknown>;
        } catch (error) {
            this.refused = `${method}: ${String(error)}`;
            throw error;
        } finally {
            await client.closeAsync().catch(() => undefined);
        }
    }

    log(): string {
        return `asked last and refused: ${this.refused}\nthe daemon's log:\n${this.host.hostLog()}`;
    }

    /** The first message starts the daemon, and nothing else does. */
    async startWith(
        prompt: (text: string) => Promise<void>,
        diagnostics: () => string,
    ): Promise<void> {
        await prompt("Good morning.");
        await waitFor(
            "the daemon's connection file",
            () => existsSync(this.host.connectionFile) || undefined,
            FIRST_START_MS,
            diagnostics,
        );
    }
}

function talkOf(
    prompt: (text: string) => Promise<void>,
    diagnostics: () => string,
): Session["talk"] {
    return async (what, isDone) => {
        for (let turn = 1; turn <= MAX_TURNS; turn += 1) {
            await prompt(`Fact ${turn}: ${ballastProse(1_000)}`);
            // The daemon's runs go on beside the turns, and the mock answers at once.
            await Bun.sleep(500);
            if (await isDone()) return;
        }
        await waitFor(what, async () => (await isDone()) || undefined, 120_000, diagnostics);
    };
}

const logEnd = (file: string): string =>
    existsSync(file) ? readFileSync(file, "utf8").slice(-6_000) : "";

const proxied = (proxy: ProviderWatch): string =>
    `providers asked for: ${JSON.stringify(proxy.providers)}\nother hosts: ${JSON.stringify([...proxy.others])}`;

/**
 * A session of the real OpenCode with the user's AWS keys, whose summarizer is a Bedrock model. The conversation runs on
 * another provider. With `isMoved` the user's configuration has a `baseURL` for Bedrock.
 */
async function withOpenCode(
    install: Install,
    { isMoved }: { isMoved: boolean },
    body: (session: Session) => Promise<void>,
): Promise<void> {
    const proxy = new ProviderWatch();
    const mock = new MockProvider();
    const gateway = new BedrockPeer(CREDENTIALS);
    const root = new Root(install);
    const log = join(root.env.cacheDir, "eidnara-e2e.log");
    let opencode: SpawnedOpencode | undefined;
    const diagnostics = (): string =>
        `${proxied(proxy)}\ngateway: ${JSON.stringify(gateway.callers())}\nopencode stderr:\n${opencode?.stderr().slice(-3_000)}\nthe plugin's log:\n${logEnd(log)}\n${root.log()}`;
    try {
        await proxy.start();
        await gateway.start();
        const { baseURL } = await mock.start();
        mock.addMatcher(answerBySize);
        const moved = {
            "amazon-bedrock": {
                options: { baseURL: gateway.http1Url, region: CREDENTIALS.region },
            },
        };
        opencode = await spawnOpencode({
            mockProviderURL: baseURL,
            existingEnv: root.env,
            pluginEntry: install.openCodeDir,
            provisionHost: false,
            modelContextLimit: WINDOW,
            openCodeConfigExtra: {
                small_model: CONVERSATION,
                ...(isMoved ? { provider: moved } : {}),
            },
            eidnaraConfig: {
                execute_threshold_percentage: 65,
                history_summarizer: { model: MODEL_REF },
                // At Bedrock's own address OpenCode itself would read the messages there.
                memory: { auto_capture: isMoved },
            },
            extraEnv: { ...AWS_ENV, ...proxy.env, EIDNARA_LOG_PATH: log },
        });
        const sdk = await import("@opencode-ai/sdk");
        const client = sdk.createOpencodeClient({ baseUrl: opencode.url });
        const created = await client.session.create({ query: { directory: root.env.workdir } });
        if (!created.data) throw new Error(`session.create failed\n${diagnostics()}`);
        const { id } = created.data;
        const prompt = async (text: string): Promise<void> => {
            const { error } = await client.session.prompt({
                path: { id },
                body: {
                    model: { providerID: "mock-anthropic", modelID: MOCK_MODEL_ID },
                    parts: [{ type: "text", text }],
                },
            });
            if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${diagnostics()}`);
        };
        await root.startWith(prompt, diagnostics);
        await body({
            proxy,
            place: new URL(gateway.http1Url).host,
            prompt,
            talk: talkOf(prompt, diagnostics),
            ask: (method) => root.ask("opencode", id, method),
            async status() {
                // No terminal of Eidnara's shows the session, so the command's request has the answer.
                const { error } = await client.session.command({
                    path: { id },
                    body: { command: "eidnara-status", arguments: "", model: CONVERSATION },
                });
                if (typeof error !== "string")
                    throw new Error(`no status: ${JSON.stringify(error)}\n${diagnostics()}`);
                return error;
            },
            besideTheConversation: () => gateway.requests.length,
            diagnostics,
        });
    } finally {
        await opencode?.kill().catch(() => undefined);
        await mock.stop().catch(() => undefined);
        await gateway.stop().catch(() => undefined);
        await root.end().finally(() => proxy.stop());
    }
}

/** Runs `start` with `values` in this process's environment, which Pi's runner copies into its child. */
async function withVariables<T>(
    values: Record<string, string>,
    start: () => Promise<T>,
): Promise<T> {
    const saved = Object.keys(values).map((name) => [name, process.env[name]] as const);
    Object.assign(process.env, values);
    try {
        return await start();
    } finally {
        for (const [name, value] of saved) {
            if (value === undefined) delete process.env[name];
            else process.env[name] = value;
        }
    }
}

/** The newest text that `/eidnara-status` left in the session's file. */
function statusEntry(sessionFile: string): string | undefined {
    const texts = readFileSync(sessionFile, "utf8")
        .split("\n")
        .filter((line) => line.includes("Eidnara Status"))
        .map((line) => (JSON.parse(line) as { data?: { text?: unknown } }).data?.text)
        .filter((text) => typeof text === "string");
    return texts.at(-1);
}

/** A session of the real Pi whose summarizer is of the provider that its models.json calls at the mock. */
async function withPi(
    install: Install,
    command: string,
    body: (session: Session) => Promise<void>,
): Promise<void> {
    const proxy = new ProviderWatch();
    const root = new Root(install);
    const own = createPiIsolatedEnv();
    const { dataDir, workdir } = root.env;
    const env: PiIsolatedEnv = { ...own, dataDir, workdir, pluginDir: install.piDir };
    const log = join(env.baseDir, "eidnara.log");
    let pi: PiTestHarness | undefined;
    const diagnostics = (): string =>
        `${proxied(proxy)}\nthe plugin's log:\n${logEnd(log)}\n${root.log()}`;
    try {
        await proxy.start();
        const harness = await withVariables(proxy.env, () =>
            PiTestHarness.create({
                env,
                command,
                modelContextLimit: WINDOW,
                eidnaraConfig: {
                    execute_threshold_percentage: 65,
                    history_summarizer: { model: PI_SUMMARIZER },
                    memory: {
                        enabled: true,
                        auto_capture: true,
                        auto_search: { enabled: false },
                        git_commit_indexing: { enabled: false },
                    },
                },
            }),
        );
        pi = harness;
        harness.mock.addMatcher(answerBySize);
        const { sessionId, sessionFile } = await harness.getState();
        if (typeof sessionId !== "string" || typeof sessionFile !== "string")
            throw new Error(`Pi began no session\n${diagnostics()}`);
        const models = JSON.parse(readFileSync(join(env.agentDir, "models.json"), "utf8")) as {
            providers: { anthropic: { baseUrl: string } };
        };
        const prompt = async (text: string): Promise<void> => {
            const { assistantText } = await harness.sendPrompt(text);
            if (assistantText !== "ok")
                throw new Error(`Pi answered ${JSON.stringify(assistantText)}\n${diagnostics()}`);
        };
        await root.startWith(prompt, diagnostics);
        await body({
            proxy,
            place: new URL(models.providers.anthropic.baseUrl).host,
            prompt,
            talk: talkOf(prompt, diagnostics),
            ask: (method) => root.ask("pi", sessionId, method),
            async status() {
                // RPC mode shows no dialog. Print mode writes the text into the session, which one process may have open.
                await harness.dispose();
                const child = spawn(
                    "node",
                    [
                        command,
                        "--no-skills",
                        "--no-prompt-templates",
                        "--no-themes",
                        "--model",
                        PI_SUMMARIZER,
                        "--api-key",
                        "test-key-not-real",
                        "--session",
                        sessionFile,
                        "-p",
                        "/eidnara-status",
                    ],
                    {
                        cwd: workdir,
                        env: { ...childEnv(env, { command }), ...proxy.env },
                        stdio: ["ignore", "pipe", "pipe"],
                    },
                );
                let output = "";
                for (const stream of [child.stdout, child.stderr])
                    stream.on("data", (chunk) => {
                        output += String(chunk);
                    });
                const timer = setTimeout(() => child.kill("SIGKILL"), 90_000);
                await new Promise<void>((resolve) => child.once("close", () => resolve()));
                clearTimeout(timer);
                const text = statusEntry(sessionFile);
                if (text === undefined)
                    throw new Error(
                        `no status, exit ${child.exitCode}:\n${output}\n${diagnostics()}`,
                    );
                return text;
            },
            besideTheConversation: () => undefined,
            diagnostics,
        });
    } finally {
        await pi?.dispose().catch(() => undefined);
        await root.end().finally(() => proxy.stop());
        rmSync(own.baseDir, { recursive: true, force: true });
    }
}

/** Nothing of the session leaves for the provider's own address, nothing typed waits for memory, and the user reads why. */
async function expectNothingPassesTheGateway(session: Session, provider: string): Promise<void> {
    const { proxy, diagnostics } = session;
    await session.prompt(RULE);
    // The daemon was due to fold the session and did not: it has noted the model as one that gave no summary.
    await session.talk("a summary that the daemon did not make", async () => {
        const status = await session.ask("session.status").catch(() => undefined);
        const summarizer = status?.history_summarizer as { model_failures?: unknown[] } | undefined;
        return (summarizer?.model_failures?.length ?? 0) > 0;
    });
    await session.prompt("One more, behind the refused summary.");
    // Capture offers a message once the turn is over.
    await Bun.sleep(3_000);

    const { history_segment_count } = await session.ask("session.status");
    expect(Number(history_segment_count ?? 0), diagnostics()).toBe(0);
    const capture = await session.ask("memory.capture.status");
    const none = { pending: 0, prepared: 0, completed: 0, failed: 0 };
    expect(capture, diagnostics()).toMatchObject(none);
    expect(session.besideTheConversation() ?? 0, diagnostics()).toBe(0);

    const text = await session.status();
    const told = `configuration sends the calls to ${provider} to ${session.place}`;
    expect(text, diagnostics()).toContain(told);
    expect(text).toMatch(/name a summarizer model of a provider that you call at its own address/i);
    // Asked last, so it holds for all of the above, the status included.
    expect(proxy.providers, diagnostics()).toEqual([]);
}

describe.skipIf(!RELEASE)("a gateway at the installed release", () => {
    let release: Install;
    let piCommand: string;
    let restoreEnv: (() => void) | undefined;

    beforeAll(() => {
        for (const pinned of [pinnedOpencodeOnPath(), pinnedNodeOnPath()])
            expect(pinned.ok ? "pinned" : pinned.reason).toBe("pinned");
        release = installAt(RELEASE as string);
        piCommand = piClosureEntrypoint(ensurePiInstall());
        restoreEnv = isolateProviderEnv();
    }, CASE_MS);

    afterAll(() => restoreEnv?.());

    // The first control: this daemon calls Bedrock for a session that calls it at its own address, and the proxy sees it.
    it(
        "is needed for nothing where OpenCode calls the provider at its own address",
        () =>
            withOpenCode(release, { isMoved: false }, async (session) => {
                const own = `bedrock-runtime.${CREDENTIALS.region}.amazonaws.com:443`;
                await session.talk("the daemon's call to Bedrock", () =>
                    session.proxy.providers.includes(own),
                );
                expect(await session.status()).not.toContain("sends the calls to");
            }),
        CASE_MS,
    );

    it(
        "keeps an OpenCode session from the provider's own address, and the user reads why",
        () =>
            withOpenCode(release, { isMoved: true }, (session) =>
                expectNothingPassesTheGateway(session, "amazon-bedrock"),
            ),
        CASE_MS,
    );

    it(
        "keeps a Pi session with a baseUrl in models.json from it, and the user reads why",
        () =>
            withPi(release, piCommand, (session) =>
                expectNothingPassesTheGateway(session, "anthropic"),
            ),
        CASE_MS,
    );

    // The second control: the same two sessions at a release that did not know of a gateway.
    describe.skipIf(!BEFORE)("beside the release before it, whose daemon calls past it", () => {
        it(
            "for OpenCode",
            () =>
                withOpenCode(installAt(BEFORE as string), { isMoved: true }, (session) =>
                    session.talk("a call past the gateway", () =>
                        session.proxy.providers.some((host) => host.startsWith("bedrock-runtime.")),
                    ),
                ),
            CASE_MS,
        );

        it(
            "for Pi",
            () =>
                withPi(installAt(BEFORE as string), piCommand, (session) =>
                    session.talk("a call past the gateway", () =>
                        session.proxy.providers.includes("api.anthropic.com:443"),
                    ),
                ),
            CASE_MS,
        );
    });
});

describe.skipIf(Boolean(RELEASE))("a gateway at the installed release: skip visibility", () => {
    it("prints why it skips", () => {
        console.log("[release-gateway] SKIPPED: EIDNARA_E2E_UPDATE_TO names no install");
    });
});
