/**
 * The rows of a create that is asked again under a new call, which the test files of OpenCode and of Pi run at their
 * own tool: a rejected approach, and a memory whose words hold a value that the store masks, are stored once.
 */

import { HostCallError } from "../shared/host-client/errors";
import { renderAntiMemoryContent } from "../shared/kernel-client/anti-memory";
import type { FakeKernel, FakeKernelTransport } from "../shared/kernel-client-testing/fake-kernel";
import { ALICE, aliceScopeId } from "./named-person";

/** One harness's tool over a fake store: `create` answers with the tool's text, and `clock` is the runner's `setSystemTime`. */
export interface Door {
    kernel: FakeKernel;
    transport: FakeKernelTransport;
    create: (args: Record<string, unknown>, call: string) => Promise<string>;
    clock: (now?: number) => void;
}

type Answer = { outcome: string; objectId: string; note: string };
type Row = [name: string, run: (door: Door) => Promise<[got: unknown, want: unknown]>];

const DAY = 86_400_000;
/** Noon of 1 March 2027, and two midnights: one behind it and one ahead of it. */
const NOON = Date.UTC(2027, 2, 1, 12);
const [PAST, SOON] = [Date.UTC(2027, 1, 17), Date.UTC(2027, 2, 31)];
const NOTE =
    "Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.";
const NOT_COMPARED = `${NOTE} This memory was not compared with the project's memories, which could not all be read, so it can stand beside one of the same words.`;
/** What the answer says of a memory that stands, with what it says behind a mask and of an expiry that is kept. */
const stands = (id: string, isMasked: boolean, kept = ""): string =>
    `${NOTE} These words are stored already as ${id}; nothing was written.${isMasked ? " One value was not compared, since it is kept masked." : ""}${kept} Its reason is the one this answer gives; to give it another, revise ${id}.`;
/** What it says of a rejected approach two days later: the tool gave the first call the midnight behind 90 days from `NOON`. */
const keeps = (id: string): string =>
    ` It keeps its expiry, 2027-05-31T00:00:00.000Z, and not the later one that this call would give; to give it that one, revise ${id} with this antiMemory.`;

const APPROACH = {
    trigger: "session caching",
    rejectedStrategy: "Redis",
    rejectionReason: "it creates split ownership",
};
const REJECTED = { action: "create", category: "REJECTED_APPROACH", antiMemory: APPROACH };
/** A value in parts, so that no scan of this file reads a secret, and the mask that the fake store keeps in its place: the daemon of this checkout kept these quote signs and gave this label when a probe stored such words. */
const VALUE = ["blue", "horse", "nine"].join(" ");
const MASK = "<REDACTED:db_password>";
const words = (value: string) => `The staging DB_PASSWORD='${value}', rotated monthly.`;

/** The two kinds: the call, the text that the store holds of it, and one call whose words differ by one sign. */
const KINDS = [
    {
        kind: "a rejected approach",
        args: REJECTED,
        stored: renderAntiMemoryContent({ ...APPROACH, expiresAt: SOON }),
        other: { antiMemory: { ...APPROACH, rejectedStrategy: "Redis." } },
        isMasked: false,
    },
    {
        kind: "a memory with a masked value",
        args: { action: "create", category: "CONFIG_VALUES", content: words(VALUE) },
        stored: words(MASK),
        other: { content: words(VALUE).replace("monthly.", "monthly!") },
        isMasked: true,
    },
];

/** Sets the time to `NOON` and has the fake store keep `MASK` in the place of `VALUE`, as the daemon masks a secret. The stored row gets a payload of its own: the client sends the one of its request again behind a lost answer. */
function opened(door: Door): Door {
    door.clock(NOON);
    const send = door.transport.call.bind(door.transport);
    door.transport.call = async (call) => {
        const reply = await send(call);
        for (const { decision } of door.kernel.objects.values()) {
            if (!decision) continue;
            const summary = decision.payload.summary.replace(VALUE, MASK);
            decision.payload = { ...decision.payload, summary };
        }
        return reply;
    };
    return door;
}

const ask = async ({ create }: Door, args: Record<string, unknown>, call: string) =>
    JSON.parse(await create(args, call)) as Answer;
const live = ({ kernel }: Door) => kernel.liveRows().length;

/** The rows of one kind. Each run is of one fresh door, and its two values are what the tool did and what it has to do. */
function rowsOf({ kind, args, stored, other, isMasked }: (typeof KINDS)[number]): Row[] {
    const seed = ({ kernel }: Door, object_id: string, more: object) =>
        kernel.seedDecision({ object_id, decision_kind: args.category, summary: stored, ...more });
    /** Two calls of the create under two new call ids: the outcomes, the id that the second names, and the rows that stand. */
    const twice = async (door: Door, more: object = {}) => {
        const first = await ask(door, { ...args, ...more }, `call-1-${JSON.stringify(more)}`);
        const again = await ask(door, { ...args, ...more }, `call-2-${JSON.stringify(more)}`);
        return { first, again, got: [first.outcome, again.outcome, again.objectId, live(door)] };
    };
    const once = (id: string, rows = 1) => ["applied", "already stored", id, rows];
    const run = (row: (door: Door) => Promise<[unknown, unknown]>) => (door: Door) =>
        row(opened(door));
    return [
        [
            `${kind} asked again under a new call, and in a turn two days later, is the one that stands`,
            run(async (door) => {
                const { first, again } = await twice(door);
                door.clock(NOON + 2 * DAY);
                const later = await ask(door, args, "call-3");
                const stood = { ...first, outcome: "already stored", rationale: "" };
                const kept = isMasked ? "" : keeps(first.objectId);
                return [
                    [first.outcome, first.note, again, later, live(door)],
                    [
                        "applied",
                        NOTE,
                        { ...stood, note: stands(first.objectId, isMasked) },
                        { ...stood, note: stands(first.objectId, isMasked, kept) },
                        1,
                    ],
                ];
            }),
        ],
        ...[false, true].map((isSent): Row => {
            const where = isSent ? "behind" : "ahead of";
            return [
                `${kind} whose first call was cut ${where} the commit is stored once`,
                run(async (door) => {
                    const send = door.transport.call.bind(door.transport);
                    door.transport.call = async (call) => {
                        if (call.method !== "kernel.commit") return send(call);
                        if (isSent) await send(call);
                        throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
                    };
                    await door.create(args, "call-0");
                    door.transport.call = send;
                    // The client sends a commit again behind a lost answer, and the second send has to be the first one's request.
                    const digests = door.transport.calls
                        .filter(({ method }) => method === "kernel.commit")
                        .map(({ body }) => (body as { intent: object }).intent)
                        .map((intent) => JSON.stringify(intent));
                    const stood = live(door);
                    const { got } = await twice(door);
                    const outcome = isSent ? "already stored" : "applied";
                    return [
                        [digests.length, new Set(digests).size, stood, got[0], got[1], got[3]],
                        [
                            isSent ? 2 : 0,
                            isSent ? 1 : 0,
                            isSent ? 1 : 0,
                            outcome,
                            "already stored",
                            1,
                        ],
                    ];
                }),
            ];
        }),
        [
            `${kind} beside the same words of memory capture, and beside them marked stale, is stored once more`,
            run(async (door) => {
                seed(door, "mem_captured", { source_id: "memory_capture" });
                seed(door, "mem_stale", { disposition: "stale" });
                const { first, got } = await twice(door);
                return [got, once(first.objectId, 3)];
            }),
        ],
        [
            `${kind} of one person's is stored once for her and once for the project`,
            run(async (door) => {
                door.transport.person = ALICE;
                const own = await twice(door);
                // The fake keeps every row for the project, so the row is given the scope that the daemon gives it.
                door.kernel.scopeIds.set(own.first.objectId, aliceScopeId(""));
                const hers = await ask(door, args, "call-3");
                const shared = await twice(door, { forProject: true });
                const kept = door.transport.calls
                    .filter(({ method }) => method === "kernel.commit")
                    .flatMap(({ body }) => (body as { operations: { spec: object }[] }).operations)
                    .map(({ spec }) => ("principal_only" in spec ? spec.principal_only : "none"));
                return [
                    [hers.outcome, hers.objectId, shared.got, kept],
                    [
                        "already stored",
                        own.first.objectId,
                        once(shared.first.objectId, 2),
                        [true, "none"],
                    ],
                ];
            }),
        ],
        [
            `${kind} whose words differ by one sign is another memory, and one that was not compared says so`,
            run(async (door) => {
                await twice(door);
                const differs = await ask(door, { ...args, ...other }, "call-3");
                door.kernel.readTruncated = true;
                const unread = await ask(door, args, "call-4");
                return [
                    [differs.outcome, differs.note, unread.outcome, unread.note, live(door)],
                    ["applied", NOTE, "applied", NOT_COMPARED, 3],
                ];
            }),
        ],
    ];
}

/** One of the same fields that is past its expiry does not count as the one that stands, with a label or with none: one with no label is asked no marks, so the expiry at the read alone holds it back. */
const EXPIRED: Row = [
    "a rejected approach beside two of the same fields that are expired is stored",
    async (raw) => {
        const door = opened(raw);
        const summary = renderAntiMemoryContent({ ...APPROACH, expiresAt: PAST });
        const decision_kind = "REJECTED_APPROACH";
        door.kernel.seedDecision({ object_id: "mem_old", decision_kind, summary });
        door.kernel.seedDecision({ object_id: "mem_bare", decision_kind, summary, labeled: false });
        const { outcome, objectId } = await ask(door, REJECTED, "call-1");
        return [
            [outcome, ["mem_old", "mem_bare"].includes(objectId), live(door)],
            ["applied", false, 3],
        ];
    },
];

export const ASKED_AGAIN: Row[] = [...KINDS.flatMap(rowsOf), EXPIRED];
