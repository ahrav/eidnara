/**
 * The user's way to a daemon: a plugin loaded from an install finds the payload package beside it and starts the
 * daemon at the first message, with no connection file in the configuration. Every other suite dials a daemon that
 * the test started. The harnesses of one block share a data root, a repository, and an API key, as two terminals of
 * one user do.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { existsSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import {
    coordinationDirPath,
    managedSubtreePath,
} from "@eidnara/opencode/shared/host-lifecycle/paths";
import { lockedHarnessClosures } from "@eidnara/opencode/shared/runner-offer";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
    pinnedOpencodeOnPath,
} from "../src/bedrock-peer/harness-runtime";
import { type Disposable, disposeAll, waitFor } from "../src/harness-primitives";
import { createdId, rowFor } from "../src/memory-tool-results";
import { createIsolatedEnv } from "../src/opencode-runner/spawn";
import { PiTestHarness } from "../src/pi-harness";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { SurvivingChildError } from "../src/process-exit";
import { type HarnessHost, RustTestHarness } from "../src/rust-harness";
import { type InstalledPackages, installPackages } from "../src/rust-runner/installed-packages";
import { missingPayloadFiles, PAYLOAD_DIR_ENV, PayloadHost } from "../src/rust-runner/payload-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";
import { runScriptedToolCall } from "../src/scripted-tool-call";
import { git } from "../src/source-corpus/materialize";

const PAYLOAD_DIR = process.env[PAYLOAD_DIR_ENV];
const SUITE_TIMEOUT_MS = 600_000;
/** A first start copies the payload and opens new stores before a memory can be written. */
const FIRST_START_MS = 240_000;
/** A harness that joins finds the daemon running. */
const JOIN_MS = 60_000;

/** The result text of one call of a tool. */
type CallTool = (tool: string, input: Record<string, unknown>) => Promise<string>;

/** One harness, as far as this file drives it: all in one session, which stands before the first message. */
interface Terminal {
    say(text: string): Promise<void>;
    call: CallTool;
    /** The end of what its plugin logged. A refused start is named there, and in no answer behind the first. */
    log(): string;
}

const LOG_CHARACTERS = 8_192;

let install: InstalledPackages;
/** The `pi` of an install by npm. Bun lays the one of the workspace with links, and the plugin offers the daemon no such install. */
let piCommand: string;

/** The digest of the closure that the lock names first for `harness`. */
const digestOf = (harness: "opencode" | "pi") =>
    lockedHarnessClosures(harness)[0]?.manifest_sha256 ?? "none";

/** A data root and a repository that every harness of one block shares, and the daemon one of them starts there. */
class Root {
    /** The roots that have not ended. Their harnesses or daemon may run from the install yet, so it stays with them. */
    static readonly live = new Set<Root>();
    private readonly env = createIsolatedEnv();
    /** What ends each harness that was opened, one that is still starting included. */
    private readonly harnesses: Promise<Disposable>[] = [];
    /** What each harness has for itself. */
    private readonly directories: string[] = [];
    private ended: Promise<void> | undefined;
    readonly host = PayloadHost.startedByHarness(this.env.dataDir, PAYLOAD_DIR as string);

    /** Runs `drive` on a new root and ends the root. A failure of `drive` is reported ahead of one of the end. */
    static async with(drive: (root: Root) => Promise<void>): Promise<void> {
        const root = new Root();
        Root.live.add(root);
        const driven = async () => {
            git(root.env.workdir, ["init", "-q"]);
            await drive(root);
        };
        await disposeAll([{ dispose: driven }, { dispose: () => root.end() }]);
    }

    /**
     * Ends the harnesses, then their daemon, and then removes the root and what the harnesses had. A harness that may
     * still run keeps the daemon and all that it uses, and a daemon that does not confirm its stop keeps the root with
     * the PID record that ends it. Either fails the test. A second call waits for the first.
     */
    end(): Promise<void> {
        this.ended ??= (async () => {
            await disposeAll(
                this.harnesses.map((opened) => ({ dispose: async () => (await opened).dispose() })),
            );
            await this.host.stop();
            Root.live.delete(this);
            await disposeAll(
                [dirname(this.env.dataDir), ...this.directories].map((directory) => ({
                    dispose: async () => rmSync(directory, { recursive: true, force: true }),
                })),
            );
        })();
        return this.ended;
    }

    async openOpenCode(): Promise<Terminal> {
        const own = createIsolatedEnv();
        const { dataDir, workdir } = this.env;
        const { connectionFile } = this.host;
        const hostLog = () => this.host.hostLog();
        const harness = await this.open(dirname(own.dataDir), () =>
            RustTestHarness.createWithHost<HarnessHost>(
                { env: { ...own, dataDir, workdir }, installedPluginEntry: install.openCodeDir },
                // A harness ignores a stop that fails, and other harnesses use this daemon, so the root stops it.
                async () => ({ connectionFile, hostLog, stop: async () => undefined }),
            ),
        );
        const session = await harness.createSession();
        const call: CallTool = async (tool, input) => {
            const prompt = `Run ${tool}.`;
            const { resultText } = await runScriptedToolCall(harness, session, {
                tool,
                input,
                prompt,
            });
            return resultText;
        };
        return {
            say: async (text) => {
                await harness.sendPrompt(session, text);
            },
            call,
            log: () => harness.diagnosticLog().slice(-LOG_CHARACTERS),
        };
    }

    async openPi(): Promise<Terminal> {
        const own = createPiIsolatedEnv();
        const { dataDir, workdir } = this.env;
        const harness = await this.open(own.baseDir, () =>
            PiTestHarness.create({
                env: { ...own, dataDir, workdir, pluginDir: install.piDir },
                command: piCommand,
            }),
        );
        // Pi answers once its session and its extensions stand.
        await harness.getState();
        const logFile = join(own.baseDir, "eidnara.log");
        return {
            say: async (text) => {
                await harness.sendPrompt(text);
            },
            call: (tool, input) => runScriptedPiToolCall(harness, tool, input),
            log: () =>
                existsSync(logFile) ? readFileSync(logFile, "utf8").slice(-LOG_CHARACTERS) : "",
        };
    }

    /** Starts a harness that the end of the root ends. `directory` is its own and goes with the root. */
    open<Harness extends Disposable>(
        directory: string,
        start: () => Promise<Harness>,
    ): Promise<Harness> {
        if (this.ended) {
            rmSync(directory, { recursive: true, force: true });
            return Promise.reject(new Error("the root has ended"));
        }
        this.directories.push(directory);
        const opening = start();
        // A start that fails ends its process by itself; one that says it could not keeps all that the process uses.
        const failed = (error: unknown): Disposable => ({
            dispose: async () => {
                if (error instanceof Error && error.cause instanceof SurvivingChildError)
                    throw error;
            },
        });
        this.harnesses.push(opening.catch(failed));
        return opening;
    }

    private logs(from: Terminal): string {
        return `its plugin's log:\n${from.log()}\nthe daemon's log:\n${this.host.hostLog()}`;
    }

    /** `first` sends one plain message, and the daemon comes up without another. Returns its connection file. */
    async startWith(first: Terminal): Promise<Buffer> {
        const { connectionFile } = this.host;
        // The launcher makes this directory as a start begins, long ahead of the connection file.
        expect(existsSync(coordinationDirPath(this.env.dataDir))).toBe(false);
        await first.say("Good morning.");
        return waitFor(
            "the daemon's connection file",
            () => (existsSync(connectionFile) ? readFileSync(connectionFile) : undefined),
            FIRST_START_MS,
            () => this.logs(first),
        );
    }

    /** Writes `content` as a memory by the harness's own tool, once the daemon serves it, and returns its id. */
    remember(from: Terminal, content: string, timeoutMs: number): Promise<string> {
        let last = "";
        const input = { action: "create", content, category: "PROJECT_RULES" };
        return waitFor(
            `the memory "${content}"`,
            async () => {
                last = await from.call("eidnara_memory", input).catch((cause: unknown) => {
                    throw new Error(`the tool gave no answer: ${cause}\n${this.logs(from)}`, {
                        cause,
                    });
                });
                return last.includes('"objectId"') ? createdId(last) : undefined;
            },
            timeoutMs,
            () => `the tool's last answer: ${last}\n${this.logs(from)}`,
        );
    }

    private closures = (): string => join(managedSubtreePath(this.env.dataDir), "harness-closures");

    /** What the daemon's own start selected: the digest of each harness's closure that it can run, by the harness's name. */
    selection(): Record<string, unknown> {
        return JSON.parse(readFileSync(join(this.closures(), "active-selection.json"), "utf8"));
    }

    /** The same of the harnesses that later starts have brought the daemon. A root has one daemon, so one file at most. */
    brought(): Record<string, unknown> {
        const files = readdirSync(this.closures()).filter((name) =>
            /^joined-harnesses-/.test(name),
        );
        expect(files.length).toBeLessThanOrEqual(1);
        return Object.assign(
            {},
            ...files.map((name) => JSON.parse(readFileSync(join(this.closures(), name), "utf8"))),
        );
    }
}

async function finds(from: Terminal, id: string, content: string): Promise<boolean> {
    const found = await from.call("eidnara_search", { query: "lighthouse", sources: ["memory"] });
    return rowFor(found, id)?.body === content;
}

const OC_MEMORY = "The lighthouse deploy checklist lives in the release folder.";
const PI_MEMORY = "The lighthouse dashboard lists the flaky suites every Monday.";
const SECOND_MEMORY = "The lighthouse runbook names the on-call rotation.";

describe.skipIf(!PAYLOAD_DIR)("a daemon that a harness starts from its own install", () => {
    beforeAll(() => {
        const payload = PAYLOAD_DIR as string;
        expect(missingPayloadFiles(payload), `${PAYLOAD_DIR_ENV}=${payload}`).toEqual([]);
        expect(rustPrereqs.skipReason ?? "present").toBe("present");
        expect(detectPiPrereqs().skipReason ?? "present").toBe("present");
        // The daemon runs the pinned releases alone.
        for (const pinned of [pinnedOpencodeOnPath(), pinnedNodeOnPath()])
            expect(pinned.ok ? "pinned" : pinned.reason).toBe("pinned");
        piCommand = piClosureEntrypoint(ensurePiInstall());
        install = installPackages(payload);
    }, SUITE_TIMEOUT_MS);

    afterAll(async () => {
        // A case that ran out of time is still being driven; the end of its root ends that as well.
        await disposeAll([...Root.live].map((root) => ({ dispose: () => root.end() })));
        install?.remove();
    }, SUITE_TIMEOUT_MS);

    it(
        "starts at OpenCode's first message, and Pi and a second OpenCode join it",
        () =>
            Root.with(async (root) => {
                const first = await root.openOpenCode();
                const started = await root.startWith(first);
                const ocId = await root.remember(first, OC_MEMORY, FIRST_START_MS);
                const held = root.selection();
                expect(held.opencode).toBe(digestOf("opencode"));
                expect(held).not.toHaveProperty("pi");
                expect(root.brought()).toEqual({});

                const pi = await root.openPi();
                const piId = await root.remember(pi, PI_MEMORY, JOIN_MS);
                // Pi's start came ahead of its first tool call, and brought the daemon what it runs Pi's summaries with.
                expect(root.brought()).toEqual({ pi: digestOf("pi") });
                expect(await finds(pi, ocId, OC_MEMORY)).toBe(true);

                const second = await root.openOpenCode();
                const secondId = await root.remember(second, SECOND_MEMORY, JOIN_MS);
                expect(await finds(second, ocId, OC_MEMORY)).toBe(true);
                expect(await finds(second, piId, PI_MEMORY)).toBe(true);
                expect(await finds(first, piId, PI_MEMORY)).toBe(true);
                expect(await finds(first, secondId, SECOND_MEMORY)).toBe(true);
                expect(await finds(pi, secondId, SECOND_MEMORY)).toBe(true);

                // The one daemon served all three. The file holds its key, so only whether its bytes are equal reaches a
                // matcher.
                expect(readFileSync(root.host.connectionFile).equals(started)).toBe(true);
                expect(root.selection()).toEqual(held);
            }),
        SUITE_TIMEOUT_MS,
    );

    it(
        "starts at Pi's first message, and OpenCode joins it",
        () =>
            Root.with(async (root) => {
                const pi = await root.openPi();
                const started = await root.startWith(pi);
                const piId = await root.remember(pi, PI_MEMORY, FIRST_START_MS);
                const held = root.selection();
                expect(held.pi).toBe(digestOf("pi"));
                expect(held).not.toHaveProperty("opencode");

                const oc = await root.openOpenCode();
                const ocId = await root.remember(oc, OC_MEMORY, JOIN_MS);
                expect(root.brought()).toEqual({
                    opencode: digestOf("opencode"),
                });
                expect(await finds(oc, piId, PI_MEMORY)).toBe(true);
                expect(await finds(pi, ocId, OC_MEMORY)).toBe(true);

                expect(readFileSync(root.host.connectionFile).equals(started)).toBe(true);
                expect(root.selection()).toEqual(held);
            }),
        SUITE_TIMEOUT_MS,
    );

    it(
        "leaves alone what lies beside the directories that a harness is given",
        () =>
            Root.with(async (root) => {
                const env = createIsolatedEnv();
                const given = dirname(env.dataDir);
                const beside = join(given, "beside");
                writeFileSync(beside, "the caller's\n");
                const connectionFile = join(env.dataDir, "no-daemon.json");
                const stop = async () => rmSync(env.dataDir, { recursive: true, force: true });
                const host: HarnessHost = { connectionFile, hostLog: () => "", stop };
                const start = (startHost: () => Promise<HarnessHost>) =>
                    root.open(given, () =>
                        RustTestHarness.createWithHost(
                            { env, installedPluginEntry: install.openCodeDir },
                            startHost,
                        ),
                    );

                const failing = start(async () => {
                    await stop();
                    throw new Error("no host");
                });
                await expect(failing).rejects.toThrow("no host");
                expect(existsSync(beside)).toBe(true);
                const harness = await start(async () => host);
                await harness.dispose();
                expect(existsSync(env.dataDir)).toBe(false);
                expect(existsSync(beside)).toBe(true);
            }),
        SUITE_TIMEOUT_MS,
    );
});

describe.skipIf(Boolean(PAYLOAD_DIR))("a daemon that a harness starts skip visibility", () => {
    it("prints why it skips", () => {
        console.log(`[payload-e2e] SKIPPED: ${PAYLOAD_DIR_ENV} names no built payload package`);
    });
});
