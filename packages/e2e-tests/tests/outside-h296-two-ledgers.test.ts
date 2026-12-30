/**
 * Seat h296 (outside, explore, system): the two ledgers.
 *
 * One scripted session of `H296_TURNS` typed turns with heavy tool output, in a real `opencode serve`
 * or a real Pi process (`H296_HARNESS`), behind the repository's mock provider and its direct-host
 * fixture. At every request of the session that reaches the provider, the request body (the harness's
 * book) is laid beside what the daemon's context store holds for the session at that moment (the
 * daemon's book), both reduced by `src/outside-h296/ledger.ts`, and each difference is written down.
 * `H296_CASE` names one disturbance, made at the turns of `H296_AT`.
 *
 * The file asserts nothing about the product: it is a measurement, and it writes its records under
 * `H296_OUT`. It runs only where `H296_OUT` is set.
 */
import { describe, it } from "bun:test";
import {
    appendFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider, type MockResponse } from "../src/mock-provider/server";
import { pluginEntryPath } from "../src/opencode-runner/spawn";
import {
    bookFromRoute,
    type DaemonBook,
    type Difference,
    daemonBook,
    diffBooks,
    markersHeld,
    type RequestBook,
    type RouteLedger,
    rawStore,
    requestBook,
} from "../src/outside-h296/ledger";
import {
    PiRpcClient,
    type PiRpcEvent,
    requireSuccessfulResponse,
} from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    createPiIsolatedEnv,
    PI_CLI,
    PI_PLUGIN_ROOT,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const OUT = process.env.H296_OUT ?? "";
const HARNESS = (process.env.H296_HARNESS ?? "opencode") as "opencode" | "pi";
const CASE = process.env.H296_CASE ?? "plain";
const TURNS = Number(process.env.H296_TURNS ?? 200);
const AT = (process.env.H296_AT ?? "60,110,160").split(",").filter(Boolean).map(Number);
const WINDOW = Number(process.env.H296_WINDOW ?? 40_000);
/** Whether the harness's own compaction may run by itself (Pi's `compaction.enabled`, OpenCode's `compaction.auto`). */
const OWN_COMPACTION = process.env.H296_OWN_COMPACTION === "1";
/** Whether the scripted provider refuses a request that is longer than the model's window, as a provider does. */
const REFUSES_OVER = process.env.H296_REFUSES_OVER !== "0";
/** What each answer of the scripted model takes, as a model does. */
const LATENCY_MS = Number(process.env.H296_LATENCY_MS ?? 0);
/** How many turns an undo takes back. */
const UNDO_BACK = Number(process.env.H296_UNDO_BACK ?? 3);
/** Whether the record takes the daemon's status line behind each disturbed turn. */
const SAYS_STATUS = process.env.H296_STATUS === "1";
/** The disturbances that the case `mixed` draws from, one for about each seventh turn, by the seed. */
const MIX = ["restart", "away", "stall", "two-stalls", "refuse", "undo", "compact", "kill", "fork"];
const MIX_RATE = Number(process.env.H296_MIX_RATE ?? 0.15);
const SEED = Number(process.env.H296_SEED ?? 1);
/** What a summary of the fixture's summarizer takes, as a model does; at once where unset. */
const DAEMON_ENV: Record<string, string> = process.env.H296_SUMMARIZER_MS
    ? { EIDNARA_FIXTURE_SUMMARIZER_LATENCY_MS: process.env.H296_SUMMARIZER_MS }
    : {};
/** A pause behind each turn, as a person takes one. */
const TURN_GAP_MS = Number(process.env.H296_TURN_GAP_MS ?? 0);
/** Whether each request is laid beside the daemon's own route as well (`session.status` with `ledger`, the prototype). */
const ROUTE = process.env.H296_ROUTE === "1" || process.env.H296_ROUTE === "bare";
/** The control of the route's cost: `session.status` is asked without `ledger`, so that its answer holds no book. */
const ROUTE_BARE = process.env.H296_ROUTE === "bare";
const MODEL_ID = "mock-sonnet";

const EIDNARA = {
    execute_threshold_percentage: 65,
    history_summarizer: { model: "fixture/deterministic" },
    // The repository's Pi runner writes 1 and its OpenCode runner leaves the default of 20; a run can set one for both.
    ...(process.env.H296_PROTECTED_TAGS
        ? { protected_tags: Number(process.env.H296_PROTECTED_TAGS) }
        : {}),
};

type Step = { bash: string } | { reduce: true } | { text: string };

const WORDS =
    "tide gauge pier buoy ledger hatch winch quay mooring fender ballast keel davit bollard sluice tally cask spar".split(
        " ",
    );
/** Made-up text of about `bytes` bytes, the same for the same seed. */
function filler(seed: number, bytes: number): string {
    let state = (seed * 2654435761 + 12345) >>> 0;
    let text = "";
    while (text.length < bytes) {
        state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        text += `${WORDS[(state >>> 16) % WORDS.length]} ${(state >>> 8) % 997} `;
    }
    return text.slice(0, bytes).trim();
}

/** The files that the scripted model reads: `out-k.txt` of some 6 KB and, each fifth turn, `outb-k.txt` of some 12 KB. */
function writeProject(workdir: string, turns: number): void {
    for (let k = 1; k <= turns; k += 1) {
        writeFileSync(
            join(workdir, `out-${k}.txt`),
            `TOOL-${k}-BEGIN ${filler(k, 6_000)} TOOL-${k}-END\n`,
        );
        if (k % 5 === 0)
            writeFileSync(
                join(workdir, `outb-${k}.txt`),
                `TOOLB-${k}-BEGIN ${filler(k + 7_000, 12_000)} TOOLB-${k}-END\n`,
            );
    }
}

/** What the scripted model does in turn `k`: a tool call or two, each tenth turn a drop by `eidnara_reduce`, and an answer. */
function stepsOf(k: number): Step[] {
    const answer: Step = { text: `ANSWER-${k} done. ${filler(k + 90_000, 200)}` };
    if (k % 7 === 3) return [answer];
    const steps: Step[] = [{ bash: `cat out-${k}.txt` }];
    if (k % 5 === 0) steps.push({ bash: `cat outb-${k}.txt` });
    if (k % 10 === 6) steps.push({ reduce: true });
    return [...steps, answer];
}

const promptOf = (k: number): string =>
    `PROMPT-${k} please show out ${k}. ${filler(k + 50_000, 300)}`;

interface Rig {
    readonly mock: MockProvider;
    readonly workdir: string;
    readonly dbPath: string;
    /** The session that the next prompt goes to. */
    session(): string;
    /** Whether `body` is a request of the session itself, and no title or summary call. */
    isMain(body: Record<string, unknown>): boolean;
    prompt(text: string, timeoutMs: number): Promise<void>;
    killHarness(): Promise<void>;
    startHarness(): Promise<void>;
    pauseDaemon(): Promise<void>;
    resumeDaemon(): Promise<void>;
    crashDaemon(): Promise<void>;
    startDaemon(): Promise<void>;
    compact(): Promise<string>;
    fork(): Promise<string>;
    undo(marker: string): Promise<string>;
    refuse(on: boolean): void;
    /** Opens the session in the other harness under its id, types one prompt there and closes it; `observe` is given each request. */
    otherHarness(
        turn: number,
        observe: (body: Record<string, unknown>, session: string) => void,
    ): Promise<string>;
    pluginLog(): string;
    daemonLog(): string;
    /** The line that `session.status` gives of the session, which `/eidnara-status` shows. */
    status(): Promise<string>;
    /** The daemon's own account of `session` as its route gives it; `undefined` where the daemon gives none. */
    ledgerRoute(session: string): Promise<RouteLedger | undefined>;
    dispose(): Promise<void>;
}

/** Two plugins around Eidnara's: the first keeps the harness's own messages, the second puts them back while the flag file stands. */
const stashPlugin = (name: string): string => `
export const ${name}Stash = async () => ({
    "experimental.chat.messages.transform": async (_input, output) => {
        globalThis.__h296 = structuredClone(output.messages);
    },
});
`;
const restorePlugin = (name: string, flag: string): string => `
import { existsSync } from "node:fs";
export const ${name}Restore = async () => ({
    "experimental.chat.messages.transform": async (_input, output) => {
        if (!existsSync(${JSON.stringify(flag)}) || !globalThis.__h296) return;
        output.messages.splice(0, output.messages.length, ...globalThis.__h296);
    },
});
`;

async function openCodeRig(scratch: string): Promise<Rig> {
    const flag = join(scratch, "refuse.flag");
    const plugins: string[] = [];
    if (CASE === "refuse" || CASE === "mixed") {
        writeFileSync(join(scratch, "stash.js"), stashPlugin("H296"));
        writeFileSync(join(scratch, "restore.js"), restorePlugin("H296", flag));
        plugins.push(join(scratch, "stash.js"), pluginEntryPath(), join(scratch, "restore.js"));
    }
    const h = await RustTestHarness.create({
        modelContextLimit: WINDOW,
        eidnaraConfig: EIDNARA,
        daemonEnv: DAEMON_ENV,
        openCodeConfigExtra: {
            ...(plugins.length > 0 ? { plugin: plugins } : {}),
            ...(OWN_COMPACTION ? { compaction: { auto: true } } : {}),
        },
    });
    let sessionId = await h.createSession();
    const post = async (path: string, body: unknown): Promise<Record<string, unknown>> => {
        const response = await fetch(`${h.opencode.url}${path}`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify(body),
        });
        const text = await response.text();
        if (!response.ok)
            throw new Error(`${path} answered ${response.status}: ${text.slice(0, 300)}`);
        try {
            return JSON.parse(text) as Record<string, unknown>;
        } catch {
            return { text };
        }
    };
    return {
        mock: h.mock,
        workdir: h.env.workdir,
        dbPath: join(h.env.dataDir, "eidnara", "context", "store.db"),
        session: () => sessionId,
        isMain: (body) => JSON.stringify(body.system ?? "").includes("## Eidnara"),
        prompt: async (text, timeoutMs) => {
            await h.sendPrompt(sessionId, text, { timeoutMs });
        },
        killHarness: async () => {
            const { pid } = h.opencode;
            if (pid !== undefined) process.kill(pid, "SIGKILL");
            await Bun.sleep(300);
        },
        startHarness: async () => {
            await h.restart({ eidnaraConfig: EIDNARA, modelContextLimit: WINDOW });
        },
        pauseDaemon: () => h.host.pauseHost(),
        resumeDaemon: () => h.host.resumeHost(),
        crashDaemon: () => h.host.crashHost(),
        startDaemon: () => h.host.restartHost(),
        compact: async () => {
            const answer = await post(`/session/${sessionId}/summarize`, {
                providerID: "mock-anthropic",
                modelID: MODEL_ID,
            });
            return JSON.stringify(answer).slice(0, 200);
        },
        fork: async () => {
            const forked = await post(`/session/${sessionId}/fork`, {});
            const from = sessionId;
            if (typeof forked.id !== "string")
                throw new Error(`fork answered ${JSON.stringify(forked).slice(0, 300)}`);
            sessionId = forked.id;
            return `${from} -> ${sessionId}`;
        },
        undo: async (marker) => {
            const messages = (await h.client.session.messages({ path: { id: sessionId } }))
                .data as {
                info: { id: string; role: string };
                parts: { type: string; text?: string }[];
            }[];
            const target = messages.find(
                ({ info, parts }) =>
                    info.role === "user" &&
                    parts.some(
                        (part) => part.type === "text" && part.text?.startsWith(`${marker} `),
                    ),
            );
            if (!target) throw new Error(`no message of ${marker} among ${messages.length}`);
            await h.revertMessage(sessionId, target.info.id);
            return `reverted to ${target.info.id} (${marker}), ${messages.length} messages before`;
        },
        refuse: (on) => {
            if (on) writeFileSync(flag, "1");
            else rmSync(flag, { force: true });
        },
        otherHarness: async (turn, observe) => {
            // A Pi process in the same project directory, on the same daemon, that is given the OpenCode session's id
            // as a person gives one: `pi --session-id <id>`.
            const env: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: h.env.workdir };
            const wrapper = join(env.baseDir, "pi-with-session-id.mjs");
            writeFileSync(
                wrapper,
                // The control: with `H296_OTHER_ID=own` Pi names its session itself.
                `${process.env.H296_OTHER_ID === "own" ? "" : `process.argv.push("--session-id", ${JSON.stringify(sessionId)});\n`}await import(${JSON.stringify(PI_CLI)});\n`,
            );
            const mock = new MockProvider();
            const { baseURL } = await mock.start();
            mock.setDefault({
                text: `OTHER-ANSWER-${turn} done.`,
                usage: { input_tokens: 2_000, output_tokens: 20 },
            });
            let seen = 0;
            mock.addMatcher((body) => {
                seen += 1;
                observe(body, sessionId);
                return null;
            });
            const rpc = new PiRpcClient({
                env,
                mockProviderURL: baseURL,
                eidnaraConfig: { host: { connection_file: h.host.connectionFile }, ...EIDNARA },
                modelContextLimit: WINDOW,
                command: wrapper,
                extraEnv: { ANTHROPIC_API_KEY: "test-key-not-real" },
            });
            try {
                await rpc.start();
                const state = requireSuccessfulResponse(
                    await rpc.sendCommand<Record<string, unknown>>("get_state"),
                );
                let started = false;
                const off = rpc.onEvent((event: PiRpcEvent) => {
                    if (event.type === "agent_start") started = true;
                });
                const ended = rpc.waitForEvent((event) => started && event.type === "agent_end", {
                    timeoutMs: 120_000,
                    label: "agent_end",
                });
                requireSuccessfulResponse(
                    await rpc.sendCommand("prompt", {
                        message: `OTHER-PROMPT-${turn} what do we know so far?`,
                    }),
                );
                await ended;
                off();
                return `Pi took the session id ${String(state.sessionId)} in ${h.env.workdir}; ${seen} request(s) of Pi reached its provider`;
            } finally {
                await rpc.shutdown().catch(() => undefined);
                await mock.stop().catch(() => undefined);
                rmSync(env.baseDir, { recursive: true, force: true });
            }
        },
        pluginLog: () => h.diagnosticLog(),
        daemonLog: () => h.host.logFile(),
        status: async () =>
            String(
                (await h.host.primaryStatus(sessionId, h.env.workdir, "session.status")).summary ??
                    "",
            ),
        ledgerRoute: async (session) =>
            (
                await h.host.primaryStatus(session, h.env.workdir, "session.status", {
                    ledger: !ROUTE_BARE,
                })
            ).ledger as RouteLedger | undefined,
        dispose: () => h.dispose(),
    };
}

const PI_STASH = `
export default function (pi) {
    pi.on("context", async (event) => {
        globalThis.__h296 = structuredClone(event.messages);
    });
}
`;
const piRestore = (flag: string): string => `
import { existsSync } from "node:fs";
export default function (pi) {
    pi.on("context", async () => {
        if (!existsSync(${JSON.stringify(flag)}) || !globalThis.__h296) return undefined;
        return { messages: globalThis.__h296 };
    });
}
`;

async function piRig(
    scratch: string,
    note: (event: string, detail?: string) => void,
): Promise<Rig> {
    const flag = join(scratch, "refuse.flag");
    // The harness's sweep of fixtures that an ended run left reads the roots of this prefix.
    const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h296-")));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir, { recursive: true });
    const env: PiIsolatedEnv = createPiIsolatedEnv();
    if (CASE === "refuse" || CASE === "mixed") {
        mkdirSync(env.pluginDir, { recursive: true });
        symlinkSync(PI_PLUGIN_ROOT, join(env.pluginDir, "eidnara"), "dir");
        writeFileSync(join(env.pluginDir, "before.js"), PI_STASH);
        writeFileSync(join(env.pluginDir, "after.js"), piRestore(flag));
        writeFileSync(
            join(env.pluginDir, "package.json"),
            JSON.stringify({
                name: "h296-around-eidnara",
                version: "0.0.0",
                type: "module",
                pi: { extensions: ["./before.js", "./eidnara/dist/index.js", "./after.js"] },
            }),
        );
    }
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 120_000,
        daemonEnv: DAEMON_ENV,
    });
    await awaitStore(stack, env.workdir);
    const mock = new MockProvider();
    const { baseURL } = await mock.start();
    mock.setDefault({
        text: "OWN-SUMMARY of the harness: what was done so far.",
        usage: { input_tokens: 2_000, output_tokens: 20 },
    });
    const options = {
        env,
        mockProviderURL: baseURL,
        eidnaraConfig: { host: { connection_file: stack.connectionFile }, ...EIDNARA },
        modelContextLimit: WINDOW,
        ...(OWN_COMPACTION ? { piSettingsExtra: { compaction: { enabled: true } } } : {}),
    };
    /** Pi can compact by itself, at a threshold or behind a refusal for length; the record says when and why. */
    const watch = (client: PiRpcClient): void => {
        client.onEvent((event: PiRpcEvent) => {
            if (event.type === "compaction_start" || event.type === "compaction_end")
                note(`pi-${event.type}`, JSON.stringify(event).slice(0, 400));
        });
    };
    let rpc = new PiRpcClient(options);
    watch(rpc);
    await rpc.start();
    const state = async (): Promise<{ sessionId: string; sessionFile: string }> => {
        const answer = requireSuccessfulResponse(
            await rpc.sendCommand<Record<string, unknown>>("get_state"),
        );
        return { sessionId: String(answer.sessionId), sessionFile: String(answer.sessionFile) };
    };
    let current = await state();
    const command = async (
        name: string,
        params: Record<string, unknown> = {},
        timeoutMs = 120_000,
    ): Promise<unknown> =>
        requireSuccessfulResponse(await rpc.sendCommand(name, params, { timeoutMs, label: name }));
    return {
        mock,
        workdir: env.workdir,
        dbPath: join(dataDir, "eidnara", "context", "store.db"),
        session: () => current.sessionId,
        isMain: (body) =>
            Array.isArray(body.tools) &&
            (body.tools as { name?: string }[]).some(({ name }) => name === "bash"),
        prompt: async (text, timeoutMs) => {
            let started = false;
            const off = rpc.onEvent((event: PiRpcEvent) => {
                if (event.type === "agent_start") started = true;
            });
            const ended = rpc.waitForEvent((event) => started && event.type === "agent_end", {
                timeoutMs,
                label: "agent_end",
            });
            try {
                requireSuccessfulResponse(
                    await rpc.sendCommand(
                        "prompt",
                        { message: text },
                        { timeoutMs, label: "prompt" },
                    ),
                );
                await ended;
                // Behind a refusal for length Pi compacts and asks again by itself: the turn is over once Pi is at rest.
                let quiet = 0;
                for (const end = Date.now() + timeoutMs; quiet < 3 && Date.now() < end; ) {
                    const at = requireSuccessfulResponse(
                        await rpc.sendCommand<Record<string, unknown>>("get_state"),
                    );
                    quiet = at.isStreaming === false && at.isCompacting === false ? quiet + 1 : 0;
                    await Bun.sleep(50);
                }
            } catch (error) {
                void ended.catch(() => undefined);
                throw error;
            } finally {
                off();
            }
        },
        killHarness: async () => {
            rpc.kill();
            await Bun.sleep(300);
        },
        startHarness: async () => {
            await rpc.shutdown().catch(() => undefined);
            rpc = new PiRpcClient({
                ...options,
                sessionFile: current.sessionFile,
                keepsConfigs: true,
            });
            watch(rpc);
            await rpc.start();
            current = await state();
        },
        pauseDaemon: () => stack.pauseHost(),
        resumeDaemon: () => stack.resumeHost(),
        crashDaemon: () => stack.crashHost(),
        startDaemon: async () => {
            await stack.restartHost();
            await awaitStore(stack, env.workdir);
        },
        compact: async () => JSON.stringify(await command("compact")).slice(0, 200),
        fork: async () => {
            const from = current.sessionId;
            const answer = await command("clone");
            current = await state();
            return `${from} -> ${current.sessionId} ${JSON.stringify(answer)}`;
        },
        undo: async (marker) => {
            const { messages } = (await command("get_fork_messages")) as {
                messages: { entryId: string; text: string }[];
            };
            const target = messages.find(({ text }) => text.startsWith(`${marker} `));
            if (!target) throw new Error(`no message of ${marker} among ${messages.length}`);
            const from = current.sessionId;
            const answer = await command("fork", { entryId: target.entryId });
            current = await state();
            return `forked ahead of ${target.entryId} (${marker}): ${from} -> ${current.sessionId} ${JSON.stringify(answer).slice(0, 120)}`;
        },
        refuse: (on) => {
            if (on) writeFileSync(flag, "1");
            else rmSync(flag, { force: true });
        },
        otherHarness: async () => {
            throw new Error(
                "OpenCode names its sessions itself, so it cannot be given a Pi session's id",
            );
        },
        pluginLog: () => {
            const path = join(env.baseDir, "eidnara.log");
            return existsSync(path) ? readFileSync(path, "utf8") : "";
        },
        daemonLog: () => stack.logFile(),
        status: async () =>
            String(
                (
                    await stack.contextRequest(
                        { project_root: env.workdir, harness: "pi", session: current.sessionId },
                        { method: "session.status", session_id: current.sessionId },
                    )
                ).summary ?? "",
            ),
        ledgerRoute: async (session) =>
            (
                await stack.contextRequest(
                    { project_root: env.workdir, harness: "pi", session },
                    { method: "session.status", session_id: session, ledger: !ROUTE_BARE },
                )
            ).ledger as RouteLedger | undefined,
        dispose: async () => {
            await rpc.shutdown().catch(() => undefined);
            await mock.stop().catch(() => undefined);
            await stack.stop().catch((error) => console.error("the daemon did not stop:", error));
            rmSync(hostRoot, { recursive: true, force: true });
            rmSync(env.baseDir, { recursive: true, force: true });
        },
    };
}

const brief = (book: RequestBook) => ({
    messages: book.messages,
    bytes: book.bytes,
    m0: book.m0 ? `${book.m0.sha}(${book.m0.bytes})` : null,
    m1: book.m1 ? `${book.m1.sha}(${book.m1.bytes})` : null,
    headings: book.headings.length,
    lastHeading: book.headings.at(-1) ?? null,
    tagged: book.tagged.length,
    firstTag: book.tagged[0]?.id ?? null,
    lastTag: book.tagged.at(-1)?.id ?? null,
    untagged: book.untagged.length,
    toolUses: book.toolUses,
    sentinels: book.sentinels.length,
});
const briefDaemon = (book: DaemonBook) => ({
    rowVersion: book.rowVersion,
    m0: book.m0 ? `${book.m0.sha}(${book.m0.bytes})` : null,
    m1: book.m1 ? `${book.m1.sha}(${book.m1.bytes})` : null,
    boundaryId: book.boundaryId,
    boundaryTag: book.boundaryTag === undefined ? "unnamed" : book.boundaryTag,
    coverageOrdinal: book.coverageOrdinal,
    renderedSeq: book.renderedSeq,
    foldedSeq: book.foldedSeq,
    segments: book.segments.length,
    lastSegment: book.segments.at(-1)
        ? `${book.segments.at(-1)?.start}-${book.segments.at(-1)?.end}`
        : null,
    live: book.live.length,
    firstLive: book.live[0]?.id ?? null,
    lastLive: book.live.at(-1)?.id ?? null,
    stale: book.stale,
    edited: book.live.filter(({ edit }) => edit !== undefined).length,
    units: book.units.length,
    pendingDrops: book.pendingDrops,
    receiveCount: book.receiveCount,
    rejectCount: book.rejectCount,
    inputTokens: book.inputTokens,
    revertEpoch: book.revertEpoch,
});

interface Row {
    n: number;
    turn: number;
    step: number;
    at: number;
    session: string;
    tokens: number;
    request: ReturnType<typeof brief>;
    daemon: ReturnType<typeof briefDaemon> | null;
    differences: Difference[];
    checkMs: number;
    /** The provider refused the request as longer than the model's window. */
    refused?: boolean;
    /** A request of the other harness, which was given the session under its id. */
    other?: boolean;
}

const SESSION_HEADERS = ["x-opencode-session-id", "x-session-affinity", "x-session-id"] as const;

describe.skipIf(OUT === "")(`h296 two ledgers: ${HARNESS}, ${CASE}`, () => {
    it(`drives ${TURNS} turns and lays the two books side by side at each request`, async () => {
        mkdirSync(OUT, { recursive: true });
        const scratch = realpathSync(mkdtempSync(join(tmpdir(), "h296-scratch-")));
        const ledger = join(OUT, "ledger.jsonl");
        writeFileSync(ledger, "");
        const rig =
            HARNESS === "pi"
                ? await piRig(scratch, (event, detail) => note(event, detail))
                : await openCodeRig(scratch);
        const rows: Row[] = [];
        let turn = 0;
        let step = 0;
        let steps: Step[] = [];
        let dumped = 0;
        const knownMids = new Map<string, Set<string>>();
        /** The route's side of each request: what its comparison said beside what the store's said, and what it took. */
        const routeKnown = new Map<string, Set<string>>();
        const routeAsked: Promise<void>[] = [];
        const routeRows: {
            n: number;
            turn: number;
            routeMs: number;
            compareMs: number;
            sameVersion: boolean;
            /** The bytes of the book in the answer. */
            bytes?: number;
            route: string[];
            store: string[];
            error?: string;
        }[] = [];
        /** A disturbance's own answer to a request, where it has one. */
        let onRequest: ((row: Row) => MockResponse | null) | undefined;
        const note = (event: string, detail = ""): void => {
            appendFileSync(
                ledger,
                `${JSON.stringify({ event, turn, detail, at: Date.now(), requests: rows.length })}\n`,
            );
        };
        try {
            writeProject(rig.workdir, TURNS);
            /** Lays the two books side by side for one request of `session`, and writes the row down. */
            const observe = (
                body: Record<string, unknown>,
                session: string,
                other = false,
            ): { row: Row; request: RequestBook } => {
                const startedAt = performance.now();
                const request = requestBook(body);
                const requestMs = performance.now() - startedAt;
                let daemon: DaemonBook | undefined;
                let differences: Difference[];
                try {
                    let known = knownMids.get(session);
                    if (!known) {
                        known = new Set();
                        knownMids.set(session, known);
                    }
                    daemon = daemonBook(rig.dbPath, session, known);
                    differences = diffBooks(request, daemon);
                } catch (error) {
                    differences = [
                        { kind: "store-unreadable", detail: String(error).slice(0, 200) },
                    ];
                }
                const checkMs = performance.now() - startedAt;
                const serialized = JSON.stringify(body);
                const tokens = Math.ceil(Buffer.byteLength(serialized) / 4);
                const row: Row = {
                    n: rows.length + 1,
                    turn,
                    step,
                    at: Date.now(),
                    session,
                    tokens,
                    request: brief(request),
                    daemon: daemon ? briefDaemon(daemon) : null,
                    differences,
                    checkMs: Math.round(checkMs * 1000) / 1000,
                    ...(REFUSES_OVER && tokens > WINDOW ? { refused: true } : {}),
                    ...(other ? { other: true } : {}),
                };
                rows.push(row);
                appendFileSync(ledger, `${JSON.stringify(row)}\n`);
                if (ROUTE && !other) {
                    const askedAt = performance.now();
                    const storeKinds = [...new Set(differences.map(({ kind }) => kind))].sort();
                    const storeVersion = daemon?.rowVersion ?? null;
                    routeAsked.push(
                        rig
                            .ledgerRoute(session)
                            .then((answer) => {
                                const routeMs = performance.now() - askedAt;
                                let known = routeKnown.get(session);
                                if (!known) {
                                    known = new Set();
                                    routeKnown.set(session, known);
                                }
                                const comparedAt = performance.now();
                                const kinds = answer
                                    ? diffBooks(request, bookFromRoute(answer, known)).map(
                                          ({ kind }) => kind,
                                      )
                                    : ["no-ledger"];
                                return {
                                    routeMs,
                                    compareMs: requestMs + performance.now() - comparedAt,
                                    sameVersion: answer?.row_version === storeVersion,
                                    bytes: answer ? JSON.stringify(answer).length : 0,
                                    route: [...new Set(kinds)].sort(),
                                };
                            })
                            .catch((error) => ({
                                routeMs: performance.now() - askedAt,
                                compareMs: 0,
                                sameVersion: false,
                                route: ["route-failed"],
                                error: String(error).slice(0, 160),
                            }))
                            .then((answered) => {
                                const routeRow = {
                                    n: row.n,
                                    turn: row.turn,
                                    ...answered,
                                    store: storeKinds,
                                };
                                routeRows.push(routeRow);
                                appendFileSync(
                                    join(OUT, "route.jsonl"),
                                    `${JSON.stringify(routeRow)}\n`,
                                );
                            }),
                    );
                }
                if (differences.length > 0 && dumped < 16) {
                    dumped += 1;
                    let store: unknown = null;
                    try {
                        store = rawStore(rig.dbPath, session);
                    } catch {}
                    writeFileSync(
                        join(OUT, `differing-request-${row.n}.json`),
                        JSON.stringify({ row, store, body: body.messages }, null, 1),
                    );
                }
                return { row, request };
            };
            rig.mock.addMatcher((body, headers) => {
                if (!rig.isMain(body)) return null;
                const session =
                    SESSION_HEADERS.map((name) => headers[name]).find(
                        (value) => value !== undefined,
                    ) ?? rig.session();
                const { row, request } = observe(body, session);
                const { tokens } = row;
                const usage = { input_tokens: tokens, output_tokens: 20 };
                const own = onRequest?.(row);
                if (own) return own;
                if (row.refused)
                    return {
                        error: {
                            status: 400,
                            type: "invalid_request_error",
                            message: `prompt is too long: ${tokens} tokens > ${WINDOW} maximum`,
                        },
                    };
                // The harness's own call for a summary of its messages, as OpenCode's `/compact` makes it: a model answers it with a summary.
                if (
                    JSON.stringify(body.messages ?? "").includes("Here is the conversation so far:")
                ) {
                    note("own-summary-asked", `request ${row.n}, ${tokens} tokens`);
                    return {
                        text: `## Objective\n- OWN-SUMMARY-${turn} of the harness: the files out-1 to out-${turn} were shown.\n\n## Next Move\n1. (none)`,
                        usage,
                        delayMs: LATENCY_MS,
                    };
                }
                let next = steps[step] ?? { text: `ANSWER-${turn} once more.` };
                step += 1;
                if ("reduce" in next) {
                    const tools = (Array.isArray(body.tools) ? body.tools : []) as {
                        name?: string;
                    }[];
                    const name = tools.find((tool) => /eidnara_reduce/.test(tool.name ?? ""))?.name;
                    const target = [...request.tagged]
                        .reverse()
                        .find(
                            ({ kind, marker }) =>
                                kind === "tool_result" &&
                                marker !== undefined &&
                                Number(marker.split("-")[1]) <= turn - 1,
                        );
                    if (name && target) {
                        note("reduce-asked", `${target.id}=${target.marker}`);
                        return {
                            content: [
                                {
                                    type: "tool_use",
                                    id: `toolu_h296_${turn}_${step}`,
                                    name,
                                    input: { drop: target.id.slice(1, -1) },
                                },
                            ],
                            stop_reason: "tool_use" as const,
                            usage,
                            delayMs: LATENCY_MS,
                        };
                    }
                    next = steps[step] ?? { text: `ANSWER-${turn} once more.` };
                    step += 1;
                }
                if ("bash" in next) {
                    const input =
                        HARNESS === "opencode"
                            ? { command: next.bash, description: `show ${next.bash}` }
                            : { command: next.bash };
                    return {
                        content: [
                            {
                                type: "tool_use",
                                id: `toolu_h296_${turn}_${step}`,
                                name: "bash",
                                input,
                            },
                        ],
                        stop_reason: "tool_use" as const,
                        usage,
                        delayMs: LATENCY_MS,
                    };
                }
                return {
                    text: "text" in next ? next.text : `ANSWER-${turn}.`,
                    usage,
                    delayMs: LATENCY_MS,
                };
            });

            /** Set while a kill waits for the first request that shows a boundary the daemon has just moved. */
            /** The disturbance of the turn in hand: the case itself, or what the case `mixed` drew. */
            let now = CASE;
            let state = (SEED * 2654435761 + 97) >>> 0;
            const random = (): number => {
                state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
                return state / 4294967296;
            };
            let killArmed = false;
            let killed: (() => void) | undefined;
            const lastBoundary = new Map<string, string>();
            /** How many more requests reach the provider before the stopped daemon goes on. */
            let stalled = 0;
            const before = async (): Promise<void> => {
                switch (now) {
                    case "restart":
                        await rig.crashDaemon();
                        await rig.startDaemon();
                        note(
                            "daemon-restarted",
                            "SIGKILL between two turns, then started on the same data root",
                        );
                        break;
                    case "away":
                        await rig.crashDaemon();
                        note("daemon-ended", "SIGKILL; it stays away for this turn");
                        break;
                    case "kill":
                        killArmed = true;
                        note(
                            "kill-armed",
                            "the harness is ended at the first request that shows a boundary the daemon has just moved",
                        );
                        break;
                    case "stall":
                    case "two-stalls":
                        stalled = now === "stall" ? 1 : steps.length;
                        await rig.pauseDaemon();
                        note(
                            "daemon-stopped",
                            `SIGSTOP; it goes on when ${stalled} request(s) of this turn have reached the provider`,
                        );
                        break;
                    case "refuse":
                        rig.refuse(true);
                        note(
                            "refusing",
                            "a plugin behind Eidnara's puts the harness's own messages back for this turn",
                        );
                        break;
                    case "fork":
                        note("forked", await rig.fork());
                        break;
                    case "undo":
                        note("undone", await rig.undo(`PROMPT-${turn - UNDO_BACK}`));
                        break;
                    case "compact":
                        note("compacted", await rig.compact());
                        break;
                    case "other-harness":
                        note(
                            "other-harness",
                            await rig.otherHarness(
                                turn,
                                (body, session) => void observe(body, session, true),
                            ),
                        );
                        break;
                    default:
                        break;
                }
            };
            const after = async (): Promise<void> => {
                if (SAYS_STATUS)
                    note(
                        "status",
                        await rig
                            .status()
                            .catch((error) => `unread: ${String(error).slice(0, 200)}`),
                    );
                if (now === "away") {
                    await rig.startDaemon();
                    note("daemon-started", "on the same data root");
                }
                if (now === "refuse") {
                    rig.refuse(false);
                    note("refusing-ended");
                }
                if (now === "stall" || now === "two-stalls") {
                    stalled = 0;
                    await rig.resumeDaemon();
                }
            };
            onRequest = (row) => {
                const boundary = row.daemon?.boundaryId ?? "";
                const moved =
                    lastBoundary.has(row.session) && lastBoundary.get(row.session) !== boundary;
                lastBoundary.set(row.session, boundary);
                if (stalled > 0) {
                    stalled -= 1;
                    if (stalled === 0) {
                        note("daemon-goes-on", "SIGCONT");
                        void rig.resumeDaemon();
                    }
                }
                if (killArmed && moved) {
                    killArmed = false;
                    note(
                        "kill",
                        `request ${row.n} shows the boundary ${boundary} for the first time; the harness is ended before it is answered`,
                    );
                    killed?.();
                    return {
                        text: "an answer that never arrives",
                        usage: { input_tokens: row.tokens, output_tokens: 5 },
                        delayMs: 20_000,
                    };
                }
                return null;
            };
            for (turn = 1; turn <= TURNS; turn += 1) {
                steps = stepsOf(turn);
                step = 0;
                const disturbed =
                    CASE === "mixed" ? turn > 12 && random() < MIX_RATE : AT.includes(turn);
                if (CASE === "mixed" && disturbed)
                    now = MIX[Math.floor(random() * MIX.length)] ?? "restart";
                try {
                    if (disturbed)
                        await before().catch((error) =>
                            note("disturbance-failed", `${now}: ${String(error).slice(0, 300)}`),
                        );
                    const kill = new Promise<"killed">((resolve) => {
                        killed = () => resolve("killed");
                    });
                    const sent = rig.prompt(promptOf(turn), 180_000).then(() => "done" as const);
                    sent.catch(() => undefined);
                    if ((await Promise.race([sent, kill])) === "killed") {
                        await rig.killHarness();
                        await rig.startHarness();
                        note("harness-started-anew", `session ${rig.session()}`);
                    }
                } catch (error) {
                    note("turn-failed", String(error).slice(0, 600));
                    if (CASE === "kill" || CASE === "mixed") {
                        await rig.killHarness().catch(() => undefined);
                        await rig.startHarness();
                        note("harness-started-anew", "behind a failed turn");
                    }
                }
                if (disturbed)
                    await after().catch((error) =>
                        note("after-failed", String(error).slice(0, 400)),
                    );
                // No pause ahead of a disturbed turn, so that a restart falls right behind the last request.
                if (TURN_GAP_MS > 0 && !AT.includes(turn + 1)) await Bun.sleep(TURN_GAP_MS);
                if (turn % 20 === 0)
                    console.log(
                        `h296 ${HARNESS} ${CASE}: turn ${turn}, ${rows.length} requests, ${rows.filter((row) => row.differences.length > 0).length} differ`,
                    );
            }
            await Bun.sleep(1_500);
            const differing = rows.filter((row) => row.differences.length > 0);
            const kinds: Record<string, number> = {};
            for (const row of differing)
                for (const { kind } of row.differences) kinds[kind] = (kinds[kind] ?? 0) + 1;
            const checks = rows.map((row) => row.checkMs).sort((a, b) => a - b);
            await Promise.allSettled(routeAsked);
            const routeAnswered = routeRows.filter(({ error }) => error === undefined);
            const routeTimes = routeAnswered
                .map(({ routeMs, compareMs }) => routeMs + compareMs)
                .sort((a, b) => a - b);
            const summary = {
                harness: HARNESS,
                case: CASE,
                at: AT,
                turns: TURNS,
                requests: rows.length,
                differingRequests: differing.length,
                firstDifferingTurn: differing[0]?.turn ?? null,
                firstDifferingRequest: differing[0]?.n ?? null,
                kinds,
                checkMs: {
                    median: checks[Math.floor(checks.length / 2)] ?? null,
                    p95: checks[Math.floor(checks.length * 0.95)] ?? null,
                    max: checks.at(-1) ?? null,
                    total: Math.round(checks.reduce((sum, value) => sum + value, 0)),
                },
                ...(ROUTE
                    ? {
                          route: {
                              asked: routeRows.length,
                              answered: routeAnswered.length,
                              sameVersion: routeAnswered.filter(({ sameVersion }) => sameVersion)
                                  .length,
                              sameVerdict: routeAnswered.filter(
                                  ({ route, store }) => route.length > 0 === store.length > 0,
                              ).length,
                              sameKinds: routeAnswered.filter(
                                  ({ route, store }) => route.join("+") === store.join("+"),
                              ).length,
                              sameKindsAtOneVersion: routeAnswered.filter(
                                  ({ route, store, sameVersion }) =>
                                      sameVersion && route.join("+") === store.join("+"),
                              ).length,
                              medianMs: routeTimes[Math.floor(routeTimes.length / 2)] ?? null,
                              p95Ms: routeTimes[Math.floor(routeTimes.length * 0.95)] ?? null,
                              maxMs: routeTimes.at(-1) ?? null,
                          },
                      }
                    : {}),
                typedNotHeldByDaemon: (() => {
                    try {
                        const held = new Set(
                            markersHeld(rig.dbPath, [...new Set(rows.map((row) => row.session))]),
                        );
                        return Array.from(
                            { length: TURNS },
                            (_, index) => `PROMPT-${index + 1}`,
                        ).filter((marker) => !held.has(marker));
                    } catch (error) {
                        return [`unread: ${String(error).slice(0, 100)}`];
                    }
                })(),
                latencyMs: LATENCY_MS,
                lastDaemon: rows.at(-1)?.daemon ?? null,
                lastRequest: rows.at(-1)?.request ?? null,
            };
            writeFileSync(join(OUT, "summary.json"), JSON.stringify(summary, null, 1));
            writeFileSync(join(OUT, "plugin.log"), rig.pluginLog());
            writeFileSync(join(OUT, "daemon.log"), rig.daemonLog().slice(-2_000_000));
            console.log(JSON.stringify(summary));
        } finally {
            await rig.dispose().catch((error) => console.error("dispose:", error));
            rmSync(scratch, { recursive: true, force: true });
        }
    }, 3_600_000);
});
