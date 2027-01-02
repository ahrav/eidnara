/**
 * The rows of a create that is asked again under a new call, which the test files of OpenCode and of Pi run at their
 * own tool: a rejected approach and a memory of masked words are stored once.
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
const NOT_COMPARED = `${NOTE} This memory was not compared with the project's memories, which could not all be read, so it can stand beside one of the same words. Where the stored text of both is the same, a later pass of the daemon takes this one out, and the older one stays.`;
/** What the answer says of a memory that stands, with what it says of an expiry that is kept. */
const stands = (id: string, kept = ""): string =>
    `${NOTE} These words are stored already as ${id}; nothing was written.${kept} Its reason is the one this answer gives; to give it another, revise ${id}.`;
/** What it says two days later: the tool gave the first call the midnight behind 90 days from `NOON`. */
const keeps = (id: string): string =>
    ` It keeps its expiry, 2027-05-31T00:00:00.000Z, and not the later one that this call would give; to give it that one, revise ${id} with category REJECTED_APPROACH and this antiMemory.`;

const APPROACH = {
    trigger: "session caching",
    rejectedStrategy: "Redis",
    rejectionReason: "it creates split ownership",
};
const REJECTED = { action: "create", category: "REJECTED_APPROACH", antiMemory: APPROACH };
/** The text that the store holds of such a call, and one call whose fields differ by one sign. */
const STORED = renderAntiMemoryContent({ ...APPROACH, expiresAt: SOON });
const OTHER = { ...APPROACH, rejectedStrategy: "Redis." };

const ask = async ({ create }: Door, args: Record<string, unknown>, call: string) =>
    JSON.parse(await create(args, call)) as Answer;
const live = ({ kernel }: Door) => kernel.liveRows().length;
/** The texts of the memories that stand. */
const texts = ({ kernel }: Door) =>
    kernel.liveRows().map(({ decision }) => decision?.payload.summary);
const seed = ({ kernel }: Door, object_id: string, more: object) =>
    kernel.seedDecision({
        object_id,
        decision_kind: "REJECTED_APPROACH",
        summary: STORED,
        ...more,
    });
/** Two calls of the create under two new call ids: the outcomes, the id that the second names, and the rows that stand. */
const twice = async (door: Door, more: object = {}) => {
    const first = await ask(door, { ...REJECTED, ...more }, `call-1-${JSON.stringify(more)}`);
    const again = await ask(door, { ...REJECTED, ...more }, `call-2-${JSON.stringify(more)}`);
    return { first, again, got: [first.outcome, again.outcome, again.objectId, live(door)] };
};
const once = (id: string, rows = 1) => ["applied", "already stored", id, rows];
/** A row whose door stands at `NOON`. Each run is of one fresh door, and its two values are what the tool did and what it has to do. */
const atNoon =
    (row: (door: Door) => Promise<[unknown, unknown]>) =>
    (door: Door): Promise<[unknown, unknown]> => {
        door.clock(NOON);
        return row(door);
    };

export const ASKED_AGAIN: Row[] = [
    [
        "a rejected approach asked again under a new call, and in a turn two days later, is the one that stands, and the revise that its note advises gives it the later expiry",
        atNoon(async (door) => {
            const { first, again } = await twice(door);
            door.clock(NOON + 2 * DAY);
            const later = await ask(door, REJECTED, "call-3");
            const stood = { ...first, outcome: "already stored", rationale: "" };
            // The advised revise holds the fields that the note names and no other: a tool refuses a rejected approach with no category.
            const { objectId } = first;
            const fields = { objectId, category: "REJECTED_APPROACH", antiMemory: APPROACH };
            const revised = await ask(door, { action: "revise", ...fields }, "call-4");
            return [
                [first.outcome, first.note, again, later, revised.outcome, texts(door)],
                [
                    "applied",
                    NOTE,
                    { ...stood, note: stands(objectId) },
                    { ...stood, note: stands(objectId, keeps(objectId)) },
                    "applied",
                    [renderAntiMemoryContent({ ...APPROACH, expiresAt: Date.UTC(2027, 5, 2) })],
                ],
            ];
        }),
    ],
    ...[false, true].map((isSent): Row => {
        const where = isSent ? "behind" : "ahead of";
        return [
            `a rejected approach whose first call was cut ${where} the commit is stored once`,
            atNoon(async (door) => {
                const send = door.transport.call.bind(door.transport);
                door.transport.call = async (call) => {
                    if (call.method !== "kernel.commit") return send(call);
                    if (isSent) await send(call);
                    throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
                };
                const cut = await door.create(REJECTED, "call-0");
                door.transport.call = send;
                // The cut ran: ahead of the commit the tool cannot know and answers an error, and behind it the tool finds its own row.
                const answered = cut.startsWith("Error:")
                    ? "an error"
                    : (JSON.parse(cut) as Answer).outcome;
                // The client sends a commit again behind a lost answer, and the second send has to be the first one's request.
                const digests = door.transport.calls
                    .filter(({ method }) => method === "kernel.commit")
                    .map(({ body }) => (body as { intent: object }).intent)
                    .map((intent) => JSON.stringify(intent));
                const stood = live(door);
                const { got } = await twice(door);
                const outcome = isSent ? "already stored" : "applied";
                return [
                    [
                        answered,
                        digests.length,
                        new Set(digests).size,
                        stood,
                        got[0],
                        got[1],
                        got[3],
                    ],
                    [
                        isSent ? "already applied" : "an error",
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
        "a rejected approach beside the same fields of memory capture, and beside them marked stale, is stored once more",
        atNoon(async (door) => {
            seed(door, "mem_captured", { source_id: "memory_capture" });
            seed(door, "mem_stale", { disposition: "stale" });
            const { first, got } = await twice(door);
            return [got, once(first.objectId, 3)];
        }),
    ],
    [
        "a rejected approach of one person's is stored once for her and once for the project",
        atNoon(async (door) => {
            door.transport.person = ALICE;
            const own = await twice(door);
            // The fake keeps every row for the project and serves a person's row whatever project its scope names, so the row is given the scope that the daemon gives it: her own, in the project that the row names.
            const { project_root: root } = door.kernel.objects.get(own.first.objectId) ?? {};
            door.kernel.scopeIds.set(own.first.objectId, aliceScopeId(root ?? ""));
            const hers = await ask(door, REJECTED, "call-3");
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
        "a rejected approach whose fields differ by one sign is another memory with its own words, and one that was not compared says so",
        atNoon(async (door) => {
            await twice(door);
            const differs = await ask(door, { ...REJECTED, antiMemory: OTHER }, "call-3");
            const written = door.kernel.objects.get(differs.objectId)?.decision?.payload.summary;
            door.kernel.readTruncated = true;
            const unread = await ask(door, REJECTED, "call-4");
            return [
                [differs.outcome, differs.note, written, unread.outcome, unread.note, live(door)],
                [
                    "applied",
                    NOTE,
                    renderAntiMemoryContent({ ...OTHER, expiresAt: Date.UTC(2027, 4, 31) }),
                    "applied",
                    NOT_COMPARED,
                    3,
                ],
            ];
        }),
    ],
    /** The daemon masks the value of `DB_PASSWORD=`, in a memory in plain words and in a field of a rejected approach, whose text has another expiry two days later. */
    [
        "a memory and a rejected approach of masked words are each stored once, also two days later and with another value",
        atNoon(async (door) => {
            const words = ["DB_PASS", "WORD="].join("");
            door.kernel.masked = (summary) =>
                summary.replace(/(DB_PASSWORD=)\w+/g, "$1<REDACTED:db_password>");
            const said = (value: string) => [
                { action: "create", category: "NAMING", content: `Use ${words}${value} there.` },
                {
                    ...REJECTED,
                    antiMemory: { ...APPROACH, rejectedStrategy: `${words}${value} in a file` },
                },
            ];
            const outcomes: string[] = [];
            const told: boolean[] = [];
            for (const [day, value] of ["first", "first", "second"].entries()) {
                door.clock(NOON + day * DAY);
                for (const [at, args] of said(value).entries()) {
                    const answer = await ask(door, args, `call-${day}-${at}`);
                    outcomes.push(answer.outcome);
                    told.push(answer.note.includes("so the value itself was not compared"));
                }
            }
            const stood = Array(4).fill("already stored");
            return [
                [outcomes, told, live(door)],
                [["applied", "applied", ...stood], [false, false, true, true, true, true], 2],
            ];
        }),
    ],
    /** One of the same fields that is past its expiry does not count as the one that stands, with a label or with none: one with no label is asked no marks, so the expiry at the read alone holds it back. */
    [
        "a rejected approach beside two of the same fields that are expired is stored",
        atNoon(async (door) => {
            const summary = renderAntiMemoryContent({ ...APPROACH, expiresAt: PAST });
            const decision_kind = "REJECTED_APPROACH";
            door.kernel.seedDecision({ object_id: "mem_old", decision_kind, summary });
            door.kernel.seedDecision({
                object_id: "mem_bare",
                decision_kind,
                summary,
                labeled: false,
            });
            const { outcome, objectId } = await ask(door, REJECTED, "call-1");
            return [
                [outcome, ["mem_old", "mem_bare"].includes(objectId), live(door)],
                ["applied", false, 3],
            ];
        }),
    ],
];
