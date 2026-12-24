import { afterEach, describe, expect, it } from "bun:test";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { isRecord } from "../../shared/record-type-guard";
import {
    createRustModeTransform,
    type RustModeModuleClient,
    type RustModeTransformDeps,
} from "./opencode-transform-adapter";
import { setRawMessageProvider } from "./read-session-chunk";
import { closeReadOnlySessionDb } from "./read-session-db";
import type { RawMessage } from "./read-session-raw";
import type { MessageLike } from "./tag-content-primitives";
import { defaultTransformCaptureAdmission } from "./transform-capture";

/**
 * An OpenCode pass whose daemon answers a `transform` with a well-formed recipe that inserts a
 * member of another type. `parseRecipe` takes any JSON value for an inserted value, and the
 * adapter's `publish` writes each one into OpenCode's own `output.messages`. Only an answer that
 * names a `boundary_id` has its first message read, by `assertNativeBoundary`.
 *
 * OpenCode 1.19.6 answers such an array with "Unexpected server error" and exit status 1, or
 * with "Invalid prompt: The messages do not match the ModelMessage[] schema" (the runs are in the
 * finding). What the pass should do instead is what it does when the daemon declines: leave
 * OpenCode's array as it was. Each case states that, and fails where the wrong member is published.
 */

const unregisters: Array<() => void> = [];

afterEach(() => {
    closeReadOnlySessionDb();
    for (const unregister of unregisters.splice(0)) unregister();
    expect(defaultTransformCaptureAdmission.activePasses).toBe(0);
});

function installRawRow(sessionId: string): void {
    const rows = [{ id: "m-1", timeCreated: 1, contributesOrdinal: true, hasValidInfo: true }];
    unregisters.push(
        setRawMessageProvider(sessionId, {
            readMessages: () => rows as unknown as RawMessage[],
            readMessageOrdinalPage: (after, limit) =>
                rows.filter((row) => !after || row.timeCreated > after.timeCreated).slice(0, limit),
        }),
    );
}

function makeDeps(): RustModeTransformDeps {
    return {
        client: {
            app: { agents: async () => ({ data: [] }) },
            session: { get: async () => ({ data: { directory: "/tmp/project" } }) },
        } as never,
        contextUsageMap: new BoundedSessionMap(8),
        protectedTags: 4,
        clearReasoningAge: 50,
        cacheTtl: "5m",
        directory: "/tmp/project",
        sessionDirectoryBySession: new Map(),
        isSubagentSession: () => false,
        systemPromptHashFor: () => "",
    };
}

function hostMessages(sessionId: string): MessageLike[] {
    return [
        {
            info: { id: "m-1", role: "user", sessionID: sessionId },
            parts: [{ type: "text", text: "first question" }],
        },
    ];
}

/** A daemon that folds: `inserted` ahead of the kept window, with `extra` beside the recipe. */
function daemon(inserted: unknown[], extra: Record<string, unknown> = {}): RustModeModuleClient {
    return {
        call: async ({ method, body }) => {
            if (method === "transform.boundary") return { anchors: [] };
            if (method !== "transform") return { ok: true };
            const request = body as Record<string, unknown>;
            return {
                status: "ok",
                boundary: null,
                ...extra,
                base_revision: request.base_revision,
                output_revision: "out-1",
                operations: [
                    { op: "insert", values: inserted },
                    {
                        op: "keep",
                        source: "input",
                        start: 0,
                        count: (request.native_messages as unknown[]).length,
                    },
                ],
            };
        },
    };
}

/** What OpenCode's message array holds: an `info` object and a `parts` array of objects whose text is text. */
function isOpenCodeMessage(value: unknown): boolean {
    return (
        isRecord(value) &&
        isRecord(value.info) &&
        Array.isArray(value.parts) &&
        value.parts.every(
            (part) => isRecord(part) && (part.type !== "text" || typeof part.text === "string"),
        )
    );
}

const USER = { id: "msg-h124-m0", role: "user" };

/** Inserted values that are no OpenCode message. Each is published today. */
const WRONG: [string, unknown][] = [
    ["a number in a message's place", 7],
    ["a string in a message's place", "folded history"],
    ["null in a message's place", null],
    ["a message with no info", { parts: [{ type: "text", text: "folded history" }] }],
    ["a message whose parts is a string", { info: USER, parts: "folded history" }],
    ["a message whose info is a number", { info: 7, parts: [] }],
    ["a text part whose text is a number", { info: USER, parts: [{ type: "text", text: 7 }] }],
];

async function pass(
    client: (sessionId: string) => RustModeModuleClient,
): Promise<{ outcome: unknown; published: unknown[] }> {
    const sessionId = `oc-wrong-${Math.random().toString(36).slice(2)}`;
    installRawRow(sessionId);
    const transform = createRustModeTransform(makeDeps(), { moduleClient: client(sessionId) });
    const output = { messages: hostMessages(sessionId) as unknown[] };
    const outcome = await transform.run(sessionId, output);
    return { outcome, published: output.messages };
}

describe("an OpenCode pass whose daemon answers a transform with a member of another type", () => {
    for (const [name, value] of WRONG) {
        it(`leaves OpenCode's array as it was: ${name}`, async () => {
            const { outcome, published } = await pass(() => daemon([value]));
            // Every member of the array OpenCode reads next is an OpenCode message.
            expect(published.filter((member) => !isOpenCodeMessage(member))).toEqual([]);
            // The pass says it declined, so the session's failure state can count it.
            expect(outcome).toMatchObject({ kind: "declined" });
        });
    }

    it("leaves OpenCode's array as it was: a number behind a well-formed first message of an answer that names a boundary_id", async () => {
        const { published } = await pass((sessionId) =>
            daemon(
                [
                    {
                        info: { id: "msg-h124-m0", role: "user", sessionID: sessionId },
                        parts: [{ type: "text", text: "folded history", synthetic: true }],
                    },
                    7,
                ],
                { boundary_id: "b-1" },
            ),
        );
        expect(published.filter((member) => !isOpenCodeMessage(member))).toEqual([]);
    });

    // This one holds today: `assertNativeBoundary` reads the first message of an answer that names a `boundary_id`.
    it("leaves OpenCode's array as it was: a number in the first message's place of an answer that names a boundary_id", async () => {
        const { outcome, published } = await pass(() => daemon([7], { boundary_id: "b-1" }));
        expect(published.filter((member) => !isOpenCodeMessage(member))).toEqual([]);
        expect(outcome).toMatchObject({ kind: "declined" });
    });
});
