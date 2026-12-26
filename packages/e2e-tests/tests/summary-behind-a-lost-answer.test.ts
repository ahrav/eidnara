/**
 * A pass whose answer was lost can have been done all the same, and the daemon can be writing a summary since. The plugin
 * sends the pass again and does not ask for that run first (D84). Over a real daemon, with every call of the summarizer's
 * model written down: the second pass takes nothing away from the run and begins no other one for the same messages. A run
 * lives in the daemon's process, so one that ends with it is begun once more, and once alone.
 */
import { afterEach, beforeAll, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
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
const SESSION = "lost-answer";
/** The messages alone are longer than this window, so a request without an answer waits for the daemon. */
const WINDOW = 70_000;
/** A run begins from 85 percent of the window on. */
const USED = 60_200;
const FIRST_MESSAGES = 201;
const FILL =
    "The build reads its settings from a file and writes down what it found there. ".repeat(30);

interface Answer {
    status?: string;
    history_summarizer?: { fired?: boolean; started?: boolean; no_fire?: string };
}
interface Row {
    start_message_id: string;
    end_message_id: string;
}
interface Status {
    history_segments: Row[];
    history_summarizer: { run_alive?: boolean };
}

async function until(isSo: () => Promise<boolean> | boolean, what: string, withinMs = 60_000) {
    for (const end = Date.now() + withinMs; !(await isSo()); await Bun.sleep(20))
        if (Date.now() > end) throw new Error(`waited in vain for ${what}`);
}

describe.skipIf(!prereqs.ok)("a pass that is sent again because its answer was lost", () => {
    let fixtureBin: string;
    let root: string;
    let stack: HermeticHostStack;
    let calls: string;
    let close: (() => void) | undefined;

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    beforeEach(async () => {
        root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-lost-answer-")));
        calls = join(root, "summarizer-calls.jsonl");
        const dataDir = join(root, "data");
        mkdirSync(dataDir);
        stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin,
            startTimeoutMs: 120_000,
            daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_DUMP: calls },
        });
        await awaitStore(stack, root);
    }, 180_000);

    afterEach(async () => {
        close?.();
        close = undefined;
        await stack?.stop();
        rmSync(root, { recursive: true, force: true });
    });

    /** The numbers of the messages that each call of the summarizer's model was asked to tell, over all daemons. */
    const asked = (): number[][] => {
        if (!existsSync(calls)) return [];
        const lines = readFileSync(calls, "utf8").split("\n").filter(Boolean);
        return lines.map((line) => {
            const { prompt } = JSON.parse(line) as { prompt: string };
            const part = /<new_messages>([\s\S]*?)<\/new_messages>/.exec(prompt)?.[1] ?? "";
            return [...part.matchAll(/message (\d+) body/g)].map(([, n]) => Number(n));
        });
    };

    const status = async (): Promise<Status> =>
        (await stack.contextRequest(
            { project_root: root, harness: "opencode", session: SESSION },
            {
                method: "session.status",
                session_id: SESSION,
                include_history_segments_after_seq: -1,
            },
        )) as unknown as Status;
    const isIdle = async (): Promise<boolean> =>
        (await status()).history_summarizer.run_alive === false;
    /** The first and the last message under the stored summaries, `undefined` without one. */
    const told = async (): Promise<[number, number] | undefined> => {
        const rows = (await status()).history_segments;
        const [first, last] = [rows[0], rows.at(-1)];
        const numberOf = (block: string): number => Number(/^m(\d+)/.exec(block)?.[1]);
        return first && last && [numberOf(first.start_message_id), numberOf(last.end_message_id)];
    };

    /**
     * A conversation of OpenCode through the plugin's transform. The answer of the first pass that begins a run is lost
     * behind the daemon, and `between` runs ahead of whatever the plugin asks next.
     */
    async function talk(between: () => Promise<void>) {
        const { adapter, transport, maps, limits } = await pluginModules();
        // The suite's process is one of Pi for the plugin, which then looks up no window of OpenCode's models.
        const window = spyOn(limits, "resolveTrustedContextLimit").mockReturnValue(WINDOW);
        const connected = transport.createHostModuleClient(stack.connectionFile);
        close = () => {
            window.mockRestore();
            connected.disconnect();
        };
        let behindTheLoss: Promise<void> | undefined;
        /** What the daemon said to each whole pass behind the lost one. */
        const answers: Answer[] = [];
        const moduleClient = {
            async call(args: { method: string }): Promise<unknown> {
                await behindTheLoss;
                const answer = (await connected.call(args)) as Answer;
                if (args.method !== "transform" || answer.status !== "ok") return answer;
                if (behindTheLoss) {
                    answers.push(answer);
                    return answer;
                }
                const run = answer.history_summarizer;
                if (run?.fired !== true || run.started === false) return answer;
                behindTheLoss = between();
                throw new HostCallError(
                    "outcome_unknown",
                    "the answer was lost",
                    "request_deadline",
                );
            },
            endBackoff: () => connected.endBackoff(),
        };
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
            },
            { moduleClient, projectRoot: root },
        );
        let length = FIRST_MESSAGES - 2;
        /** One request behind the next prompt, and the text that goes to the model. */
        const ask = async (): Promise<string[]> => {
            length += 2;
            // A summary of one row that names its messages alone, whatever the part.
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
                        time: { created: BASE_MS + n * 1_000 },
                        ...(isPrompt
                            ? {}
                            : { providerID: "anthropic", modelID: "claude-sonnet-4-5" }),
                    },
                    parts: [{ id: `p${n}`, type: "text", text: `${body(n)} ${FILL}` }],
                };
            });
            const output = { messages };
            await transform.run(SESSION, output);
            return output.messages.map(textOf);
        };
        /** Asks until the answer of a pass that began a run is lost, and that request has gone out by a later one. */
        const loses = async (): Promise<void> => {
            for (let tries = 0; !behindTheLoss; tries += 1) {
                if (tries === 10) throw new Error("no pass began a run");
                await ask();
            }
        };
        return { ask, loses, answers };
    }

    it("leaves the run its summary, and begins no second one, where the daemon lives on", async () => {
        await stack.blockNextBackendCall();
        const { ask, loses, answers } = await talk(async () => {
            await until(async () => (await stack.backendCounters()).blocked === 1, "the call");
        });
        const request = loses();
        await Promise.race([request, until(() => answers.length > 0, "the second pass")]);
        // The model is still writing.
        expect(answers.map((answer) => answer.history_summarizer?.no_fire)).toContain("busy");
        expect((await status()).history_summarizer.run_alive).toBe(true);
        expect(await told()).toBeUndefined();
        expect((await stack.backendCounters()).started).toBe(1);

        expect(await stack.releaseBlockedBackendCall()).toBe(true);
        await request;
        await until(isIdle, "the end of the run");
        const [part] = asked();
        expect(await told()).toEqual([part?.[0] as number, part?.at(-1) as number]);

        // A request behind it shows it, and whatever run begins there takes other messages.
        let shown: string[] = [];
        for (let tries = 0; shown.length === 0 && tries < 5; tries += 1) {
            const [history = ""] = await ask();
            shown = segmentRanges(history);
            await until(isIdle, "the end of a later run");
        }
        expect(shown[0]).toStartWith(`${part?.[0]}-`);
        const messages = asked().flat();
        expect(messages.filter((n, at) => messages.indexOf(n) !== at)).toEqual([]);
    }, 240_000);

    it("begins the run once more, and once alone, where the daemon is started anew in between", async () => {
        await stack.blockNextBackendCall();
        const { ask, loses } = await talk(async () => {
            await until(async () => (await stack.backendCounters()).blocked === 1, "the call");
            await stack.restartHost();
            await awaitStore(stack, root);
            await stack.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        });
        await loses();
        await until(isIdle, "the end of the look for the lost run");
        // The run ended with its daemon. The new one pauses for a minute ahead of the next, so this request begins none.
        await ask();
        await until(isIdle, "the end of a pass");
        expect(await told()).toBeUndefined();
        expect((await stack.backendCounters()).started).toBe(0);

        const isStored = async (): Promise<boolean> => {
            await ask();
            await until(isIdle, "the end of a run");
            // One can have begun and ended between the two, and another request would begin the next.
            const isTold = (await told()) !== undefined;
            if (!isTold) await Bun.sleep(3_000);
            return isTold;
        };
        await until(isStored, "the summary of the second run", 120_000);
        const [lost, again, ...others] = asked();
        expect(again?.[0]).toBe(lost?.[0] as number);
        expect(await told()).toEqual([again?.[0] as number, again?.at(-1) as number]);
        expect(others).toEqual([]);
        expect((await stack.backendCounters()).started).toBe(1);
    }, 300_000);
});
