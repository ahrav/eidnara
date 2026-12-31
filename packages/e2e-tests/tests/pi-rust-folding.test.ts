import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { PiTestHarness } from "../src/pi-harness";
import {
    BASE_MS,
    type Binaries,
    body,
    buildBinaries,
    COVERED,
    CROSS_ROOT,
    compactionEnd,
    MESSAGES,
    noteCall,
    openCodeTranscript,
    openPiSession,
    pluginModules,
    segmentRanges,
    startFixture as startSeededFixture,
    textOf,
    untagged,
} from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { detectRustModePrereqs, type HermeticHostStack } from "../src/rust-runner/hermetic-host";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rust.ok && pi.ok;

/**
 * The segments of `served`, and the messages of `m1`..`m<count>` that it holds neither themselves nor under one.
 * In a session that the daemon counts from the row of an eviction on, `shift` is how far its numbers
 * in the new history, the first text, are behind those of the messages. The row itself tells the old ones.
 */
function told(served: string[], count: number, shift = 0): { segments: number; untold: number[] } {
    const raw = new Set(served.map((text) => /message (\d+) body$/.exec(text)?.[1]));
    // Every text, since a new m0 without a fold stands ahead of the row of an eviction, which holds the folds.
    const ranges = served.flatMap((text, index) =>
        segmentRanges(text).map((range) => {
            const [start, end] = range.split("-").map(Number) as [number, number];
            const by = index === 0 ? shift : 0;
            return [start === 1 ? 1 : start + by, end + by] as const;
        }),
    );
    const untold = Array.from({ length: count }, (_, index) => index + 1).filter(
        (n) => !raw.has(String(n)) && !ranges.some(([start, end]) => start <= n && n <= end),
    );
    return { segments: ranges.length, untold };
}

/** More one-block messages than the daemon's window cap holds: a request ends its window ahead of them. */
const LONG = 1_000;

/** Whether `served` is the output of a pass: its first text is then the history of Eidnara, empty or not. */
const isApplied = (served: string[]): boolean => served[0]?.includes("<session-history>") === true;

describe.skipIf(!active)("pi folding against the direct-host fixture", () => {
    let binaries: Binaries;
    const roots: string[] = [];
    const startFixture = async (sessions: string[]) => {
        const fixture = await startSeededFixture(binaries, sessions);
        roots.push(noteFixtureRoot(fixture.root));
        return fixture;
    };

    beforeAll(async () => {
        binaries = await buildBinaries();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    it("folds a Pi session to the m0, m1, and tail an equivalent OpenCode session gets", async () => {
        const f = await startFixture(["oc-parity", "pi-parity"]);
        const modules = await pluginModules();
        const project = join(f.root, "parity");
        const run = await openPiSession(f.root, f.stack, "pi-parity", project);
        const harness = run.harness;
        try {
            await harness.session.prompt(body(MESSAGES + 1));
            const served = (harness.requests[0]?.messages ?? []).map(textOf);
            const promptedAt = (harness.session.messages.at(-2) as { timestamp: number }).timestamp;
            const client = modules.transport.createHostModuleClient(f.stack.connectionFile);
            // Pi reads the previous response's completion from the window's last assistant
            // message; OpenCode reads it from its usage map, so the map carries the same time.
            const contextUsageMap = new modules.maps.BoundedSessionMap(8);
            contextUsageMap.set("oc-parity", {
                usage: { percentage: 0, inputTokens: 0 },
                updatedAt: BASE_MS + MESSAGES * 1_000,
                lastResponseTime: BASE_MS + MESSAGES * 1_000,
            });
            const openCode = modules.adapter.createRustModeTransform(
                {
                    client: {
                        app: { agents: async () => ({ data: [] }) },
                        session: { get: async () => ({ data: { directory: project } }) },
                    },
                    contextUsageMap,
                    clearReasoningAge: 50,
                    cacheTtl: "5m",
                    directory: project,
                    sessionDirectoryBySession: new Map(),
                    isSubagentSession: () => false,
                    systemPromptHashFor: () => "",
                },
                { moduleClient: client, projectRoot: project },
            );
            const messages = openCodeTranscript("oc-parity", MESSAGES + 1);
            // The prompt's own timestamp decides its temporal mark, so both transcripts share it.
            (messages.at(-1)?.info as { time: { created: number } }).time.created = promptedAt;
            const output = { messages };
            await openCode.run("oc-parity", output);
            client.disconnect();

            const expected = output.messages.map(textOf);
            expect(expected[0]).toContain("<session-history>");
            expect(expected.at(-1)).toMatch(/§\d+§ message 51 body$/);
            expect(expected[1]).toBe("(no new content since last materialization)");
            expect(expected).toHaveLength(MESSAGES - COVERED + 3);
            expect(served).toEqual(expected);
        } finally {
            await run.close();
            await f.stack.stop();
        }
    }, 300_000);

    // A mark of capture's is for the plugin alone. OpenCode's part takes it to the daemon, and Pi's entry stands on the branch.
    it("gives the provider the same bytes where the user's messages bear the marks of capture", async () => {
        const sessions = ["oc-plain", "oc-marked", "pi-plain", "pi-marked"];
        const f = await startFixture(sessions);
        const { adapter, transport, maps } = await pluginModules();
        const project = join(f.root, "marks");
        const mark = { salt: "1".repeat(64), digest: "2".repeat(64) };
        const client = transport.createHostModuleClient(f.stack.connectionFile);
        const throughOpenCode = async (session: string) => {
            const openCode = adapter.createRustModeTransform(
                {
                    client: {
                        app: { agents: async () => ({ data: [] }) },
                        session: { get: async () => ({ data: { directory: project } }) },
                    },
                    contextUsageMap: new maps.BoundedSessionMap(8),
                    clearReasoningAge: 50,
                    cacheTtl: "5m",
                    directory: project,
                    sessionDirectoryBySession: new Map(),
                    isSubagentSession: () => false,
                    systemPromptHashFor: () => "",
                },
                { moduleClient: client, projectRoot: project },
            );
            const messages = openCodeTranscript(session, MESSAGES + 1);
            for (const { info, parts } of messages as { info: { role: string }; parts: object[] }[])
                if (session === "oc-marked" && info.role === "user")
                    Object.assign(parts[0] as object, { metadata: { "eidnara-capture": mark } });
            const output = { messages };
            expect((await openCode.run(session, output))?.kind).toBe("applied");
            return output.messages;
        };
        /** Each message as the harness sends it on. The mark on a part is the plugin's own, and goes to no provider. */
        const sent = (messages: readonly unknown[]) =>
            messages.map((message) =>
                JSON.stringify(message, (key, value) =>
                    key === "metadata" && Object.keys(value as object).join() === "eidnara-capture"
                        ? undefined
                        : value,
                ),
            );
        /** Without the time of each message, which is that of the run. */
        const contentOf = (message: unknown) => {
            const { role, content } = message as { role: unknown; content: unknown };
            return { role, content };
        };
        const throughPi = async (session: string) => {
            const run = await openPiSession(f.root, f.stack, session, project);
            const { harness } = run;
            try {
                if (session === "pi-marked") {
                    const { sessionManager } = harness as unknown as {
                        sessionManager: { appendCustomEntry(type: string, data: unknown): string };
                    };
                    const data = { session, project, entries: [`m${MESSAGES - 1}`], ...mark };
                    sessionManager.appendCustomEntry("eidnara-capture-waits", data);
                }
                await harness.session.prompt(body(MESSAGES + 1));
                return harness.requests[0]?.messages ?? [];
            } finally {
                await run.close();
            }
        };
        try {
            const plain = await throughOpenCode("oc-plain");
            expect(isApplied(plain.map(textOf))).toBe(true);
            const marked = await throughOpenCode("oc-marked");
            expect(sent(marked)).toEqual(
                sent(plain).map((message) => message.replaceAll("oc-plain", "oc-marked")),
            );
            const unmarked = await throughPi("pi-plain");
            expect(isApplied(unmarked.map(textOf))).toBe(true);
            expect((await throughPi("pi-marked")).map(contentOf)).toEqual(unmarked.map(contentOf));
        } finally {
            client.disconnect();
            await f.stack.stop();
        }
    }, 300_000);

    it("re-walks to the same entry ids after a plugin restart and infers no revert", async () => {
        const f = await startFixture(["pi-restart"]);
        const project = join(f.root, "restart");
        const run = await openPiSession(f.root, f.stack, "pi-restart", project);
        const { agent, extension } = await pluginModules();
        const allRanges = Array.from(
            { length: COVERED / 2 },
            (_, k) => `${2 * k + 1}-${2 * k + 2}`,
        );
        try {
            await run.harness.session.prompt("before the restart");
            const sessionManager = (run.harness as unknown as { sessionManager: unknown })
                .sessionManager;
            await run.harness.dispose();
            extension.__test.clearPiEidnaraActive();
            const restarted = await agent.createTestAgentSession({
                cwd: project,
                extensionFactories: [extension.default],
                sessionManager,
                contextWindow: 1_000_000,
            });
            try {
                await restarted.session.prompt("after the restart");
                const served = (restarted.requests.at(-1)?.messages ?? []).map(textOf);
                expect(segmentRanges(served[0] as string)).toEqual(allRanges);
                expect(served.slice(2).map(untagged)).toEqual([
                    ...Array.from({ length: MESSAGES - COVERED }, (_, k) => body(COVERED + 1 + k)),
                    "before the restart",
                    "ok",
                    "after the restart",
                ]);
            } finally {
                await restarted.dispose();
            }
        } finally {
            await run.close().catch(() => undefined);
            await f.stack.stop();
        }
    }, 300_000);

    const SUMMARY = "what was done so far";

    /** What OpenCode's own compaction puts ahead of the messages it keeps: a row that marks it, and its summary. */
    function compactionRows(sessionID: string): Record<string, unknown>[] {
        const time = { created: BASE_MS + 300_500 };
        return [
            {
                info: { id: "m-cut", sessionID, role: "user", time },
                parts: [{ id: "p-cut", type: "compaction", auto: true }],
            },
            {
                info: {
                    id: "m-sum",
                    sessionID,
                    role: "assistant",
                    time,
                    summary: true,
                    finish: "stop",
                },
                parts: [{ id: "p-sum", type: "text", text: SUMMARY }],
            },
        ];
    }

    /**
     * An OpenCode session of the stack. `send` serves its first `count` messages, or those from
     * `keptFrom` on behind a compaction of OpenCode, and says whether the request holds the row that marks it and
     * its summary.
     */
    async function openCodeSession(
        stack: HermeticHostStack,
        session: string,
        project: string,
        subagent = false,
    ) {
        const { adapter, transport, maps } = await pluginModules();
        mkdirSync(project, { recursive: true });
        const client = transport.createHostModuleClient(stack.connectionFile);
        const openCode = adapter.createRustModeTransform(
            {
                client: {
                    app: { agents: async () => ({ data: [] }) },
                    session: { get: async () => ({ data: { directory: project } }) },
                },
                contextUsageMap: new maps.BoundedSessionMap(8),
                clearReasoningAge: 50,
                cacheTtl: "5m",
                directory: project,
                sessionDirectoryBySession: new Map(),
                isSubagentSession: () => subagent,
                systemPromptHashFor: () => "",
            },
            { moduleClient: client, projectRoot: project },
        );
        return {
            disconnect: () => client.disconnect(),
            async send(count: number, keptFrom = 1) {
                const kept = openCodeTranscript(session, count).slice(keptFrom - 1);
                const output = {
                    messages: keptFrom > 1 ? [...compactionRows(session), ...kept] : kept,
                };
                // A declined pass leaves the array of the harness, which holds every message too.
                expect((await openCode.run(session, output))?.kind).toBe("applied");
                const served = output.messages.map(textOf);
                const { segments, untold } = told(served, count);
                return {
                    segments,
                    untold: untold.filter((n) => n >= keptFrom),
                    mark: JSON.stringify(output.messages).includes('"type":"compaction"'),
                    summary: served.some((text) => text.includes(SUMMARY)),
                };
            },
        };
    }

    // Each message is one block, and the plugins start a suffix past 400 of them.
    it("tells the first message of an OpenCode session that grows past half the window cap ahead of its first fold", async () => {
        const f = await startFixture([]);
        const session = await openCodeSession(f.stack, "oc-grows", join(f.root, "oc-grows"));
        try {
            for (const count of [399, 401, 403])
                expect((await session.send(count)).untold).toEqual([]);
        } finally {
            session.disconnect();
            await f.stack.stop();
        }
    }, 300_000);

    it("tells each message where one large step carries an OpenCode session past half the window cap", async () => {
        const f = await startFixture([]);
        const session = await openCodeSession(f.stack, "oc-leaps", join(f.root, "oc-leaps"));
        try {
            for (const count of [399, 450]) expect((await session.send(count)).untold).toEqual([]);
        } finally {
            session.disconnect();
            await f.stack.stop();
        }
    }, 300_000);

    // A subagent takes no fold at any length, so its task has to stay in the request itself.
    it("tells a subagent of OpenCode its task past half the window cap and past the whole of it", async () => {
        const f = await startFixture([]);
        const session = await openCodeSession(f.stack, "oc-child", join(f.root, "oc-child"), true);
        try {
            for (const count of [399, 401, 810])
                expect(await session.send(count)).toMatchObject({ segments: 0, untold: [] });
        } finally {
            session.disconnect();
            await f.stack.stop();
        }
    }, 300_000);

    it("tells OpenCode's own summary and all that it kept once that grows past half the window cap", async () => {
        const f = await startFixture([]);
        const session = await openCodeSession(f.stack, "oc-compacts", join(f.root, "oc-compacts"));
        try {
            expect((await session.send(300)).untold).toEqual([]);
            for (const count of [300, 302, 640])
                expect(await session.send(count, 201)).toEqual({
                    segments: 0,
                    untold: [],
                    mark: true,
                    summary: true,
                });
        } finally {
            session.disconnect();
            await f.stack.stop();
        }
    }, 300_000);

    it("tells the first message of a Pi session that grows past half the window cap ahead of its first fold", async () => {
        const f = await startFixture([]);
        const count = 398;
        const run = await openPiSession(
            f.root,
            f.stack,
            "pi-grows",
            join(f.root, "pi-grows"),
            undefined,
            undefined,
            count,
        );
        try {
            for (const prompt of ["within it", "past it", "and once more"]) {
                await run.harness.session.prompt(prompt);
                const served = (run.harness.requests.at(-1)?.messages ?? []).map(textOf);
                // Only the output of a pass has a tag ahead of the prompt.
                expect(served.at(-1)).toMatch(new RegExp(`§\\d+§ ${prompt}`));
                expect(told(served, count).untold).toEqual([]);
            }
        } finally {
            await run.close();
            await f.stack.stop();
        }
    }, 300_000);

    it("keeps the summaries of a Pi session behind /eidnara-recomp, which is off", async () => {
        const f = await startFixture(["pi-recomp"]);
        const run = await openPiSession(f.root, f.stack, "pi-recomp", join(f.root, "pi-recomp"));
        const send = async (prompt: string) => {
            await run.harness.session.prompt(prompt);
            return told((run.harness.requests.at(-1)?.messages ?? []).map(textOf), MESSAGES);
        };
        try {
            const folded = { segments: COVERED / 2, untold: [] };
            expect(await send("ahead of it")).toEqual(folded);
            await run.harness.session.prompt("/eidnara-recomp");
            for (const prompt of ["the first behind it", "the second"])
                expect(await send(prompt)).toEqual(folded);
        } finally {
            await run.close();
            await f.stack.stop();
        }
    }, 300_000);

    /** One start of OpenCode on `session`: a connection of its own, and the adapter over it. */
    const startOpenCode = async (
        connectionFile: string,
        session: string,
        project: string,
        compactionOff = false,
    ) => {
        const { adapter, transport, maps } = await pluginModules();
        mkdirSync(project, { recursive: true });
        const client = transport.createHostModuleClient(connectionFile);
        let native: boolean | undefined;
        const moduleClient = {
            call: async (args: { method: string }) => {
                const answer = (await client.call(args)) as {
                    history_summarizer?: { no_fire?: string };
                };
                if (args.method === "transform")
                    native = answer.history_summarizer?.no_fire === "native_authority";
                return answer;
            },
        };
        const openCode = adapter.createRustModeTransform(
            {
                client: {
                    app: { agents: async () => ({ data: [] }) },
                    session: { get: async () => ({ data: { directory: project } }) },
                },
                contextUsageMap: new maps.BoundedSessionMap(8),
                clearReasoningAge: 50,
                cacheTtl: "5m",
                compactionOff,
                reduceOff: compactionOff,
                directory: project,
                sessionDirectoryBySession: new Map(),
                isSubagentSession: () => false,
                systemPromptHashFor: () => "",
            },
            { moduleClient, projectRoot: project },
        );
        return {
            /**
             * What a request over `m1`..`m<count>` leaves untold, whether it has the history of
             * Eidnara, without which the array of OpenCode went out as it was, and who folds.
             */
            async send(count: number) {
                const output = { messages: openCodeTranscript(session, count) };
                await openCode.run(session, output);
                const served = output.messages.map(textOf);
                return { untold: told(served, count).untold, applied: isApplied(served), native };
            },
            stop: () => client.disconnect(),
        };
    };

    for (const { name, edited, settings } of [
        { name: "its first prompt", edited: "m1", settings: undefined },
        {
            name: "its first prompt, with the folded messages evicted",
            edited: "m1",
            settings: { compaction: { enabled: true, keepRecentTokens: 1 } },
        },
        // The control: m10 is the end of a segment and stays on both branches.
        { name: "a later prompt", edited: "m11", settings: undefined },
    ])
        it(`tells every message of a long session behind a return from an edit of ${name}`, async () => {
            const session = `pi-return-${edited}-${settings === undefined ? "whole" : "evicted"}`;
            const f = await startFixture([session]);
            const run = await openPiSession(
                f.root,
                f.stack,
                session,
                join(f.root, session),
                settings,
                undefined,
                LONG,
            );
            const { sessionManager } = run.harness as unknown as {
                sessionManager: { getEntries(): { type: string }[]; getLeafId(): string | null };
            };
            /** What `prompt` leaves untold, and what it tells itself although the new history covers it. */
            const send = async (prompt: string, shift = 0) => {
                await run.harness.session.prompt(prompt);
                const served = (run.harness.requests.at(-1)?.messages ?? []).map(textOf);
                expect(isApplied(served)).toBe(true);
                const newest = segmentRanges(served[0] ?? "").at(-1);
                const covered = newest ? Number(newest.split("-")[1]) + shift : 0;
                const twice = served
                    .map((text) => Number(/message (\d+) body$/.exec(text)?.[1] ?? Number.NaN))
                    .filter((n) => n <= covered);
                return { prompt, newest, twice, untold: told(served, LONG, shift).untold };
            };
            const all = { twice: [], untold: [] };
            try {
                expect(await send("ahead of the edit")).toMatchObject(all);
                const evicted = () =>
                    sessionManager.getEntries().some(({ type }) => type === "compaction");
                for (const end = Date.now() + 10_000; settings && !evicted(); await Bun.sleep(10))
                    if (Date.now() > end) throw new Error("Pi evicted nothing");
                await compactionEnd(run.harness.session);
                expect(await send("one more ahead of the edit")).toMatchObject(all);
                const tip = sessionManager.getLeafId() as string;
                await run.harness.session.navigateTree(edited);
                await run.harness.session.prompt("the prompt in other words");
                await run.harness.session.prompt("one more on the new branch");
                await run.harness.session.navigateTree(tip);
                // The row of the eviction is number 1 now, and the first message that Pi kept is number 2.
                const shift = settings ? COVERED - 2 : 0;
                for (const prompt of ["the first behind the return", "the second", "the third"])
                    expect(await send(prompt, shift)).toMatchObject(all);
            } finally {
                await run.close();
                await f.stack.stop();
            }
        }, 300_000);

    it("tells every message of a long session behind a start with compaction off", async () => {
        const session = "oc-authority";
        const f = await startFixture([session]);
        const project = join(f.root, session);
        const data = readdirSync(f.root).find((name) => name.startsWith("data-")) as string;
        const file = join(f.root, data, "fixture-config", "eidnara", "eidnara.jsonc");
        const folding = readFileSync(file, "utf8");
        const native = JSON.stringify({
            ...(JSON.parse(folding) as Record<string, unknown>),
            compaction: { enabled: false },
        });
        /** Starts OpenCode anew under `config` until the daemon has taken it over, and asks once. */
        const startWith = async (config: string, count: number) => {
            const off = config === native;
            writeFileSync(file, config);
            for (const end = Date.now() + 20_000; ; await Bun.sleep(100)) {
                const started = await startOpenCode(f.stack.connectionFile, session, project, off);
                try {
                    const answer = await started.send(count);
                    // A bind beside the last one, not closed yet, leaves the authority for a later one.
                    if (answer.native === off) return answer;
                } finally {
                    started.stop();
                }
                if (Date.now() > end) throw new Error(`the daemon did not take over: off=${off}`);
            }
        };
        try {
            const told = { untold: [], applied: true, native: false };
            expect(await startWith(folding, LONG + 1)).toEqual(told);
            expect((await startWith(native, LONG + 3)).untold).toEqual([]);
            expect(await startWith(folding, LONG + 5)).toEqual(told);
        } finally {
            await f.stack.stop();
        }
    }, 300_000);

    it("meets a long OpenCode session for the first time and tells every message of it", async () => {
        const session = "oc-first-meeting";
        const f = await startFixture([]);
        const started = await startOpenCode(f.stack.connectionFile, session, join(f.root, session));
        try {
            for (const count of [LONG + 1, LONG + 3, LONG + 5])
                expect(await started.send(count)).toMatchObject({ untold: [], applied: true });
        } finally {
            started.stop();
            await f.stack.stop();
        }
    }, 300_000);

    it("meets a long Pi session for the first time and tells every message of it", async () => {
        const session = "pi-first-meeting";
        const f = await startFixture([]);
        const run = await openPiSession(
            f.root,
            f.stack,
            session,
            join(f.root, session),
            undefined,
            undefined,
            LONG,
        );
        try {
            for (const prompt of ["the first with Eidnara", "the second", "the third"]) {
                await run.harness.session.prompt(prompt);
                const served = (run.harness.requests.at(-1)?.messages ?? []).map(textOf);
                expect({ untold: told(served, LONG).untold, applied: isApplied(served) }).toEqual({
                    untold: [],
                    applied: true,
                });
            }
        } finally {
            await run.close();
            await f.stack.stop();
        }
    }, 300_000);

    it("meets a session anew behind a restart ahead of its first fold and tells every message", async () => {
        const session = "oc-restart-unfolded";
        const f = await startFixture([]);
        const { connectionFile } = f.stack;
        const told = { untold: [], applied: true };
        try {
            // Each start sends the session from its first message, also where a fold of the one ahead of
            // it is written and not in use yet.
            for (const count of [399, 403, 799, 803, LONG]) {
                const started = await startOpenCode(connectionFile, session, join(f.root, session));
                try {
                    expect(await started.send(count)).toMatchObject(told);
                } finally {
                    started.stop();
                }
            }
        } finally {
            await f.stack.stop();
        }
    }, 300_000);

    it("resolves navigation across the rendered boundary and keeps every surviving segment", async () => {
        const f = await startFixture(["pi-navigation"]);
        const run = await openPiSession(f.root, f.stack, "pi-navigation", join(f.root, "nav"));
        const { harness } = run;
        const allRanges = Array.from(
            { length: COVERED / 2 },
            (_, k) => `${2 * k + 1}-${2 * k + 2}`,
        );
        try {
            await harness.session.prompt("first");
            const first = (harness.requests.at(-1)?.messages ?? []).map(textOf);
            expect(segmentRanges(first[0] as string)).toEqual(allRanges);

            // m46 follows the rendered boundary m40, which stays in view.
            await harness.session.navigateTree("m46");
            await harness.session.prompt("after the boundary");
            const after = (harness.requests.at(-1)?.messages ?? []).map(textOf);
            expect(segmentRanges(after[0] as string)).toEqual(allRanges);
            expect(after.slice(2).map(untagged)).toEqual([
                ...Array.from({ length: 6 }, (_, k) => body(COVERED + 1 + k)),
                "after the boundary",
            ]);

            // m30 precedes the rendered boundary, so the boundary leaves the branch: the pass that
            // sees it folds from m30.
            await harness.session.navigateTree("m30");
            await harness.session.prompt("before the boundary");
            const refolded = (harness.requests.at(-1)?.messages ?? []).map(textOf);
            expect(segmentRanges(refolded[0] as string)).toEqual(allRanges.slice(0, 15));
            expect(refolded.slice(2).map(untagged)).toEqual(["before the boundary"]);
            await harness.session.prompt("again");
            const steady = (harness.requests.at(-1)?.messages ?? []).map(textOf);
            expect(segmentRanges(steady[0] as string)).toEqual(allRanges.slice(0, 15));
            expect(steady.slice(2).map(untagged)).toEqual(["before the boundary", "ok", "again"]);
        } finally {
            await run.close();
            await f.stack.stop();
        }
    }, 300_000);

    it("gives the agent a summary of its own session through eidnara_search", async () => {
        const f = await startFixture(["pi-looks-up"]);
        const project = join(f.root, "pi-looks-up");
        const tools = ["eidnara_search"];
        const run = await openPiSession(
            f.root,
            f.stack,
            "pi-looks-up",
            project,
            undefined,
            undefined,
            MESSAGES,
            tools,
        );
        const harness = run.harness as unknown as {
            session: { prompt(text: string): Promise<void> };
            requests: { messages: { role: string }[] }[];
            respond(steps: unknown[]): void;
        };
        try {
            await harness.session.prompt("first");
            const history = harness.requests[0]?.messages.map(textOf)[0] ?? "";
            const title = /^## 1-2 · (?:.* · )?(.+)$/m.exec(history)?.[1];
            expect(title).toBeDefined();
            const call = {
                type: "toolCall",
                id: "call-1",
                name: "eidnara_search",
                arguments: { query: title, sources: ["session"] },
            };
            harness.respond([{ role: "assistant", content: [call], stopReason: "toolUse" }]);
            await harness.session.prompt("What did we begin with?");
            const sent = harness.requests.at(-1)?.messages ?? [];
            const text = textOf(sent.filter(({ role }) => role === "toolResult").at(-1));
            expect(text).toStartWith("A model wrote these summaries. A later message");
            expect(text).toContain(`[messages 1-2] ${title}\n`);
        } finally {
            await run.close();
            await f.stack.stop();
        }
    }, 300_000);

    it("folds the Pi RPC process's context through the fixture and refuses a cross-root call", async () => {
        const f = await startFixture([]);
        const env = createPiIsolatedEnv();
        const other = join(env.baseDir, "other-project");
        mkdirSync(other, { recursive: true });
        const { transport } = await pluginModules();
        const client = transport.createHostModuleClient(f.stack.connectionFile);
        try {
            const harness = await PiTestHarness.create({
                env,
                eidnaraConfig: {
                    history_summarizer: { model: "fixture/deterministic" },
                    host: { connection_file: f.stack.connectionFile },
                },
            });
            let sessionId = "";
            try {
                const turn = await harness.sendPrompt("through the daemon", { timeoutMs: 120_000 });
                expect(turn.assistantText).toBeTruthy();
                sessionId = turn.sessionId as string;
            } finally {
                await harness.dispose();
            }
            const passes = readFileSync(join(env.baseDir, "eidnara.log"), "utf8")
                .split("\n")
                .filter((line) => line.includes(`[${sessionId}] rust pass:`));
            expect(passes.some((line) => line.includes("applied=true"))).toBe(true);
            await expect(noteCall(client, sessionId, other)).rejects.toThrow(CROSS_ROOT);
        } finally {
            client.disconnect();
            await f.stack.stop();
            rmSync(env.baseDir, { recursive: true, force: true });
        }
    }, 300_000);

    it("after a /cd, forms lineage on the new root at its first pass, before any tool call", async () => {
        const f = await startFixture([]);
        const { transport, agent, extension } = await pluginModules();
        const rootA = join(f.root, "project-a");
        const rootB = join(f.root, "project-b");
        mkdirSync(rootB, { recursive: true });
        const client = transport.createHostModuleClient(f.stack.connectionFile);
        const first = await openPiSession(f.root, f.stack, "pi-cd", rootA);
        const sessionManager = (first.harness as unknown as { sessionManager: unknown })
            .sessionManager;
        try {
            await first.harness.session.prompt("in project a");
            // Lineage formed on the session's own cwd, not the process's boot directory.
            expect(await noteCall(client, "pi-cd", rootA)).toBeDefined();
            await expect(noteCall(client, "pi-cd", rootB)).rejects.toThrow(CROSS_ROOT);
            await first.harness.dispose();

            // Pi continues a session in another directory through a runtime built for that cwd.

            extension.__test.clearPiEidnaraActive();
            const moved = await agent.createTestAgentSession({
                cwd: rootB,
                extensionFactories: [extension.default],
                sessionManager,
                contextWindow: 1_000_000,
            });
            try {
                await moved.session.prompt("in project b");
                expect(moved.requests).toHaveLength(1);
                // The first runtime's shutdown disconnected the shared transport.
                const after = transport.createHostModuleClient(f.stack.connectionFile);
                try {
                    expect(await noteCall(after, "pi-cd", rootB)).toBeDefined();
                } finally {
                    after.disconnect();
                }
            } finally {
                await moved.dispose();
            }
        } finally {
            await first.close().catch(() => undefined);
            client.disconnect();
            await f.stack.stop();
        }
    }, 300_000);
});

describe.skipIf(active || !PI_REQUIRED)("pi folding prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, `${rust.skipReason ?? ""} ${pi.skipReason ?? ""}`).toBe(true);
    });
});
