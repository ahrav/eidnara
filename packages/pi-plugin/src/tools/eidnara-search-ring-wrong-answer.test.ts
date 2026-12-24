import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fauxAssistantMessage, fauxToolCall } from "@earendil-works/pi-ai/compat";
import {
    type RingRequest,
    ScriptedRingDaemon,
} from "@eidnara/opencode/hooks/context/__tests__/scripted-ring-daemon";
import { FakeKernel } from "@eidnara/opencode/shared/kernel-client-testing/fake-kernel";
import { probeCapabilities } from "@eidnara/shm-native";

import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import eidnaraPiExtension, { __test } from "../index";
import { resetPiKernelClientsForTest } from "../kernel-client-pi";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";

/**
 * A whole Pi session over the plugin's real transport and real rings, whose agent calls
 * `eidnara_search` and whose daemon ranks one memory and then answers the read of it wrongly:
 * with another memory's row, with that row beside the one asked for, or with a row whose text is
 * of another type. Each case states what the agent is shown. All of them hold: the tool renders
 * a row only under the id the ranking named, and a row that does not parse renders nothing.
 *
 * The cases need the native addon (`bun run --cwd packages/shm-native build:native`) and are
 * skipped without it.
 */

const NATIVE = probeCapabilities().available;
const ASKED = `mem_${"1".padStart(32, "0")}`;
const OTHER = `mem_${"2".padStart(32, "0")}`;
const ASKED_TEXT = "Release branches are cut from main.";
const OTHER_TEXT = "ANOTHER MEMORY: deploy from the staging branch.";

const saved = {
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
let root: string;
let harness: TestAgentSession | undefined;
let daemon: ScriptedRingDaemon;

beforeEach(async () => {
    if (!NATIVE) return;
    daemon = await ScriptedRingDaemon.start();
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-search-"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(
        join(root, "config", "eidnara", "eidnara.jsonc"),
        JSON.stringify({
            history_summarizer: { model: "fixture/deterministic" },
            host: { connection_file: daemon.connectionFile },
        }),
    );
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
});

afterEach(async () => {
    if (!NATIVE) return;
    await harness?.dispose();
    harness = undefined;
    __test.clearPiEidnaraActive();
    resetPiKernelClientsForTest();
    await daemon.stop();
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

const methodOf = (request: RingRequest) => String(request.json.method ?? request.json.op);

/** A kernel that holds `memories` and ranks the asked memory first for every question. */
function kernelOf(memories: [string, string][]): FakeKernel {
    const kernel = new FakeKernel();
    for (const [id, summary] of memories)
        kernel.seedDecision({ object_id: id, decision_kind: "PROJECT_RULES", summary });
    kernel.routeReply = () => ({
        kind: "fused",
        degraded: false,
        truncated: false,
        lanes: {
            exact: { status: "complete" },
            lexical: { status: "complete" },
            dense: { status: "complete" },
        },
        entries: [
            {
                occurrence_id: "occ-0",
                position: 1,
                score: 1,
                lanes: { dense: { position: 1, raw: 0.5 } },
                canonical: {
                    decision_object_id: ASKED,
                    source_revision: 1,
                    visibility: "visible",
                    causality: "unknown",
                },
            },
        ],
    });
    return kernel;
}

/**
 * Runs one turn whose agent searches, against a daemon that ranks from a kernel holding the asked
 * memory and answers `kernel.read` with `read`, and returns the text of the tool's result.
 */
async function searched(
    read: (request: RingRequest, healthy: unknown) => unknown,
): Promise<string> {
    const kernel = kernelOf([[ASKED, ASKED_TEXT]]);
    daemon.script = (request) => {
        const method = methodOf(request);
        const kernelRoute = method.startsWith("kernel.") || method === "retrieval.query";
        if (request.header.channel === 0 || !kernelRoute) return undefined;
        const healthy = kernel.reply({
            sessionId: String(request.json.session_id),
            projectRoot: String(request.json.project_root),
            method,
            body: request.json,
        } as never);
        request.link.respond(
            request.header,
            method === "kernel.read" ? read(request, healthy) : healthy,
        );
        return "handled";
    };
    harness = await createTestAgentSession({
        cwd: root,
        extensionFactories: [eidnaraPiExtension],
        tools: ["eidnara_search"],
    });
    harness.respond([
        fauxAssistantMessage([fauxToolCall("eidnara_search", { query: "release branch" })], {
            stopReason: "toolUse",
        }),
        fauxAssistantMessage("done"),
    ]);
    await harness.session.prompt("what is the branch rule?");
    const results = (
        harness.sessionManager.getEntries() as {
            message?: { role?: string; content?: { text?: string }[] };
        }[]
    )
        .filter((entry) => entry.message?.role === "toolResult")
        .map((entry) => (entry.message?.content ?? []).map((part) => part.text ?? "").join(""));
    expect(results).toHaveLength(1);
    return results[0] as string;
}

/** The read's answer as a kernel gives it that holds `memories`, whatever ids the request named. */
function readOf(memories: [string, string][]) {
    return (request: RingRequest): unknown =>
        kernelOf(memories).reply({
            sessionId: String(request.json.session_id),
            projectRoot: String(request.json.project_root),
            method: "kernel.read",
            body: { ...request.json, object_ids: undefined },
        } as never);
}

describe.skipIf(!NATIVE)(
    "eidnara_search in a Pi session whose daemon answers the read wrongly",
    () => {
        it("shows the ranked memory's text when the daemon answers as a healthy one does", async () => {
            const text = await searched((_request, healthy) => healthy);
            expect(text).toContain(ASKED_TEXT);
        });

        it("shows no text of a memory the read answers in the asked one's place", async () => {
            const text = await searched(readOf([[OTHER, OTHER_TEXT]]));
            expect(text).not.toContain(OTHER_TEXT);
            expect(text).not.toContain(ASKED_TEXT);
            expect(text).toContain("was not rendered");
        });

        it("shows the asked memory alone when the read answers another one beside it", async () => {
            const text = await searched(
                readOf([
                    [ASKED, ASKED_TEXT],
                    [OTHER, OTHER_TEXT],
                ]),
            );
            expect(text).toContain(ASKED_TEXT);
            expect(text).not.toContain(OTHER_TEXT);
        });

        it("shows no row, and a word to act on, when the asked row's summary is a number", async () => {
            const text = await searched((_request, healthy) => {
                const reply = structuredClone(healthy) as {
                    rows: { decision: { payload: { summary: unknown } } }[];
                };
                for (const row of reply.rows) row.decision.payload.summary = 7;
                return reply;
            });
            expect(text).not.toContain(ASKED_TEXT);
            // The tool answers with a word the user can act on.
            expect(text).toContain("this client does not recognize; update the plugin or daemon");
        });
    },
);
