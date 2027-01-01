/**
 * The stop key ends the summary that the stopped request waits for (`session.summary.cancel`, Section 7.10.5 of the wire
 * document). Over a real daemon and the plugin's own transport, in OpenCode's transform: the model's call is cancelled,
 * the session has no run and no summary, and the next request, sent at once, begins the summary anew, waits for it
 * and goes out with it.
 */
import { afterEach, beforeAll, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    awaitStore,
    BASE_MS,
    body,
    pluginModules,
    segmentRanges,
    textOf,
} from "../src/pi-runner/rust-fixture";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const prereqs = detectRustModePrereqs();
const SESSION = "stopped-wait";
/** The messages alone are longer than this window, so a request waits for the summary that its pass began. */
const WINDOW = 70_000;
/** A run begins from 85 percent of the window on. */
const USED = 60_200;
const FILL =
    "The build reads its settings from a file and writes down what it found there. ".repeat(30);
/** An answer whose request the provider counted at the window, so the request behind it would pass the limit. */
const ANSWERED = {
    providerID: "anthropic",
    modelID: "claude-sonnet-4-5",
    tokens: { input: WINDOW, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
};

interface Status {
    history_segments: unknown[];
    history_summarizer: {
        run_alive?: boolean;
        recent_firings: { outcome?: { kind: string; class?: string } }[];
    };
}

async function until(isSo: () => Promise<boolean> | boolean, what: string, withinMs = 60_000) {
    for (const end = Date.now() + withinMs; !(await isSo()); await Bun.sleep(20))
        if (Date.now() > end) throw new Error(`waited in vain for ${what}`);
}

describe.skipIf(!prereqs.ok)("a request that waits for a summary and is stopped", () => {
    let fixtureBin: string;
    let root: string;
    let stack: HermeticHostStack;
    let close: (() => void) | undefined;

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    beforeEach(async () => {
        root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-stopped-wait-")));
        const dataDir = join(root, "data");
        mkdirSync(dataDir);
        stack = await HermeticHostStack.start({ dataDir, fixtureBin, startTimeoutMs: 120_000 });
        await awaitStore(stack, root);
    }, 180_000);

    afterEach(async () => {
        close?.();
        close = undefined;
        await stack?.stop();
        rmSync(root, { recursive: true, force: true });
    });

    const status = async (): Promise<Status> =>
        (await stack.contextRequest(
            { project_root: root, harness: "opencode", session: SESSION },
            {
                method: "session.status",
                session_id: SESSION,
                include_history_segments_after_seq: -1,
            },
        )) as unknown as Status;

    it("ends the run with the wait in OpenCode, and the next request has the summary made anew", async () => {
        const { adapter, transport, maps, limits } = await pluginModules();
        // The suite's process is one of Pi for the plugin, which then looks up no window of OpenCode's models.
        const window = spyOn(limits, "resolveTrustedContextLimit").mockReturnValue(WINDOW);
        const connected = transport.createHostModuleClient(stack.connectionFile);
        close = () => {
            window.mockRestore();
            connected.disconnect();
        };
        /** What the daemon said of a run to each pass, and each stop that the plugin sent. */
        const passes: (string | undefined)[] = [];
        const stops: unknown[] = [];
        const moduleClient = {
            async call(args: { method: string; body: unknown }): Promise<unknown> {
                const answered = connected.call(args);
                if (args.method === "session.summary.cancel") stops.push(args.body);
                const answer = (await answered) as {
                    history_summarizer?: { fired?: boolean; no_fire?: string };
                };
                const run = answer.history_summarizer;
                if (args.method === "transform") passes.push(run?.fired ? "fired" : run?.no_fire);
                return answer;
            },
            endBackoff: () => connected.endBackoff(),
        };
        const waits: string[] = [];
        const contextUsageMap = new maps.BoundedSessionMap(8);
        const transform = adapter.createRustModeTransform(
            {
                client: {
                    app: { agents: async () => ({ data: [] }) },
                    session: { get: async () => ({ data: { directory: root } }) },
                },
                contextUsageMap,
                historyBudgetPercentage: 0.15,
                clearReasoningAge: 50,
                cacheTtl: "5m",
                directory: root,
                sessionDirectoryBySession: new Map(),
                isSubagentSession: () => false,
                systemPromptHashFor: () => "",
                onSummaryWait: (_: string, wait: string) => waits.push(wait),
            },
            { moduleClient, projectRoot: root },
        );
        let length = 199;
        /** One request behind the next prompt, and the text that goes to the model. */
        const ask = async (): Promise<string[]> => {
            length += 2;
            await stack.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
            const usage = { percentage: (USED / WINDOW) * 100, inputTokens: USED };
            contextUsageMap.set(SESSION, { usage, updatedAt: Date.now() });
            const messages: unknown[] = Array.from({ length }, (_, index) => {
                const n = index + 1;
                const isPrompt = n % 2 === 1;
                return {
                    info: {
                        id: `m${n}`,
                        sessionID: SESSION,
                        role: isPrompt ? "user" : "assistant",
                        time: { created: BASE_MS + n * 1_000, completed: BASE_MS + n * 1_000 },
                        ...(isPrompt ? {} : { ...ANSWERED, finish: "stop" }),
                    },
                    parts: [{ id: `p${n}`, type: "text", text: `${body(n)} ${FILL}` }],
                };
            });
            const output = { messages };
            await transform.run(SESSION, output);
            return output.messages.map(textOf);
        };

        await stack.blockNextBackendCall();
        // The first passes of a session begin no run, so the prompts go on until a request waits for one.
        let stopped: Promise<string[]> | undefined;
        for (let tries = 0; !waits.includes("begins"); tries += 1) {
            if (tries === 10) throw new Error("no request waited for a summary");
            let isOver = false;
            stopped = ask().finally(() => {
                isOver = true;
            });
            await until(() => isOver || waits.includes("begins"), "a pass");
        }
        await until(async () => (await stack.backendCounters()).blocked === 1, "the model's call");
        expect((await status()).history_summarizer.run_alive).toBe(true);

        // The person presses the stop key, and sends the next message at once.
        const behind = passes.length;
        transform.turnOver(SESSION);
        await stopped;
        const [history = ""] = await ask();

        expect(stops).toEqual([{ method: "session.summary.cancel", session_id: SESSION }]);
        // One call of the model was cancelled, and a later one gave the summary.
        expect((await stack.backendCounters()).cancelled).toBe(1);
        const ended = (await status()).history_summarizer.recent_firings.map(
            ({ outcome }) => outcome?.class ?? outcome?.kind,
        );
        expect(ended.slice(0, 2)).toEqual(["invalidated", "published"]);
        // The pass of the next request stood behind the answer to the stop, so it met no run and began its own,
        // and the request waited for that one and went out with its summary.
        expect([passes[behind - 1], passes[behind]]).toEqual(["fired", "fired"]);
        expect(segmentRanges(history)).not.toEqual([]);
        expect(waits).toEqual(["begins", "begins"]);
    }, 240_000);
});
