import { afterEach, beforeEach, describe, expect, it, setSystemTime, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { validateToolArguments } from "@earendil-works/pi-ai";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { renderToolStateText } from "@eidnara/opencode/shared/kernel-client";
import {
    FakeKernel,
    FakeKernelTransport,
} from "@eidnara/opencode/shared/kernel-client-testing/fake-kernel";
import {
    MEMORY_STATE_TABLE,
    stubKernelClient,
} from "@eidnara/opencode/shared/kernel-client-testing/state-table";
import { renderMemoryList } from "@eidnara/opencode/shared/memory-list";
import { ASKED_AGAIN } from "@eidnara/opencode/testing/asked-again-table";
import { checkoutTree, naming } from "@eidnara/opencode/testing/checkout-tree";
import { WRITABLE_MEMORY_CATEGORIES } from "@eidnara/opencode/tools/eidnara-memory/constants";
import { createEidnaraMemoryTools } from "@eidnara/opencode/tools/eidnara-memory/tools";
import {
    EIDNARA_MEMORY_ACTIONS,
    type EidnaraMemoryAction,
    eidnaraMemoryActions,
} from "@eidnara/opencode/tools/eidnara-memory/types";
import { createCountingPi, fakeKernelResolver } from "../__tests__/test-utils";
import eidnaraPiExtension, { __test } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";
import { createEidnaraMemoryTool, PI_EIDNARA_MEMORY_ACTOR } from "./eidnara-memory";
import { createEidnaraSearchTool } from "./eidnara-search";

const PROJECT = "git:kernel-pi";
const CWD = "/tmp/kernel-pi";
const SESSION = "ses-kernel-pi";
const ARCHIVE_NOTE =
    "The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.";

interface CommitJson {
    action: string;
    outcome: string;
    commitSeq: number;
    knownAsOf: number;
    objects: string[];
}

interface ReadJson {
    action: string;
    knownAsOf: number;
    memories: Array<{ objectId: string; category: string; content: string }>;
    missingObjectIds?: string[];
}

function harness(
    kernel = new FakeKernel(),
    options: {
        kernelClient?: ReturnType<typeof fakeKernelResolver>["kernelClient"];
        allowedActions?: readonly EidnaraMemoryAction[];
    } = {},
) {
    const fake = fakeKernelResolver(kernel);
    const tool = createEidnaraMemoryTool({
        kernelClient: options.kernelClient ?? fake.kernelClient,
        resolveProjectPath: () => PROJECT,
        ...(options.allowedActions ? { allowedActions: options.allowedActions } : {}),
    });
    const execute = async (args: Record<string, unknown>, callId: string) =>
        tool.execute(callId, args as never, new AbortController().signal, undefined, {
            cwd: CWD,
            sessionManager: { getSessionId: () => SESSION },
        } as never);
    return { tool, execute, ...fake };
}

type ExecuteResult = Awaited<ReturnType<ReturnType<typeof harness>["execute"]>>;

function textOf(result: ExecuteResult): string {
    return result.content[0]?.text ?? "";
}

function parseResult<T>(result: ExecuteResult): T {
    expect(result.isError).toBeUndefined();
    expect(result.content).toHaveLength(1);
    return JSON.parse(textOf(result)) as T;
}

function createArgs(content: string) {
    return { action: "create", category: "ARCHITECTURE", content };
}

function reduced(inner: Record<string, unknown>) {
    return { reduced: true, summary: JSON.stringify(inner) };
}

describe("Pi eidnara_memory provider schema", () => {
    it("advertises flat string enums and explains every category", () => {
        const { tool } = harness();
        expect(tool.parameters.properties.category).toMatchObject({
            type: "string",
            enum: [...WRITABLE_MEMORY_CATEGORIES],
        });
        expect(tool.parameters.properties.category).not.toHaveProperty("anyOf");
        expect(tool.parameters.properties.action).not.toHaveProperty("anyOf");
        for (const category of WRITABLE_MEMORY_CATEGORIES) {
            expect(tool.description).toContain(category);
        }
    });

    it("rejects an invented category before SDK validation, then accepts a corrected call", async () => {
        const { tool, kernel } = harness();
        const prepare = (args: unknown) => tool.prepareArguments?.(args);
        const bad = { action: "create", category: "project_fact", content: "Use port 4321." };
        expect(() => prepare(bad)).toThrow(
            `expected one of ${WRITABLE_MEMORY_CATEGORIES.join(", ")}`,
        );
        expect(kernel.liveRows()).toHaveLength(0);
        const args = prepare({ ...bad, category: "CONFIG_VALUES" });
        const validated = validateToolArguments(tool, {
            type: "toolCall",
            id: "corrected",
            name: tool.name,
            arguments: args,
        });
        const result = await tool.execute("corrected", validated, undefined, undefined, {
            cwd: CWD,
            sessionManager: { getSessionId: () => SESSION },
        } as never);
        expect(parseResult<CommitJson>(result).outcome).toBe("applied");
        expect(kernel.liveRows()).toHaveLength(1);
        expect(kernel.liveRows()[0]?.decision?.payload.summary).toBe("Use port 4321.");
    });
});

describe("Pi eidnara_memory create", () => {
    it("returns a commit receipt and stores the decision in the kernel", async () => {
        const tool = harness();
        const created = parseResult<CommitJson>(
            await tool.execute(createArgs("Pi uses the kernel."), "call-create"),
        );
        expect(created).toMatchObject({
            action: "create",
            outcome: "applied",
            commitSeq: 1,
        });
        expect(created.objects).toHaveLength(1);
        const objectId = created.objects[0] as string;
        expect(objectId).toMatch(/^mem_[0-9a-f]{32}$/);
        expect(tool.kernel.objects.get(objectId)?.decision).toEqual({
            decision_kind: "ARCHITECTURE",
            payload: { summary: "Pi uses the kernel.", rationale: "" },
        });
        // The create looks for an equal memory first, so its commit is the second call.
        const commit = tool.transport.calls[1]?.body as {
            intent: { actor: string };
        };
        expect(commit.intent.actor).toBe(PI_EIDNARA_MEMORY_ACTOR);
    });

    it("replays a duplicate call and creates no second object", async () => {
        const tool = harness();
        const args = createArgs("Replay exact bytes.");
        const first = parseResult<CommitJson>(await tool.execute(args, "call-replay"));
        const second = parseResult<CommitJson>(await tool.execute(args, "call-replay"));
        expect(second).toMatchObject({
            outcome: "already applied",
            objects: first.objects,
        });
        expect(tool.kernel.liveRows()).toHaveLength(1);
    });

    it("an aborted tool call answers cancelled without committing", async () => {
        const tool = harness();
        const controller = new AbortController();
        controller.abort();
        const result = await tool.tool.execute(
            "call-abort",
            createArgs("never lands") as never,
            controller.signal,
            undefined,
            {
                cwd: CWD,
                sessionManager: { getSessionId: () => SESSION },
            } as never,
        );
        expect(result.isError).toBe(true);
        expect(textOf(result)).toBe("Error: The memory request was cancelled before it completed.");
        expect(tool.kernel.objects.size).toBe(0);
    });
});

describe("Pi eidnara_memory revise", () => {
    it("revises by object id through the cached token and supersedes the target", async () => {
        const tool = harness();
        const created = parseResult<CommitJson>(
            await tool.execute(createArgs("Pi uses the kernel."), "call-create"),
        );
        const objectId = created.objects[0] as string;
        const revised = parseResult<CommitJson>(
            await tool.execute(
                { action: "revise", objectId, content: "Pi uses the kernel routes." },
                "call-revise",
            ),
        );
        expect(revised.outcome).toBe("applied");
        const survivor = revised.objects.find((id) => id !== objectId) as string;
        expect(tool.kernel.objects.get(objectId)?.superseded_by).toBe(survivor);
        expect(tool.kernel.objects.get(survivor)?.decision?.payload.summary).toBe(
            "Pi uses the kernel routes.",
        );
        expect(tool.transport.methods()).toEqual([
            "kernel.read",
            "kernel.commit",
            "kernel.read",
            "kernel.commit",
        ]);
    });

    it("renders the same conflict text as OpenCode after a concurrent change", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_seeded",
            decision_kind: "CONSTRAINTS",
            summary: "Seeded.",
        });
        const pi = harness(kernel);
        parseResult<ReadJson>(
            await pi.execute({ action: "get", objectIds: ["mem_seeded"] }, "call-get"),
        );
        kernel.beforeCommit = () => kernel.touch("mem_seeded");
        const piResult = await pi.execute(
            { action: "revise", objectId: "mem_seeded", content: "Moved." },
            "call-revise-conflict",
        );
        expect(piResult.isError).toBe(true);
        const conflictText = renderToolStateText({
            kind: "conflict",
            reason: "known_as_of_advanced",
        });
        expect(textOf(piResult)).toBe(
            `Error: ${conflictText} Re-read mem_seeded with eidnara_memory get, then retry.`,
        );

        const openCodeKernel = new FakeKernel();
        openCodeKernel.seedDecision({
            object_id: "mem_seeded",
            decision_kind: "CONSTRAINTS",
            summary: "Seeded.",
        });
        const openCodeFake = fakeKernelResolver(openCodeKernel);
        const openCode = createEidnaraMemoryTools({
            kernelClient: openCodeFake.kernelClient,
            resolveProjectPath: () => PROJECT,
        }).eidnara_memory;
        const openCodeExecute = (args: Record<string, unknown>, callID: string) =>
            openCode.execute(
                args as never,
                {
                    sessionID: SESSION,
                    directory: CWD,
                    callID,
                    agent: "primary",
                } as never,
            ) as Promise<string>;
        await openCodeExecute({ action: "get", objectIds: ["mem_seeded"] }, "call-get");
        openCodeKernel.beforeCommit = () => openCodeKernel.touch("mem_seeded");
        expect(
            await openCodeExecute(
                { action: "revise", objectId: "mem_seeded", content: "Moved." },
                "call-revise-conflict",
            ),
        ).toBe(textOf(piResult));
    });
});

describe("Pi eidnara_memory archive and merge", () => {
    it("archives by object id and retires the target", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_old", decision_kind: "NAMING", summary: "Old." });
        const tool = harness(kernel);
        const archived = parseResult<CommitJson>(
            await tool.execute(
                { action: "archive", objectId: "mem_old", reason: "obsolete" },
                "call-archive",
            ),
        );
        expect(archived).toMatchObject({ action: "archive", outcome: "applied" });
        expect(kernel.objects.get("mem_old")?.invalidated_commit_seq).not.toBeNull();
    });

    it("merges two objects into one survivor", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_x", decision_kind: "NAMING", summary: "X." });
        kernel.seedDecision({ object_id: "mem_y", decision_kind: "NAMING", summary: "Y." });
        const tool = harness(kernel);
        const merged = parseResult<CommitJson>(
            await tool.execute(
                { action: "merge", objectIds: ["mem_x", "mem_y"], content: "XY." },
                "call-merge",
            ),
        );
        expect(merged.outcome).toBe("applied");
        const survivor = merged.objects.find((id) => id !== "mem_x" && id !== "mem_y") as string;
        expect(kernel.objects.get("mem_x")?.superseded_by).toBe(survivor);
        expect(kernel.objects.get("mem_y")?.superseded_by).toBe(survivor);
        expect(kernel.objects.get(survivor)?.decision?.payload.summary).toBe("XY.");
    });
});

describe("Pi eidnara_memory reads and action gates", () => {
    it("reads by object id and reports missing ids", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_kind: "NAMING",
            summary: "A.",
        });
        const tool = harness(kernel);
        const read = parseResult<ReadJson>(
            await tool.execute({ action: "get", objectIds: ["mem_a", "mem_missing"] }, "call-get"),
        );
        expect(read.memories.map((memory) => memory.objectId)).toEqual(["mem_a"]);
        expect(read.missingObjectIds).toEqual(["mem_missing"]);
    });

    it("rejects disallowed actions and malformed writes before any kernel call", async () => {
        const tool = harness();
        const humanHostOwned =
            "Error: approve and enforce are human-host-owned commands, not agent actions.";
        const cases: Array<{ args: Record<string, unknown>; text: string }> = [
            {
                args: { action: "list" },
                text: "Error: Action 'list' is not allowed in this context.",
            },
            { args: { action: "approve" }, text: humanHostOwned },
            { args: { action: "enforce" }, text: humanHostOwned },
            {
                args: { action: "create", category: "ARCHITECTURE" },
                text: "Error: create requires non-empty content and category",
            },
        ];
        for (const { args, text } of cases) {
            const result = await tool.execute(args, `call-${String(args.action)}`);
            expect(result.isError).toBe(true);
            expect(textOf(result)).toBe(text);
        }
        expect(tool.transport.calls).toHaveLength(0);
    });
});

describe("eidnara_memory in a folder that kept memories before a checkout stood above it", () => {
    // It rejects a tool that goes by the checkout alone, which finds no such memory, and one that goes by the folder alone.
    it.each([
        "Pi",
        "OpenCode",
    ])("%s reads, revises and archives a memory where it stands, and creates at the root", async (harnessName) => {
        const tree = checkoutTree();
        const { kernel, transport, kernelClient } = fakeKernelResolver();
        const directory = tree.below;
        const named = naming(kernelClient, directory);
        const deps = { kernelClient: named, resolveProjectPath: () => PROJECT };
        const openCode = createEidnaraMemoryTools(deps).eidnara_memory;
        const use = async (args: Record<string, unknown>, callID: string): Promise<string> => {
            if (harnessName === "OpenCode") {
                const context = { sessionID: SESSION, directory, callID, agent: "primary" };
                return String(await openCode.execute(args as never, context as never));
            }
            const ctx = { cwd: directory, sessionManager: { getSessionId: () => SESSION } };
            const call = [callID, args, undefined, undefined, ctx] as const;
            return textOf(await createEidnaraMemoryTool(deps).execute(...(call as never)));
        };
        const roots = { mem_root: tree.first, mem_own: tree.below, mem_sibling: tree.plain };
        for (const [summary, projectRoot] of Object.entries(roots)) {
            const row = { object_id: summary, decision_kind: "NAMING", summary };
            kernel.seedDecision({ ...row, projectRoot });
        }
        try {
            for (const objectId of ["mem_own", "mem_root"] as const) {
                const got = await use({ action: "get", objectIds: [objectId] }, "g");
                expect(got).toContain(objectId);
                const revise = { action: "revise", objectId, content: `${objectId} anew` };
                const revised = JSON.parse(await use(revise, `r-${objectId}`)) as CommitJson;
                const [id = ""] = revised.objects;
                expect(kernel.objects.get(id)?.project_root).toBe(roots[objectId]);
                const archive = { action: "archive", objectId: id, reason: "Done." };
                const archived = await use(archive, id);
                expect(archived).toContain(`"outcome":"applied"`);
                expect(kernel.objects.get(id)?.invalidated_commit_seq).not.toBeNull();
            }
            const create = { action: "create", category: "NAMING", content: "A new one." };
            const [made = ""] = (JSON.parse(await use(create, "c")) as CommitJson).objects;
            expect(kernel.objects.get(made)?.project_root).toBe(tree.first);
            const foreign = await use({ action: "get", objectIds: ["mem_sibling"] }, "s");
            expect(foreign).toContain('"missingObjectIds":["mem_sibling"]');
            expect(new Set(transport.calls.map(({ projectRoot }) => projectRoot))).toEqual(
                new Set([tree.first, tree.below]),
            );
        } finally {
            tree.remove();
        }
    });
});

describe("Pi eidnara_memory imitated reduced arguments", () => {
    it("decodes reduced revise and merge arguments that name their object ids", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_reduced",
            decision_kind: "NAMING",
            summary: "Before.",
        });
        kernel.seedDecision({ object_id: "mem_x", decision_kind: "NAMING", summary: "X." });
        kernel.seedDecision({ object_id: "mem_y", decision_kind: "NAMING", summary: "Y." });
        const tool = harness(kernel);
        const revised = parseResult<CommitJson>(
            await tool.execute(
                reduced({
                    action: "revise",
                    objectId: "mem_reduced",
                    content: "After.",
                }),
                "call-reduced-revise",
            ),
        );
        expect(revised.outcome).toBe("applied");
        expect(tool.kernel.objects.get("mem_reduced")?.superseded_by).toBeString();

        const merged = parseResult<CommitJson>(
            await tool.execute(
                reduced({
                    action: "merge",
                    objectIds: ["mem_x", "mem_y"],
                    content: "XY.",
                }),
                "call-reduced-merge",
            ),
        );
        expect(merged.outcome).toBe("applied");
        expect(tool.kernel.objects.get("mem_x")?.superseded_by).toBe(
            tool.kernel.objects.get("mem_y")?.superseded_by ?? "",
        );
    });
});

describe("Pi eidnara_memory memory state table", () => {
    it.each(
        MEMORY_STATE_TABLE,
    )("a stubbed client answering %s drives the tool text", async (_key, state) => {
        const tool = harness(new FakeKernel(), {
            kernelClient: () => stubKernelClient(state),
        });
        const result = await tool.execute({ action: "get", objectIds: ["mem_a"] }, "call-get");
        if (state.kind === "available") {
            expect(parseResult<ReadJson>(result)).toMatchObject({
                action: "get",
                memories: [],
                missingObjectIds: ["mem_a"],
            });
        } else {
            expect(result.isError).toBe(true);
            expect(textOf(result)).toBe(`Error: ${renderToolStateText(state)}`);
        }
    });
});

describe("Pi eidnara_memory source", () => {
    it("contains no local-store IDs, embeddings, or mutation-log writes", () => {
        const source = readFileSync(resolve(import.meta.dir, "eidnara-memory.ts"), "utf8");
        for (const forbidden of [
            "memory_embeddings",
            "memory_mutation_log",
            "storage-memory-claims",
            'storage-memory"',
            "memoryId",
            "publicClaimId",
            "mutationToken",
        ]) {
            expect(source).not.toContain(forbidden);
        }
    });
});

describe("Pi eidnara_memory dispute", () => {
    const disputeArgs = {
        action: "dispute",
        objectId: "mem_rule",
        event: "contradict",
        path: "src/a.rs",
        gitObjectId: "0123456789abcdef0123456789abcdef01234567",
    };

    function seeded(allowedActions?: readonly EidnaraMemoryAction[]) {
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_rule", decision_kind: "ARCHITECTURE", summary: "r" });
        return harness(kernel, allowedActions ? { allowedActions } : {});
    }

    it("is absent from the default schema and refused by the default allowlist", async () => {
        const h = seeded();
        expect(h.tool.parameters.properties.action).toMatchObject({
            enum: ["create", "get", "revise", "archive", "merge"],
        });
        expect(h.tool.parameters.properties).not.toHaveProperty("evidenceId");
        const refused = await h.execute(disputeArgs, "call-default");
        expect(textOf(refused)).toBe("Error: Action 'dispute' is not allowed in this context.");
        const listed = { action: "candidates", objectId: "mem_rule" };
        expect(textOf(await h.execute(listed, "call-candidates"))).toBe(
            "Error: Action 'candidates' is not allowed in this context.",
        );
        expect(h.transport.calls).toHaveLength(0);
    });

    it("refuses an action outside the canonical set even when a caller's allowlist names it", async () => {
        // An untyped caller can hand the factory any strings; only canonical actions may dispatch.
        const h = seeded(["typo", "merge"] as unknown as readonly EidnaraMemoryAction[]);
        const refused = await h.execute(
            {
                action: "typo",
                objectIds: ["mem_rule", "mem_other"],
                content: "x",
                category: "PROJECT_RULES",
            },
            "call-typo",
        );
        expect(textOf(refused)).toBe("Error: Action 'typo' is not allowed in this context.");
        expect(h.transport.calls).toHaveLength(0);
    });

    it("files a dispute under agent:pi and the assistant source kind when allowed", async () => {
        const h = seeded(EIDNARA_MEMORY_ACTIONS);
        expect(h.tool.parameters.properties.action).toMatchObject({
            enum: [...EIDNARA_MEMORY_ACTIONS],
        });
        const filed = parseResult<{ outcome: string; disposition: string }>(
            await h.execute(disputeArgs, "call-dispute"),
        );
        expect(filed).toMatchObject({ outcome: "applied", disposition: "contradicted" });
        const bodies = h.transport.calls.map(
            (call) =>
                call.body as {
                    preview?: boolean;
                    intent: { actor: string; cause: string };
                    source_kind: string;
                    asserted_source_class?: string;
                    asserted_taint_class?: string;
                    operations: unknown[];
                },
        );
        expect(bodies.map((body) => body.preview === true)).toEqual([true, false]);
        for (const body of bodies) {
            expect(body.intent.actor).toBe("agent:pi");
            expect(body.intent.cause).toBe("eidnara_memory dispute call-dispute");
            expect(body.source_kind).toBe("assistant");
            expect(body.asserted_source_class).toBeUndefined();
            expect(body.asserted_taint_class).toBeUndefined();
            expect(body.operations).toEqual([
                {
                    op: "disposition",
                    object_id: "mem_rule",
                    event: "contradict",
                    evidence_ref: { path: "src/a.rs", git_object_id: disputeArgs.gitObjectId },
                },
            ]);
        }
    });

    it("needs a stable tool-call identity and sends an evidence id as evidence_id", async () => {
        const h = seeded(EIDNARA_MEMORY_ACTIONS);
        const byId = {
            action: "dispute",
            objectId: "mem_rule",
            event: "mark_disputed",
            evidenceId: "ev-1",
        };
        expect(textOf(await h.execute(byId, ""))).toContain("requires a stable tool-call identity");
        expect(h.transport.calls).toHaveLength(0);
        await h.execute(byId, "call-id");
        const commit = h.transport.calls.at(-1)?.body as { operations: unknown[] };
        expect(commit.operations).toEqual([
            {
                op: "disposition",
                object_id: "mem_rule",
                event: "mark_disputed",
                evidence_id: "ev-1",
            },
        ]);
    });

    it("refuses a dispute without evidence before sending anything", async () => {
        const h = seeded(EIDNARA_MEMORY_ACTIONS);
        for (const args of [
            { action: "dispute", objectId: "mem_rule", event: "contradict" },
            { action: "dispute", objectId: "mem_rule", event: "contradict", evidenceId: "" },
            {
                action: "dispute",
                objectId: "mem_rule",
                event: "contradict",
                path: "",
                gitObjectId: "",
            },
            { action: "dispute", objectId: "mem_rule", event: "contradict", path: "src/a.rs" },
            { action: "dispute", event: "contradict", evidenceId: "ev-1" },
        ]) {
            const result = await h.execute(args, "call-x");
            expect(textOf(result)).toStartWith("Error: dispute needs objectId");
            expect(result.isError).toBeTrue();
        }
        expect(h.transport.calls).toHaveLength(0);
    });
});

describe("Pi eidnara_memory candidates", () => {
    const WITH_CANDIDATES = eidnaraMemoryActions({ contradiction_candidates: { enabled: true } });

    it("is in the schema with its switch on, with its paging fields, and reads without a stable tool-call identity", async () => {
        const calls: { method: string; body: Record<string, unknown> }[] = [];
        const transport = {
            connectionFileExists: () => true,
            ensureRoute: async () => {},
            call: async (call: { method: string; body: unknown }) => {
                calls.push({ method: call.method, body: call.body as Record<string, unknown> });
                return { kind: "terminal", terminal: "disabled" };
            },
        };
        const { KernelClient } = await import("@eidnara/opencode/shared/kernel-client");
        const byDefault = harness(new FakeKernel()).tool;
        expect(JSON.stringify([byDefault.description, byDefault.parameters])).not.toMatch(
            /candidates|"after"|"limit"/,
        );
        const h = harness(new FakeKernel(), {
            kernelClient: ({ sessionId, projectRoot }) =>
                new KernelClient({ transport, enabled: true, sessionId, projectRoot }),
            allowedActions: WITH_CANDIDATES,
        });
        expect(h.tool.parameters.properties.action).toMatchObject({
            enum: expect.arrayContaining(["candidates"]),
        });
        expect(h.tool.parameters.properties.objectId).toMatchObject({
            description: "Object id for revise/archive/candidates",
        });
        expect(h.tool.parameters.properties).toHaveProperty("after");
        expect(h.tool.parameters.properties).toHaveProperty("limit");
        const result = await h.execute({ action: "candidates", objectId: "mem_rule" }, "");
        expect(textOf(result)).toStartWith("Contradiction candidates are off for this project. ");
        for (const said of [
            " only while memory is on, contradiction_candidates.enabled or memory_reviewer.enabled is true ",
            ", and the memory review has taken up the project, ",
            " where memory_reviewer.enabled is true, a model is named for it or for the summarizer, and a session has opened.",
            " contradiction_candidates.enabled alone brings no new candidates: they are written only where source_capture.enabled is true as well, which memory_reviewer.enabled also sets, and served only for a project that the review has taken up. ",
        ])
            expect(textOf(result)).toContain(said);
        expect(result.isError).toBeUndefined();
        expect(calls.map((call) => call.method)).toEqual(["review.candidates"]);
    });

    it("names who can file the confirm form from the Pi allowlist", async () => {
        const page = {
            kind: "page",
            as_of: 3,
            items: [
                {
                    evidence_id: "srcev:pi",
                    decision_object_id: "mem_rule",
                    decision_id: "dec_rule",
                    matched_terms: 2,
                    decision_terms: 4,
                    score: 5000,
                    publish_tip: 3,
                    created_at_ms: 1,
                },
            ],
            next: null,
        };
        const { KernelClient } = await import("@eidnara/opencode/shared/kernel-client");
        const noteFor = async (allowedActions: readonly EidnaraMemoryAction[]) => {
            const transport = {
                connectionFileExists: () => true,
                ensureRoute: async () => {},
                call: async () => page,
            };
            const h = harness(new FakeKernel(), {
                kernelClient: ({ sessionId, projectRoot }) =>
                    new KernelClient({ transport, enabled: true, sessionId, projectRoot }),
                allowedActions,
            });
            const result = await h.execute({ action: "candidates", objectId: "mem_rule" }, "");
            return parseResult<{ note: string }>(result).note;
        };
        expect(await noteFor(WITH_CANDIDATES)).toContain("not admitted in this context");
        expect(await noteFor(["candidates", "dispute"])).not.toContain("not admitted");
    });
});

describe("Pi eidnara_memory create of a finding", () => {
    const finding = {
        action: "create",
        category: "FINDING",
        content: "The nightly import stops at the staging queue.",
        evidence: "src/queue.rs:41 returns AttemptsExhausted",
    };

    it("says in its schema what the evidence is", () => {
        const { tool } = harness();
        expect(tool.parameters.properties.evidence).toMatchObject({
            type: "string",
            description:
                "What showed this finding: a command and its output, a file and its line, or a test. Required for category FINDING.",
        });
    });

    it("stores a finding sent twice under one tool call once, with its evidence as the rationale", async () => {
        const tool = harness();
        // The evidence stands ahead of the reason, and a reduced call carries it as well.
        const args = { ...finding, reason: "kept for later" };
        const first = parseResult<CommitJson>(await tool.execute(args, "call-finding"));
        const second = parseResult<CommitJson>(await tool.execute(reduced(args), "call-finding"));
        expect(first.outcome).toBe("applied");
        expect(second).toMatchObject({ outcome: "already applied", objects: first.objects });
        expect(tool.kernel.liveRows().map((row) => row.decision)).toEqual([
            {
                decision_kind: "FINDING",
                payload: { summary: finding.content, rationale: finding.evidence },
            },
        ]);
    });

    it("refuses a finding without evidence by what is missing ahead of every lookup", async () => {
        const looked: string[] = [];
        const look = (name: string) => () => {
            looked.push(name);
            throw new Error(name);
        };
        const tool = createEidnaraMemoryTool({
            kernelClient: look("client"),
            resolveProjectPath: look("project"),
        });
        const execute = (args: object) =>
            tool.execute("call-bare", args as never, undefined, undefined, {
                cwd: CWD,
                sessionManager: { getSessionId: look("session") },
            } as never);
        const { evidence: _, ...bare } = finding;
        for (const args of [
            bare,
            { ...bare, evidence: " \n" },
            { ...bare, reason: "kept" },
            reduced({ ...bare, evidence: null }),
        ]) {
            const result = await execute(args);
            expect(result.isError).toBe(true);
            expect(textOf(result)).toBe(
                "Error: a FINDING needs 'evidence'. Say what showed it: a command and its output, a file and its line, or a test.",
            );
        }
        // No client was asked for, so nothing was sent; a finding with evidence reaches a lookup, whichever the wrapper makes first.
        expect(looked).toEqual([]);
        await expect(execute(finding)).rejects.toThrow(/^(project|session|client)$/);
    });
});

describe("Pi eidnara_memory on what serves a write", () => {
    it("a_write_says_that_it_is_stored_for_search_and_enters_no_block", async () => {
        const kernel = new FakeKernel();
        const tool = harness(kernel);
        const answer = async (args: Record<string, unknown>, callId: string) =>
            parseResult<Record<string, unknown>>(await tool.execute(args, callId));
        const written = async (
            args: Record<string, unknown>,
            callId: string,
            retired: string[] = [],
        ) => {
            const seq = kernel.tip + 1;
            const fresh = await answer(args, callId);
            const objectId = [...kernel.objects.values()].find(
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
            expect(fresh).toEqual(applied);
            expect(await answer(args, callId)).toEqual({ ...applied, outcome: "already applied" });
            return objectId;
        };
        const first = await written(createArgs("Use tabs."), "call-1");
        const second = await written(createArgs("Use two spaces in YAML."), "call-2");
        const revised = await written(
            { action: "revise", objectId: first, content: "Use tabs in Go." },
            "call-3",
            [first],
        );
        const merged = await written(
            { action: "merge", objectIds: [revised, second], content: "Tabs in Go, not YAML." },
            "call-4",
            [revised, second],
        );
        const others = [
            await answer({ action: "get", objectIds: [merged] }, "call-5"),
            await answer({ action: "archive", objectId: merged }, "call-6"),
            await answer({ action: "archive", objectId: merged }, "call-6"),
        ];
        expect(others.map((said) => said.outcome)).toEqual([
            undefined,
            "applied",
            "already applied",
        ]);
        for (const said of others) expect(said).not.toHaveProperty("served");
        expect(others[0]).not.toHaveProperty("note");
        expect(others.slice(1).map((said) => said.note)).toEqual([ARCHIVE_NOTE, ARCHIVE_NOTE]);
    });
});

describe("Pi eidnara_memory on what an archive did", () => {
    /** The whole answers of the `get` of `objectIds`, the memory list and the search. */
    async function readersOf(tool: ReturnType<typeof harness>, objectIds: string[]) {
        const { kernelClient } = tool;
        const projectRoot = resolveProjectRootDirectory(CWD);
        const search = createEidnaraSearchTool({ kernelClient, resolveProjectPath: () => PROJECT });
        const query = { query: "indent" } as never;
        const ctx = { cwd: CWD, sessionManager: { getSessionId: () => SESSION } } as never;
        return {
            get: await tool.execute({ action: "get", objectIds }, "call-get"),
            list: await renderMemoryList({
                client: kernelClient({ sessionId: SESSION, projectRoot }),
                projectRoot,
                request: { page: 1, words: [] },
            }),
            search: await search.execute("call-search", query, undefined, undefined, ctx),
        };
    }

    it.each([
        ["beside one that stays", ["Indent YAML with spaces."]],
        ["as the last one", []],
    ])("an_applied_archive_says_what_it_did: %s", async (_case, staying) => {
        // `other` is the same project, had it never held the archived memory.
        const [tool, other] = [harness(), harness()];
        const create = async (into: typeof tool, content: string, callId: string) =>
            parseResult<CommitJson & { objectId: string }>(
                await into.execute(createArgs(content), callId),
            ).objectId;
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
        expect(parseResult<unknown>(await archive())).toEqual(answer("applied"));
        for (const said of Object.values(await readersOf(tool, ids)))
            expect(JSON.stringify(said)).not.toContain("Indent Go with tabs.");
        tool.kernel.tip = readAt;
        expect(parseResult<unknown>(await archive())).toEqual(answer("already applied"));

        // None of the three serves the archived record. No other record names it here, and the search is the one over the stored rows.
        const after = await readersOf(tool, ids);
        expect(after).toEqual(never);
        expect(parseResult<unknown>(after.get)).toEqual({
            action: "get",
            knownAsOf: readAt,
            memories: ids
                .slice(1)
                .map((objectId) => expect.objectContaining({ objectId, knownAsOf: readAt })),
            missingObjectIds: [archived],
        });
    });
});

describe("Pi eidnara_memory on a refused rewrite of the user's own rule", () => {
    const written = { category: "PROJECT_RULES", content: "Use tabs in Go." };
    function kernelWithTwoRules() {
        const kernel = new FakeKernel();
        for (const object_id of ["mem_a", "mem_b"])
            kernel.seedDecision({
                object_id,
                decision_kind: "PROJECT_RULES",
                summary: `Rule ${object_id}.`,
                source_id: "memory_capture",
                labeled: false,
            });
        return kernel;
    }
    const ONE_RULE =
        "Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Tell the user the two ways, in a session opened at the root of this project: state the new rule in a message as a plain sentence, which normally replaces it while memory capture is on, or run /eidnara-memory-mark mark_stale mem_a to take it out. The typed rule is normally enough; if the old rule still shows afterwards, take it out with that mark, and do not mark the new one. If memory was switched off for this session since this call read the memory, that is the cause instead.";
    const TWO_RULES =
        "Error: mem_a and mem_b rest on the user's own statement or on an approval, and this tool does not change or archive them; nothing was written. Tell the user the two ways, in a session opened at the root of this project: state the new rule in a message as a plain sentence, which normally replaces it while memory capture is on, or run /eidnara-memory-mark mark_stale with the id to take out. The typed rule is normally enough; if the old rule still shows afterwards, take it out with that mark, and do not mark the new one. If memory was switched off for this session since this call read the memory, that is the cause instead.";
    // An archive asks for no new rule, so its two ways are the user's marks.
    const ARCHIVED_RULE =
        "Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Tell the user the two ways, in a session opened at the root of this project: /eidnara-memory-mark mark_stale mem_a takes it out of the <project-memory> block, and /eidnara-memory-mark explicit_reject mem_a hides it from every list and search. Its text stays in the store either way. If memory was switched off for this session since this call read the memory, that is the cause instead.";

    it.each([
        ["revise", { objectId: "mem_a", ...written }, ONE_RULE],
        ["archive", { objectId: "mem_a" }, ARCHIVED_RULE],
        ["merge", { objectIds: ["mem_a", "mem_b"], ...written }, TWO_RULES],
    ])("a_refused_rewrite_of_the_users_rule_names_that_cause_first_and_the_two_ways: %s", async (action, args, answer) => {
        const kernel = kernelWithTwoRules();
        const tool = harness(kernel);
        const tip = kernel.tip;
        kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
        const refused = await tool.execute({ action, ...args }, "call-refused");
        expect([textOf(refused), refused.isError]).toEqual([answer, true]);
        expect(kernel.nextCommitState).toBeNull();
        expect([kernel.tip, kernel.receipts.size]).toEqual([tip, 0]);
        parseResult<CommitJson>(await tool.execute({ action, ...args }, "call-admitted"));
        expect([kernel.tip, kernel.receipts.size]).toEqual([tip + 1, 1]);
    });

    it("a_refused_archive_answers_as_before_with_no_note", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_kind: "PROJECT_RULES",
            summary: "A rule.",
            source_id: "memory_capture",
            labeled: false,
        });
        const tool = harness(kernel);
        const refused = async (objectId: string) => {
            const result = await tool.execute({ action: "archive", objectId }, "call-archive");
            expect([result.content.length, result.isError]).toEqual([1, true]);
            return textOf(result);
        };
        kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
        expect(await refused("mem_a")).toBe(ARCHIVED_RULE);
        kernel.beforeCommit = () => kernel.touch("mem_a");
        expect(await refused("mem_a")).toBe(
            "Error: The object changed since it was read; read it again before writing. Re-read mem_a with eidnara_memory get, then retry.",
        );
        expect(await refused("mem_never")).toBe(
            "Error: memory not found or not visible from this project: mem_never",
        );
        expect(kernel.receipts.size).toBe(0);
    });

    it("the description says that such a memory takes no revise, archive or merge", () => {
        // A Pi session is given no guidance (`docs/DECISIONS.md`, D9), so the description alone says it ahead of a call.
        expect(harness().tool.description.split("\n")).toContain(
            "A memory that rests on the user's own statement or approval takes no revise, archive or merge from this tool: the daemon refuses it and writes nothing.",
        );
    });

    describe("with capture off, as Pi's entry file registers the tool", () => {
        const oneRule = (cause: string) =>
            `Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Memory capture is off (${cause}), so a sentence that the user types now replaces nothing. Tell the user the one way, in a session opened at the root of this project: run /eidnara-memory-mark mark_stale mem_a to take it out, and then store the new rule with this tool's create. A rule stored so is found by a search and is given to no session unasked. If memory was switched off for this session since this call read the memory, that is the cause instead.`;
        const twoRules = (cause: string) =>
            `Error: mem_a and mem_b rest on the user's own statement or on an approval, and this tool does not change or archive them; nothing was written. Memory capture is off (${cause}), so a sentence that the user types now replaces nothing. Tell the user the one way, in a session opened at the root of this project: run /eidnara-memory-mark mark_stale with each id to take out, and then store the new rule with this tool's create. A rule stored so is found by a search and is given to no session unasked. If memory was switched off for this session since this call read the memory, that is the cause instead.`;
        const revise = { action: "revise", objectId: "mem_a", ...written };
        const merge = { action: "merge", objectIds: ["mem_a", "mem_b"], ...written };
        const archive = { action: "archive", objectId: "mem_a" };
        const environment = { ...process.env };
        const startDirectory = process.cwd();
        let root = "";

        beforeEach(() => {
            root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-capture-off-")));
            process.env.XDG_CONFIG_HOME = join(root, "config");
            process.env.XDG_DATA_HOME = join(root, "data");
            delete process.env[EIDNARA_PI_SUBAGENT_ENV];
            __test.clearPiEidnaraActive();
        });
        afterEach(() => {
            spyOn(HostModuleTransport.prototype, "canDemandStart").mockRestore();
            spyOn(HostModuleTransport.prototype, "call").mockRestore();
            spyOn(HostModuleTransport.prototype, "personOf").mockRestore();
            process.chdir(startDirectory);
            for (const name of ["XDG_CONFIG_HOME", "XDG_DATA_HOME", EIDNARA_PI_SUBAGENT_ENV]) {
                if (environment[name] === undefined) delete process.env[name];
                else process.env[name] = environment[name];
            }
            __test.clearPiEidnaraActive();
            rmSync(root, { recursive: true, force: true });
        });

        /** Writes `memory` into the settings file below `directory`, and returns the file. */
        function settings(directory: string, memory: object): string {
            mkdirSync(directory, { recursive: true });
            const file = join(directory, "eidnara.jsonc");
            writeFileSync(file, JSON.stringify({ memory }));
            return file;
        }
        const project = (name: string) => {
            const directory = join(root, name);
            mkdirSync(join(directory, ".git"), { recursive: true });
            return directory;
        };

        /** The tool as Pi's entry file registers it in a process started in `directory`. Every request of the process to a daemon goes to a fake kernel that holds two of the user's rules. */
        async function registeredIn(directory: string) {
            const kernel = kernelWithTwoRules();
            const transport = new FakeKernelTransport(kernel);
            spyOn(HostModuleTransport.prototype, "canDemandStart").mockReturnValue(true);
            spyOn(HostModuleTransport.prototype, "call").mockImplementation((args) =>
                transport.call(args as never),
            );
            process.chdir(directory);
            const registrations = createCountingPi();
            await eidnaraPiExtension(registrations.pi);
            const tool = registrations.toolDefinitions.get("eidnara_memory");
            const execute = async (args: object, cwd: string, callId = "call-refused") => {
                const context = { cwd, sessionManager: { getSessionId: () => SESSION } };
                return (await tool?.execute(
                    callId,
                    args as never,
                    undefined,
                    undefined,
                    context as never,
                )) as ExecuteResult;
            };
            const refused = async (args: object, cwd = directory) => {
                kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
                const result = await execute(args, cwd);
                expect(result.isError).toBe(true);
                return textOf(result);
            };
            return { kernel, transport, refused, execute };
        }

        // Rejects a typed sentence as a way where nothing reads it, a tool that sets the mark or stores the new rule itself or reads the settings anew at the call, and new words for an archive, which asks for no new rule.
        it("a_refused_rewrite_with_capture_off_names_the_file_and_the_one_way_and_writes_nothing", async () => {
            const file = settings(join(root, "config", "eidnara"), { auto_capture: false });
            const { kernel, transport, refused } = await registeredIn(project("own"));
            // The process goes on with what it loaded.
            settings(join(root, "config", "eidnara"), { auto_capture: true });
            const held = () =>
                structuredClone([[...kernel.objects], [...kernel.receipts], kernel.tip]);
            const before = held();
            const cause = `memory.auto_capture = false in your own file ${shownFilePath(file)}`;
            expect(await refused(revise)).toBe(oneRule(cause));
            expect(await refused(merge)).toBe(twoRules(cause));
            expect(await refused(archive)).toBe(ARCHIVED_RULE);
            expect(held()).toEqual(before);
            const own = ["kernel.read", "kernel.commit"];
            expect(transport.methods()).toEqual([...own, ...own, ...own]);
            // Any change of a rule moves the tip, so one does show.
            kernel.touch("mem_a");
            expect(held()).not.toEqual(before);
        });

        // Rejects a `create` named with no word of `forProject` where the session's route names a person, for whom alone it would keep the new rule, and "for everyone" said of that `create`.
        it("where the route names a person, the create is named with forProject", async () => {
            const file = settings(join(root, "config", "eidnara"), { auto_capture: false });
            const directory = project("own");
            const { kernel, transport, refused, execute } = await registeredIn(directory);
            const ada = { name: "ada", file: "/home/u/eidnara.jsonc", readAtMs: 0 };
            spyOn(HostModuleTransport.prototype, "personOf").mockReturnValue(ada);
            const cause = `memory.auto_capture = false in your own file ${shownFilePath(file)}`;
            for (const [args, standing] of [
                [revise, oneRule(cause)],
                [merge, twoRules(cause)],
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
                parseResult<CommitJson>(await execute(create, directory, `call-${forProject}`));
                const { operations } = transport.calls.at(-1)?.body as {
                    operations: { spec: { principal_only?: boolean } }[];
                };
                expect(operations.map(({ spec }) => spec.principal_only)).toEqual([member]);
            }
            Object.assign(kernel.objects.get("mem_b")?.decision?.payload ?? {}, {
                applies_to: "ada",
            });
            expect(await refused({ ...revise, objectId: "mem_b" })).toBe(
                oneRule(cause)
                    .replace("mem_a", "mem_b")
                    .replace(
                        /, and then store the new rule .* unasked\./,
                        ". This tool's create would store the new rule for this user alone, or with forProject set to true for everyone in this project, so ask the user first.",
                    ),
            );
        });

        // Rejects a typed sentence as a way where the load takes another setting for capture that is off, and a file named for a `false` that it does not hold.
        it.each([
            [
                { auto_capture: "false" },
                "memory.auto_capture holds a value that is neither true nor false",
            ],
            [{ auto_promote: false }, "memory.auto_promote is set to a value other than true"],
            [{ auto_promote: "no" }, "memory.auto_promote is set to a value other than true"],
        ])("capture that is off by %j has the one way too, and no file is named", async (memory, cause) => {
            settings(join(root, "config", "eidnara"), memory);
            const { refused } = await registeredIn(project("own"));
            expect(await refused(revise)).toBe(oneRule(cause));
            expect(await refused(archive)).toBe(ARCHIVED_RULE);
        });

        // Rejects a tool that goes by the project in which Pi started, and a project's file named as the user's.
        it("goes by the settings of the project that the session is in at the call", async () => {
            const [off, on] = [project("off"), project("on")];
            const file = settings(join(off, ".eidnara"), { auto_capture: false });
            settings(join(on, ".eidnara"), { auto_capture: true });
            const cause = `memory.auto_capture = false in the project's file ${shownFilePath(file)}`;
            for (const started of [off, on]) {
                __test.clearPiEidnaraActive();
                const { refused } = await registeredIn(started);
                expect(await refused(revise, off)).toBe(oneRule(cause));
                expect(await refused(merge, off)).toBe(twoRules(cause));
                expect(await refused(revise, on)).toBe(ONE_RULE);
                expect(await refused(merge, on)).toBe(TWO_RULES);
                expect(await refused(archive, on)).toBe(ARCHIVED_RULE);
            }
        });

        // Rejects a tool that looks for the project's root once more behind the refused commit.
        it("goes by the project of the call also where its checkout changes during the commit", async () => {
            const [outer, inner] = [project("outer"), project("outer/inner")];
            settings(join(outer, ".eidnara"), { auto_capture: true });
            const file = settings(join(inner, ".eidnara"), { auto_capture: false });
            const { transport, refused } = await registeredIn(outer);
            spyOn(HostModuleTransport.prototype, "call").mockImplementation((args) => {
                if (args.method === "kernel.commit")
                    rmSync(join(inner, ".git"), { recursive: true });
                return transport.call(args as never);
            });
            const cause = `memory.auto_capture = false in the project's file ${shownFilePath(file)}`;
            expect(await refused(revise, inner)).toBe(oneRule(cause));
        });
    });
});

describe("Pi eidnara_memory on an install whose user file names a person", () => {
    /** The test's own directory. Each install takes a directory of its own in it for its session; the search for a checkout above it still looks at the shared temporary directory, and no assertion rests on that. */
    let scratch = "";
    beforeEach(() => {
        scratch = mkdtempSync(join(tmpdir(), "eidnara-pi-memory-person-"));
    });
    afterEach(() => rmSync(scratch, { recursive: true, force: true }));

    function install(namesPerson?: boolean, name?: string) {
        const { kernelClient, transport, kernel } = fakeKernelResolver();
        if (name) transport.person = { name, file: "/home/u/eidnara.jsonc", readAtMs: 0 };
        const cwd = mkdtempSync(join(scratch, "install-"));
        const tool = createEidnaraMemoryTool({
            kernelClient,
            resolveProjectPath: () => PROJECT,
            ...(namesPerson === undefined ? {} : { namesPerson }),
        });
        const execute = (args: Record<string, unknown>) =>
            tool.execute("call-1", args as never, undefined, undefined, {
                cwd,
                sessionManager: { getSessionId: () => SESSION },
            } as never);
        return { tool, execute, transport, kernel };
    }

    // Rejects an argument or a sentence shown on every install.
    it("shows the argument and its sentence there alone", () => {
        const plain = install().tool;
        const off = install(false).tool;
        expect([off.description, off.parameters]).toEqual([plain.description, plain.parameters]);
        const { description, parameters } = install(true).tool;
        expect(description).toBe(
            `${plain.description}\n\nWhere this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.`,
        );
        const { forProject, ...others } = parameters.properties as Record<string, unknown>;
        expect(others).toEqual(plain.parameters.properties);
        expect(forProject).toMatchObject({
            type: "boolean",
            description:
                "true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too",
        });
        expect(parameters.required ?? []).toEqual(plain.parameters.required ?? []);
    });

    // Rejects a wrapper of Pi's that drops the argument on its way through Pi's own validation, and an install that decides in the route's place.
    it("sends what the route and the call say, whatever the install shows", async () => {
        const args = createArgs("Made up: use tabs.");
        const cases = [
            ["alice", {}, true],
            ["alice", { forProject: false }, true],
            ["alice", { forProject: true }, undefined],
            [undefined, {}, undefined],
            [undefined, { forProject: true }, undefined],
        ] as const;
        for (const namesPerson of [true, false]) {
            for (const [name, said, member] of cases) {
                for (const shape of [(sent: Record<string, unknown>) => sent, reduced]) {
                    const { tool, execute, transport } = install(namesPerson, name);
                    const call = { type: "toolCall", id: "call-1", name: tool.name } as const;
                    const prepared = tool.prepareArguments?.(shape({ ...args, ...said }));
                    const valid = validateToolArguments(tool, { ...call, arguments: prepared });
                    expect(valid).toEqual({ ...args, ...said });
                    parseResult<CommitJson>(await execute(valid));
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

    // Rejects a word that Pi's validation or the wrapper loses on its way to the check, for this change or for all three, where the schema shows the argument or hides it, a refusal that Pi reads as a result, and a call with the word that loses its content or leaves the memory that it retires.
    it.each(
        CHANGES,
    )("refuses a %s of the project's memory without the word on a route that names a person, whatever the install shows", async (action, args, seeded, which, left) => {
        const refusal = `Error: ${which} of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.`;
        const change = { action, ...args };
        for (const namesPerson of [true, false]) {
            for (const shape of [(sent: Record<string, unknown>) => sent, reduced]) {
                const { tool, execute, transport, kernel } = install(namesPerson, "alice");
                for (const object_id of seeded)
                    kernel.seedDecision({ object_id, decision_kind: "NAMING", summary: "A." });
                const send = (sent: Record<string, unknown>) => {
                    const prepared = tool.prepareArguments?.(shape(sent));
                    const call = { type: "toolCall", id: "call-1", name: tool.name } as const;
                    return execute(validateToolArguments(tool, { ...call, arguments: prepared }));
                };
                const refused = await send(change);
                expect([refused.isError, textOf(refused)]).toEqual([true, refusal]);
                expect(transport.methods()).toEqual(["kernel.read"]);
                const said = await send({ ...change, forProject: true });
                expect(parseResult<CommitJson>(said).outcome).toBe("applied");
                const texts = kernel.liveRows().map((row) => row.decision?.payload.summary);
                expect(texts.sort()).toEqual([...left]);
            }
        }
    });
});

describe("Pi eidnara_memory create asked again under a new call", () => {
    afterEach(() => setSystemTime());

    it.each(ASKED_AGAIN)("%s", async (_, run) => {
        const { kernel, transport, execute } = harness();
        // Pi reads the flag as a failed call, so it stands exactly where the answer is an error, beside one block of text.
        const create = async (args: Record<string, unknown>, call: string) => {
            const result = await execute(args, call);
            const text = textOf(result);
            const isError = text.startsWith("Error:");
            expect([result.content.length, result.isError === true]).toEqual([1, isError]);
            return text;
        };
        const [got, want] = await run({ kernel, transport, create, clock: setSystemTime });
        expect(got).toEqual(want);
    });
});
