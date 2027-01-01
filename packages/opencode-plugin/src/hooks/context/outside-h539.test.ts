/**
 * Outside seat h539 (explore, fields; O5.3): what the shipped OpenCode client declares in `boundary` behind an
 * answer that did not go into the request. The daemon is a fake that records each `transform` body, after the
 * pattern of `rust-mode-window.test.ts`; the client is the plugin's own (`createRustModeTransform`).
 *
 * Three roads, each printed as `h539plugin` lines:
 * 1. a request that declared a segment, and whose answer was lost;
 * 2. a request with `null`, and whose answer was lost;
 * 3. a request with `null`, whose answer came and whose recipe the client refused, so nothing of it was published.
 *
 * No part of a tree that lands: the file stands on the seat's own branch and holds what the seat saw.
 */
import { describe, expect, it } from "bun:test";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import {
    createRustModeTransform,
    type RustModeModuleClient,
    type RustModeTransformDeps,
} from "./opencode-transform-adapter";
import type { MessageLike } from "./tag-content-primitives";

type Anchor = { mid: string; sequence: number };
type Body = Record<string, unknown>;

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
        reduceOff: false,
    };
}

const message = (sessionId: string, id: string): MessageLike => ({
    info: { id, role: "user", sessionID: sessionId },
    parts: [{ type: "text", text: `message ${id}` }],
});

const hostArray = (sessionId: string, count: number): MessageLike[] =>
    Array.from({ length: count }, (_, index) => message(sessionId, `m-${index}`));

const folded = (sessionId: string, name: string): MessageLike => ({
    info: { id: name, role: "user", sessionID: sessionId },
    parts: [{ type: "text", text: `summary ${name}` }],
});

let outputCounter = 0;

/** An answer that puts one summary message in front of the window behind its first message. */
function foldedAnswer(sessionId: string, body: Body, boundary: Anchor | null): Body {
    outputCounter += 1;
    const count = (body.native_messages as unknown[]).length;
    return {
        base_revision: body.base_revision,
        output_revision: `h539-out-${outputCounter}`,
        boundary,
        operations: [
            { op: "insert", values: [folded(sessionId, `fold-${outputCounter}`)] },
            ...(count > 1 ? [{ op: "keep", source: "input", start: 1, count: count - 1 }] : []),
        ],
    };
}

/** A daemon fake: `pages` answers `transform.boundary`, `transform` answers each transform body. */
function fakeDaemon(args: {
    pages?: () => unknown;
    transform: (body: Body, index: number) => unknown;
}): {
    client: RustModeModuleClient;
    bodies: Body[];
    walks: number[];
} {
    const bodies: Body[] = [];
    const walks: number[] = [];
    const client: RustModeModuleClient = {
        call: async ({ method, body }) => {
            const request = body as Body;
            if (method === "transform.boundary") {
                walks.push(bodies.length);
                return (args.pages ?? (() => ({ anchors: [] })))();
            }
            if (method !== "transform") return { ok: true };
            bodies.push(request);
            return args.transform(request, bodies.length - 1);
        },
    };
    return { client, bodies, walks };
}

const short = (boundary: unknown): string => {
    const b = boundary as Anchor | null | undefined;
    return b === undefined ? "absent" : b === null ? "null" : `${b.mid}/${b.sequence}`;
};

const windowOf = (body: Body | undefined): string => {
    const rows = (body?.native_messages ?? []) as { info?: { id?: string } }[];
    return `${rows[0]?.info?.id ?? "-"}..${rows.at(-1)?.info?.id ?? "-"} (${rows.length})`;
};

const idsOf = (messages: unknown[]): string =>
    (messages as { info?: { id?: string } }[]).map((m) => m.info?.id ?? "?").join(" ");

/** The answer of a daemon whose rendered boundary is `boundary`: one summary, then the window behind that message. */
function servedBehind(sessionId: string, body: Body, boundary: Anchor): Body {
    outputCounter += 1;
    const rows = body.native_messages as { info?: { id?: string } }[];
    const at = rows.findIndex((row) => row.info?.id === boundary.mid);
    const rest = rows.length - at - 1;
    return {
        base_revision: body.base_revision,
        output_revision: `h539-out-${outputCounter}`,
        boundary,
        operations: [
            { op: "insert", values: [folded(sessionId, `fold-through-${boundary.mid}`)] },
            ...(rest > 0 ? [{ op: "keep", source: "input", start: at + 1, count: rest }] : []),
        ],
    };
}

interface Seen {
    pass: number;
    declared: string;
    window: string;
    kind: string;
    toModel: string;
}

/** Runs one pass over a host of `count` messages and records what the client sent and what the request holds. */
async function pass(
    transform: ReturnType<typeof createRustModeTransform>,
    sessionId: string,
    count: number,
    bodies: Body[],
    seen: Seen[],
): Promise<void> {
    const before = bodies.length;
    const output = { messages: [...hostArray(sessionId, count)] as unknown[] };
    const result = await transform.run(sessionId, output);
    const body = bodies[before];
    seen.push({
        pass: seen.length + 1,
        declared: body ? short(body.boundary) : "(no request)",
        window: windowOf(body),
        kind: String(result?.kind),
        toModel: idsOf(output.messages),
    });
}

function print(road: string, seen: Seen[], walks: number[]): void {
    console.log(`h539plugin road=${road} discovery_walks_before_request=${JSON.stringify(walks)}`);
    for (const row of seen) {
        console.log(
            `h539plugin   pass ${row.pass} | declared ${row.declared} | window ${row.window} | ${row.kind} | to the model: ${row.toModel}`,
        );
    }
}

const B1: Anchor = { mid: "m-2", sequence: 1 };
const B2: Anchor = { mid: "m-4", sequence: 2 };

describe("outside seat h539: what the client declares behind an answer that did not go into the request", () => {
    it("declares the older segment again behind a lost answer to a request that declared it", async () => {
        const sessionId = `h539-declared-lost-${Date.now()}`;
        const { client, bodies, walks } = fakeDaemon({
            pages: () => ({ anchors: [B1] }),
            transform: (body, index) => {
                if (index === 0) return servedBehind(sessionId, body, B1);
                // The daemon renders B2 here, and its answer is lost on the way.
                if (index === 1) throw new Error("request deadline expired after a possible send");
                return servedBehind(sessionId, body, B2);
            },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const seen: Seen[] = [];
        for (const count of [6, 8, 10, 12]) await pass(transform, sessionId, count, bodies, seen);
        print("declared-then-lost", seen, walks);
        expect(seen.map((row) => row.declared)).toEqual(["m-2/1", "m-2/1", "m-2/1", "m-4/2"]);
        expect(seen.map((row) => row.kind)).toEqual(["applied", "declined", "applied", "applied"]);
    });

    it("sends null again behind a lost answer to a request that declared nothing", async () => {
        const sessionId = `h539-null-lost-${Date.now()}`;
        const { client, bodies, walks } = fakeDaemon({
            transform: (body, index) => {
                // The daemon renders B1 here, and its answer is lost on the way.
                if (index === 0) throw new Error("request deadline expired after a possible send");
                return servedBehind(sessionId, body, index === 1 ? B1 : B2);
            },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const seen: Seen[] = [];
        for (const count of [6, 8, 10, 12]) await pass(transform, sessionId, count, bodies, seen);
        print("null-then-lost", seen, walks);
        expect(seen.map((row) => row.declared)).toEqual(["null", "null", "m-2/1", "m-4/2"]);
        expect(seen.map((row) => row.kind)).toEqual(["declined", "applied", "applied", "applied"]);
    });

    it("declares the boundary of an answer whose recipe it refused", async () => {
        const sessionId = `h539-refused-recipe-${Date.now()}`;
        const { client, bodies, walks } = fakeDaemon({
            transform: (body, index) => {
                if (index === 0) return foldedAnswer(sessionId, body, null);
                if (index === 1)
                    // The answer names B1 and a recipe that reaches past its source, so the client publishes nothing of it.
                    return {
                        base_revision: body.base_revision,
                        output_revision: "h539-refused",
                        boundary: B1,
                        operations: [{ op: "keep", source: "input", start: 0, count: 9_999 }],
                    };
                return servedBehind(sessionId, body, B1);
            },
        });
        const transform = createRustModeTransform(makeDeps(), { moduleClient: client });
        const seen: Seen[] = [];
        for (const count of [6, 8, 10]) await pass(transform, sessionId, count, bodies, seen);
        print("null-answered-recipe-refused", seen, walks);
        // Pass 2 published nothing of the answer that named m-2/1, and pass 3 declares m-2/1.
        expect(seen.map((row) => row.kind)).toEqual(["applied", "declined", "applied"]);
        expect(seen.map((row) => row.declared)).toEqual(["null", "null", "m-2/1"]);
        // The request of pass 2 holds what pass 1 applied and the two new messages, and no summary through m-2.
        expect(seen[1]?.toModel).toBe(`${seen[0]?.toModel} m-6 m-7`);
    });
});
