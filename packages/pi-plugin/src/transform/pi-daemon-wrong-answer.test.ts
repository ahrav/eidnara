import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { CompactionEntry } from "@earendil-works/pi-coding-agent";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";

import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import eidnaraPiExtension, { __test } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";

/**
 * A whole Pi session (Pi's own `createAgentSession`, the extension, a faux provider) whose daemon
 * answers a `transform` with a well-formed recipe that inserts a member of another type. The
 * recipe is applied as the daemon sent it: `parseRecipe` takes any JSON value for an inserted
 * value, and `publish` of `createPiTransform` hands Pi `value.message` of each one.
 *
 * What the session should do instead is what it does when the daemon declines: go on with Pi's
 * own array. Each case states that, and fails where the wrong member reaches Pi.
 */

type Json = Record<string, unknown>;

const saved = {
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
let root: string;
let harness: TestAgentSession | undefined;

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-wrong-answer-"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(
        join(root, "config", "eidnara", "eidnara.jsonc"),
        JSON.stringify({ history_summarizer: { model: "fixture/deterministic" } }),
    );
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
});

afterEach(async () => {
    await harness?.dispose();
    harness = undefined;
    __test.clearPiEidnaraActive();
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

/**
 * A daemon that folds every pass: `row(sequence)` ahead of the window from `head` on, at a
 * boundary on the row at `head` where `bounded` holds. Every other call is accepted. While
 * `away.now` holds, a transform fails as it does with the daemon down.
 */
function foldingDaemon(row: (sequence: number) => unknown, bounded = false) {
    const away = { now: false };
    let sequence = 0;
    const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (input) => {
        const body = input.body as Json;
        if (input.method === "transform.boundary") return { anchors: [] };
        if (input.method !== "transform") return { state: "accepted" };
        if (away.now) throw new Error("daemon unavailable");
        const rows = body.native_messages as { id: string }[];
        const head = bounded ? Math.max(0, rows.length - 2) : 0;
        sequence += 1;
        return {
            status: "ok",
            action: "HARD",
            boundary: bounded ? { mid: rows[head]?.id, sequence } : null,
            base_revision: body.base_revision,
            output_revision: `out-${sequence}`,
            operations: [
                { op: "insert", values: [row(sequence)] },
                { op: "keep", source: "input", start: head, count: rows.length - head },
            ],
        };
    });
    return { call, away };
}

const m0 = (message: unknown) => ({ id: "eidnara:synthetic:m0", message });

/** The `errorMessage` of every assistant entry Pi stored with `stopReason: "error"`. */
function storedErrors(session: TestAgentSession): (string | undefined)[] {
    return (
        session.sessionManager.getEntries() as {
            message?: { stopReason?: string; errorMessage?: string };
        }[]
    )
        .filter((entry) => entry.message?.stopReason === "error")
        .map((entry) => entry.message?.errorMessage);
}

/** Text parts of every provider request whose `text` is no string. */
function wrongTextParts(session: TestAgentSession): unknown[] {
    return session.requests.flatMap((request) =>
        (request.messages as { content?: unknown }[]).flatMap((message) =>
            Array.isArray(message.content)
                ? message.content.filter(
                      (part: { type?: unknown; text?: unknown }) =>
                          part?.type === "text" && typeof part.text !== "string",
                  )
                : [],
        ),
    );
}

const USER = { role: "user", timestamp: 0 };

/** Inserted values that Pi cannot take. Each ends every turn in an error today, or reaches the provider. */
const WRONG: [string, unknown][] = [
    ["a row with no message member", { id: "eidnara:synthetic:m0" }],
    ["a string in a row's place", "folded history"],
    ["a number in a row's place", 7],
    ["a user message whose content is a number", m0({ ...USER, content: 7 })],
    ["a user message whose content is an object", m0({ ...USER, content: { text: "folded" } })],
    [
        "an assistant message whose content is a string",
        m0({ role: "assistant", content: "folded history", timestamp: 0 }),
    ],
    [
        "a user message whose text part holds a number",
        m0({ ...USER, content: [{ type: "text", text: 7 }] }),
    ],
    ["a user message whose text part has no text", m0({ ...USER, content: [{ type: "text" }] })],
];

/** Inserted values that the session survives today: the pass throws in `publish`, or Pi drops the row. */
const SURVIVED: [string, unknown][] = [
    ["null in a row's place", null],
    ["a row whose message is a string", m0("folded history")],
    ["a row whose message has no role", m0({ content: "folded history", timestamp: 0 })],
];

describe("a Pi session whose daemon answers a transform with a member of another type", () => {
    for (const [name, row] of [...WRONG, ...SURVIVED]) {
        it(`goes on with both turns: ${name}`, async () => {
            const { call } = foldingDaemon(() => row);
            try {
                harness = await createTestAgentSession({
                    cwd: root,
                    extensionFactories: [eidnaraPiExtension],
                });
                await harness.session.prompt("first question");
                await harness.session.prompt("second question");
                // No turn ends in an error that Pi stores and shows.
                expect(storedErrors(harness)).toEqual([]);
                // Each turn reached the provider.
                expect(harness.requests).toHaveLength(2);
                // No request carries a text part whose text is no string.
                expect(wrongTextParts(harness)).toEqual([]);
            } finally {
                call.mockRestore();
            }
        });
    }

    it("writes no summary into Pi's session file from a first message whose text part has no text", async () => {
        const { call, away } = foldingDaemon(
            () => m0({ ...USER, content: [{ type: "text" }] }),
            true,
        );
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction: { enabled: true, keepRecentTokens: 1 } },
            });
            const first = `one ${"x".repeat(400)}`;
            await harness.session.prompt(first);
            await harness.session.prompt(`two ${"x".repeat(400)}`);
            const compactions = (): CompactionEntry[] =>
                (harness as TestAgentSession).sessionManager
                    .getEntries()
                    .filter((entry): entry is CompactionEntry => entry.type === "compaction");
            // An eviction commits at the next idle `agent_end`; a session that commits none stays so.
            const deadline = Date.now() + 2_000;
            while (compactions().length === 0 && Date.now() < deadline) await Bun.sleep(5);
            // With the daemon away, Pi's request is the session file's own context.
            away.now = true;
            await harness.session.prompt("three");
            const served = JSON.stringify(harness.requests.at(-1)?.messages ?? []);
            // The session file holds no compaction whose summary is the word JavaScript makes of a missing member.
            expect(compactions().map((entry) => entry.summary)).toEqual([]);
            // The first prompt is still in what the agent reads.
            expect(served).toContain(first);
        } finally {
            call.mockRestore();
        }
    });
});
