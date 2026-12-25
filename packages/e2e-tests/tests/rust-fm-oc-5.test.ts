import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { resetEidnaraReduceRegisteredGloballyForTest } from "@eidnara/opencode/hooks/context/eidnara-reduce-availability";
import {
    kernelClientResolver,
    resetKernelClientsForTest,
} from "@eidnara/opencode/hooks/context/kernel-transport";
import { createHostModuleClient } from "@eidnara/opencode/hooks/context/module-transport";
import { createRustModeTransform } from "@eidnara/opencode/hooks/context/opencode-transform-adapter";
import { BoundedSessionMap } from "@eidnara/opencode/shared/bounded-session-map";
import { HostClient } from "@eidnara/opencode/shared/host-client";
import {
    EIDNARA_MEMORY_ACTOR,
    executeEidnaraMemory,
} from "@eidnara/opencode/tools/eidnara-memory/execute";
import { wireCarriesTagOverlay } from "../src/incident-pool/scenarios/source-linked-regressions";
import { awaitStore, openCodeTranscript, textOf } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    assertLoudModuleFailure,
    assertMessagesHaveNoPlaceholders,
    driveToSteadyState,
    rustPrereqs,
} from "../src/rust-scenario-support";

describe.skipIf(!rustPrereqs.ok)("rust failure-mode drill FM-OC-5: transport hang", () => {
    let h: RustTestHarness;

    beforeEach(async () => {
        h = await RustTestHarness.create({
            modelContextLimit: 100_000,
            eidnaraConfig: {
                history_summarizer: { model: "fixture/deterministic" },
                execute_threshold_percentage: 40,
                protected_tags: 1,
            },
        });
    });

    afterEach(async () => {
        await h?.dispose();
    });

    it("continues through a transport timeout and recovers after SIGCONT", async () => {
        const sessionId = await h.createSession();
        await driveToSteadyState(h, sessionId, 2);
        const beforeCount = h.readRustPasses().length;

        await h.host.pauseHost();
        await h.sendPrompt(sessionId, `FM-OC-5 stopped module: ${h.ballast(400)}`);
        assertMessagesHaveNoPlaceholders(h.lastMainMessages(), sessionId);

        await h.host.resumeHost();
        await h.sendPrompt(sessionId, `FM-OC-5 continued module: ${h.ballast(400)}`);
        const recovered = await h.waitForRustPasses(beforeCount + 2);
        expect(
            recovered.slice(beforeCount + 1).some((pass) => pass.servedFrom === "transform"),
        ).toBe(true);
        // The pass log is per session, so recovery is confirmed on the resumed main request itself: a transform-served wire carries the tag overlay and the raw fallback does not.
        const resumedRequest = h.mainRequests().at(-1);
        expect(resumedRequest).toBeDefined();
        expect(wireCarriesTagOverlay(resumedRequest!.body)).toBe(true);

        // An outage pass fails open from the last applied output or serves the input unchanged.
        const lines = assertLoudModuleFailure(h, sessionId);
        expect(
            lines.some(
                (line) =>
                    line.includes("served_from=last_applied") || line.includes("served_from=raw"),
            ),
        ).toBe(true);
        assertMessagesHaveNoPlaceholders(h.lastMainMessages(), sessionId);
    }, 300_000);
});

/** The plugin's own transports in this process, on the real daemon: one for a session's passes, one for memory. */
describe.skipIf(!rustPrereqs.ok)("a look at the boundary that runs out of its second", () => {
    it("costs its own pass, and neither the next one nor a memory write its connection", async () => {
        // The daemon tags a served pass only where the reduce tool is registered, and every plugin start sets that flag for the whole process.
        resetEidnaraReduceRegisteredGloballyForTest();
        const root = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-look-")));
        const dataDir = join(root, "data");
        mkdirSync(dataDir, { mode: 0o700 });
        const fixtureBin = await buildDirectHostFixture();
        const stack = await HermeticHostStack.start({ dataDir, fixtureBin });
        const { connectionFile } = stack;
        const passes = createHostModuleClient(connectionFile);
        const session = "looks";
        const dials = spyOn(HostClient, "connect");
        try {
            await awaitStore(stack, root);
            dials.mockClear();
            const status = { method: "session.status", session_id: session };
            await passes.call({
                sessionId: session,
                projectRoot: root,
                method: "session.status",
                body: status,
            });

            const memory = kernelClientResolver({ host: { connection_file: connectionFile } })({
                sessionId: "writes",
                projectRoot: root,
            });
            // The write needs no new route, so its first request is out before the look ends.
            const read = () => memory.read({ surface: "explicit_search", gated: false });
            const deadline = Date.now() + 60_000;
            let warmed = await read();
            while (warmed.state.kind !== "available" && Date.now() < deadline) {
                await Bun.sleep(50);
                warmed = await read();
            }
            expect(warmed).toMatchObject({ state: { kind: "available" } });
            // The daemon counts each connection that it has begun to serve. The client that both transports hold asks for the
            // count, so the question opens none.
            const shared = (await dials.mock.results[0]?.value) as HostClient;
            const begun = async (): Promise<number> => {
                const { sharedMemory } = await shared.hostStatus();
                const { completed } = sharedMemory?.activation as { completed: number };
                return completed;
            };
            const connections = await begun();
            expect(connections).toBeGreaterThan(0);

            const looks: unknown[] = [];
            let written: Promise<string> | undefined;
            const call: typeof passes.call = async (args) => {
                if (args.method !== "transform.boundary" || written) return passes.call(args);
                // The daemon stands still, as a loaded one does, from ahead of the first look until behind its end.
                await stack.pauseHost();
                written = executeEidnaraMemory({
                    client: memory,
                    action: "create",
                    args: { content: "The lighthouse has two doors.", category: "PROJECT_RULES" },
                    identity: { sessionId: "writes", toolCallId: "call-1" },
                    actor: EIDNARA_MEMORY_ACTOR,
                    disputeAdmitted: false,
                });
                try {
                    return await passes.call(args);
                } catch (error) {
                    looks.push(error);
                    throw error;
                } finally {
                    await stack.resumeHost();
                }
            };
            const deps = {
                client: {
                    app: { agents: async () => ({ data: [] }) },
                    session: { get: async () => ({ data: { directory: root } }) },
                },
                contextUsageMap: new BoundedSessionMap(8),
                clearReasoningAge: 50,
                cacheTtl: "5m",
                directory: root,
                sessionDirectoryBySession: new Map(),
                isSubagentSession: () => false,
                systemPromptHashFor: () => "",
            } as unknown as Parameters<typeof createRustModeTransform>[0];
            const transform = createRustModeTransform(deps, {
                moduleClient: { ...passes, call },
                projectRoot: root,
            });
            const pass = async (): Promise<string[]> => {
                const output = { messages: openCodeTranscript(session, 5) };
                await transform.run(session, output);
                return output.messages.map(textOf);
            };

            const raw = openCodeTranscript(session, 5).map(textOf);
            expect(await pass()).toEqual(raw);
            expect(looks).toMatchObject([{ kind: "outcome_unknown", code: "request_deadline" }]);
            const served = await pass();
            expect(served.at(-1)).toMatch(/§\d+§/);
            expect(await written).toContain('"objectId"');
            expect(await begun()).toBe(connections);
            // Two connections that stood from the start would give the same count, so both transports have to have come by one dial.
            expect(dials).toHaveBeenCalledTimes(1);
        } finally {
            dials.mockRestore();
            resetKernelClientsForTest();
            passes.disconnect();
            await stack.stop();
            rmSync(root, { recursive: true, force: true });
        }
    }, 300_000);
});
