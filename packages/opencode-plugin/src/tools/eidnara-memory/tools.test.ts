import { afterEach, beforeEach, describe, expect, setSystemTime, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { CONTEXT_RESEARCHER_AGENT } from "../../agents/context-researcher";
import { type EidnaraPluginConfig, loadPluginConfig } from "../../config";
import { shownFilePath } from "../../config/schema/eidnara";
import { resolveProjectRootDirectory } from "../../features/context/project-identity";
import { HostModuleTransport } from "../../hooks/context/module-transport";
import { resolveSessionDirectory } from "../../hooks/context/session-directory";
import { createToolRegistry } from "../../plugin/tool-registry";
import { HostCallError } from "../../shared/host-client/errors";
import { KernelClient, LaneFullError, TokenCache } from "../../shared/kernel-client";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { renderMemoryList } from "../../shared/memory-list";
import { parseMemoryMarkArgs } from "../../shared/memory-mark-command";
import { EidnaraRpcServer } from "../../shared/rpc-server";
import { ASKED_AGAIN } from "../../testing/asked-again-table";
import { freshPluginServer, HOST_CONFIG_ENV, isolateEnv } from "../../testing/plugin-server";
import { createEidnaraSearchTools } from "../eidnara-search/tools";
import { createEidnaraMemoryTools } from "./tools";
import {
    EIDNARA_MEMORY_ACTIONS,
    EIDNARA_MEMORY_DEFAULT_ACTIONS,
    type EidnaraMemoryAction,
    eidnaraMemoryActions,
} from "./types";

const PROJECT = "git:kernel-opencode";
const ROOT = "/tmp/kernel-opencode";
const SESSION = "ses-kernel-opencode";
const ARCHIVE_NOTE =
    "The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.";

interface CommitJson {
    action: string;
    outcome: string;
    commitSeq: number;
    knownAsOf: number;
    objectId?: string;
    objects: string[];
}

interface ReadJson {
    action: string;
    knownAsOf: number;
    memories: Array<{
        objectId: string;
        category: string;
        content: string;
        antiMemory?: Record<string, string | null>;
        labeled: boolean;
    }>;
    missingObjectIds?: string[];
    truncated?: boolean;
}

function harness(kernel = new FakeKernel(), enabled = true, root?: string) {
    const transport = new FakeKernelTransport(kernel);
    const tokens = new TokenCache();
    const kernelClient = (scope: { sessionId: string; projectRoot: string }) =>
        new KernelClient({
            transport,
            enabled,
            sessionId: scope.sessionId,
            projectRoot: root ?? scope.projectRoot,
            tokens,
        });
    const definition = createEidnaraMemoryTools({
        kernelClient,
        resolveProjectPath: () => PROJECT,
        allowedActions: ["create", "get", "revise", "archive", "merge"],
    }).eidnara_memory;
    const execute = async (
        args: Record<string, unknown>,
        callID: string,
        agent = "primary",
    ): Promise<string> =>
        definition.execute(
            args as never,
            { sessionID: SESSION, directory: ROOT, callID, agent } as never,
        ) as Promise<string>;
    return { definition, execute, transport, kernel, tokens, kernelClient };
}

function parseJson<T>(text: string): T {
    expect(text).not.toStartWith("Error:");
    return JSON.parse(text) as T;
}

function createArgs(content: string) {
    return { action: "create", category: "ARCHITECTURE", content };
}

function reduced(inner: Record<string, unknown>) {
    return { reduced: true, summary: JSON.stringify(inner) };
}

describe("eidnara_memory without a daemon", () => {
    test("routes a pinned session independently of the tool context directory", async () => {
        const transport = new FakeKernelTransport(new FakeKernel());
        const routedRoots: string[] = [];
        const identityDirectories: string[] = [];
        const pinnedRoot = "/tmp/kernel-opencode-pinned";
        const sessionDirectories = new Map([[SESSION, pinnedRoot]]);
        let metadataReads = 0;
        const definition = createEidnaraMemoryTools({
            kernelClient: ({ sessionId, projectRoot }) => {
                routedRoots.push(projectRoot);
                return new KernelClient({
                    transport,
                    enabled: true,
                    sessionId,
                    projectRoot,
                    tokens: new TokenCache(),
                });
            },
            resolveProjectPath: (directory) => {
                identityDirectories.push(directory);
                return PROJECT;
            },
            resolveSessionDirectory: (sessionId, fallbackDirectory) =>
                resolveSessionDirectory(
                    {
                        client: {
                            session: {
                                get: async () => {
                                    metadataReads += 1;
                                    throw new Error("session metadata unavailable");
                                },
                            },
                        } as never,
                        directory: pinnedRoot,
                        sessionDirectoryBySession: sessionDirectories,
                    },
                    sessionId,
                    fallbackDirectory,
                ),
        }).eidnara_memory;

        const text = (await definition.execute(createArgs("Pinned route."), {
            sessionID: SESSION,
            directory: "/tmp/divergent-tool-context",
            callID: "call-pinned-route",
            agent: "primary",
        } as never)) as string;

        expect(text).not.toStartWith("Error:");
        expect(metadataReads).toBe(0);
        expect(sessionDirectories.get(SESSION)).toBe(pinnedRoot);
        expect(identityDirectories).toEqual([pinnedRoot]);
        expect(routedRoots).toEqual([pinnedRoot]);
    });

    test("get answers with the unavailable text, no retry wording, and no kernel call", async () => {
        const tool = harness();
        tool.transport.fileExists = false;
        const text = await tool.execute({ action: "get", objectIds: ["mem_a"] }, "call-get");
        expect(text).toBe("Error: Memory is unavailable because the daemon is not running.");
        expect(text.toLowerCase()).not.toContain("retry");
        expect(tool.transport.calls).toHaveLength(0);
    });

    test("a disabled client answers with the disabled text", async () => {
        const tool = harness(new FakeKernel(), false);
        expect(await tool.execute(createArgs("x"), "call-disabled")).toBe(
            "Error: Memory is disabled by configuration (memory.enabled = false). The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew.",
        );
    });

    test("an aborted tool call answers the cancelled text without committing", async () => {
        const tool = harness();
        const controller = new AbortController();
        controller.abort();
        const text = (await tool.definition.execute(
            createArgs("never lands") as never,
            {
                sessionID: SESSION,
                directory: ROOT,
                callID: "call-abort",
                agent: "primary",
                abort: controller.signal,
            } as never,
        )) as string;
        expect(text).toBe("Error: The memory request was cancelled before it completed.");
        expect(tool.kernel.objects.size).toBe(0);
    });

    test("cancellation between the read and the commit never sends the mutation", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        const tool = harness(kernel);
        const controller = new AbortController();
        const call = tool.transport.call.bind(tool.transport);
        // The abort lands after the archive's visibility read is served; the
        // client's pre-send gate keeps the commit envelope off the wire.
        tool.transport.call = async (args) => {
            const reply = await call(args);
            if (args.method === "kernel.read") controller.abort();
            return reply;
        };
        const text = (await tool.definition.execute(
            { action: "archive", objectId: "mem_a" } as never,
            {
                sessionID: SESSION,
                directory: ROOT,
                callID: "call-abort-late",
                agent: "primary",
                abort: controller.signal,
            } as never,
        )) as string;
        expect(text).toBe("Error: The memory request was cancelled before it completed.");
        expect(tool.transport.methods()).toEqual(["kernel.read"]);
        expect(kernel.objects.get("mem_a")?.invalidated_commit_seq).toBeNull();
    });
});

describe("eidnara_memory create and revise through the cached token", () => {
    test("write ids pin to the root, session and tool-call derivation byte-for-byte", async () => {
        // The literals detect changes to hash inputs, separator, field order, or slice. The root is given, so no
        // link or checkout on the test's host moves it.
        const tool = harness(undefined, true, ROOT);
        const created = parseJson<CommitJson>(
            await tool.execute(createArgs("Pinned derivation."), "call-pin-id"),
        );
        expect(created.objectId).toBe("mem_3c0e617511e47876e3b1b3f05a12f407");
        // The create looks for an equal memory first, so its commit is the second call.
        const commit = tool.transport.calls[1]?.body as {
            operations: Array<{ spec: { decision_id: string } }>;
        };
        expect(commit.operations[0]?.spec.decision_id).toBe("dec_4b3a0963f7cf908eb9280993a54a5970");
    });

    test("create then revise by object id issues one read for the token and supersedes", async () => {
        const tool = harness();
        const created = parseJson<CommitJson>(
            await tool.execute(createArgs("OpenCode uses the kernel."), "call-create"),
        );
        expect(created).toMatchObject({ action: "create", outcome: "applied", commitSeq: 1 });
        expect(created.objects).toHaveLength(1);
        const objectId = created.objects[0] as string;
        expect(created.objectId).toBe(objectId);
        expect(objectId).toMatch(/^mem_[0-9a-f]{32}$/);
        expect(tool.kernel.objects.get(objectId)?.decision).toEqual({
            decision_kind: "ARCHITECTURE",
            payload: { summary: "OpenCode uses the kernel.", rationale: "" },
        });

        const revised = parseJson<CommitJson>(
            await tool.execute(
                { action: "revise", objectId, content: "OpenCode uses the kernel routes." },
                "call-revise",
            ),
        );
        expect(revised.outcome).toBe("applied");
        expect(revised.objects).toContain(objectId);
        const survivor = revised.objects.find((id) => id !== objectId) as string;
        // The tool result names the survivor apart from the retired predecessor.
        expect(revised.objectId).toBe(survivor);
        expect(tool.kernel.objects.get(objectId)?.superseded_by).toBe(survivor);
        expect(tool.kernel.objects.get(survivor)?.decision?.payload.summary).toBe(
            "OpenCode uses the kernel routes.",
        );
        expect(tool.kernel.objects.get(survivor)?.decision?.decision_kind).toBe("ARCHITECTURE");
        // The create looks once for an equal memory. The revise's own read supplies the token; the client does not read a second time.
        expect(tool.transport.methods()).toEqual([
            "kernel.read",
            "kernel.commit",
            "kernel.read",
            "kernel.commit",
        ]);
        const commit = tool.transport.calls[3]?.body as { tokens: unknown[] };
        expect(commit.tokens).toEqual([{ object_id: objectId, known_as_of: 1 }]);
    });

    test("revise after a concurrent change renders the conflict directive", async () => {
        const tool = harness();
        const seeded = tool.kernel.seedDecision({
            object_id: "mem_seeded",
            decision_kind: "CONSTRAINTS",
            summary: "Seeded.",
        });
        // Prime the token cache from a read, then let the object move underneath it.
        parseJson<ReadJson>(
            await tool.execute({ action: "get", objectIds: [seeded.object_id] }, "call-get"),
        );
        tool.kernel.beforeCommit = () => tool.kernel.touch(seeded.object_id);
        const text = await tool.execute(
            { action: "revise", objectId: seeded.object_id, content: "Moved." },
            "call-revise-conflict",
        );
        expect(text).toBe(
            "Error: The object changed since it was read; read it again before writing. Re-read mem_seeded with eidnara_memory get, then retry.",
        );
    });

    test("revise of an object seen only in m[0] re-reads then succeeds", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_injected", decision_kind: "NAMING", summary: "N." });
        const tool = harness(kernel);
        // No prior tool read: the token cache is empty for this object.
        expect(tool.tokens.get(ROOT, "mem_injected")).toBeUndefined();
        const revised = parseJson<CommitJson>(
            await tool.execute(
                { action: "revise", objectId: "mem_injected", content: "Renamed." },
                "call-revise-m0",
            ),
        );
        expect(revised.outcome).toBe("applied");
        expect(tool.transport.methods()).toEqual(["kernel.read", "kernel.commit"]);
    });

    test("a duplicate create on the same tool call replays and creates no second object", async () => {
        const tool = harness();
        const args = createArgs("Replay exact bytes.");
        const first = parseJson<CommitJson>(await tool.execute(args, "call-replay"));
        const second = parseJson<CommitJson>(await tool.execute(args, "call-replay"));
        expect(first.outcome).toBe("applied");
        expect(second).toMatchObject({ outcome: "already applied", objects: first.objects });
        expect(tool.kernel.liveRows()).toHaveLength(1);
        // Changed arguments under the same tool call retain the operation key
        // and change the request digest, so the daemon rejects the redelivery
        // instead of committing a second operation.
        expect(await tool.execute(createArgs("Changed args."), "call-replay")).toBe(
            "Error: The operation key was already used.",
        );
        expect(tool.kernel.liveRows()).toHaveLength(1);
    });

    test("a redelivered revise that inherited category and reason replays as already applied", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        const tool = harness(kernel);
        const args = { action: "revise", objectId: "mem_a", content: "A, revised." };
        const first = parseJson<CommitJson>(await tool.execute(args, "call-revise-inherit"));
        expect(first.outcome).toBe("applied");
        // The omitted fields inherited from the retired predecessor, which no read serves; the probe compares only the stated content and lets the daemon's digest prove the rest.
        const second = parseJson<CommitJson>(await tool.execute(args, "call-revise-inherit"));
        expect(second).toMatchObject({
            outcome: "already applied",
            objectId: first.objectId,
            objects: first.objects,
        });
        expect(kernel.liveRows()).toHaveLength(1);
        expect(kernel.liveRows()[0]?.decision?.payload.summary).toBe("A, revised.");
    });

    test("a revise reusing an identity with different explicit content errors instead of replaying", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        const tool = harness(kernel);
        const first = parseJson<CommitJson>(
            await tool.execute(
                { action: "revise", objectId: "mem_a", content: "A, revised." },
                "call-revise-differs",
            ),
        );
        expect(first.outcome).toBe("applied");
        // An explicit field that differs from the successor is not a redelivery, so the probe declines and the ordinary path reports the retired target.
        const text = await tool.execute(
            { action: "revise", objectId: "mem_a", content: "A, revised differently." },
            "call-revise-differs",
        );
        expect(text).toStartWith(
            `Error: memory not found or not visible from this project: mem_a. A call with this tool-call id has already written ${first.objectId}.`,
        );
        expect(kernel.liveRows()).toHaveLength(1);
        expect(kernel.liveRows()[0]?.decision?.payload.summary).toBe("A, revised.");
    });

    test("a retry that drops the original's explicit expiry keeps its digest conflict", async () => {
        const digestError = "Error: The operation key was already used.";
        const antiMemory = {
            trigger: "session caching",
            rejectedStrategy: "Redis",
            rejectionReason: "it creates split ownership",
        };
        try {
            setSystemTime(new Date("2026-01-01T12:00:00Z"));
            // The stored expiry is not day-aligned, so it cannot have been generated; the probe must not substitute it.
            const misaligned = harness();
            const first = parseJson<CommitJson>(
                await misaligned.execute(
                    {
                        action: "create",
                        category: "REJECTED_APPROACH",
                        antiMemory: {
                            ...antiMemory,
                            expiresAt: Date.parse("2026-02-15T07:30:00Z"),
                        },
                    },
                    "call-anti-explicit",
                ),
            );
            expect(first.outcome).toBe("applied");
            expect(
                await misaligned.execute(
                    { action: "create", category: "REJECTED_APPROACH", antiMemory },
                    "call-anti-explicit",
                ),
            ).toStartWith(digestError);
            // A day-aligned explicit expiry beyond the retry's own generated horizon fails the substitution bound.
            const farFuture = harness();
            const second = parseJson<CommitJson>(
                await farFuture.execute(
                    {
                        action: "create",
                        category: "REJECTED_APPROACH",
                        antiMemory: {
                            ...antiMemory,
                            expiresAt: Date.parse("2027-06-01T00:00:00Z"),
                        },
                    },
                    "call-anti-explicit-far",
                ),
            );
            expect(second.outcome).toBe("applied");
            expect(
                await farFuture.execute(
                    { action: "create", category: "REJECTED_APPROACH", antiMemory },
                    "call-anti-explicit-far",
                ),
            ).toStartWith(digestError);
        } finally {
            setSystemTime();
        }
    });

    test("a revise retry reusing its identity against an absent target errors instead of replaying", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        const tool = harness(kernel);
        const args = {
            action: "revise",
            category: "ARCHITECTURE",
            content: "A, revised.",
            reason: "clarified",
        };
        const first = parseJson<CommitJson>(
            await tool.execute({ ...args, objectId: "mem_a" }, "call-revise-retarget"),
        );
        expect(first.outcome).toBe("applied");
        // The retry names a target that never existed: absence from the read cannot prove it was the committed predecessor, and the probe's digest names the new target, so the daemon rejects the reuse and the ordinary visibility error surfaces.
        expect(
            await tool.execute({ ...args, objectId: "mem_gone" }, "call-revise-retarget"),
        ).toStartWith(
            `Error: memory not found or not visible from this project: mem_gone. A call with this tool-call id has already written ${first.objectId}.`,
        );
        expect(kernel.liveRows()).toHaveLength(1);
        expect(kernel.liveRows()[0]?.object_id).toBe(first.objectId as string);
    });
});

describe("eidnara_memory reads", () => {
    test("get returns typed memories complete with no elision fields and reports missing ids", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_kind: "ARCHITECTURE",
            summary: "A.",
            labeled: true,
        });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "NAMING", summary: "B." });
        const tool = harness(kernel);
        const got = parseJson<ReadJson & { elidedObjectIds?: string[] }>(
            await tool.execute({ action: "get", objectIds: ["mem_a", "mem_missing"] }, "call-get"),
        );
        expect(got.memories).toEqual([
            expect.objectContaining({
                objectId: "mem_a",
                category: "ARCHITECTURE",
                content: "A.",
                labeled: true,
            }),
        ]);
        expect(got.missingObjectIds).toEqual(["mem_missing"]);
        expect(got.elidedObjectIds).toBeUndefined();
        const read = tool.transport.calls[0]?.body as { surface: string; gated: boolean };
        expect(read).toMatchObject({ surface: "explicit_search", gated: false });
        expect(await tool.execute({ action: "list" }, "call-list-primary")).toContain(
            "not allowed",
        );
    });

    test("get with more than 20 unique ids is rejected naming the limit", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        const tool = harness(kernel);
        const objectIds = Array.from({ length: 21 }, (_, index) => `mem_over_${index}`);
        expect(await tool.execute({ action: "get", objectIds }, "call-get-over")).toBe(
            "Error: get accepts at most 20 objectIds; 21 were given. Split the request.",
        );
        // Duplicates collapse before the limit check, so 21 entries with 20 unique ids pass.
        const got = parseJson<ReadJson>(
            await tool.execute(
                {
                    action: "get",
                    objectIds: [...objectIds.slice(0, 20), "mem_over_0"],
                },
                "call-get-dedup",
            ),
        );
        expect(got.missingObjectIds).toHaveLength(20);
    });

    test("a stale read renders the state text", async () => {
        const kernel = new FakeKernel();
        kernel.surfaceStates.set("explicit_search", {
            kind: "stale",
            lag_positions: 3,
            oldest_unconsumed_age_ms: 10,
        });
        const tool = harness(kernel);
        expect(await tool.execute({ action: "get", objectIds: ["mem_a"] }, "call-get")).toBe(
            "Error: Memory results may lag recent changes; the projector has not caught up.",
        );
    });
});

describe("eidnara_memory reads beyond the daemon row cap", () => {
    test("get and revise resolve a row the capped unfiltered snapshot drops", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "ARCHITECTURE", summary: "B." });
        kernel.seedDecision({ object_id: "mem_c", decision_kind: "ARCHITECTURE", summary: "C." });
        kernel.readRowCap = 2;
        const tool = harness(kernel);
        const got = parseJson<ReadJson>(
            await tool.execute({ action: "get", objectIds: ["mem_a"] }, "call-get-capped"),
        );
        expect(got.truncated).toBeUndefined();
        expect(got.memories.map((memory) => memory.objectId)).toEqual(["mem_a"]);
        const readBodies = tool.transport.calls
            .filter((call) => call.method === "kernel.read")
            .map((call) => call.body as Record<string, unknown>);
        expect(readBodies[0]?.object_ids).toEqual(["mem_a"]);
        const revised = parseJson<CommitJson>(
            await tool.execute(
                { action: "revise", objectId: "mem_a", content: "A, revised." },
                "call-revise-capped",
            ),
        );
        expect(revised.outcome).toBe("applied");
        expect(kernel.objects.get("mem_a")?.superseded_by).toBe(revised.objectId ?? "");
    });

    test("a merge whose targeted preflight is byte-truncated resolves every target through chunked reads", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "ARCHITECTURE", summary: "B." });
        kernel.seedDecision({ object_id: "mem_c", decision_kind: "ARCHITECTURE", summary: "C." });
        // The id filter bypasses the daemon's row cap but not its byte budget; the cap stands in for a budget that holds two rows per filtered read.
        kernel.filteredReadRowCap = 2;
        const tool = harness(kernel);
        const merged = parseJson<CommitJson>(
            await tool.execute(
                {
                    action: "merge",
                    objectIds: ["mem_a", "mem_b", "mem_c"],
                    content: "A, B, and C.",
                },
                "call-merge-byte-truncated",
            ),
        );
        expect(merged.outcome).toBe("applied");
        expect(merged.objects).toContain("mem_a");
        expect(merged.objects).toContain("mem_b");
        expect(merged.objects).toContain("mem_c");
        expect(kernel.liveRows().map((row) => row.decision?.payload.summary)).toEqual([
            "A, B, and C.",
        ]);
        // Every follow-up read after the truncated preflight names a strict subset of the ids.
        const idReads = tool.transport.calls
            .filter((call) => call.method === "kernel.read")
            .map((call) => (call.body as { object_ids?: string[] }).object_ids)
            .filter((ids): ids is string[] => Array.isArray(ids));
        expect(idReads[0]).toHaveLength(4);
        for (const ids of idReads.slice(1)) {
            expect(ids.length).toBeLessThanOrEqual(2);
        }
    });
});

describe("eidnara_memory lifecycle and merge", () => {
    test("archive retires and merge folds two into one", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "ARCHITECTURE", summary: "B." });
        kernel.seedDecision({ object_id: "mem_c", decision_kind: "ARCHITECTURE", summary: "C." });
        const tool = harness(kernel);
        const archived = parseJson<CommitJson>(
            await tool.execute(
                { action: "archive", objectId: "mem_a", reason: "obsolete" },
                "call-archive",
            ),
        );
        expect(archived.outcome).toBe("applied");
        expect(archived.objectId).toBeUndefined();
        expect(kernel.objects.get("mem_a")?.invalidated_commit_seq).not.toBeNull();

        const merged = parseJson<CommitJson>(
            await tool.execute(
                { action: "merge", objectIds: ["mem_b", "mem_c"], content: "B and C." },
                "call-merge",
            ),
        );
        expect(merged.outcome).toBe("applied");
        expect(merged.objects).toContain("mem_b");
        expect(merged.objects).toContain("mem_c");
        // The tool result names the merge survivor apart from the retired predecessors.
        expect(merged.objectId).toMatch(/^mem_[0-9a-f]{32}$/);
        expect(merged.objectId).not.toBe("mem_b");
        expect(merged.objectId).not.toBe("mem_c");
        expect(kernel.objects.get(merged.objectId as string)?.decision?.payload.summary).toBe(
            "B and C.",
        );
        expect(kernel.liveRows().map((row) => row.decision?.payload.summary)).toEqual(["B and C."]);
        expect(await tool.execute({ action: "merge", objectIds: ["only"] }, "call-merge-one")).toBe(
            "Error: merge requires at least two objectIds",
        );
    });

    test("archive persists the supplied reason in the commit cause", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "ARCHITECTURE", summary: "B." });
        const tool = harness(kernel);
        await tool.execute(
            { action: "archive", objectId: "mem_a", reason: "superseded by ADR-7" },
            "call-archive-reason",
        );
        const withReason = tool.transport.calls.find((call) => call.method === "kernel.commit")
            ?.body as { intent: { cause: string } };
        expect(withReason.intent.cause).toBe("call-archive-reason reason: superseded by ADR-7");

        await tool.execute({ action: "archive", objectId: "mem_b" }, "call-archive-bare");
        const bare = tool.transport.calls.filter((call) => call.method === "kernel.commit")[1]
            ?.body as { intent: { cause: string } };
        expect(bare.intent.cause).toBe("call-archive-bare");
    });

    test("an archive refused for the user's own statement names the user's command", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_kind: "PROJECT_RULES",
            summary: "User stated: A.",
            ...CAPTURED_RULE,
        });
        const tool = harness(kernel);
        // The daemon answers this state to an agent's archive of a memory that rests on the user's statement.
        kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
        const text = await tool.execute(
            { action: "archive", objectId: "mem_a", reason: "the user asked to forget it" },
            "call-archive-refused",
        );
        expect(text).toBe(ARCHIVED_RULE("mem_a"));
    });

    test("a write that the admission policy refuses names a likely cause and the user's ways for a named memory alone", async () => {
        const kernel = new FakeKernel();
        for (const object_id of ["mem_a", "mem_b", "my rule", "one\ntwo, three"])
            kernel.seedDecision({ object_id, decision_kind: "NAMING", summary: object_id });
        const tool = harness(kernel);
        const refusal = { kind: "invalid", reason: "admission_policy" } as const;
        const refused = (args: Record<string, unknown>) => {
            kernel.nextCommitState = refusal;
            return tool.execute(args, `call-${args.action}`);
        };
        const written = { category: "NAMING", content: "C." };
        const state =
            "Error: Admission policy rejected the request and this delivery wrote nothing: either the policy refuses this content, or the daemon reads memory as off for this session (memory.enabled is false, or it could not read a configuration file whole; its log names the file, or the operator archived it), and then no retry can succeed, or none before the operator's restore.";
        expect(await refused({ action: "create", ...written })).toBe(state);
        for (const [args, rests, id] of [
            [{ action: "archive", objectId: "mem_a" }, "mem_a rests", "mem_a"],
            // The command takes back an id with a space in this form alone.
            [{ action: "archive", objectId: "my rule" }, "--id=my%20rule rests", "--id=my%20rule"],
            [{ action: "revise", objectId: "mem_a", ...written }, "mem_a rests", "mem_a"],
            // Two targets are as unnamed by the daemon as three.
            [
                { action: "merge", objectIds: ["mem_a", "mem_b"], ...written },
                "mem_a or mem_b rests",
                "<object_id>",
            ],
            [
                { action: "merge", objectIds: ["mem_a", "mem_b", "one\ntwo, three"], ...written },
                "mem_a or mem_b or --id=one%0Atwo%2C%20three rests",
                "<object_id>",
            ],
        ] as const) {
            const text = await refused(args);
            expect(text).toStartWith(state);
            const added = text.slice(state.length);
            // The daemon's answer has no cause, so the text says which condition it takes and that the cause is likely.
            expect(added).toStartWith(" If memory is on for this session, the likely cause is ");
            expect(added).toContain(`${rests} on the user's own statement or approval`);
            for (const [mark, effect] of [
                ["mark_stale", "takes it out of the <project-memory> block"],
                ["explicit_reject", "hides it from every list and search"],
            ])
                expect(added).toContain(`/eidnara-memory-mark ${mark} ${id} ${effect}`);
            expect(added).toContain("in a session opened at the root of this project: /");
            const named = added.split("the likely cause is that ")[1]?.split(" rests on ")[0] ?? "";
            const targets = "objectIds" in args ? args.objectIds : [args.objectId];
            expect(
                named.split(" or ").map((word) => parseMemoryMarkArgs(`mark_stale ${word}`)),
            ).toMatchObject(targets.map((objectId) => ({ ok: true, args: { objectId } })));
            expect(added.includes(" The daemon names none of them, so the user picks one.")).toBe(
                targets.length > 1,
            );
            expect(added).toEndWith("stays in the store either way.");
            // The state's sentence has said it.
            expect(added).not.toMatch(/wrote nothing|nothing was written/i);
        }
        expect(kernel.receipts.size).toBe(0);
    });

    test("an archive redelivered with another target keeps its key regardless of the reason text", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "ARCHITECTURE", summary: "B." });
        const tool = harness(kernel);
        const first = parseJson<CommitJson>(
            await tool.execute(
                { action: "archive", objectId: "mem_a", reason: "first delivery" },
                "call-archive-reason-swap",
            ),
        );
        expect(first.outcome).toBe("applied");
        // The reason is caller-controlled audit text and never enters the operation key, so a fresh reason cannot mint a fresh key.
        expect(
            await tool.execute(
                { action: "archive", objectId: "mem_b", reason: "second delivery" },
                "call-archive-reason-swap",
            ),
        ).toBe("Error: The operation key was already used.");
        expect(kernel.objects.get("mem_b")?.invalidated_commit_seq).toBeNull();
    });

    test("two sessions sharing a tool-call id commit as distinct operations", async () => {
        const tool = harness();
        const args = createArgs("Session-scoped operation keys.");
        const first = parseJson<CommitJson>(await tool.execute(args, "call-shared"));
        expect(first.outcome).toBe("applied");
        const otherSession = parseJson<CommitJson>(
            (await tool.definition.execute(
                { ...args, content: "A different fact from another session." } as never,
                {
                    sessionID: "ses-kernel-opencode-2",
                    directory: ROOT,
                    callID: "call-shared",
                    agent: "primary",
                } as never,
            )) as string,
        );
        expect(otherSession.outcome).toBe("applied");
        expect(otherSession.objectId).not.toBe(first.objectId);
        expect(tool.kernel.liveRows()).toHaveLength(2);
    });

    test("a target the project cannot read is refused before any commit", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({
            object_id: "mem_secret",
            decision_kind: "ARCHITECTURE",
            summary: "S.",
            sensitivity: "secret",
        });
        const tool = harness(kernel);
        const refused = "Error: memory not found or not visible from this project: mem_secret";
        expect(
            await tool.execute(
                { action: "revise", objectId: "mem_secret", content: "S2." },
                "call-revise-x",
            ),
        ).toBe(refused);
        expect(
            await tool.execute(
                { action: "merge", objectIds: ["mem_a", "mem_secret"], content: "AS." },
                "call-merge-x",
            ),
        ).toBe(refused);
        expect(tool.transport.methods()).not.toContain("kernel.commit");
        // Archive's replay probe reaches the daemon, but its snapshot-0 token trips the token conflict before the envelope can mutate the hidden row.
        expect(
            await tool.execute({ action: "archive", objectId: "mem_secret" }, "call-archive-x"),
        ).toBe(refused);
        const probe = tool.transport.calls.find((call) => call.method === "kernel.commit");
        expect(probe?.body).toMatchObject({
            tokens: [{ object_id: "mem_secret", known_as_of: 0 }],
        });
        expect(kernel.objects.get("mem_secret")?.invalidated_commit_seq).toBeNull();
    });
});

describe("eidnara_memory on a named file's id", () => {
    test("answers archive, revise and merge by the id's form and asks the daemon nothing", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        const tool = harness(kernel);
        const nfu = "nfu_58543811d6f363858f368626007af796";
        const dnf = "dnf_58543811d6f363858f368626007af796";
        for (const [n, call] of [
            { action: "archive", objectId: nfu },
            { action: "archive", objectId: ` ${dnf} ` },
            { action: "revise", objectId: nfu, content: "B." },
            { action: "revise", objectId: dnf, content: "B." },
            { action: "revise", objectId: `\t${nfu}\n`, content: "B." },
            { action: "merge", objectIds: ["mem_a", nfu], content: "AB." },
            { action: "merge", objectIds: [dnf, "mem_a"] },
            { action: "merge", objectIds: ["mem_a", ` ${nfu} `], content: "AB." },
        ].entries()) {
            expect(await tool.execute(call, `call-named-${n}`)).toBe(
                "Error: An id of the form nfu_ or dnf_ and 32 hex characters is a named file's. No mark and no tool takes a named file out: later sessions can be given its path while the file exists, and again when it is back.",
            );
        }
        expect(tool.transport.calls).toEqual([]);
        // An older store can hold a memory under an id that has a prefix and not the form.
        for (const object_id of ["nfu_1", `dnf_${"A".repeat(32)}`, `nfu_${"g".repeat(32)}`]) {
            kernel.seedDecision({ object_id, decision_kind: "ARCHITECTURE", summary: "Old." });
            const reply = await tool.execute(
                { action: "archive", objectId: object_id },
                `call-${object_id}`,
            );
            expect(reply).toContain('"outcome":"applied"');
        }
        expect(await tool.execute({ action: "get", objectIds: [nfu] }, "call-get")).toContain(
            `"missingObjectIds":["${nfu}"]`,
        );
        expect(await tool.execute({ action: "archive", objectId: "mem_a" }, "call-mem")).toContain(
            '"outcome":"applied"',
        );
    });
});

describe("eidnara_memory merge category and sensitivity fences", () => {
    test("merge rejects a duplicated target naming the id, before any read or commit", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "ARCHITECTURE", summary: "B." });
        const tool = harness(kernel);
        expect(
            await tool.execute(
                { action: "merge", objectIds: ["mem_a", "mem_a", "mem_b"], content: "AB." },
                "call-merge-duplicate",
            ),
        ).toBe("Error: merge requires distinct objectIds; duplicated: mem_a");
        expect(tool.transport.methods()).not.toContain("kernel.commit");
        expect(kernel.objects.get("mem_a")?.invalidated_commit_seq).toBeNull();
        expect(kernel.objects.get("mem_b")?.invalidated_commit_seq).toBeNull();
    });

    test("merge refuses predecessors from different categories before any commit", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "CONSTRAINTS", summary: "B." });
        const tool = harness(kernel);
        expect(
            await tool.execute(
                { action: "merge", objectIds: ["mem_a", "mem_b"], content: "AB." },
                "call-merge-cross-category",
            ),
        ).toBe(
            "Error: merge targets span categories (ARCHITECTURE, CONSTRAINTS); one survivor cannot replace facts from different categories. Merge same-category memories only.",
        );
        expect(tool.transport.methods()).not.toContain("kernel.commit");
        expect(kernel.objects.get("mem_a")?.invalidated_commit_seq).toBeNull();
        expect(kernel.objects.get("mem_b")?.invalidated_commit_seq).toBeNull();
    });

    test("merge refuses folding anti-memories into a positive survivor", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_r1",
            decision_kind: "REJECTED_APPROACH",
            summary: "Trigger: retries. Rejected strategy: unbounded retry loop.",
        });
        kernel.seedDecision({
            object_id: "mem_r2",
            decision_kind: "REJECTED_APPROACH",
            summary: "Trigger: caching. Rejected strategy: cache without invalidation.",
        });
        const tool = harness(kernel);
        expect(
            await tool.execute(
                {
                    action: "merge",
                    objectIds: ["mem_r1", "mem_r2"],
                    category: "ARCHITECTURE",
                    content: "Do retries and caching.",
                },
                "call-merge-anti-to-positive",
            ),
        ).toBe(
            "Error: merge cannot fold REJECTED_APPROACH memories into a positive survivor; the negation would be lost",
        );
        expect(tool.transport.methods()).not.toContain("kernel.commit");
    });

    test("merge refuses folding positive memories into an anti-memory survivor", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "ARCHITECTURE", summary: "B." });
        const tool = harness(kernel);
        expect(
            await tool.execute(
                {
                    action: "merge",
                    objectIds: ["mem_a", "mem_b"],
                    category: "REJECTED_APPROACH",
                    antiMemory: {
                        trigger: "merging",
                        rejectedStrategy: "merging positives",
                        rejectionReason: "positives are not rejections",
                    },
                },
                "call-merge-positive-to-anti",
            ),
        ).toBe("Error: merge cannot fold positive memories into an anti-memory survivor");
        expect(tool.transport.methods()).not.toContain("kernel.commit");
    });

    test("the merge survivor carries the strictest predecessor sensitivity", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        kernel.seedDecision({
            object_id: "mem_b",
            decision_kind: "ARCHITECTURE",
            summary: "B.",
            sensitivity: "sensitive",
        });
        const tool = harness(kernel);
        const merged = parseJson<CommitJson>(
            await tool.execute(
                { action: "merge", objectIds: ["mem_a", "mem_b"], content: "A and B." },
                "call-merge-sensitive",
            ),
        );
        expect(merged.outcome).toBe("applied");
        expect(kernel.objects.get(merged.objectId as string)?.sensitivity).toBe("sensitive");
        const commit = tool.transport.calls.find((call) => call.method === "kernel.commit")
            ?.body as { operations: Array<{ spec: { sensitivity?: string } }> };
        expect(commit.operations.every((op) => op.spec.sensitivity === "sensitive")).toBeTrue();
    });

    test("revise inherits the predecessor's sensitivity instead of resetting to normal", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_s",
            decision_kind: "ARCHITECTURE",
            summary: "S.",
            sensitivity: "sensitive",
        });
        const tool = harness(kernel);
        const revised = parseJson<CommitJson>(
            await tool.execute(
                { action: "revise", objectId: "mem_s", content: "S2." },
                "call-revise-sensitive",
            ),
        );
        expect(revised.outcome).toBe("applied");
        expect(kernel.objects.get(revised.objectId as string)?.sensitivity).toBe("sensitive");
    });
});

describe("eidnara_memory domain fence and lineage", () => {
    test("a decision outside the memory domain is invisible and cannot be archived", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_notes",
            decision_kind: "ARCHITECTURE",
            summary: "Notes.",
            domain_id: "notes",
        });
        const tool = harness(kernel);
        const got = parseJson<ReadJson>(
            await tool.execute({ action: "get", objectIds: ["mem_notes"] }, "call-get-domain"),
        );
        expect(got.memories).toEqual([]);
        expect(got.missingObjectIds).toEqual(["mem_notes"]);
        expect(
            await tool.execute({ action: "archive", objectId: "mem_notes" }, "call-archive-domain"),
        ).toBe("Error: memory not found or not visible from this project: mem_notes");
        // Archive's replay probe reaches the daemon, but its snapshot-0 token trips the token conflict before the envelope can mutate the out-of-domain row.
        const probe = tool.transport.calls.find((call) => call.method === "kernel.commit");
        expect(probe?.body).toMatchObject({
            tokens: [{ object_id: "mem_notes", known_as_of: 0 }],
        });
        expect(kernel.objects.get("mem_notes")?.invalidated_commit_seq).toBeNull();
    });

    test("a memory-domain row with a legacy category reads and archives", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_legacy",
            decision_kind: "USER_DIRECTIVES",
            summary: "Legacy.",
            source_id: "claim-lane-import",
            source_kind: "model",
        });
        const tool = harness(kernel);
        const got = parseJson<ReadJson>(
            await tool.execute({ action: "get", objectIds: ["mem_legacy"] }, "call-get-legacy"),
        );
        expect(got.memories).toEqual([
            expect.objectContaining({ objectId: "mem_legacy", category: "USER_DIRECTIVES" }),
        ]);
        const archived = parseJson<CommitJson>(
            await tool.execute(
                { action: "archive", objectId: "mem_legacy" },
                "call-archive-legacy",
            ),
        );
        expect(archived.outcome).toBe("applied");
        expect(kernel.objects.get("mem_legacy")?.invalidated_commit_seq).not.toBeNull();
    });

    test("revise of a history_summarizer-promoted memory sends the predecessor's lineage", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_hist",
            decision_kind: "ARCHITECTURE",
            summary: "H.",
            source_id: "history_summarizer",
            source_kind: "model",
        });
        const tool = harness(kernel);
        const revised = parseJson<CommitJson>(
            await tool.execute(
                { action: "revise", objectId: "mem_hist", content: "H2." },
                "call-revise-hist",
            ),
        );
        expect(revised.outcome).toBe("applied");
        const survivor = revised.objects.find((id) => id !== "mem_hist") as string;
        const commit = tool.transport.calls.find((call) => call.method === "kernel.commit")
            ?.body as { source_kind?: string };
        expect(commit.source_kind).toBe("model");
        expect(kernel.objects.get(survivor)).toMatchObject({
            source_id: "history_summarizer",
            source_kind: "model",
            source_revision: 2,
        });
    });

    test("merge across differing lineages is refused before any commit", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_own",
            decision_kind: "ARCHITECTURE",
            summary: "O.",
        });
        kernel.seedDecision({
            object_id: "mem_hist",
            decision_kind: "ARCHITECTURE",
            summary: "H.",
            source_id: "history_summarizer",
            source_kind: "model",
        });
        const tool = harness(kernel);
        const text = await tool.execute(
            { action: "merge", objectIds: ["mem_own", "mem_hist"], content: "OH." },
            "call-merge-mixed",
        );
        expect(text).toContain("Merge same-lineage memories only");
        expect(tool.transport.methods()).not.toContain("kernel.commit");
        expect(kernel.liveRows()).toHaveLength(2);
    });
});

describe("eidnara_memory anti-memory", () => {
    test("an omitted or explicit null expiry defaults the anti-memory horizon, and the omitted create replays byte-identically", async () => {
        const payload = {
            trigger: "Choosing a cache backend",
            rejectedStrategy: "Use Redis",
            rejectionReason: "The project must work offline",
        };
        const ninetyDays = 90 * 24 * 60 * 60 * 1_000;
        const day = 24 * 60 * 60 * 1_000;
        const tool = harness();
        // The second names a trigger of its own, since the same fields are answered with the memory that stands.
        for (const [callId, antiMemory] of [
            ["call-anti-ttl", payload],
            ["call-anti-null-ttl", { ...payload, trigger: "Choosing a queue", expiresAt: null }],
        ] as const) {
            const created = parseJson<CommitJson>(
                await tool.execute(
                    { action: "create", category: "REJECTED_APPROACH", antiMemory },
                    callId,
                ),
            );
            const objectId = created.objects[0] as string;
            const summary = tool.kernel.objects.get(objectId)?.decision?.payload.summary ?? "";
            const match = summary.match(/^Expires at: (\d+)$/m);
            expect(match, callId).not.toBeNull();
            const expiresAt = Number(match?.[1]);
            expect(expiresAt, callId).toBeGreaterThanOrEqual(Date.now() + ninetyDays - day);
            expect(expiresAt, callId).toBeLessThanOrEqual(Date.now() + ninetyDays + day);
        }

        const replayed = parseJson<CommitJson>(
            await tool.execute(
                { action: "create", category: "REJECTED_APPROACH", antiMemory: payload },
                "call-anti-ttl",
            ),
        );
        expect(replayed.outcome).toBe("already applied");
        expect(tool.kernel.liveRows()).toHaveLength(2);
    });

    test("get reads an expired anti-memory as missing, like search does", async () => {
        const tool = harness();
        const expired = {
            trigger: "Choosing a cache backend",
            rejectedStrategy: "Use Redis",
            rejectionReason: "The project must work offline",
            expiresAt: Date.now() - 1_000,
        };
        const created = parseJson<CommitJson>(
            await tool.execute(
                reduced({ action: "create", category: "REJECTED_APPROACH", antiMemory: expired }),
                "call-anti-expired",
            ),
        );
        const objectId = created.objects[0] as string;
        const got = parseJson<ReadJson>(
            await tool.execute({ action: "get", objectIds: [objectId] }, "call-anti-expired-get"),
        );
        expect(got.memories).toHaveLength(0);
        expect(got.missingObjectIds).toEqual([objectId]);
    });

    test("creates typed anti-memory, reads it back parsed, and rejects cross-arm shapes", async () => {
        const tool = harness();
        const payload = {
            trigger: "Choosing a cache backend",
            rejectedStrategy: "Use Redis",
            rejectionReason: "The project must work offline",
            saferAlternative: "Use SQLite",
        };
        const created = parseJson<CommitJson>(
            await tool.execute(
                reduced({ action: "create", category: "REJECTED_APPROACH", antiMemory: payload }),
                "call-anti-create",
            ),
        );
        const objectId = created.objects[0] as string;
        const got = parseJson<ReadJson>(
            await tool.execute({ action: "get", objectIds: [objectId] }, "call-anti-get"),
        );
        expect(got.memories[0]).toMatchObject({
            category: "REJECTED_APPROACH",
            antiMemory: expect.objectContaining(payload),
        });
        for (const [callId, args] of [
            ["call-anti-missing", { action: "create", category: "REJECTED_APPROACH" }],
            [
                "call-positive-payload",
                { action: "create", category: "ARCHITECTURE", content: "p", antiMemory: payload },
            ],
            ["call-bad-category", { action: "create", category: "arbitrary", content: "x" }],
        ] as const) {
            expect(await tool.execute(args, callId)).toContain("Error:");
        }
        expect(tool.kernel.liveRows()).toHaveLength(1);
    });

    test("revise of an anti-memory without a replacement inherits the parsed payload", async () => {
        const tool = harness();
        const payload = {
            trigger: "Choosing a cache backend",
            rejectedStrategy: "Use Redis",
            rejectionReason: "The project must work offline",
        };
        const created = parseJson<CommitJson>(
            await tool.execute(
                { action: "create", category: "REJECTED_APPROACH", antiMemory: payload },
                "call-anti-create-revise",
            ),
        );
        const objectId = created.objects[0] as string;
        const revised = parseJson<CommitJson>(
            await tool.execute(
                { action: "revise", objectId, reason: "still true" },
                "call-anti-revise",
            ),
        );
        expect(revised.outcome).toBe("applied");
        const survivor = revised.objectId as string;
        const got = parseJson<ReadJson>(
            await tool.execute({ action: "get", objectIds: [survivor] }, "call-anti-revise-get"),
        );
        expect(got.memories[0]).toMatchObject({
            category: "REJECTED_APPROACH",
            antiMemory: expect.objectContaining(payload),
        });
    });

    test("a redelivered anti-memory revise without an expiry replays across a day boundary", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_anti_predecessor",
            decision_kind: "REJECTED_APPROACH",
            summary: "Trigger: caching\nRejected strategy: Redis\nWhy rejected: offline builds",
        });
        const tool = harness(kernel);
        const args = {
            action: "revise",
            objectId: "mem_anti_predecessor",
            category: "REJECTED_APPROACH",
            reason: "sharpened",
            antiMemory: {
                trigger: "Choosing a cache backend",
                rejectedStrategy: "Use Redis",
                rejectionReason: "The project must work offline",
            },
        };
        try {
            setSystemTime(new Date("2026-01-01T12:00:00Z"));
            const first = parseJson<CommitJson>(await tool.execute(args, "call-anti-revise-day"));
            expect(first.outcome).toBe("applied");
            // The generated expiry re-renders day-aligned two days later, so only the stored-expiry comparison recognizes the committed successor.
            setSystemTime(new Date("2026-01-03T12:00:00Z"));
            const second = parseJson<CommitJson>(await tool.execute(args, "call-anti-revise-day"));
            expect(second).toMatchObject({
                outcome: "already applied",
                objectId: first.objectId,
            });
            expect(kernel.liveRows()).toHaveLength(1);
        } finally {
            setSystemTime();
        }
    });

    test("revise of an anti-memory whose summary does not parse names the input error", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_anti_broken",
            decision_kind: "REJECTED_APPROACH",
            summary: "free prose that is not an anti-memory payload",
        });
        const tool = harness(kernel);
        const text = await tool.execute(
            { action: "revise", objectId: "mem_anti_broken" },
            "call-anti-broken",
        );
        expect(text).toBe(
            "Error: the anti-memory being replaced has an unparseable stored payload; pass a full antiMemory payload to replace it",
        );
        expect(kernel.objects.get("mem_anti_broken")?.invalidated_commit_seq).toBeNull();
    });

    test("merge inherits category and reason from the caller's first target, not store order", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_first_in_store",
            decision_kind: "ARCHITECTURE",
            summary: "Stored earlier.",
            rationale: "earlier why",
        });
        kernel.seedDecision({
            object_id: "mem_second_in_store",
            decision_kind: "ARCHITECTURE",
            summary: "Stored later.",
            rationale: "why",
        });
        const tool = harness(kernel);
        const merged = parseJson<CommitJson>(
            await tool.execute(
                {
                    action: "merge",
                    objectIds: ["mem_second_in_store", "mem_first_in_store"],
                    content: "Stored, combined.",
                },
                "call-merge-order",
            ),
        );
        const survivor = kernel.objects.get(merged.objectId as string);
        expect(survivor?.decision?.decision_kind).toBe("ARCHITECTURE");
        expect(survivor?.decision?.payload.summary).toBe("Stored, combined.");
        expect(survivor?.decision?.payload.rationale).toBe("why");
    });

    test("merge without survivor content is rejected before any target is retired", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "NAMING", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "NAMING", summary: "B." });
        const tool = harness(kernel);
        const text = await tool.execute(
            { action: "merge", objectIds: ["mem_a", "mem_b"] },
            "call-merge-no-content",
        );
        expect(text).toStartWith(
            "Error: merge requires content (with category) or antiMemory for the survivor",
        );
        expect(kernel.liveRows()).toHaveLength(2);
        expect(tool.transport.calls.some((call) => call.method === "kernel.commit")).toBeFalse();
    });
});

describe("eidnara_memory human authority", () => {
    test("agent approve and enforce actions are rejected", async () => {
        const tool = harness();
        expect(await tool.execute({ action: "approve" }, "call-approve")).toContain(
            "human-host-owned",
        );
        expect(await tool.execute({ action: "enforce" }, "call-enforce")).toContain(
            "human-host-owned",
        );
        expect(await tool.execute({ action: "delete" }, "call-delete")).toContain("not allowed");
    });
});

describe("eidnara_memory action allowlist", () => {
    function toolWith(allowedActions: EidnaraMemoryAction[] | undefined) {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_allow",
            decision_kind: "ARCHITECTURE",
            summary: "Allowlist probe.",
        });
        const transport = new FakeKernelTransport(kernel);
        const definition = createEidnaraMemoryTools({
            kernelClient: ({ sessionId, projectRoot }) =>
                new KernelClient({ transport, enabled: true, sessionId, projectRoot }),
            resolveProjectPath: () => PROJECT,
            ...(allowedActions === undefined ? {} : { allowedActions }),
        }).eidnara_memory;
        const execute = (args: Record<string, unknown>, callID: string) =>
            definition.execute(
                args as never,
                { sessionID: SESSION, directory: ROOT, callID, agent: "primary" } as never,
            ) as Promise<string>;
        return { execute, transport };
    }

    test("an explicitly empty allowlist admits no action and sends nothing to the daemon", async () => {
        const tool = toolWith([]);
        for (const action of EIDNARA_MEMORY_ACTIONS) {
            const text = await tool.execute(
                { action, objectIds: ["mem_allow"], category: "ARCHITECTURE", content: "x" },
                `call-${action}`,
            );
            expect(text).toBe(`Error: Action '${action}' is not allowed in this context.`);
        }
        expect(tool.transport.calls).toHaveLength(0);
    });

    test("an omitted allowlist admits the default actions, which exclude dispute and candidates", async () => {
        const tool = toolWith(undefined);
        expect(
            await tool.execute(
                {
                    action: "dispute",
                    objectId: "mem_allow",
                    event: "mark_disputed",
                    evidenceId: "e",
                },
                "call-dispute-default",
            ),
        ).toBe("Error: Action 'dispute' is not allowed in this context.");
        expect(
            await tool.execute(
                { action: "candidates", objectId: "mem_allow" },
                "call-candidates-default",
            ),
        ).toBe("Error: Action 'candidates' is not allowed in this context.");
        expect(tool.transport.calls).toHaveLength(0);
    });

    test("an omitted allowlist admits every default action", async () => {
        const tool = toolWith(undefined);
        const text = await tool.execute(
            { action: "get", objectIds: ["mem_allow"] },
            "call-get-default",
        );
        expect(text.startsWith("Error:")).toBeFalse();
        expect(text).toContain("mem_allow");
    });

    test("a partial allowlist admits only the listed actions", async () => {
        const tool = toolWith(["get"]);
        expect(
            await tool.execute(
                { action: "create", category: "ARCHITECTURE", content: "x" },
                "call-create-denied",
            ),
        ).toBe("Error: Action 'create' is not allowed in this context.");
        const got = await tool.execute({ action: "get", objectIds: ["mem_allow"] }, "call-get-ok");
        expect(got.startsWith("Error:")).toBeFalse();
    });
});

describe("eidnara_memory response byte budget", () => {
    const bigContent = (seed: string) => seed.repeat(8 * 1024);

    test("get keeps leading ids complete and elides trailing ids by name", async () => {
        const kernel = new FakeKernel();
        for (const suffix of ["a", "b", "c"]) {
            kernel.seedDecision({
                object_id: `mem_big_${suffix}`,
                decision_kind: "ARCHITECTURE",
                summary: bigContent(suffix),
            });
        }
        const tool = harness(kernel);
        const got = parseJson<ReadJson & { elidedObjectIds?: string[]; elisionNote?: string }>(
            await tool.execute(
                { action: "get", objectIds: ["mem_big_a", "mem_big_b", "mem_big_c"] },
                "call-get-big",
            ),
        );
        // The daemon serves rows newest first, so `mem_big_c` leads and the older two are elided by name.
        expect(got.memories).toEqual([
            expect.objectContaining({ objectId: "mem_big_c", content: bigContent("c") }),
        ]);
        expect(got.elidedObjectIds).toEqual(["mem_big_b", "mem_big_a"]);
        expect(got.elisionNote).toContain("2 elided ids");
        expect(got.missingObjectIds).toEqual([]);
    });

    test("get bounds a single id whose row alone exceeds the budget", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_huge",
            decision_kind: "ARCHITECTURE",
            summary: "x".repeat(64 * 1024),
        });
        const tool = harness(kernel);
        const got = parseJson<ReadJson & { elidedObjectIds?: string[] }>(
            await tool.execute({ action: "get", objectIds: ["mem_huge"] }, "call-get-huge"),
        );
        expect(got.memories).toHaveLength(1);
        expect(got.memories[0].content.endsWith("… [truncated]")).toBeTrue();
        // The one row fills the 16 KiB to the last byte.
        expect(Buffer.byteLength(JSON.stringify(got.memories[0]))).toBe(16 * 1024);
        expect(got.elidedObjectIds).toBeUndefined();
    });

    test("get leaves the ids that it does not find their room beside a row that it cuts", async () => {
        const kernel = new FakeKernel();
        const summary = "x".repeat(64 * 1024);
        kernel.seedDecision({ object_id: "mem_huge", decision_kind: "ARCHITECTURE", summary });
        const gone = Array.from({ length: 10 }, (_, at) => `mem_${at}${"g".repeat(1_000)}`);
        const got = parseJson<ReadJson & { elidedRequestedIdCount?: number }>(
            await harness(kernel).execute(
                { action: "get", objectIds: ["mem_huge", ...gone] },
                "call-get-huge-and-gone",
            ),
        );
        expect(got.missingObjectIds).toEqual(gone);
        expect(got.elidedRequestedIdCount).toBeUndefined();
        expect(got.memories[0].content).toMatch(/^x{4000,}… \[truncated\]$/);
    });

    test("get gives a row that fits at one cut alone", async () => {
        const rowFor = async (object_id: string, summary: string) => {
            const kernel = new FakeKernel();
            kernel.seedDecision({
                object_id,
                decision_kind: "ARCHITECTURE",
                summary,
                rationale: "no",
            });
            const answer = await harness(kernel).execute(
                { action: "get", objectIds: [object_id] },
                "call-get-at-one-cut",
            );
            return parseJson<ReadJson>(answer).memories[0];
        };
        // At two bytes a field the rationale stands whole, without the 15 bytes of a marker, and the row has 16 KiB to the
        // byte. At one byte and at three it has more.
        const frame = Buffer.byteLength(JSON.stringify(await rowFor("i", "x"))) - "ixno".length;
        const id = "i".repeat(16 * 1024 - frame - "xx… [truncated]no".length - 2);
        expect(await rowFor(id, "x".repeat(64 * 1024))).toMatchObject({
            content: "xx… [truncated]",
            rationale: "no",
        });
    });
});

describe("eidnara_memory dispute", () => {
    const OID = "0123456789abcdef0123456789abcdef01234567";

    function disputeHarness(
        allowedActions: readonly EidnaraMemoryAction[] = EIDNARA_MEMORY_ACTIONS,
        transportFor: (kernel: FakeKernel) => FakeKernelTransport = (kernel) =>
            new FakeKernelTransport(kernel),
    ) {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_labeled",
            decision_kind: "ARCHITECTURE",
            summary: "l",
        });
        kernel.seedDecision({
            object_id: "mem_verified",
            decision_kind: "ARCHITECTURE",
            summary: "v",
            labeled: false,
        });
        kernel.seedDecision({
            object_id: "mem_quarantined",
            decision_kind: "ARCHITECTURE",
            summary: "q",
            disposition: "quarantined",
        });
        const transport = transportFor(kernel);
        const definition = createEidnaraMemoryTools({
            kernelClient: ({ sessionId, projectRoot }) =>
                new KernelClient({ transport, enabled: true, sessionId, projectRoot }),
            resolveProjectPath: () => PROJECT,
            allowedActions: [...allowedActions],
        }).eidnara_memory;
        const execute = (
            args: Record<string, unknown>,
            callID: string | undefined,
            agent = "primary",
        ) =>
            definition.execute(
                args as never,
                { sessionID: SESSION, directory: ROOT, callID, agent } as never,
            ) as Promise<string>;
        return { definition, execute, transport, kernel };
    }

    const byId = {
        action: "dispute",
        objectId: "mem_labeled",
        event: "mark_disputed",
        evidenceId: "ev-1",
    };

    function commits(transport: FakeKernelTransport) {
        return transport.calls
            .filter((call) => call.method === "kernel.commit")
            .map((call) => call.body as Record<string, any>);
    }

    test("is a gated mutation: tool-call identity, agent, and allowlist", async () => {
        const h = disputeHarness();
        expect(await h.execute(byId, undefined)).toContain("requires a stable tool-call identity");
        expect(await h.execute(byId, "call-r", CONTEXT_RESEARCHER_AGENT)).toContain(
            "not available to the context_researcher agent",
        );
        const narrowed = disputeHarness(["get"]);
        expect(await narrowed.execute(byId, "call-n")).toBe(
            "Error: Action 'dispute' is not allowed in this context.",
        );
        expect(h.transport.calls).toHaveLength(0);
        expect(narrowed.transport.calls).toHaveLength(0);
        expect(EIDNARA_MEMORY_DEFAULT_ACTIONS).not.toContain("dispute");
        for (const forbidden of ["approve", "enforce"]) {
            expect(EIDNARA_MEMORY_ACTIONS as readonly string[]).not.toContain(forbidden);
        }
    });

    test("is in the exposed schema exactly when the allowlist names it", () => {
        const shapeOf = (actions: readonly EidnaraMemoryAction[]) =>
            disputeHarness(actions).definition.args as Record<string, any>;
        const allowed = shapeOf(EIDNARA_MEMORY_ACTIONS);
        const defaulted = shapeOf(EIDNARA_MEMORY_DEFAULT_ACTIONS);
        expect(allowed.action.safeParse("dispute").success).toBeTrue();
        expect(defaulted.action.safeParse("dispute").success).toBeFalse();
        for (const field of ["event", "evidenceId", "path", "gitObjectId"]) {
            expect(Object.hasOwn(allowed, field)).toBeTrue();
            expect(Object.hasOwn(defaulted, field)).toBeFalse();
        }
        expect(disputeHarness(EIDNARA_MEMORY_ACTIONS).definition.description).toContain("dispute:");
        expect(disputeHarness(EIDNARA_MEMORY_DEFAULT_ACTIONS).definition.description).not.toContain(
            "dispute:",
        );
    });

    test("sends the evidence under the tool identity, actor, cause, and assistant source kind", async () => {
        const h = disputeHarness();
        const text = await h.execute(byId, "call-1");
        expect(JSON.parse(text)).toEqual({
            action: "dispute",
            outcome: "applied",
            objectId: "mem_labeled",
            event: "mark_disputed",
            previousDisposition: "active",
            disposition: "disputed",
            commitSeq: expect.any(Number),
            replayed: false,
            visibilityChanged: false,
        });
        const [preview, commit] = commits(h.transport);
        for (const body of [preview, commit]) {
            expect(body.operations).toEqual([
                {
                    op: "disposition",
                    object_id: "mem_labeled",
                    event: "mark_disputed",
                    evidence_id: "ev-1",
                },
            ]);
            expect(body.source_kind).toBe("assistant");
            expect(body.asserted_source_class).toBeUndefined();
            expect(body.asserted_taint_class).toBeUndefined();
            expect(body.intent).toMatchObject({
                actor: "agent:opencode",
                cause: "eidnara_memory dispute call-1",
            });
        }
        expect(preview.preview).toBeTrue();

        const byFile = await h.execute(
            {
                action: "dispute",
                objectId: "mem_verified",
                event: "contradict",
                path: "src/a.rs",
                gitObjectId: OID,
            },
            "call-2",
        );
        expect(JSON.parse(byFile)).toEqual({
            action: "dispute",
            outcome: "applied",
            objectId: "mem_verified",
            event: "contradict",
            previousDisposition: "active",
            disposition: "contradicted",
            commitSeq: expect.any(Number),
            replayed: false,
            visibilityChanged: true,
        });
        expect(commits(h.transport).at(-1)?.operations[0].evidence_ref).toEqual({
            path: "src/a.rs",
            git_object_id: OID,
        });
    });

    function callWithAbort(
        h: ReturnType<typeof disputeHarness>,
        signal: AbortSignal,
        callID: string,
    ) {
        return h.definition.execute(
            byId as never,
            {
                sessionID: SESSION,
                directory: ROOT,
                callID,
                agent: "primary",
                abort: signal,
            } as never,
        ) as Promise<string>;
    }

    test("an aborted tool call sends nothing", async () => {
        const h = disputeHarness();
        const controller = new AbortController();
        controller.abort();
        const text = await callWithAbort(h, controller.signal, "call-abort");
        expect(text).toBe(
            "Error: dispute refused at preview: The memory request was cancelled before it completed. (cancelled)",
        );
        expect(h.transport.calls).toHaveLength(0);
        expect(h.kernel.receipts.size).toBe(0);
    });

    test("an abort while the commit is unbound stops the rebind and the resend", async () => {
        const controller = new AbortController();
        class UnboundCommitTransport extends FakeKernelTransport {
            private unbound = false;
            override async call(args: Parameters<FakeKernelTransport["call"]>[0]) {
                const body = args.body as { preview?: boolean };
                if (args.method === "kernel.commit" && body.preview !== true && !this.unbound) {
                    this.unbound = true;
                    this.calls.push(args);
                    controller.abort();
                    throw new HostCallError("terminal", "no binding", "route_unbound");
                }
                return super.call(args);
            }
        }
        const h = disputeHarness(
            EIDNARA_MEMORY_ACTIONS,
            (kernel) => new UnboundCommitTransport(kernel),
        );
        const text = await callWithAbort(h, controller.signal, "call-unbound");
        expect(text).toStartWith("Error: dispute refused at commit");
        expect(h.transport.rebinds).toBe(0);
        expect(commits(h.transport).filter((body) => body.preview !== true)).toHaveLength(1);
        expect(h.kernel.receipts.size).toBe(0);
        expect(h.kernel.objects.get("mem_labeled")?.disposition).toBe("active");
    });

    test("beside a transient result it is refused at its preview in the ruled sentence", async () => {
        const h = disputeHarness();
        h.kernel.nextCommitState = { kind: "invalid", reason: "unsupported_retention" };
        expect(await h.execute(byId, "call-beside")).toBe(
            "Error: dispute refused at preview: Nothing was written, because this request holds the result of a tool whose results the user's configuration keeps out of Eidnara; answer first, then make the write in a later turn and leave out everything that this result told you. (invalid:unsupported_retention)",
        );
        expect(commits(h.transport)).toHaveLength(1);
    });

    test("is refused on a memory that rests on a stored approval", async () => {
        const h = disputeHarness();
        h.kernel.seedApproval("approval-1");
        const held = h.kernel.seedDecision({
            object_id: "mem_held",
            decision_kind: "ARCHITECTURE",
            summary: "h",
            disposition: "quarantined",
        });
        held.approval_object_id = "approval-1";
        const text = await h.execute({ ...byId, objectId: "mem_held" }, "call-held");
        expect(text).toStartWith("Error: dispute refused at preview: ");
        expect(text).toEndWith("(invalid:admission_policy)");
        expect(commits(h.transport).filter((body) => body.preview !== true)).toHaveLength(0);
        expect(h.kernel.objects.get("mem_held")?.disposition).toBe("quarantined");
    });

    test("a dispute that is recorded and gets no verdict behind its preview does not ask for a second one, or say that nothing was written", async () => {
        const h = disputeHarness();
        const send = h.transport.call.bind(h.transport);
        let refusal: Error = new LaneFullError();
        const late = new HostCallError("not_sent", "late", "deadline_expired");
        const refuseCommits = async (call: Parameters<typeof send>[0]) => {
            const isPreview = (call.body as { preview?: boolean }).preview === true;
            if (call.method !== "kernel.commit" || isPreview) return send(call);
            // The client reads its deadline from this clock.
            if (refusal === late) clock.mockReturnValue(performance.now() + 60_000);
            throw refusal;
        };
        h.transport.call = refuseCommits;
        expect(await h.execute(byId, "call-a")).toBe(
            "Error: dispute refused at commit: Memory is busy with other calls. Nothing is wrong: send this call again by itself. (unavailable:lane_full)",
        );
        h.transport.call = send;
        expect(JSON.parse(await h.execute(byId, "call-a"))).toMatchObject({ outcome: "applied" });
        h.transport.call = refuseCommits;
        const clock = spyOn(performance, "now");
        const silent = { code: "startup_timeout", state: "running" };
        try {
            for (const [error, key] of [
                [new LaneFullError(), "lane_full"],
                [Object.assign(new Error("refused"), silent), "daemon_silent"],
                [late, "deadline_passed"],
            ] as const) {
                refusal = error;
                expect(await h.execute(byId, "call-a")).toBe(
                    `Error: dispute refused at commit: The mark is recorded, and the daemon does not say what it did. (unavailable:${key})`,
                );
            }
        } finally {
            clock.mockRestore();
        }
        expect(h.kernel.receipts.size).toBe(1);
    });

    test("a recorded dispute delivered again whose preview got no answer does not say that no mark stands", async () => {
        const h = disputeHarness();
        const contradict = { ...byId, objectId: "mem_verified", event: "contradict" };
        const disputes = [
            [byId, "mem_labeled", "No read names that mark, and a dispute"],
            [contradict, "mem_verified", "A dispute"],
        ] as const;
        const send = h.transport.call.bind(h.transport);
        const clock = spyOn(performance, "now");
        const late = new HostCallError("not_sent", "late", "deadline_expired");
        const silent = { code: "startup_timeout", state: "running" };
        try {
            for (const [args, objectId, dispute] of disputes) {
                h.transport.call = send;
                const applied = JSON.parse(await h.execute(args, `call-${objectId}`));
                expect(applied).toMatchObject({ outcome: "applied", objectId });
                for (const [error, said, key] of [
                    [
                        Object.assign(new Error("refused"), silent),
                        "Memory is unavailable because a daemon holds this data root and gives no answer; nothing was written. `eidnara daemon status` says more.",
                        "daemon_silent",
                    ],
                    [
                        late,
                        "The daemon did not answer in time; nothing was written.",
                        "deadline_passed",
                    ],
                ] as const) {
                    h.transport.call = async () => {
                        // The client reads its deadline from this clock.
                        if (error === late) clock.mockReturnValue(performance.now() + 60_000);
                        throw error;
                    };
                    expect(await h.execute(args, `call-${objectId}`)).toBe(
                        `Error: dispute refused at preview: ${said} An earlier delivery of this call may have put its mark on \`${objectId}\`. ${dispute} sent as a new call is recorded a second time. (unavailable:${key})`,
                    );
                }
            }
        } finally {
            clock.mockRestore();
        }
        expect(h.kernel.receipts.size).toBe(2);
        expect(h.kernel.objects.get("mem_labeled")?.disposition).toBe("disputed");
        expect(h.kernel.objects.get("mem_verified")?.disposition).toBe("contradicted");
    });

    test("a first dispute whose commit was never sent names no earlier mark, since its preview saw no receipt", async () => {
        const h = disputeHarness();
        const send = h.transport.call.bind(h.transport);
        h.transport.call = async (call) => {
            if ((call.body as { preview?: boolean }).preview === true) return send(call);
            throw Object.assign(new Error("refused"), {
                code: "startup_timeout",
                state: "running",
            });
        };
        expect(await h.execute(byId, "call-a")).toBe(
            "Error: dispute refused at commit: Memory is unavailable because a daemon holds this data root and gives no answer; nothing was written. `eidnara daemon status` says more. (unavailable:daemon_silent)",
        );
        expect(h.kernel.receipts.size).toBe(0);
    });

    test("a dispute whose first delivery is still under way is not called recorded", async () => {
        const h = disputeHarness();
        const send = h.transport.call.bind(h.transport);
        const isPreview = (call: Parameters<typeof send>[0]) =>
            (call.body as { preview?: boolean }).preview === true;
        const underWay = Promise.withResolvers<void>();
        const lost = Promise.withResolvers<never>();
        h.transport.call = async (call) => {
            if (isPreview(call)) return send(call);
            underWay.resolve();
            return lost.promise;
        };
        const first = h.execute(byId, "call-a");
        await underWay.promise;
        for (const step of ["preview", "commit"]) {
            h.transport.call = async (call) => {
                if (step === "commit" && isPreview(call)) return send(call);
                throw new LaneFullError();
            };
            expect(await h.execute(byId, "call-a")).toBe(
                `Error: dispute refused at ${step}: Memory is busy with other calls. Nothing is wrong: send this call again by itself. (unavailable:lane_full)`,
            );
        }
        lost.reject(new HostCallError("not_sent", "made up", "aborted"));
        expect(await first).toEndWith("(unavailable:daemon_absent)");
        expect(h.kernel.receipts.size).toBe(0);
    });

    test("a retry with the same tool-call id replays; a new tool-call id is a second write", async () => {
        const h = disputeHarness();
        const first = JSON.parse(await h.execute(byId, "call-a"));
        const again = JSON.parse(await h.execute(byId, "call-a"));
        expect(again).toEqual({
            action: "dispute",
            outcome: "applied",
            objectId: "mem_labeled",
            event: "mark_disputed",
            previousDisposition: first.previousDisposition,
            disposition: first.disposition,
            commitSeq: first.commitSeq,
            replayed: true,
        });
        const receipts = h.kernel.receipts.size;
        const second = JSON.parse(await h.execute(byId, "call-b"));
        expect(second.replayed).toBeFalse();
        expect(h.kernel.receipts.size).toBe(receipts + 1);
    });

    test("refuses missing evidence and unsupported events before sending; renders denials and refusals", async () => {
        const h = disputeHarness();
        for (const args of [
            { action: "dispute", objectId: "mem_labeled", event: "mark_disputed" },
            { action: "dispute", objectId: "mem_labeled", event: "mark_disputed", evidenceId: "" },
            {
                action: "dispute",
                objectId: "mem_labeled",
                event: "mark_disputed",
                path: "",
                gitObjectId: "",
            },
            {
                action: "dispute",
                objectId: "mem_labeled",
                event: "mark_disputed",
                path: "src/a.rs",
            },
            { action: "dispute", event: "mark_disputed", evidenceId: "ev" },
        ]) {
            expect(await h.execute(args, "call-usage")).toStartWith(
                "Error: dispute needs objectId",
            );
        }
        expect(await h.execute({ ...byId, event: "quarantine" }, "call-event")).toStartWith(
            "Error: dispute event 'quarantine' is not supported",
        );
        expect(h.transport.calls).toHaveLength(0);

        const denied = JSON.parse(
            await h.execute({ ...byId, objectId: "mem_quarantined" }, "call-denied"),
        );
        expect(denied).toMatchObject({ outcome: "denied", disposition: "quarantined" });
        const refused = await h.execute(
            {
                action: "dispute",
                objectId: "mem_labeled",
                event: "contradict",
                path: "src/a.rs",
                gitObjectId: OID.toUpperCase(),
            },
            "call-refused",
        );
        expect(refused).toStartWith("Error: dispute refused at preview: ");
        expect(refused).toContain("(invalid:invalid_input)");
    });
});

describe("eidnara_memory candidates", () => {
    const ITEM = {
        evidence_id: "srcev:abc",
        decision_object_id: "mem_labeled",
        decision_id: "dec_labeled",
        matched_terms: 3,
        decision_terms: 4,
        score: 7500,
        publish_tip: 41,
        created_at_ms: 1_700_000_000_000,
    };

    const WITH_CANDIDATES = eidnaraMemoryActions({ contradiction_candidates: { enabled: true } });

    function candidatesHarness(
        replies: unknown[] | ((body: Record<string, unknown>) => unknown),
        allowedActions?: readonly EidnaraMemoryAction[],
    ) {
        const calls: { method: string; body: Record<string, unknown> }[] = [];
        const transport = {
            connectionFileExists: () => true,
            ensureRoute: async () => {},
            call: async (call: { method: string; body: unknown }) => {
                const body = call.body as Record<string, unknown>;
                calls.push({ method: call.method, body });
                return typeof replies === "function" ? replies(body) : replies.shift();
            },
        };
        const definition = createEidnaraMemoryTools({
            kernelClient: ({ sessionId, projectRoot }) =>
                new KernelClient({ transport, enabled: true, sessionId, projectRoot }),
            resolveProjectPath: () => PROJECT,
            allowedActions: [...(allowedActions ?? WITH_CANDIDATES)],
        }).eidnara_memory;
        const execute = (args: Record<string, unknown>) =>
            definition.execute(
                args as never,
                {
                    sessionID: SESSION,
                    directory: ROOT,
                    callID: undefined,
                    agent: "primary",
                } as never,
            ) as Promise<string>;
        return { definition, execute, calls };
    }

    test("is a read with its switch on: admitted without a tool-call identity and present in the schema", async () => {
        const h = candidatesHarness([{ kind: "page", as_of: 41, items: [ITEM], next: null }]);
        const action = (h.definition.args as Record<string, any>).action;
        expect(action.safeParse("candidates").success).toBe(true);
        const text = await h.execute({ action: "candidates", objectId: "mem_labeled" });
        const parsed = JSON.parse(text);
        expect(h.calls).toEqual([
            {
                method: "review.candidates",
                body: expect.objectContaining({
                    method: "review.candidates",
                    decision_object_id: "mem_labeled",
                    after: null,
                }),
            },
        ]);
        expect(parsed.asOf).toBe(41);
        expect(parsed.next).toBeNull();
        expect(parsed.note).toContain("lexical overlap");
        expect(parsed.note).toContain("not a judgment");
        expect(parsed.candidates).toEqual([
            {
                evidenceId: "srcev:abc",
                decisionId: "dec_labeled",
                score: 7500,
                matchedTerms: 3,
                decisionTerms: 4,
                publishTip: 41,
                createdAtMs: 1_700_000_000_000,
                confirm: {
                    action: "dispute",
                    event: "mark_disputed",
                    objectId: "mem_labeled",
                    evidenceId: "srcev:abc",
                },
            },
        ]);
    });

    test("pages with after and limit and renders each terminal by name", async () => {
        const h = candidatesHarness([
            { kind: "page", as_of: 9, items: [], next: "7500.1.61" },
            { kind: "terminal", terminal: "disabled" },
            { kind: "terminal", terminal: "not_live" },
            { kind: "terminal", terminal: "store_unavailable" },
            { state: { kind: "unavailable", reason: "store_starting" } },
        ]);
        const first = JSON.parse(
            await h.execute({ action: "candidates", objectId: "m", after: "7500.2.62", limit: 5 }),
        );
        expect(h.calls[0].body).toEqual(expect.objectContaining({ after: "7500.2.62", limit: 5 }));
        expect(first).toEqual(
            expect.objectContaining({ candidates: [], next: "7500.1.61", asOf: 9 }),
        );
        const configHome = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = "/xdg";
        try {
            // The whole answer. Rejects one that leaves out a condition of the daemon's: either key, a project that the review has taken up, and source capture, without which the first key brings nothing new. It rejects one that leaves out a project's own no as well.
            expect(await h.execute({ action: "candidates", objectId: "m" })).toBe(
                "Contradiction candidates are off for this project. The daemon serves them only while memory is on, contradiction_candidates.enabled or memory_reviewer.enabled is true in the user's own configuration file, most likely /xdg/eidnara/eidnara.jsonc, or the file of the daemon that host.connection_file names, and the memory review has taken up the project, which a pass of it does where memory_reviewer.enabled is true, a model is named for it or for the summarizer, and a session has opened. contradiction_candidates.enabled alone brings no new candidates: they are written only where source_capture.enabled is true as well, which memory_reviewer.enabled also sets, and served only for a project that the review has taken up. Only the user changes these settings, and a session opened after that goes by them: tell the user so and go on without candidates. A project's own file that says memory_reviewer.enabled: false takes away those that the review alone turned on.",
            );
        } finally {
            if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = configHome;
        }
        const refused = await h.execute({ action: "candidates", objectId: "m" });
        expect(refused).toContain("not_live");
        // The terminal does not say why: the text names every cause, a live pasted block among them, and does not call the memory retired.
        expect(refused).toContain("no live memory of this project that takes candidates");
        expect(refused).toContain("PASTED_TEXT");
        expect(await h.execute({ action: "candidates", objectId: "m" })).toContain(
            "store_unavailable",
        );
        const starting = await h.execute({ action: "candidates", objectId: "m" });
        expect(starting).toMatch(/^Error: /);
        expect(starting).toContain("while the store opens");
        expect(await h.execute({ action: "candidates" })).toBe(
            "Error: 'objectId' is required when action is 'candidates'",
        );
    });

    test("refuses a page above the 64-item bound, an item whose score breaks the basis-point formula, an item past as_of, items out of reader order, an id no row stores, an empty next, and a state beside a page", async () => {
        const h = candidatesHarness([
            {
                kind: "page",
                as_of: 41,
                // Distinct ascending ids keep the page in reader order, so the bound is the check that refuses it.
                items: Array.from({ length: 65 }, (_, index) => ({
                    ...ITEM,
                    evidence_id: `srcev:${String(index).padStart(3, "0")}`,
                })),
                next: null,
            },
            { kind: "page", as_of: 41, items: [{ ...ITEM, score: 9999 }], next: null },
            {
                kind: "page",
                as_of: 41,
                items: [{ ...ITEM, matched_terms: 5, decision_terms: 4 }],
                next: null,
            },
            {
                kind: "page",
                as_of: 41,
                items: [{ ...ITEM, matched_terms: 0, decision_terms: 0, score: 0 }],
                next: null,
            },
            { kind: "page", as_of: 40, items: [ITEM], next: null },
            {
                kind: "page",
                as_of: 41,
                items: [
                    { ...ITEM, matched_terms: 2, score: 5000 },
                    { ...ITEM, evidence_id: "srcev:other" },
                ],
                next: null,
            },
            {
                kind: "page",
                as_of: 41,
                items: [
                    { ...ITEM, created_at_ms: 1 },
                    { ...ITEM, created_at_ms: 2 },
                ],
                next: null,
            },
            {
                kind: "page",
                as_of: 41,
                items: [
                    { ...ITEM, evidence_id: "srcev:b" },
                    { ...ITEM, evidence_id: "srcev:a" },
                ],
                next: null,
            },
            { kind: "page", as_of: 41, items: [{ ...ITEM, evidence_id: "" }], next: null },
            {
                kind: "page",
                as_of: 41,
                items: [{ ...ITEM, evidence_id: `srcev:${"x".repeat(507)}` }],
                next: null,
            },
            {
                kind: "page",
                as_of: 41,
                items: [{ ...ITEM, decision_id: "dec\u0001" }],
                next: null,
            },
            {
                kind: "page",
                as_of: 41,
                items: [
                    {
                        ...ITEM,
                        matched_terms: 9_007_199_254_740_990,
                        decision_terms: 9_007_199_254_740_991,
                        score: 10_000,
                    },
                ],
                next: null,
            },
            { kind: "page", as_of: 41, items: [ITEM], next: "" },
            {
                kind: "page",
                as_of: 41,
                items: [
                    { ...ITEM, matched_terms: 4, score: 10_000 },
                    { ...ITEM, created_at_ms: 1 },
                ],
                next: null,
            },
            {
                kind: "page",
                as_of: 41,
                items: [{ ...ITEM, evidence_id: "srcev:\ud800" }],
                next: null,
            },
            {
                kind: "page",
                as_of: 41,
                items: [ITEM],
                next: null,
                state: { kind: "unavailable", reason: "project_mismatch" },
            },
        ]);
        for (const shape of [
            "65 items",
            "score 9999",
            "matched over decision",
            "zero terms",
            "publish_tip past as_of",
            "score ascending",
            "created_at_ms ascending within a score",
            "evidence_id descending within a tie",
            "empty evidence_id",
            "evidence_id past 512 bytes",
            "control character in decision_id",
            "terms past the store's u32",
            "empty next",
            "an evidence id named twice",
            "a lone surrogate in evidence_id",
            "a state beside a page",
        ]) {
            const text = await h.execute({ action: "candidates", objectId: "mem_labeled" });
            expect(text, shape).toMatch(/^Error: /);
            expect(text, shape).not.toContain("candidates");
        }
    });

    test("refuses a page whose item carries any key outside the documented set", async () => {
        const h = candidatesHarness([
            { kind: "page", as_of: 41, items: [{ ...ITEM, summary: "leaked text" }], next: null },
        ]);
        const text = await h.execute({ action: "candidates", objectId: "mem_labeled" });
        expect(text).not.toContain("leaked text");
        expect(text).toContain("does not recognize");
    });

    test("names who can file the confirm form from the allowlist", async () => {
        const page = { kind: "page", as_of: 41, items: [ITEM], next: null };
        const byDefault = candidatesHarness([page]);
        const note = JSON.parse(
            await byDefault.execute({ action: "candidates", objectId: "mem_labeled" }),
        ).note;
        expect(note).toContain("not admitted in this context");
        const admitted = candidatesHarness([page], ["candidates", "dispute"]);
        const parsed = JSON.parse(
            await admitted.execute({ action: "candidates", objectId: "mem_labeled" }),
        );
        expect(parsed.note).not.toContain("not admitted");
        expect(parsed.candidates[0].confirm.action).toBe("dispute");
        expect(note).not.toContain("File a confirm form");
        expect(byDefault.definition.description).not.toContain("source you read yourself");
        expect(admitted.definition.description).toContain("source you read yourself");
    });

    test("refuses a page whose next is the cursor it was asked after", async () => {
        const h = candidatesHarness([
            { kind: "page", as_of: 41, items: [], next: "7500.2.62" },
            { kind: "page", as_of: 41, items: [ITEM], next: "7500.1.61" },
        ]);
        expect(
            await h.execute({ action: "candidates", objectId: "mem_labeled", after: "7500.2.62" }),
        ).toMatch(/^Error: /);
        expect(
            await h.execute({ action: "candidates", objectId: "mem_labeled", after: "7500.2.62" }),
        ).not.toStartWith("Error:");
    });

    test("refuses an empty page whose cursor alone leaves the response budget", async () => {
        const h = candidatesHarness([
            { kind: "page", as_of: 41, items: [], next: "7500.1.".concat("61".repeat(60_000)) },
        ]);
        const text = await h.execute({ action: "candidates", objectId: "mem_labeled" });
        expect(text).toMatch(/^Error: /);
        expect(Buffer.byteLength(text, "utf8")).toBeLessThanOrEqual(16 * 1024);
        expect(h.calls).toHaveLength(1);
    });

    test("refuses a page with more rows than the requested limit and an item with a zero score", async () => {
        const two = [
            { ...ITEM, evidence_id: "srcev:a" },
            { ...ITEM, evidence_id: "srcev:b" },
        ];
        const h = candidatesHarness([
            { kind: "page", as_of: 41, items: two, next: null },
            {
                kind: "page",
                as_of: 41,
                items: [{ ...ITEM, matched_terms: 1, decision_terms: 20_000, score: 0 }],
                next: null,
            },
        ]);
        expect(
            await h.execute({ action: "candidates", objectId: "mem_labeled", limit: 1 }),
            "a page past the requested limit",
        ).toMatch(/^Error: /);
        expect(
            await h.execute({ action: "candidates", objectId: "mem_labeled" }),
            "a zero score",
        ).toMatch(/^Error: /);
    });

    test("renders complete rows under the response budget and takes next from a page of that size", async () => {
        // Rows of several id lengths, each page carrying a cursor of the longest form the store issues (a 512-byte id in hex).
        for (const idLength of [120, 150, 180, 215, 250, 300, 350, 400, 450, 500]) {
            const wide = Array.from({ length: 64 }, (_, index) => ({
                ...ITEM,
                evidence_id: `srcev:${String(index).padStart(3, "0")}:${"x".repeat(idLength)}`,
                decision_id: `dec:${"y".repeat(idLength)}`,
            }));
            // The first page's cursor is null or short; the fitted page's cursor names a 512-byte id, as a stable store answers when the last stored row's id is short.
            const cursorAfter = (count: number) =>
                count === 64
                    ? idLength % 2 === 0
                        ? null
                        : "7500.1.7a7a"
                    : `10000.${"9".repeat(19)}.${String(count).padStart(2, "0").repeat(512)}`;
            // The daemon answers the leading rows of the requested size and the cursor after its last row.
            const h = candidatesHarness((body) => {
                const limit = typeof body.limit === "number" ? body.limit : 64;
                return {
                    kind: "page",
                    as_of: 41,
                    items: wide.slice(0, limit),
                    next: cursorAfter(limit),
                };
            });
            const text = await h.execute({ action: "candidates", objectId: "mem_labeled" });
            expect(text, `id length ${idLength}`).not.toStartWith("Error:");
            expect(Buffer.byteLength(text, "utf8"), `id length ${idLength}`).toBeLessThanOrEqual(
                16 * 1024,
            );
            const parsed = JSON.parse(text);
            const limits = h.calls.map((call) => call.body.limit);
            expect(limits[0]).toBeUndefined();
            expect(limits[1], `id length ${idLength}`).toBeGreaterThan(0);
            expect(limits[1]).toBeLessThan(64);
            expect(parsed.candidates.length).toBe(limits[1]);
            expect(parsed.next).toBe(cursorAfter(limits[1] as number));
        }
    });

    test("refuses a page naming another memory and paging fields the schema would refuse", async () => {
        const h = candidatesHarness([
            {
                kind: "page",
                as_of: 41,
                items: [{ ...ITEM, decision_object_id: "mem_other" }],
                next: null,
            },
        ]);
        const text = await h.execute({ action: "candidates", objectId: "mem_labeled" });
        expect(text).toBe(
            "Error: the daemon answered candidates for another memory than mem_labeled; nothing was rendered. Retry once; report it to the user if it repeats.",
        );
        expect(text).not.toContain("srcev:abc");
        expect(await h.execute({ action: "candidates", objectId: "m", limit: "5" })).toBe(
            "Error: 'limit' must be an integer from 1 to 64",
        );
        expect(await h.execute({ action: "candidates", objectId: "m", limit: 2.5 })).toBe(
            "Error: 'limit' must be an integer from 1 to 64",
        );
        expect(await h.execute({ action: "candidates", objectId: "m", after: 5 })).toBe(
            "Error: 'after' must be a string",
        );
        expect(await h.execute({ action: "candidates", objectId: "m", limit: 65 })).toBe(
            "Error: 'limit' must be an integer from 1 to 64",
        );
        expect(h.calls).toHaveLength(1);
    });
});

describe("eidnara_memory create of a finding", () => {
    const finding = {
        action: "create",
        category: "FINDING",
        content: "The nightly import stops at the staging queue.",
        evidence: "src/queue.rs:41 returns AttemptsExhausted",
    };

    test("a finding sent twice under one tool call is one memory with its evidence as the rationale", async () => {
        const tool = harness();
        // The evidence stands ahead of the reason, and a reduced call carries it as well.
        const args = { ...finding, reason: "kept for later" };
        const first = parseJson<CommitJson>(await tool.execute(args, "call-finding"));
        const second = parseJson<CommitJson>(await tool.execute(reduced(args), "call-finding"));
        expect(first.outcome).toBe("applied");
        expect(second).toMatchObject({ outcome: "already applied", objectId: first.objectId });
        expect(tool.kernel.liveRows().map((row) => row.decision)).toEqual([
            {
                decision_kind: "FINDING",
                payload: { summary: finding.content, rationale: finding.evidence },
            },
        ]);
    });

    test("a finding without evidence is refused by what is missing ahead of every lookup", async () => {
        const looked: string[] = [];
        const look = (name: string) => () => {
            looked.push(name);
            throw new Error(name);
        };
        const definition = createEidnaraMemoryTools({
            kernelClient: look("client"),
            resolveProjectPath: look("project"),
            resolveSessionDirectory: look("session"),
        }).eidnara_memory;
        const execute = (args: object) =>
            definition.execute(
                args as never,
                { sessionID: SESSION, directory: ROOT, callID: "call-bare" } as never,
            );
        const { evidence: _, ...bare } = finding;
        const refusal =
            "Error: a FINDING needs 'evidence'. Say what showed it: a command and its output, a file and its line, or a test.";
        for (const args of [
            bare,
            { ...bare, evidence: " \n" },
            { ...bare, reason: "kept" },
            reduced({ ...bare, evidence: null }),
            // A category that the shape check admits behind a trim asks for evidence as well.
            { ...bare, category: " FINDING " },
        ]) {
            expect(await execute(args)).toBe(refusal);
        }
        expect(await execute({ ...bare, evidence: 41 })).toBe("Error: 'evidence' must be a string");
        expect(looked).toEqual([]);
        await expect(execute(finding)).rejects.toThrow("session");
    });
});

describe("eidnara_memory on what serves a write", () => {
    test("a_write_says_that_it_is_stored_for_search_and_enters_no_block", async () => {
        const tool = harness();
        const answer = async (args: Record<string, unknown>, callID: string) =>
            parseJson<Record<string, unknown>>(await tool.execute(args, callID));
        const written = async (
            args: Record<string, unknown>,
            callID: string,
            retired: string[] = [],
        ) => {
            const seq = tool.kernel.tip + 1;
            const fresh = await answer(args, callID);
            const objectId = [...tool.kernel.objects.values()].find(
                (object) => object.created_commit_seq === seq,
            )?.object_id as string;
            const applied = {
                action: args.action,
                outcome: "applied",
                commitSeq: seq,
                knownAsOf: seq,
                objectId,
                objects: [...retired, objectId].sort(),
                served: "search_only",
                note: "Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.",
            };
            const replayed = { ...applied, outcome: "already applied" };
            expect(fresh).toEqual(applied);
            expect(await answer(args, callID)).toEqual(replayed);
            return { objectId, replayed };
        };
        try {
            setSystemTime(new Date("2026-01-01T12:00:00Z"));
            const { objectId: first } = await written(createArgs("Use tabs."), "call-1");
            const { objectId: second } = await written(createArgs("Use two spaces."), "call-2");
            const { objectId: revised } = await written(
                { action: "revise", objectId: first, content: "Use tabs in Go." },
                "call-3",
                [first],
            );
            const { objectId: merged } = await written(
                { action: "merge", objectIds: [revised, second], content: "Tabs in Go alone." },
                "call-4",
                [revised, second],
            );
            const rejected = {
                action: "create",
                category: "REJECTED_APPROACH",
                antiMemory: {
                    trigger: "session caching",
                    rejectedStrategy: "Redis",
                    rejectionReason: "it creates split ownership",
                },
            };
            const { replayed } = await written(rejected, "call-5");
            // Past the day its expiry was made on, the replay is answered from the stored row and not from a receipt.
            setSystemTime(new Date("2026-01-03T12:00:00Z"));
            expect(await answer(rejected, "call-5")).toEqual(replayed);

            const others = [
                await answer({ action: "get", objectIds: [merged] }, "call-6"),
                await answer({ action: "archive", objectId: merged }, "call-7"),
                await answer({ action: "archive", objectId: merged }, "call-7"),
            ];
            expect(others.map((said) => said.outcome)).toEqual([
                undefined,
                "applied",
                "already applied",
            ]);
            for (const said of others) expect(said).not.toHaveProperty("served");
            expect(others[0]).not.toHaveProperty("note");
            expect(others.slice(1).map((said) => said.note)).toEqual([ARCHIVE_NOTE, ARCHIVE_NOTE]);
        } finally {
            setSystemTime();
        }
    });
});

describe("eidnara_memory on what an archive did", () => {
    /** The whole answers of the `get` of `objectIds`, the memory list and the search. */
    async function readersOf(tool: ReturnType<typeof harness>, objectIds: string[]) {
        const { kernelClient } = tool;
        const projectRoot = resolveProjectRootDirectory(ROOT);
        const deps = { kernelClient, resolveProjectPath: () => PROJECT };
        const context = { sessionID: SESSION, directory: ROOT, callID: "call-search" };
        return {
            get: await tool.execute({ action: "get", objectIds }, "call-get"),
            list: await renderMemoryList({
                client: kernelClient({ sessionId: SESSION, projectRoot }),
                projectRoot,
                request: { page: 1, words: [] },
            }),
            search: await createEidnaraSearchTools(deps).eidnara_search?.execute(
                { query: "indent" },
                context as never,
            ),
        };
    }

    test.each([
        ["beside one that stays", ["Indent YAML with spaces."]],
        ["as the last one", []],
    ])("an_applied_archive_says_what_it_did: %s", async (_case, staying) => {
        // `other` is the same project, had it never held the archived memory.
        const [tool, other] = [harness(), harness()];
        const create = async (into: typeof tool, content: string, callID: string) =>
            parseJson<CommitJson>(await into.execute(createArgs(content), callID))
                .objectId as string;
        const archived = await create(tool, "Indent Go with tabs.", "call-1");
        const ids = [archived];
        for (const content of staying) {
            const kept = await create(tool, content, content);
            expect(await create(other, content, content)).toBe(kept);
            ids.push(kept);
        }
        const retiredAt = tool.kernel.tip + 1;
        // `never` and `after` are read behind one more commit than the archive's, so its number does not pass for the snapshot's.
        const readAt = retiredAt + 1;
        other.kernel.tip = readAt;
        const never = await readersOf(other, ids);
        const before = await readersOf(tool, ids);
        for (const [said, texts] of [
            [never, staying],
            [before, ["Indent Go with tabs.", ...staying]],
        ] as const)
            for (const answer of Object.values(said))
                for (const text of texts) expect(JSON.stringify(answer)).toContain(text);

        const archive = () => tool.execute({ action: "archive", objectId: archived }, "call-3");
        const answer = (outcome: string) => ({
            action: "archive",
            outcome,
            commitSeq: retiredAt,
            knownAsOf: retiredAt,
            objects: [archived],
            note: ARCHIVE_NOTE,
        });
        expect(parseJson<unknown>(await archive())).toEqual(answer("applied"));
        for (const said of Object.values(await readersOf(tool, ids)))
            expect(JSON.stringify(said)).not.toContain("Indent Go with tabs.");
        tool.kernel.tip = readAt;
        expect(parseJson<unknown>(await archive())).toEqual(answer("already applied"));

        // The deliveries retire the memory and take no text from it.
        const retire = [{ op: "retire_decision", object_id: archived }];
        const commits = tool.transport.calls.filter(({ method }) => method === "kernel.commit");
        expect(
            commits
                .slice(ids.length)
                .map(({ body }) => (body as { operations: unknown }).operations),
        ).toEqual([retire, retire]);

        // None of the three serves the archived record. No other record names it here, and the search is the one over the stored rows.
        const after = await readersOf(tool, ids);
        expect(after).toEqual(never);
        expect(JSON.parse(after.get)).toEqual({
            action: "get",
            knownAsOf: readAt,
            memories: ids
                .slice(1)
                .map((objectId) => expect.objectContaining({ objectId, knownAsOf: readAt })),
            missingObjectIds: [archived],
        });
    });

    test("a new archive, a revise and a merge refuse an archived memory", async () => {
        const kernel = new FakeKernel();
        for (const object_id of ["mem_a", "mem_b"])
            kernel.seedDecision({ object_id, decision_kind: "NAMING", summary: object_id });
        const tool = harness(kernel);
        const archive = { action: "archive", objectId: "mem_a" };
        parseJson<CommitJson>(await tool.execute(archive, "call-1"));
        const written = { category: "NAMING", content: "Again." };
        for (const args of [
            archive,
            { action: "revise", objectId: "mem_a", ...written },
            { action: "merge", objectIds: ["mem_a", "mem_b"], ...written },
        ])
            expect(await tool.execute(args, `call-${args.action}`)).toBe(
                "Error: memory not found or not visible from this project: mem_a",
            );
        expect(kernel.liveRows().map((row) => row.object_id)).toEqual(["mem_b"]);
    });
});

/** What the daemon serves of a rule that capture approved for the block. */
const CAPTURED_RULE = { source_id: "memory_capture", labeled: false } as const;

/** The answer to a refused rewrite of one such rule, with the id as the list prints it. */
const ONE_RULE = (id: string) =>
    `Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Tell the user the two ways, in a session opened at the root of this project: state the new rule in a message as a plain sentence, which normally replaces it while memory capture is on, or run /eidnara-memory-mark mark_stale ${id} to take it out. The typed rule is normally enough; if the old rule still shows afterwards, take it out with that mark, and do not mark the new one. If memory was switched off for this session since this call read the memory, that is the cause instead.`;

/** The answer to a refused archive of one such rule. An archive asks for no new rule, so its two ways are the user's marks, and the one that hides the memory is named. */
const ARCHIVED_RULE = (id: string) =>
    `Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Tell the user the two ways, in a session opened at the root of this project: /eidnara-memory-mark mark_stale ${id} takes it out of the <project-memory> block, and /eidnara-memory-mark explicit_reject ${id} hides it from every list and search. Its text stays in the store either way. If memory was switched off for this session since this call read the memory, that is the cause instead.`;

describe("eidnara_memory on a refused rewrite of the user's own rule", () => {
    const SEVERAL_RULES = (ids: string) =>
        `Error: ${ids} rest on the user's own statement or on an approval, and this tool does not change or archive them; nothing was written. Tell the user the two ways, in a session opened at the root of this project: state the new rule in a message as a plain sentence, which normally replaces it while memory capture is on, or run /eidnara-memory-mark mark_stale with the id to take out. The typed rule is normally enough; if the old rule still shows afterwards, take it out with that mark, and do not mark the new one. If memory was switched off for this session since this call read the memory, that is the cause instead.`;
    const ONE_RULE_CAPTURE_OFF = (id: string, cause: string) =>
        `Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Memory capture is off (${cause}), so a sentence that the user types now replaces nothing. Tell the user the one way, in a session opened at the root of this project: run /eidnara-memory-mark mark_stale ${id} to take it out, and then store the new rule with this tool's create. A rule stored so is found by a search and is given to no session unasked. If memory was switched off for this session since this call read the memory, that is the cause instead.`;
    const SEVERAL_RULES_CAPTURE_OFF = (ids: string, cause: string) =>
        `Error: ${ids} rest on the user's own statement or on an approval, and this tool does not change or archive them; nothing was written. Memory capture is off (${cause}), so a sentence that the user types now replaces nothing. Tell the user the one way, in a session opened at the root of this project: run /eidnara-memory-mark mark_stale with each id to take out, and then store the new rule with this tool's create. A rule stored so is found by a search and is given to no session unasked. If memory was switched off for this session since this call read the memory, that is the cause instead.`;
    const written = { category: "PROJECT_RULES", content: "Use tabs in Go." };

    function refusing() {
        const kernel = new FakeKernel();
        for (const [object_id, labeled] of [
            ["mem_a", false],
            ["my rule", false],
            ["mem_c", false],
            ["mem_labeled", true],
        ] as const)
            kernel.seedDecision({
                object_id,
                decision_kind: "PROJECT_RULES",
                summary: `Rule ${object_id}.`,
                ...CAPTURED_RULE,
                labeled,
            });
        // Capture files what the user states under each of the five categories, and the daemon protects them all.
        kernel.seedDecision({
            object_id: "mem_name",
            decision_kind: "NAMING",
            summary: "A name.",
            ...CAPTURED_RULE,
        });
        kernel.seedDecision({
            object_id: "mem_sensitive",
            decision_kind: "PROJECT_RULES",
            summary: "A sensitive rule.",
            ...CAPTURED_RULE,
            sensitivity: "sensitive",
        });
        const tool = harness(kernel);
        const refused = (args: Record<string, unknown>) => {
            kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
            return tool.execute(args, "call-refused");
        };
        return { kernel, tool, refused };
    }

    test.each([
        ["revise", { objectId: "mem_a", ...written }, ONE_RULE("mem_a")],
        ["archive", { objectId: "my rule" }, ARCHIVED_RULE("--id=my%20rule")],
        ["archive", { objectId: "mem_name" }, ARCHIVED_RULE("mem_name")],
        // The labeled target may be the user's too, which the tool cannot tell, so the answer names the other two.
        [
            "merge",
            { objectIds: ["mem_a", "mem_labeled", "my rule"], ...written },
            SEVERAL_RULES("mem_a and --id=my%20rule"),
        ],
        // Each target is judged by itself: a labeled one and a sensitive one beside the rule are not named and do not take the answer from it.
        [
            "merge",
            { objectIds: ["mem_labeled", "mem_sensitive", "mem_a"], ...written },
            ONE_RULE("mem_a"),
        ],
        // Three are joined as two are and in the caller's order: an id can hold a comma.
        [
            "merge",
            { objectIds: ["mem_c", "my rule", "mem_a"], ...written },
            SEVERAL_RULES("mem_c and --id=my%20rule and mem_a"),
        ],
    ])("a_refused_rewrite_of_the_users_rule_names_that_cause_first_and_the_two_ways: %s %#", async (action, args, answer) => {
        const { kernel, tool, refused } = refusing();
        const tip = kernel.tip;
        expect(await refused({ action, ...args })).toBe(answer);
        expect(kernel.nextCommitState).toBeNull();
        expect([kernel.tip, kernel.receipts.size]).toEqual([tip, 0]);
        // The same call with no refusal ahead of it does commit, so the two counts can move.
        parseJson<CommitJson>(await tool.execute({ action, ...args }, "call-admitted"));
        expect([kernel.tip, kernel.receipts.size]).toEqual([tip + 1, 1]);
    });

    test.each([
        ["an attestation of the verifier", { source_kind: "verifier", source_id: "attested" }],
        ["a sensitive memory, which capture does not replace", { sensitivity: "sensitive" }],
        // A row of capture has both capture's source id and its source kind (`isCaptureRow`).
        ["a memory that this tool wrote", { source_id: "eidnara_memory" }],
        ["a row under capture's source id of another source kind", { source_kind: "user" }],
    ] as const)("%s keeps the likely-cause answer, though it has no label", async (_, row) => {
        const { kernel, refused } = refusing();
        kernel.seedDecision({
            object_id: "mem_other",
            decision_kind: "PROJECT_RULES",
            summary: "Another.",
            ...CAPTURED_RULE,
            ...row,
        });
        const text = await refused({ action: "archive", objectId: "mem_other" });
        expect(text).toStartWith("Error: Admission policy rejected the request");
        expect(text).toContain("the likely cause is that mem_other rests on");
    });

    // The daemon answers this state to the tool of a session that names a principal, where it archives a memory of capture that is kept for the whole project and served with a label.
    test("a refused archive of a labeled memory of capture names both likely causes", async () => {
        const { refused } = refusing();
        expect(await refused({ action: "archive", objectId: "mem_labeled" })).toBe(
            "Error: Admission policy rejected the request and this delivery wrote nothing: either the policy refuses this content, or the daemon reads memory as off for this session (memory.enabled is false, or it could not read a configuration file whole; its log names the file, or the operator archived it), and then no retry can succeed, or none before the operator's restore. If memory is on for this session, the likely cause is that mem_labeled rests on the user's own statement or approval, which this tool cannot lower, or is a memory kept for the whole project that this tool did not write, which this tool can change in no session that names a principal. Tell the user the two ways, in a session opened at the root of this project: /eidnara-memory-mark mark_stale mem_labeled takes it out of the <project-memory> block, and /eidnara-memory-mark explicit_reject mem_labeled hides it from every list and search. Its text stays in the store either way.",
        );
    });

    test("a_refused_archive_answers_as_before_with_no_note", async () => {
        const { kernel, tool, refused } = refusing();
        expect(await refused({ action: "archive", objectId: "mem_a" })).toBe(
            ARCHIVED_RULE("mem_a"),
        );
        const archive = (objectId: string) =>
            tool.execute({ action: "archive", objectId }, "call-archive");
        kernel.beforeCommit = () => kernel.touch("mem_a");
        expect(await archive("mem_a")).toBe(
            "Error: The object changed since it was read; read it again before writing. Re-read mem_a with eidnara_memory get, then retry.",
        );
        expect(await archive("mem_never")).toBe(
            "Error: memory not found or not visible from this project: mem_never",
        );
        expect(kernel.receipts.size).toBe(0);
    });

    test("a row under the id that the call writes under is no target and is not named", async () => {
        const revise = { action: "revise", objectId: "mem_own", ...written };
        const merge = { action: "merge", objectIds: ["mem_own", "mem_own_too"], ...written };
        for (const [args, labeled] of [
            [revise, false],
            [revise, true],
            [merge, false],
            [merge, true],
        ] as const) {
            const { kernel, tool, refused } = refusing();
            // The tool's own rows: it sends no such rewrite of a labeled row of capture's to the daemon.
            for (const object_id of ["mem_own", "mem_own_too"])
                kernel.seedDecision({
                    object_id,
                    decision_kind: "PROJECT_RULES",
                    summary: `Note ${object_id}.`,
                    source_id: "eidnara_memory",
                    labeled: true,
                });
            // The id derives from the call's own id, so a write under the same one stands where the refused call reads.
            const { objectId } = parseJson<CommitJson>(
                await tool.execute(createArgs("Another."), "call-refused"),
            );
            const own = kernel.objects.get(objectId as string) as object;
            Object.assign(own, { ...CAPTURED_RULE, labeled });
            const answer = await refused(args);
            expect(answer).toStartWith("Error: Admission policy rejected the request");
            expect(answer).not.toContain(objectId as string);
        }
    });

    test("another refusal of the user's rule keeps its own answer", async () => {
        const { kernel, tool, refused } = refusing();
        const archive = { action: "archive", objectId: "mem_a" };
        kernel.nextCommitState = { kind: "invalid", reason: "operation_key_reused" };
        expect(await tool.execute(archive, "call-reused")).toBe(
            "Error: The operation key was already used.",
        );
        // The first send's reply is lost and the reissue refused, so the write may have landed.
        const send = tool.transport.call.bind(tool.transport);
        tool.transport.call = async (args) => {
            if (args.method !== "kernel.commit") return send(args);
            tool.transport.call = send;
            throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
        };
        expect(await refused(archive)).toBe(
            "Error: The memory request was interrupted after it was sent and may have been applied; read the memory back to see whether it took effect.",
        );
    });

    test("memory that is off answers a rewrite in its own words, and nothing reaches the daemon", async () => {
        const tool = harness(new FakeKernel(), false);
        // A rewrite reads its targets ahead of the commit, and memory that is off answers that read.
        for (const args of [
            { action: "revise", objectId: "mem_a", ...written },
            { action: "archive", objectId: "mem_a" },
            { action: "merge", objectIds: ["mem_a", "mem_b"], ...written },
        ])
            expect(await tool.execute(args, "call-off")).toBe(
                "Error: Memory is disabled by configuration (memory.enabled = false). The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew.",
            );
        expect(tool.transport.calls).toHaveLength(0);
    });

    describe("as the plugin registers the tool with the settings it loaded", () => {
        let root = "";
        let restoreEnv = () => {};
        beforeEach(() => {
            root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-capture-off-")));
            restoreEnv = isolateEnv(HOST_CONFIG_ENV);
            process.env.XDG_CONFIG_HOME = join(root, "config");
            process.env.XDG_DATA_HOME = join(root, "data");
            // The temporary directory can lie below a checkout, whose project this one would be.
            mkdirSync(join(root, "project", ".git"), { recursive: true });
        });
        afterEach(() => {
            spyOn(HostModuleTransport.prototype, "canDemandStart").mockRestore();
            spyOn(HostModuleTransport.prototype, "call").mockRestore();
            spyOn(HostModuleTransport.prototype, "personOf").mockRestore();
            spyOn(EidnaraRpcServer.prototype, "start").mockRestore();
            restoreEnv();
            rmSync(root, { recursive: true, force: true });
        });

        /** Writes a no to capture, or `memory`, into the settings file of `tier`, and returns the file. */
        function writeCapture(
            tier: "user" | "project",
            memory: object = { auto_capture: false },
        ): string {
            const directory = join(root, tier === "user" ? "config/eidnara" : "project/.eidnara");
            mkdirSync(directory, { recursive: true });
            const file = join(directory, "eidnara.jsonc");
            writeFileSync(file, JSON.stringify({ memory }));
            return file;
        }

        /** The registered tool over the rules of `refusing`: every request of the process to a daemon goes to the harness's fake kernel. The session is held to `route`, its tool goes by the root of the checkout around that, as in the plugin, and OpenCode has named `named` for it. */
        function registered(
            given: Partial<EidnaraPluginConfig> = {},
            route = join(root, "project"),
            named: string | undefined = route,
        ) {
            const { kernel, tool } = refusing();
            const { transport } = tool;
            spyOn(HostModuleTransport.prototype, "canDemandStart").mockReturnValue(true);
            spyOn(HostModuleTransport.prototype, "call").mockImplementation((args) =>
                transport.call(args as never),
            );
            const directory = join(root, "project");
            const pluginConfig = { ...loadPluginConfig(directory), ...given };
            const { eidnara_memory } = createToolRegistry({
                directory,
                pluginConfig,
                rustToolBackends: {},
                named: new Map(named === "" ? [] : [[SESSION, named]]),
                pinned: new Map([[SESSION, route]]),
                resolveSessionDirectory: async () => resolveProjectRootDirectory(route),
            });
            const execute = (args: Record<string, unknown>, callID = "call-refused") =>
                eidnara_memory?.execute(
                    args as never,
                    { sessionID: SESSION, directory, callID } as never,
                );
            const refused = (args: Record<string, unknown>) => {
                kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
                return execute(args);
            };
            return { kernel, transport, refused, execute };
        }

        const revise = { action: "revise", objectId: "mem_a", ...written };
        const merge = { action: "merge", objectIds: ["mem_a", "my rule"], ...written };
        const archive = { action: "archive", objectId: "mem_a" };

        // Rejects a typed sentence as a way where nothing reads it, a project's file named as the user's, one file named where two say no, and a tool that sets the mark or stores the new rule itself.
        test.each([
            [["user"]],
            [["project"]],
            [["user", "project"]],
        ] as const)("a_refused_rewrite_with_capture_off_names_the_file_and_the_one_way_and_writes_nothing: %j", async (tiers) => {
            const named = tiers.map(
                (tier) =>
                    `in ${tier === "user" ? "your own file" : "the project's file"} ${shownFilePath(writeCapture(tier))}`,
            );
            const cause = `memory.auto_capture = false ${named.join(" and ")}`;
            const { kernel, transport, refused } = registered();
            const held = () =>
                structuredClone([[...kernel.objects], [...kernel.receipts], kernel.tip]);
            const before = held();
            expect(await refused(revise)).toBe(ONE_RULE_CAPTURE_OFF("mem_a", cause));
            expect(await refused(merge)).toBe(
                SEVERAL_RULES_CAPTURE_OFF("mem_a and --id=my%20rule", cause),
            );
            expect(held()).toEqual(before);
            const own = ["kernel.read", "kernel.commit"];
            expect(transport.methods()).toEqual([...own, ...own]);
            // Any change of a rule moves the tip, so one does show.
            kernel.touch("mem_a");
            expect(held()).not.toEqual(before);
        });

        // Rejects new words for every refusal, for a file that says yes, and for an archive, which asks for no new rule.
        test("with no such file, and for an archive also with one, the refusal keeps its words", async () => {
            writeCapture("user", { auto_capture: true, auto_promote: true });
            const { refused } = registered();
            expect(await refused(revise)).toBe(ONE_RULE("mem_a"));
            expect(await refused(merge)).toBe(SEVERAL_RULES("mem_a and --id=my%20rule"));
            expect(await refused(archive)).toBe(ARCHIVED_RULE("mem_a"));
            writeCapture("user");
            expect(await registered().refused(archive)).toBe(ARCHIVED_RULE("mem_a"));
        });

        // Rejects a typed sentence as a way under the flag with which the hook offers no message for capture, and that flag named where a file says no.
        test("OpenCode's flag that turns project settings off has the one way too", async () => {
            const { refused } = registered();
            // OpenCode takes `1` and `true` alone for a flag that is set.
            process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "0";
            expect(await refused(revise)).toBe(ONE_RULE("mem_a"));
            process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "1";
            const flagged = "OPENCODE_DISABLE_PROJECT_CONFIG is set";
            expect(await refused(revise)).toBe(ONE_RULE_CAPTURE_OFF("mem_a", flagged));
            expect(await refused(archive)).toBe(ARCHIVED_RULE("mem_a"));
            const written = `memory.auto_capture = false in your own file ${shownFilePath(writeCapture("user"))}`;
            expect(await registered().refused(revise)).toBe(ONE_RULE_CAPTURE_OFF("mem_a", written));
        });

        // Rejects a refusal that goes by the load alone where the hook's gate has lifted a project's no, one that lifts it for a session of another project, of a folder other than its route's or of none that OpenCode named, and one that lifts the user's own.
        test("a project's no is over once its file no longer says it, and the user's own stands", async () => {
            const own = shownFilePath(writeCapture("project"));
            const { refused } = registered();
            const cause = `memory.auto_capture = false in the project's file ${own}`;
            expect(await refused(revise)).toBe(ONE_RULE_CAPTURE_OFF("mem_a", cause));
            writeCapture("project", { auto_capture: true });
            expect(await refused(revise)).toBe(ONE_RULE("mem_a"));
            writeCapture("project");
            expect(await refused(revise)).toBe(ONE_RULE_CAPTURE_OFF("mem_a", cause));
            // The hook offers what is typed in any folder of the project that OpenCode named and the text goes under.
            for (const folder of ["elsewhere/.git", "project/app", "project/lib"])
                mkdirSync(join(root, folder), { recursive: true });
            const [app, lib, elsewhere] = ["project/app", "project/lib", "elsewhere"].map(
                (folder) => join(root, folder),
            );
            for (const [route, named, answer] of [
                [app, app, ONE_RULE("mem_a")],
                [app, lib, ONE_RULE_CAPTURE_OFF("mem_a", cause)],
                [app, "", ONE_RULE_CAPTURE_OFF("mem_a", cause)],
                [elsewhere, elsewhere, ONE_RULE_CAPTURE_OFF("mem_a", cause)],
            ]) {
                writeCapture("project");
                const there = registered({}, route, named);
                writeCapture("project", { auto_capture: true });
                expect(await there.refused(revise)).toBe(answer);
            }
            const mine = `memory.auto_capture = false in your own file ${shownFilePath(writeCapture("user"))}`;
            writeCapture("project", { auto_capture: true });
            const users = registered();
            writeCapture("user", { auto_capture: true });
            expect(await users.refused(revise)).toBe(ONE_RULE_CAPTURE_OFF("mem_a", mine));
        });

        // Rejects an entry file that hands the registry another folder than the one it loaded, or another record of the sessions' folders than the hook's.
        test("the plugin's entry file asks for the session as its hook does", async () => {
            const directory = join(root, "project");
            const own = shownFilePath(writeCapture("project"));
            const { kernel, tool } = refusing();
            spyOn(EidnaraRpcServer.prototype, "start").mockResolvedValue();
            spyOn(HostModuleTransport.prototype, "canDemandStart").mockReturnValue(true);
            spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (args) =>
                args.method.startsWith("kernel.") ? tool.transport.call(args as never) : {},
            );
            const client = {
                config: { providers: async () => ({ data: { providers: [] } }) },
                session: {
                    list: async () => [],
                    messages: async () => ({ data: [] }),
                    // OpenCode names the one session and no other.
                    get: async ({ path }: { path: { id: string } }) => ({
                        data: path.id === SESSION ? { id: SESSION, directory } : undefined,
                    }),
                },
            };
            const hooks = await (await freshPluginServer())({ directory, client });
            try {
                const { eidnara_memory } = hooks.tool as ReturnType<typeof createToolRegistry>;
                const refused = (sessionID = SESSION) => {
                    kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
                    const context = { sessionID, directory, callID: "call-refused" };
                    return eidnara_memory?.execute(revise as never, context as never);
                };
                const cause = `memory.auto_capture = false in the project's file ${own}`;
                expect(await refused()).toBe(ONE_RULE_CAPTURE_OFF("mem_a", cause));
                writeCapture("project", { auto_capture: true });
                expect(await refused()).toBe(ONE_RULE("mem_a"));
                expect(await refused("ses-unnamed")).toBe(ONE_RULE_CAPTURE_OFF("mem_a", cause));
            } finally {
                await (hooks.dispose as () => Promise<void>)();
            }
        });

        // Rejects a rule that one person alone reads, or a stricter one, handed to a `create`, which stores for the whole project at normal sensitivity where the session's route names no person.
        test("a target that is not everyone's is not sent through a create", async () => {
            const cause = `memory.auto_capture = false in your own file ${shownFilePath(writeCapture("user"))}`;
            const { kernel, refused } = registered();
            const alone = (ways: string) =>
                ways.replace(
                    /, and then store the new rule .* unasked\./,
                    ". This tool's create would store the new rule for everyone in this project, so ask the user first.",
                );
            // The refusal names no sensitive or labeled target, and the merged rule would hold its text all the same.
            const mixed = { ...merge, objectIds: ["mem_sensitive", "mem_a"] };
            expect(await refused(mixed)).toBe(alone(ONE_RULE_CAPTURE_OFF("mem_a", cause)));
            for (const id of ["my rule", "mem_labeled"])
                Object.assign(kernel.objects.get(id)?.decision?.payload ?? {}, {
                    applies_to: "ada",
                });
            expect(await refused({ ...merge, objectIds: ["mem_labeled", "mem_a"] })).toBe(
                alone(ONE_RULE_CAPTURE_OFF("mem_a", cause)),
            );
            expect(await refused({ ...revise, objectId: "my rule" })).toBe(
                alone(ONE_RULE_CAPTURE_OFF("--id=my%20rule", cause)),
            );
            expect(await refused(merge)).toBe(
                alone(SEVERAL_RULES_CAPTURE_OFF("mem_a and --id=my%20rule", cause)),
            );
            expect(await refused(revise)).toBe(ONE_RULE_CAPTURE_OFF("mem_a", cause));
        });

        // Rejects a `create` named with no word of `forProject` where the session's route names a person, for whom alone it would keep the new rule, and "for everyone" said of that `create`.
        test("where the route names a person, the create is named with forProject", async () => {
            const cause = `memory.auto_capture = false in your own file ${shownFilePath(writeCapture("user"))}`;
            const { kernel, transport, refused, execute } = registered();
            const ada = { name: "ada", file: "/home/u/eidnara.jsonc", readAtMs: 0 };
            spyOn(HostModuleTransport.prototype, "personOf").mockReturnValue(ada);
            for (const [args, standing] of [
                [revise, ONE_RULE_CAPTURE_OFF("mem_a", cause)],
                [merge, SEVERAL_RULES_CAPTURE_OFF("mem_a and --id=my%20rule", cause)],
            ] as const)
                expect(await refused(args)).toBe(
                    standing.replace(
                        "this tool's create.",
                        "this tool's create, with forProject set to true.",
                    ),
                );
            // The `create` that the refusal names is kept for the whole project, and one without the argument for ada alone.
            for (const [forProject, member] of [
                [true, undefined],
                [undefined, true],
            ] as const) {
                // Words of its own for each, since equal ones are answered with the memory that stands.
                const content = `Use tabs in Go, forProject ${forProject}.`;
                const create = { action: "create", ...written, content, forProject };
                parseJson<CommitJson>((await execute(create, `call-${forProject}`)) as string);
                const { operations } = transport.calls.at(-1)?.body as {
                    operations: { spec: { principal_only?: boolean } }[];
                };
                expect(operations.map(({ spec }) => spec.principal_only)).toEqual([member]);
            }
            Object.assign(kernel.objects.get("my rule")?.decision?.payload ?? {}, {
                applies_to: "ada",
            });
            expect(await refused({ ...revise, objectId: "my rule" })).toBe(
                ONE_RULE_CAPTURE_OFF("--id=my%20rule", cause).replace(
                    /, and then store the new rule .* unasked\./,
                    ". This tool's create would store the new rule for this user alone, or with forProject set to true for everyone in this project, so ask the user first.",
                ),
            );
        });

        // Rejects a typed sentence as a way where the load takes another setting for capture that is off, and a file named for a `false` that it does not hold.
        test.each([
            [
                { auto_capture: "false" },
                "memory.auto_capture holds a value that is neither true nor false",
            ],
            [{ auto_promote: false }, "memory.auto_promote is set to a value other than true"],
            [{ auto_promote: "no" }, "memory.auto_promote is set to a value other than true"],
        ])("capture that is off by %j has the one way too, and no file is named", async (memory, cause) => {
            for (const tier of ["user", "project"] as const) {
                rmSync(writeCapture("user"));
                writeCapture(tier, memory);
                const { refused } = registered();
                expect(await refused(revise)).toBe(ONE_RULE_CAPTURE_OFF("mem_a", cause));
                expect(await refused(archive)).toBe(ARCHIVED_RULE("mem_a"));
            }
        });

        // Rejects a file in which nobody wrote the `false` named as one that holds it.
        test("a file that the load could not read is not named", async () => {
            const unread = { tier: "user", shownPath: "/u/eidnara.jsonc", unread: true } as const;
            const off = { tier: "project", shownPath: "/p/eidnara.jsonc" } as const;
            writeCapture("user", { auto_capture: false, auto_promote: false });
            const { refused } = registered({ captureOffSources: [unread, off] });
            const cause = "memory.auto_capture = false in the project's file /p/eidnara.jsonc";
            expect(await refused(revise)).toBe(ONE_RULE_CAPTURE_OFF("mem_a", cause));
        });
    });
});

describe("eidnara_memory on an install whose user file names a person", () => {
    /** The test's own directory. Each install takes a directory of its own in it for its session; the search for a checkout above it still looks at the shared temporary directory, and no assertion rests on that. */
    let scratch = "";
    beforeEach(() => {
        scratch = mkdtempSync(join(tmpdir(), "eidnara-memory-person-"));
    });
    afterEach(() => rmSync(scratch, { recursive: true, force: true }));

    function install(namesPerson?: boolean, name?: string) {
        const transport = new FakeKernelTransport();
        if (name) transport.person = { name, file: "/home/u/eidnara.jsonc", readAtMs: 0 };
        const directory = mkdtempSync(join(scratch, "install-"));
        const definition = createEidnaraMemoryTools({
            kernelClient: ({ sessionId, projectRoot }) =>
                new KernelClient({ transport, enabled: true, sessionId, projectRoot }),
            resolveProjectPath: () => PROJECT,
            allowedActions: [...EIDNARA_MEMORY_ACTIONS],
            ...(namesPerson === undefined ? {} : { namesPerson }),
        }).eidnara_memory;
        const execute = (args: Record<string, unknown>) =>
            definition.execute(
                args as never,
                {
                    sessionID: SESSION,
                    directory,
                    callID: "call-1",
                    agent: "primary",
                } as never,
            ) as Promise<string>;
        return { definition, execute, transport };
    }

    // Rejects an argument or a sentence shown on every install, and a sentence ahead of what an allowed action appends.
    test("the schema holds the argument and the description ends with its sentence there alone", () => {
        const plain = install().definition;
        const off = install(false).definition;
        expect([off.description, Object.keys(off.args)]).toEqual([
            plain.description,
            Object.keys(plain.args),
        ]);
        expect(plain.args).not.toHaveProperty("forProject");
        const { description, args } = install(true).definition;
        expect(description).toBe(
            `${plain.description}\n\nWhere this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.`,
        );
        const { forProject, ...others } = args as typeof args & {
            forProject: { isOptional(): boolean; unwrap(): { type: string }; description?: string };
        };
        expect(Object.keys(others)).toEqual(Object.keys(plain.args));
        expect(forProject.isOptional()).toBe(true);
        expect(forProject.unwrap().type).toBe("boolean");
        expect(forProject.description).toBe(
            "true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too",
        );
    });

    // Rejects a schema that decides whom a memory is for, and an argument that the wrapper of a reduced call loses.
    test("the route decides and not the install, also for a reduced call", async () => {
        const args = createArgs("Made up: use tabs.");
        for (const namesPerson of [true, false]) {
            for (const [name, forProject, member] of [
                ["alice", undefined, true],
                ["alice", true, undefined],
                [undefined, undefined, undefined],
                [undefined, false, undefined],
            ] as const) {
                for (const shape of [(sent: Record<string, unknown>) => sent, reduced]) {
                    const { execute, transport } = install(namesPerson, name);
                    parseJson<CommitJson>(await execute(shape({ ...args, forProject })));
                    const { operations } = transport.calls.at(-1)?.body as {
                        operations: { spec: { principal_only?: boolean } }[];
                    };
                    expect(operations.map(({ spec }) => spec.principal_only)).toEqual([member]);
                }
            }
        }
    });

    const NOTE = { category: "NAMING", content: "Made up: use tabs." };
    /** Each change with the memories of its store, what its refusal names, and the texts that the store holds once it is applied. The archive runs on a store of its one memory. */
    const CHANGES = [
        ["archive", { objectId: "mem_a" }, ["mem_a"], "mem_a is a memory", []],
        [
            "revise",
            { objectId: "mem_a", ...NOTE },
            ["mem_a", "mem_b"],
            "mem_a is a memory",
            ["A.", NOTE.content],
        ],
        [
            "merge",
            { objectIds: ["mem_a", "mem_b"], ...NOTE },
            ["mem_a", "mem_b"],
            "mem_a and mem_b are memories",
            [NOTE.content],
        ],
    ] as const;

    // Rejects a word that is lost on its way to the check, for this change or for all three, a check that goes by the install, and a call with the word that loses its content or leaves the memory that it retires.
    test.each(
        CHANGES,
    )("a %s of the project's memory needs the word on a route that names a person, also as a reduced call", async (action, args, seeded, which, left) => {
        const refusal = `Error: ${which} of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.`;
        const change = { action, ...args };
        for (const namesPerson of [true, false]) {
            for (const shape of [(sent: Record<string, unknown>) => sent, reduced]) {
                const { execute, transport } = install(namesPerson, "alice");
                for (const object_id of seeded)
                    transport.kernel.seedDecision({
                        object_id,
                        decision_kind: "NAMING",
                        summary: "A.",
                    });
                expect(await execute(shape(change))).toBe(refusal);
                expect(transport.methods()).toEqual(["kernel.read"]);
                const said = await execute(shape({ ...change, forProject: true }));
                expect(parseJson<CommitJson>(said).outcome).toBe("applied");
                const texts = transport.kernel
                    .liveRows()
                    .map((row) => row.decision?.payload.summary);
                expect(texts.sort()).toEqual([...left]);
            }
        }
    });
});

describe("eidnara_memory under a permission rule of OpenCode", () => {
    type Deps = Partial<Parameters<typeof createEidnaraMemoryTools>[0]>;
    /** The tool with every action admitted unless `deps` says otherwise, in a context whose `ask` records each question and then answers it. */
    function asking(
        answer: () => void = () => {},
        resolveSessionDirectory: (
            sessionId: string,
            directory?: string,
            isRead?: boolean,
        ) => Promise<string> = async () => ROOT,
        deps: Deps = {},
    ) {
        const { kernel, kernelClient, transport } = harness();
        const roots: string[] = [];
        const asked: unknown[] = [];
        /** The daemon calls made by the time that each question is answered. */
        const sentWhileOpen: number[] = [];
        const definition = createEidnaraMemoryTools({
            kernelClient: (scope) => {
                roots.push(scope.projectRoot);
                return kernelClient(scope);
            },
            resolveProjectPath: () => PROJECT,
            resolveSessionDirectory,
            allowedActions: [...EIDNARA_MEMORY_ACTIONS],
            ...deps,
        }).eidnara_memory;
        const ask = async (question: unknown) => {
            asked.push(question);
            await Bun.sleep(1);
            sentWhileOpen.push(transport.calls.length);
            answer();
        };
        /** `context` stands in the place of the agent and of the `ask` that a call is handed. */
        const execute = (
            args: Record<string, unknown>,
            callID?: string,
            abort?: AbortSignal,
            context: { agent?: string; ask?: (question: unknown) => unknown } = {},
        ) =>
            definition.execute(args as never, {
                ...({ sessionID: SESSION, directory: ROOT, callID, agent: "primary" } as never),
                abort,
                ask,
                ...context,
            }) as Promise<string>;
        return { execute, asked, sentWhileOpen, roots, transport, kernel };
    }

    function question(action: EidnaraMemoryAction, ids = {}) {
        const metadata = { action, ...ids };
        return { permission: "eidnara_memory", patterns: [action], always: [action], metadata };
    }

    test("a create is asked for once, ahead of every call to the daemon", async () => {
        const tool = asking();
        const text = await tool.execute(createArgs("Asked first."), "call-ask-create");
        expect(tool.asked).toEqual([question("create")]);
        expect(tool.sentWhileOpen).toEqual([0]);
        expect(parseJson<CommitJson>(text).outcome).toBe("applied");
    });

    test("a rejected question leaves the tool as it came, and nothing reaches the daemon", async () => {
        const rejection = new Error("The user rejected permission to use this specific tool call.");
        const tool = asking(() => {
            throw rejection;
        });
        // OpenCode ends the turn by the error's class, which an equal message does not show.
        await expect(tool.execute(createArgs("Refused."), "call-ask-reject")).rejects.toBe(
            rejection,
        );
        expect(tool.asked).toEqual([question("create")]);
        expect(tool.transport.calls).toHaveLength(0);
    });

    test("a session deleted while its question stands open writes nothing", async () => {
        const refusal = new Error("Session was deleted before the Rust tool could run.");
        for (const [args, expected] of [
            [createArgs("Allowed too late."), question("create")],
            [{ action: "archive", objectId: "mem_a" }, question("archive", { objectId: "mem_a" })],
        ] as const) {
            let deleted = false;
            const tool = asking(
                () => {
                    deleted = true;
                },
                async (sessionId, _directory, isRead) => {
                    if (deleted && !isRead && sessionId === SESSION) throw refusal;
                    return ROOT;
                },
            );
            await expect(tool.execute(args, "call-ask-deleted")).rejects.toBe(refusal);
            expect(tool.asked).toEqual([expected]);
            expect(tool.transport.calls).toHaveLength(0);
        }
    });

    test("a write goes to the project that stood when its question was put", async () => {
        const outer = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-ask-")));
        const inner = join(outer, "inner");
        mkdirSync(join(inner, ".git"), { recursive: true });
        mkdirSync(join(outer, ".git"));
        try {
            const tool = asking(
                () => rmSync(join(inner, ".git"), { recursive: true }),
                async () => inner,
            );
            await tool.execute(createArgs("Asked for inner."), "call-ask-root");
            expect(resolveProjectRootDirectory(inner)).toBe(outer);
            expect(tool.roots).toEqual([inner]);
        } finally {
            rmSync(outer, { recursive: true, force: true });
        }
    });

    test("a write whose call was aborted ahead of its question is asked for nothing", async () => {
        for (const args of [createArgs("Aborted."), { action: "archive", objectId: "mem_a" }]) {
            const tool = asking();
            expect(await tool.execute(args, "call-ask-abort", AbortSignal.abort())).toBe(
                "Error: The memory request was cancelled before it completed.",
            );
            expect(tool.asked).toEqual([]);
            expect(tool.transport.calls).toHaveLength(0);
        }
    });

    test("a write whose call is aborted while its question stands open sends nothing", async () => {
        const call = new AbortController();
        const tool = asking(() => call.abort());
        expect(
            await tool.execute(createArgs("Aborted late."), "call-ask-abort-late", call.signal),
        ).toBe("Error: The memory request was cancelled before it completed.");
        expect(tool.asked).toEqual([question("create")]);
        expect(tool.transport.calls).toHaveLength(0);
    });

    test("a question that stands open for a day holds its write, and the answer then lets it go on", async () => {
        const tool = asking();
        const asked: unknown[] = [];
        const answer = Promise.withResolvers<void>();
        const ask = (question: unknown) => {
            asked.push(question);
            return answer.promise;
        };
        // Imported here, and not at the head of the file: documents cite the tests above by their lines.
        const { jest } = await import("bun:test");
        const { onStoppedClock } = await import("../../testing/stopped-clock");
        await onStoppedClock({ jest, spyOn }, async (advance) => {
            const written = tool.execute(createArgs("Left open."), "call-ask-open", undefined, {
                ask,
            });
            let isSettled = false;
            const settle = () => {
                isSettled = true;
            };
            written.then(settle, settle);
            for (let hour = 0; hour < 24; hour += 1) {
                advance(3_600_000);
                for (let turn = 0; turn < 50; turn += 1) await Promise.resolve();
            }
            expect(asked).toEqual([question("create")]);
            expect(isSettled).toBe(false);
            expect(tool.transport.calls).toHaveLength(0);
            answer.resolve();
            expect(parseJson<CommitJson>(await written).outcome).toBe("applied");
        });
    });

    test("a context whose ask returns no promise writes unasked", async () => {
        const tool = asking();
        const text = await tool.execute(
            createArgs("Not asked."),
            "call-ask-no-promise",
            undefined,
            {
                ask: () => ({ _tag: "Effect" }),
            },
        );
        expect(parseJson<CommitJson>(text).outcome).toBe("applied");
    });

    test("a write of a subagent is asked for as the primary agent's is", async () => {
        const tool = asking();
        await tool.execute(createArgs("From a subagent."), "call-ask-subagent", undefined, {
            agent: "general",
        });
        expect(tool.asked).toEqual([question("create")]);
    });

    test("each write is asked for under its own action, with the ids that it reads and no word of its text", async () => {
        const objectId = "mem_a";
        const objectIds = ["mem_a", "mem_b"];
        // An id that the action does not act on.
        const stray = ["mem_stray"];
        for (const [args, expected] of [
            [
                {
                    action: "create",
                    objectId: "mem_stray",
                    objectIds: stray,
                    category: "REJECTED_APPROACH",
                    antiMemory: {
                        trigger: "Choosing a cache backend",
                        rejectedStrategy: "Use Redis",
                        rejectionReason: "The project must work offline",
                    },
                },
                question("create"),
            ],
            [
                {
                    action: "revise",
                    objectId,
                    objectIds: stray,
                    forProject: true,
                    content: "A2.",
                    reason: "Reworded.",
                    evidence: "Run.",
                },
                question("revise", { objectId }),
            ],
            [
                reduced({ action: "archive", objectId, objectIds: stray }),
                question("archive", { objectId }),
            ],
            [
                { action: "merge", objectIds, objectId: "mem_stray", content: "A and B." },
                question("merge", { objectIds }),
            ],
            [
                {
                    action: "dispute",
                    objectId,
                    objectIds: stray,
                    event: "mark_disputed",
                    evidenceId: "ev-1",
                    path: "src/cache.ts",
                    gitObjectId: "0123456789abcdef0123456789abcdef01234567",
                },
                question("dispute", { objectId }),
            ],
        ] as const) {
            const tool = asking();
            for (const object_id of objectIds) {
                tool.kernel.seedDecision({
                    object_id,
                    decision_kind: "ARCHITECTURE",
                    summary: `${object_id}.`,
                });
            }
            const text = await tool.execute(args, "call-ask-write");
            expect(tool.asked).toEqual([expected]);
            expect(tool.sentWhileOpen).toEqual([0]);
            expect(parseJson<CommitJson>(text).outcome).toBe("applied");
        }
    });

    test("get and candidates are asked for nothing", async () => {
        const tool = asking();
        await tool.execute({ action: "get", objectIds: ["mem_a"] }, "call-ask-get");
        await tool.execute({ action: "candidates", objectId: "mem_a" }, "call-ask-candidates");
        expect(tool.transport.methods()).toEqual(["kernel.read", "review.candidates"]);
        expect(tool.asked).toEqual([]);
    });

    test("a write that the tool itself refuses is asked for nothing", async () => {
        for (const [args, callID, error, context, deps] of [
            [{ action: "approve" }, "call-ask-approve", "human-host-owned"],
            [
                { action: "create", category: "ARCHITECTURE" },
                "call-ask-empty",
                "create requires non-empty content",
            ],
            [createArgs("No call id."), undefined, "requires a stable tool-call identity"],
            [
                createArgs("From the researcher."),
                "call-ask-researcher",
                "not available to the context_researcher agent",
                { agent: CONTEXT_RESEARCHER_AGENT },
            ],
            [
                { action: "archive", objectId: "mem_a" },
                "call-ask-unadmitted",
                "Action 'archive' is not allowed in this context",
                {},
                { allowedActions: ["create"] },
            ],
            [
                createArgs("No project."),
                "call-ask-no-project",
                "Could not resolve project identity",
                {},
                { resolveProjectPath: () => undefined },
            ],
        ] as const) {
            const tool = asking(undefined, undefined, deps as Deps);
            expect(await tool.execute(args, callID, undefined, context)).toContain(error);
            expect(tool.asked).toEqual([]);
            expect(tool.transport.calls).toHaveLength(0);
        }
    });

    test("a write that the checks shared with Pi refuse is asked for first, and sends nothing", async () => {
        const tool = asking();
        expect(await tool.execute({ action: "archive" }, "call-ask-no-target")).toBe(
            "Error: 'objectId' is required when action is 'archive'",
        );
        expect(tool.asked).toEqual([question("archive")]);
        expect(tool.transport.calls).toHaveLength(0);
    });

    test("a second delivery of one call id is asked for again and takes effect once", async () => {
        const tool = asking();
        const args = createArgs("Delivered twice.");
        const first = parseJson<CommitJson>(await tool.execute(args, "call-ask-twice"));
        const second = parseJson<CommitJson>(await tool.execute(args, "call-ask-twice"));
        expect(tool.asked).toEqual([question("create"), question("create")]);
        expect([first.outcome, second.outcome]).toEqual(["applied", "already applied"]);
        expect(tool.kernel.liveRows()).toHaveLength(1);
    });
});

describe("eidnara_memory create asked again under a new call", () => {
    afterEach(() => setSystemTime());

    test.each(ASKED_AGAIN)("%s", async (_, run) => {
        const { kernel, transport, execute } = harness();
        const [got, want] = await run({ kernel, transport, create: execute, clock: setSystemTime });
        expect(got).toEqual(want);
    });
});
