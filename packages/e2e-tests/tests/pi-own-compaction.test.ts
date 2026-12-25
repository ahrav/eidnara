/**
 * Pi's own compaction inside a session that Eidnara folds.
 *
 * A request the provider refuses for its length is handed back to Pi (`session_before_compact`,
 * reason `overflow`): Pi writes a summary with its own model and keeps its newest messages. Where
 * that cut lies behind the daemon's rendered boundary, the array no longer holds the boundary's
 * message and the daemon resets the session's history (host-wire-protocol 7.10.4). These tests
 * state what the requests behind that compaction hold.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import {
    awaitStore,
    type Binaries,
    buildBinaries,
    memoryId,
    occurrences,
    openPiSession,
    pluginModules,
    segmentRanges,
    startFixture as startSeededFixture,
    textOf,
    userConfig,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { detectRustModePrereqs, HermeticHostStack } from "../src/rust-runner/hermetic-host";

type Json = Record<string, unknown>;
type Entry = {
    id: string;
    type: string;
    summary?: string;
    firstKeptEntryId?: string;
    fromHook?: boolean;
};

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rust.ok && pi.ok;

// Pi refuses a compaction that keeps fewer tokens than `keepRecentTokens`; these transcripts are short.
const SETTINGS = { compaction: { enabled: true, keepRecentTokens: 1 } };
const COMPACTION_OFF = { compaction: { enabled: false } };
const OVERFLOW = "prompt is too long: 213462 tokens > 200000 maximum";
const TOKEN = "zq17";
const STATEMENT = `From now on, name every temporary file with the prefix ${TOKEN}.`;
const OWN_SUMMARY = `PI-OWN-SUMMARY. The user's standing rule, word for word: ${STATEMENT}`;
const TURN_PREFIX = "PI-TURN-PREFIX. The user sent the request the provider refused.";
const MEMORY = { category: "PROJECT_RULES", text: "Every release note names its reviewer." };
const PROJECT_MEMORY = "<project-memory>";
const EMPTY_HISTORY = "<session-history></session-history>";

interface Harness {
    session: { prompt(text: string): Promise<void>; messages: { role?: string }[] };
    sessionManager: { getEntries(): Entry[] };
    requests: { messages: unknown[]; systemPrompt: string | undefined }[];
    respond(steps: unknown[]): void;
    dispose(): Promise<void>;
}

function assistant(
    content: unknown[],
    stopReason: "stop" | "toolUse" | "error",
    errorMessage?: string,
) {
    return {
        role: "assistant",
        content,
        api: "faux",
        provider: "faux",
        model: "faux-model",
        usage: {
            input: 0,
            output: 0,
            cacheRead: 0,
            cacheWrite: 0,
            totalTokens: 0,
            cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
        },
        stopReason,
        ...(errorMessage ? { errorMessage } : {}),
        timestamp: Date.now(),
    };
}
const says = (text: string) => assistant([{ type: "text", text }], "stop");

function compactions(harness: Harness): Entry[] {
    return harness.sessionManager.getEntries().filter((entry) => entry.type === "compaction");
}

async function eventually(check: () => boolean, budgetMs = 10_000): Promise<void> {
    const deadline = Date.now() + budgetMs;
    while (!check()) {
        if (Date.now() > deadline) throw new Error(`condition did not hold within ${budgetMs} ms`);
        await Bun.sleep(10);
    }
}

async function recordTransforms() {
    const { transport } = await pluginModules();
    const calls: { body: Json; answer: Json }[] = [];
    const original = transport.HostModuleTransport.prototype.call;
    transport.HostModuleTransport.prototype.call = async function recorded(
        this: unknown,
        args: { method: string; body: Json },
    ) {
        const answer = await original.call(this, args);
        if (args.method === "transform") calls.push({ body: args.body, answer: answer as Json });
        return answer;
    };
    return {
        calls,
        restore() {
            transport.HostModuleTransport.prototype.call = original;
        },
    };
}

/** Stores one verified project memory for `project` through a Pi session of its own. */
async function seedMemory(
    stack: { connectionFile: string; memorySeed: (...args: string[]) => Promise<Json> },
    root: string,
    project: string,
    config: Json = {},
): Promise<string> {
    const { agent, extension } = await pluginModules();
    const configHome = join(root, "seed-config");
    mkdirSync(project, { recursive: true });
    userConfig(configHome, stack.connectionFile, config);
    const saved = process.env.XDG_CONFIG_HOME;
    process.env.XDG_CONFIG_HOME = configHome;
    extension.__test.clearPiEidnaraActive();
    const setup = (await agent.createTestAgentSession({
        cwd: project,
        extensionFactories: [extension.default],
        contextWindow: 1_000_000,
        tools: ["eidnara_memory"],
    })) as Harness;
    try {
        setup.respond([
            assistant(
                [
                    {
                        type: "toolCall",
                        id: "call-memory-create",
                        name: "eidnara_memory",
                        arguments: {
                            action: "create",
                            content: MEMORY.text,
                            category: MEMORY.category,
                        },
                    },
                ],
                "toolUse",
            ),
            says("recorded"),
        ]);
        await setup.session.prompt("Record this workspace convention as project memory.");
        const result = setup.session.messages.find((message) => message.role === "toolResult");
        const anchor = /"objectId":"(mem_[0-9a-f]{32})"/.exec(textOf(result))?.[1];
        if (!anchor) throw new Error("eidnara_memory create returned no object id");
        const seeded = memoryId("pi-own-compaction");
        const admitted = await stack.memorySeed(anchor, seeded, MEMORY.category, MEMORY.text);
        expect([admitted.effectiveMaturity, admitted.visibility]).toEqual([
            "verified",
            "automatic",
        ]);
        return `${seeded}: ${MEMORY.text}`;
    } finally {
        await setup.dispose();
        if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = saved;
    }
}

describe.skipIf(!active)("pi's own compaction inside a session Eidnara folds", () => {
    let binaries: Binaries;
    const roots: string[] = [];

    beforeAll(async () => {
        binaries = await buildBinaries();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
    });

    it("behind Pi's own compaction at a refusal for length, each request holds the project memory and Pi's summary once, and no fold", async () => {
        const f = await startSeededFixture(binaries, ["pi-own"]);
        roots.push(f.root);
        const project = join(f.root, "own");
        const line = await seedMemory(f.stack as never, f.root, project);
        const run = await openPiSession(f.root, f.stack, "pi-own", project, SETTINGS);
        const harness = run.harness as unknown as Harness;
        const recorded = await recordTransforms();
        try {
            await harness.session.prompt("first");
            const folded = (harness.requests.at(-1)?.messages ?? []).map(textOf);
            expect(segmentRanges(folded[0] as string)).toHaveLength(20);
            expect(folded[0]).toContain(`\n${line}\n`);
            // Eidnara's eviction writes the fold into Pi's session, without the project memory.
            await eventually(() => compactions(harness).length === 1);
            const evicted = compactions(harness)[0]?.summary ?? "";
            expect(segmentRanges(evicted)).toHaveLength(20);
            expect(evicted).not.toContain(PROJECT_MEMORY);

            await harness.session.prompt(STATEMENT);
            await harness.session.prompt("third");

            harness.respond([
                assistant([], "error", OVERFLOW),
                says(OWN_SUMMARY),
                says(TURN_PREFIX),
                says("answer behind the compaction"),
            ]);
            const sent = harness.requests.length;
            await harness.session.prompt("the request the provider refuses for its length");
            // The refused request, Pi's two summary calls, and the request again.
            expect(harness.requests.length - sent).toBe(4);
            const own = compactions(harness).at(-1);
            expect(compactions(harness)).toHaveLength(2);
            expect(own?.fromHook).not.toBe(true);
            expect(own?.summary).toContain(STATEMENT);

            // Pi's model read the fold as the previous summary, and no project memory.
            const summaryCall = JSON.stringify(harness.requests[sent + 1]);
            expect(summaryCall).toContain("<previous-summary>");
            expect(summaryCall).toContain("## 1-2 ·");
            expect(summaryCall).toContain(STATEMENT);
            expect(summaryCall).not.toContain(PROJECT_MEMORY);
            expect(JSON.stringify(harness.requests[sent + 2])).not.toContain(PROJECT_MEMORY);

            // The pass behind the compaction names no boundary, and the daemon answers with none.
            expect(recorded.calls.at(-1)?.body.boundary).toBeNull();
            expect(recorded.calls.at(-1)?.answer.status).toBe("ok");
            expect(recorded.calls.at(-1)?.answer.boundary).toBeNull();

            await harness.session.prompt("one turn later");
            await harness.session.prompt("two turns later");
            const behind = harness.requests.slice(sent + 3);
            expect(behind).toHaveLength(3);
            for (const request of behind) {
                const served = request.messages.map(textOf);
                const wire = JSON.stringify(request.messages);
                // The fold is gone from the daemon and stands in Pi's summary alone.
                expect(served[0]).toContain(EMPTY_HISTORY);
                expect(occurrences(wire, "## 1-2 ·")).toBe(0);
                expect(occurrences(wire, PROJECT_MEMORY)).toBe(1);
                expect(served[0]).toContain(`\n${line}\n`);
                expect(occurrences(wire, "PI-OWN-SUMMARY")).toBe(1);
                expect(occurrences(wire, TOKEN)).toBe(1);
            }
        } finally {
            recorded.restore();
            await run.close();
            await f.stack.stop().catch(() => undefined);
        }
    }, 300_000);

    it("answers a request refused for its length while an eviction is due", async () => {
        const f = await startSeededFixture(binaries, ["pi-due"]);
        roots.push(f.root);
        const run = await openPiSession(f.root, f.stack, "pi-due", join(f.root, "due"), SETTINGS);
        const harness = run.harness as unknown as Harness;
        // A provider with a window: the session's first request, which Eidnara folds, is over it
        // by a twentieth. Pi's own summary call and the request behind Pi's own compaction fit.
        let limit: number | undefined;
        const sizes: number[] = [];
        const byLength = (context: { messages: { role?: string }[] }) => {
            const conversation = context.messages.filter((message) => message.role !== "system");
            const size = JSON.stringify(conversation).length;
            sizes.push(size);
            limit ??= Math.floor(size * 0.95);
            return size > limit ? assistant([], "error", OVERFLOW) : says("ok");
        };
        harness.respond(Array.from({ length: 8 }, () => byLength));
        try {
            // The pass of this request acknowledges the boundary; no eviction has committed yet.
            await harness.session.prompt("first");
            const last = harness.session.messages.at(-1) as { role?: string; stopReason?: string };
            // README, Configuration: "Pi compacts and asks again after an error that it takes for
            // a refusal for length". The request Pi asks again fits the window.
            expect([last.role, last.stopReason]).toEqual(["assistant", "stop"]);
            expect(sizes.at(-1)).toBeLessThanOrEqual(limit as number);
        } finally {
            await run.close();
            await f.stack.stop().catch(() => undefined);
        }
    }, 300_000);

    it("answers a request refused for its length once the eviction has committed", async () => {
        const f = await startSeededFixture(binaries, ["pi-evicted"]);
        roots.push(f.root);
        const run = await openPiSession(
            f.root,
            f.stack,
            "pi-evicted",
            join(f.root, "evicted"),
            SETTINGS,
        );
        const harness = run.harness as unknown as Harness;
        try {
            await harness.session.prompt("first");
            await eventually(() => compactions(harness).length === 1);
            // The same provider as in the test above, from the second request on.
            let limit: number | undefined;
            const sizes: number[] = [];
            const byLength = (context: { messages: { role?: string }[] }) => {
                const conversation = context.messages.filter(
                    (message) => message.role !== "system",
                );
                const size = JSON.stringify(conversation).length;
                sizes.push(size);
                limit ??= Math.floor(size * 0.95);
                return size > limit ? assistant([], "error", OVERFLOW) : says("ok");
            };
            harness.respond(Array.from({ length: 8 }, () => byLength));
            await harness.session.prompt("second");
            const last = harness.session.messages.at(-1) as { role?: string; stopReason?: string };
            expect([last.role, last.stopReason]).toEqual(["assistant", "stop"]);
            expect(sizes.at(-1)).toBeLessThanOrEqual(limit as number);
            // The refused request, Pi's two summary calls, and the request again.
            expect(sizes).toHaveLength(4);
            expect(compactions(harness).map((entry) => entry.fromHook === true)).toEqual([
                true,
                false,
            ]);
        } finally {
            await run.close();
            await f.stack.stop().catch(() => undefined);
        }
    }, 300_000);

    it("a /compact typed in a folded session evicts or is cancelled, and the requests behind it hold the fold, the project memory and the statement", async () => {
        const f = await startSeededFixture(binaries, ["pi-typed"]);
        roots.push(f.root);
        const project = join(f.root, "typed");
        const line = await seedMemory(f.stack as never, f.root, project);
        const run = await openPiSession(f.root, f.stack, "pi-typed", project, SETTINGS);
        const harness = run.harness as unknown as Harness & {
            session: { compact(instructions?: string): Promise<unknown> };
        };
        const typed = (instructions?: string) =>
            harness.session.compact(instructions).then(
                () => "compacted",
                (error: Error) => error.message,
            );
        const holds = (m0: string) => {
            const request = harness.requests.at(-1);
            const wire = JSON.stringify(request?.messages ?? []);
            expect(textOf(request?.messages[0])).toBe(m0);
            expect(occurrences(wire, PROJECT_MEMORY)).toBe(1);
            expect(occurrences(wire, line)).toBe(1);
        };
        try {
            // The user stops the first run, so no eviction is scheduled behind it.
            harness.respond([assistant([{ type: "text", text: "cut" }], "aborted" as never)]);
            await harness.session.prompt("first");
            const m0 = textOf(harness.requests.at(-1)?.messages[0]);
            expect(segmentRanges(m0)).toHaveLength(20);
            expect(compactions(harness)).toHaveLength(0);

            // With an eviction due, `/compact` commits it: the fold, without the project memory.
            expect(await typed()).toBe("compacted");
            expect(compactions(harness)).toHaveLength(1);
            expect(compactions(harness)[0]?.fromHook).toBe(true);
            expect(compactions(harness)[0]?.firstKeptEntryId).toBe("m40");
            expect(segmentRanges(compactions(harness)[0]?.summary ?? "")).toHaveLength(20);
            expect(compactions(harness)[0]?.summary).not.toContain(PROJECT_MEMORY);

            await harness.session.prompt(STATEMENT);
            holds(m0);
            await Bun.sleep(100);

            // With nothing more folded, `/compact` is cancelled, its instructions with it.
            expect(await typed("keep the names")).toBe("Compaction cancelled");
            expect(compactions(harness)).toHaveLength(1);

            await harness.session.prompt("third");
            holds(m0);
            expect(occurrences(JSON.stringify(harness.requests.at(-1)?.messages), TOKEN)).toBe(1);
            // No model wrote a summary: one request a prompt.
            expect(harness.requests).toHaveLength(3);
        } finally {
            await run.close();
            await f.stack.stop().catch(() => undefined);
        }
    }, 300_000);

    it("with Eidnara's compaction off, behind Pi's own compaction at a refusal for length each request holds Pi's summary and the project memory once", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-own-off-")));
        roots.push(root);
        const dataDir = join(root, "data");
        mkdirSync(dataDir, { recursive: true });
        const { agent, extension } = await pluginModules();
        const saved = process.env.XDG_CONFIG_HOME;
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: binaries.fixtureBin,
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                ...COMPACTION_OFF,
                memory: { auto_capture: false },
            },
        });
        try {
            const project = join(root, "project");
            mkdirSync(project, { recursive: true });
            await awaitStore(stack, project);
            const line = await seedMemory(stack as never, root, project, COMPACTION_OFF);
            const configHome = join(root, "config");
            userConfig(configHome, stack.connectionFile, COMPACTION_OFF);
            process.env.XDG_CONFIG_HOME = configHome;
            extension.__test.clearPiEidnaraActive();
            const harness = (await agent.createTestAgentSession({
                cwd: project,
                extensionFactories: [extension.default],
                contextWindow: 1_000_000,
                settings: SETTINGS,
            })) as Harness;
            try {
                await harness.session.prompt(STATEMENT);
                await harness.session.prompt("second");
                harness.respond([
                    assistant([], "error", OVERFLOW),
                    says(OWN_SUMMARY),
                    says(TURN_PREFIX),
                    says("answer behind the compaction"),
                ]);
                const sent = harness.requests.length;
                await harness.session.prompt("the request the provider refuses for its length");
                // The refused request, Pi's two summary calls, and the request again.
                expect(harness.requests.length - sent).toBe(4);
                expect(compactions(harness)).toHaveLength(1);
                expect(compactions(harness)[0]?.fromHook).not.toBe(true);
                for (const call of harness.requests.slice(sent + 1, sent + 3)) {
                    const whole = JSON.stringify(call);
                    expect(whole).not.toContain(PROJECT_MEMORY);
                    expect(whole).not.toContain("<session-history>");
                }

                await harness.session.prompt("one turn later");
                await harness.session.prompt("two turns later");
                const behind = harness.requests.slice(sent + 3);
                expect(behind).toHaveLength(3);
                for (const request of behind) {
                    const served = request.messages.map(textOf);
                    const wire = JSON.stringify(request.messages);
                    expect(served[0]).toContain(EMPTY_HISTORY);
                    expect(occurrences(wire, PROJECT_MEMORY)).toBe(1);
                    expect(served[0]).toContain(`\n${line}\n`);
                    expect(occurrences(wire, "PI-OWN-SUMMARY")).toBe(1);
                    expect(occurrences(wire, TOKEN)).toBe(1);
                }
                expect(await stack.historySummarizerLive()).toBe(false);
            } finally {
                await harness.dispose();
            }
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
            await stack.stop().catch(() => undefined);
        }
    }, 300_000);
});

describe.skipIf(active || !PI_REQUIRED)("pi's own compaction prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
    });
});
