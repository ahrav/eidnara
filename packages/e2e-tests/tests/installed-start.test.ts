/**
 * The user's way to a daemon: a plugin loaded from an install finds the payload package beside it and starts the
 * daemon at the first message, with no connection file in the configuration. Every other suite dials a daemon that
 * the test started. The harnesses of one block share a data root, a repository, and an API key, as two terminals of
 * one user do.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { existsSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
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

/** One harness, as far as this file drives it. */
interface Terminal {
    call: CallTool;
    /** The end of what its plugin logged. A refused start is named there, and in no answer behind the first. */
    log(): string;
}

const LOG_CHARACTERS = 8_192;

let install: InstalledPackages;
/** The roots whose harnesses or daemon may still run. They use the install, so it stays with them. */
let rootsInUse = 0;

/** A data root and a repository that every harness of one block shares, and the daemon one of them starts there. */
class Root {
    private readonly env = createIsolatedEnv();
    private readonly harnesses: Disposable[] = [];
    readonly host = PayloadHost.startedByHarness(this.env.dataDir, PAYLOAD_DIR as string);

    /** Runs `drive` on a new root and ends the root. A failure of `drive` is reported ahead of one of the end. */
    static async with(drive: (root: Root) => Promise<void>): Promise<void> {
        const root = new Root();
        git(root.env.workdir, ["init", "-q"]);
        rootsInUse += 1;
        await disposeAll([{ dispose: () => drive(root) }, { dispose: () => root.end() }]);
    }

    /**
     * Ends the harnesses, then their daemon, and then removes the root. A harness that may still run keeps the
     * daemon and the root it uses, and a daemon that does not confirm its stop keeps the root with the PID record
     * that ends it. Either fails the test.
     */
    private async end(): Promise<void> {
        await disposeAll(this.harnesses);
        await this.host.stop();
        rmSync(dirname(this.env.dataDir), { recursive: true, force: true });
        rootsInUse -= 1;
    }

    async openOpenCode(): Promise<Terminal> {
        const own = createIsolatedEnv();
        const { dataDir, workdir } = this.env;
        const { connectionFile } = this.host;
        const hostLog = () => this.host.hostLog();
        const harness = await this.open(dirname(own.dataDir), () =>
            RustTestHarness.createWithHost<HarnessHost>(
                { env: { ...own, dataDir, workdir }, installedPluginEntry: install.openCodeEntry },
                // A harness ignores a stop that fails, and other harnesses use this daemon, so the root stops it.
                async () => ({ connectionFile, hostLog, stop: async () => undefined }),
            ),
        );
        let session: string | undefined;
        const call: CallTool = async (tool, input) => {
            session ??= await harness.createSession();
            const prompt = `Run ${tool}.`;
            const { resultText } = await runScriptedToolCall(harness, session, {
                tool,
                input,
                prompt,
            });
            return resultText;
        };
        return { call, log: () => harness.diagnosticLog().slice(-LOG_CHARACTERS) };
    }

    async openPi(): Promise<Terminal> {
        const own = createPiIsolatedEnv();
        const { dataDir, workdir } = this.env;
        const harness = await this.open(own.baseDir, () =>
            PiTestHarness.create({
                env: { ...own, dataDir, workdir, pluginDir: install.piDir },
                asCommand: true,
            }),
        );
        const logFile = join(own.baseDir, "eidnara.log");
        return {
            call: (tool, input) => runScriptedPiToolCall(harness, tool, input),
            log: () =>
                existsSync(logFile) ? readFileSync(logFile, "utf8").slice(-LOG_CHARACTERS) : "",
        };
    }

    /**
     * Starts a harness that the end of the root ends. `directory` is its own and goes once its process has ended. A
     * start that fails ends its process by itself; one that says it could not keeps the root and `directory`.
     */
    private async open<Harness extends Disposable>(
        directory: string,
        start: () => Promise<Harness>,
    ): Promise<Harness> {
        const remove = () => rmSync(directory, { recursive: true, force: true });
        try {
            const harness = await start();
            this.harnesses.push({
                dispose: async () => {
                    await harness.dispose();
                    remove();
                },
            });
            return harness;
        } catch (error) {
            if (error instanceof Error && error.cause instanceof SurvivingChildError)
                this.harnesses.push({ dispose: () => Promise.reject(error) });
            else remove();
            throw error;
        }
    }

    /** Writes `content` as a memory by the harness's own tool, once the daemon serves it, and returns its id. */
    remember(from: Terminal, content: string, timeoutMs: number): Promise<string> {
        let last = "";
        const logs = () =>
            `its plugin's log:\n${from.log()}\nthe daemon's log:\n${this.host.hostLog()}`;
        const input = { action: "create", content, category: "PROJECT_RULES" };
        return waitFor(
            `the memory "${content}"`,
            async () => {
                last = await from.call("eidnara_memory", input).catch((cause: unknown) => {
                    throw new Error(`the tool gave no answer: ${cause}\n${logs()}`, { cause });
                });
                return last.includes('"objectId"') ? createdId(last) : undefined;
            },
            timeoutMs,
            () => `the tool's last answer: ${last}\n${logs()}`,
        );
    }

    /** The harnesses that the running daemon's selection names. */
    selected(): string[] {
        const closures = join(managedSubtreePath(this.env.dataDir), "harness-closures");
        const file = join(closures, "active-selection.json");
        const selection = JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown>;
        return ["opencode", "pi"].filter((harness) => harness in selection);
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
        install = installPackages(payload);
    }, SUITE_TIMEOUT_MS);

    afterAll(() => {
        if (rootsInUse === 0) install?.remove();
    }, 120_000);

    it(
        "starts at OpenCode's first message, and Pi and a second OpenCode join it",
        () =>
            Root.with(async (root) => {
                const { connectionFile } = root.host;
                const first = await root.openOpenCode();
                expect(existsSync(connectionFile)).toBe(false);
                const ocId = await root.remember(first, OC_MEMORY, FIRST_START_MS);
                expect(root.selected()).toEqual(["opencode"]);
                // The file holds the daemon's key, so only whether its bytes are equal reaches a matcher.
                const started = readFileSync(connectionFile);

                const pi = await root.openPi();
                const piId = await root.remember(pi, PI_MEMORY, JOIN_MS);
                expect(await finds(pi, ocId, OC_MEMORY)).toBe(true);

                const second = await root.openOpenCode();
                const secondId = await root.remember(second, SECOND_MEMORY, JOIN_MS);
                expect(await finds(second, ocId, OC_MEMORY)).toBe(true);
                expect(await finds(second, piId, PI_MEMORY)).toBe(true);
                expect(await finds(first, secondId, SECOND_MEMORY)).toBe(true);

                // The daemon keeps the harnesses of its own start, so Pi's folds wait until it starts anew.
                expect(root.selected()).toEqual(["opencode"]);
                expect(readFileSync(connectionFile).equals(started)).toBe(true);
            }),
        SUITE_TIMEOUT_MS,
    );

    it(
        "starts at Pi's first message, and OpenCode joins it",
        () =>
            Root.with(async (root) => {
                const { connectionFile } = root.host;
                const pi = await root.openPi();
                expect(existsSync(connectionFile)).toBe(false);
                const piId = await root.remember(pi, PI_MEMORY, FIRST_START_MS);
                const held = root.selected();
                expect(held).not.toContain("opencode");
                const started = readFileSync(connectionFile);

                const oc = await root.openOpenCode();
                const ocId = await root.remember(oc, OC_MEMORY, JOIN_MS);
                expect(await finds(oc, piId, PI_MEMORY)).toBe(true);
                expect(await finds(pi, ocId, OC_MEMORY)).toBe(true);

                // As above, for OpenCode's folds.
                expect(root.selected()).toEqual(held);
                expect(readFileSync(connectionFile).equals(started)).toBe(true);
            }),
        SUITE_TIMEOUT_MS,
    );
});

describe.skipIf(Boolean(PAYLOAD_DIR))("a daemon that a harness starts skip visibility", () => {
    it("prints why it skips", () => {
        console.log(`[payload-e2e] SKIPPED: ${PAYLOAD_DIR_ENV} names no built payload package`);
    });
});
