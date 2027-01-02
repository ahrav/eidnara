/**
 * The rows of the table `an_earlier_id_at_each_door`, which the test files of OpenCode and of Pi open at their own
 * doors: what each place that takes the id of a memory answers for the first id of a rule that was revised once.
 */

import { HostCallError } from "../shared/host-client/errors";
import { renderAntiMemoryContent } from "../shared/kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "../shared/kernel-client-testing/fake-kernel";

export const PROJECT = "/repo/project";
export const EARLIER = `mem_${"1".repeat(32)}`;
export const NEWEST = `mem_${"2".repeat(32)}`;
const OTHER = `mem_${"3".repeat(32)}`;
const ACCEPTED = `memreview-decision-${"2".repeat(32)}`;
/** An id as an accepted proposal of the memory reviewer writes one. */
export const REVIEWED = `memreview-decision-${"0123456789abcdef".repeat(4)}`;
export const SENTENCE = `${EARLIER} is an earlier version of ${NEWEST}; this answer is for the newest.`;

/** The five doors of one harness. `command` takes the words behind `/eidnara-memory-mark`. */
export interface Doors {
    command: (words: string) => Promise<string>;
    search: (query: string) => Promise<string>;
    get: (...objectIds: string[]) => Promise<string>;
}

type Door = "list" | "show" | "mark" | "search" | "get";
type Answers = Record<Door, string>;

/** The five answers for `objectId`, asked one behind the other; `answered` is told of each door once it has answered. */
export async function answersFor(
    doors: Doors,
    objectId: string,
    answered?: (door: Door) => void,
): Promise<Answers> {
    const ask: Record<Door, () => Promise<string>> = {
        list: () => doors.command(`list ${objectId}`),
        show: () => doors.command(`show ${objectId}`),
        mark: () => doors.command(`mark_stale ${objectId}`),
        search: () => doors.search(objectId),
        get: () => doors.get(objectId),
    };
    const answers = {} as Answers;
    for (const door of Object.keys(ask) as Door[]) {
        answers[door] = await ask[door]();
        answered?.(door);
    }
    return answers;
}

type Head = Partial<Parameters<FakeKernel["seedDecision"]>[0]>;

/** What sets a revision apart that capture stored: its lineage, and in the rationale its record, as the daemon writes one, with `more`. */
export const captured = (summary: string, more: object = {}): Head => ({
    summary,
    source_id: "memory_capture",
    rationale: JSON.stringify({
        source: "memory_capture",
        session: "s1",
        message: "m1",
        model: "test/model",
        quote: "Run clippy with --locked.",
        lifetime: "lasting",
        speaker: "user",
        ...more,
    }),
});

export const STATED = "User stated: Run clippy with --locked.";
/** A correction that a person typed. */
export const TYPED: Head = captured(STATED);
export const replacedBy = (old: string, later: string): string =>
    `${old} was replaced by a later statement, ${later}. No new session is given the old one, so it needs no mark.`;
/** What a mark on `EARLIER` answers where the newest version is `TYPED`, ahead of that version's row and behind it. */
export const REPLACED = replacedBy(EARLIER, NEWEST);
export const AS_WELL = "Nothing was written. To take the later statement out as well, run:";

/** A project with one rule, and with another one that was revised once. `head` is what sets the revision apart, and `first` and `words` are the id and the text that the rule had before it. */
export function revisedOnce(
    head: Head = {},
    first = EARLIER,
    words = "Run clippy.",
): FakeKernelTransport {
    const kernel = new FakeKernel();
    const rule = { decision_kind: "PROJECT_RULES", labeled: false, projectRoot: PROJECT };
    kernel.seedDecision({ ...rule, object_id: OTHER, summary: "Use tabs." });
    // The kernel refuses a version of another lineage than its predecessor's.
    const lineage = head.source_id === undefined ? {} : { source_id: head.source_id };
    kernel.seedDecision({ ...rule, ...lineage, object_id: first, summary: words });
    const summary = "Run clippy with --locked.";
    kernel.seedCorrection(first, { ...rule, object_id: NEWEST, summary, ...head });
    return new FakeKernelTransport(kernel);
}

/** The revision was retired with nothing in its place, so the chain's head is not live. */
function headRetired(): FakeKernelTransport {
    const transport = revisedOnce();
    const head = transport.kernel.objects.get(NEWEST);
    if (head) head.invalidated_commit_seq = transport.kernel.tip;
    return transport;
}

/**
 * What one door sent behind its own read, of `calls`: the `kernel.chain` requests, and the reads that name another id
 * than the one asked, which are the door's reads of a head. In a row whose head the lookup names and no read serves,
 * each door holds one of each, so its answer is its own and not that of a lookup that found nothing.
 */
export function sentBehind(calls: FakeKernelTransport["calls"], asked = EARLIER): Sent {
    const reads = calls.filter(({ method, body }) => {
        const named = (body as { object_ids?: string[] }).object_ids;
        return method === "kernel.read" && named !== undefined && !named.includes(asked);
    });
    const lookups = calls.filter(({ method }) => method === "kernel.chain");
    return { lookups: lookups.length, headReads: reads.length };
}

/** `answersFor`, and beside each answer what its door sent, by `sentBehind`. */
export async function answersAndSent(
    doors: Doors,
    transport: FakeKernelTransport,
    asked: string,
): Promise<{ answers: Answers; sent: Record<Door, Sent> }> {
    const sent = {} as Record<Door, Sent>;
    let from = 0;
    const answers = await answersFor(doors, asked, (door) => {
        sent[door] = sentBehind(transport.calls.slice(from), asked);
        from = transport.calls.length;
    });
    return { answers, sent };
}

interface Sent {
    lookups: number;
    headReads: number;
}
type SentByDoor = Record<Door, Partial<Sent>>;
const each = (sent: Partial<Sent>): SentByDoor => ({
    list: sent,
    show: sent,
    mark: sent,
    search: sent,
    get: sent,
});
/** `show` asks once more, when the version that it was asked for was replaced. */
const READ_BY_EACH = {
    ...each({ lookups: 1, headReads: 1 }),
    show: { lookups: 2, headReads: 1 },
};
const NO_HEAD = { ...each({ lookups: 1, headReads: 0 }), show: { lookups: 2, headReads: 0 } };

/** The lookup of the head answers `chain`, and every other request is answered as it is. */
function lookupAnswers(chain: () => Record<string, unknown>): FakeKernelTransport {
    const transport = revisedOnce();
    const reply = transport.kernel.reply.bind(transport.kernel);
    transport.kernel.reply = (call) => (call.method === "kernel.chain" ? chain() : reply(call));
    return transport;
}

/** The lookup finds the head, and the read behind it fails. */
function headReadFails(): FakeKernelTransport {
    const transport = revisedOnce();
    const reply = transport.kernel.reply.bind(transport.kernel);
    transport.kernel.reply = (call) => {
        if ((call.body as { object_ids?: string[] }).object_ids?.includes(NEWEST))
            throw new HostCallError("terminal", "the read went", "internal");
        return reply(call);
    };
    return transport;
}

/** Each `kernel.chain` call changes `connectionIdentity()` to simulate daemon replacement during lookup. */
function replacedBehindLookup(): FakeKernelTransport {
    const transport = revisedOnce();
    const connectionIdentity = () =>
        String(transport.methods().filter((method) => method === "kernel.chain").length);
    return Object.assign(transport, { connectionIdentity });
}

export function awayDaemon(): FakeKernelTransport {
    const transport = revisedOnce();
    transport.failWith = new HostCallError("not_sent", "the daemon went");
    return transport;
}

/** The daemon serves the row, and each door leaves it out by its date. */
const EXPIRED: Head = {
    decision_kind: "REJECTED_APPROACH",
    summary: renderAntiMemoryContent({
        trigger: "a slow build",
        rejectedStrategy: "Skip clippy",
        rejectionReason: "it finds bugs",
        expiresAt: 1_000,
    }),
};

const RANKING_OFF =
    "Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.";
const LISTED = `- ${NEWEST}\n  block: Run clippy with --locked.`;

/** The list's word on the version that was asked for. */
const SHOW_IT = `To see what the earlier version said, run:\n/eidnara-memory-mark show ${EARLIER}`;
/** The third commit of the store replaced it. */
const REPLACED_AT = new Date(FakeKernel.recordedAt(3)).toLocaleString(undefined, {
    dateStyle: "medium",
    timeStyle: "short",
});
/** What `show` says ahead of the newest version, where the version that was asked for names its source by `source`. */
const bothVersions = (source: string) =>
    `${EARLIER} is an earlier version of ${NEWEST}; this answer has both.\n\n${EARLIER}, the earlier version, replaced on ${REPLACED_AT}: "Run clippy."\n${source}\nTo have it back, state the rule again.\nTo take out the newest version, which replaced it, run:\n/eidnara-memory-mark mark_stale ${NEWEST}\n\nThe newest version:`;
const UNSOURCED = "No source is kept: the memory tool or a gateway wrote this memory.";

const NEWEST_ANSWERS: Answers = {
    list: `Eidnara Memory\n\n${SENTENCE}\n${LISTED}\n${SHOW_IT}`,
    show: `Eidnara Memory\n\n${bothVersions(UNSOURCED)}\n${LISTED}\n\nNo source is kept: the memory tool or a gateway wrote this memory.\n\nIt can enter the block.\nThis answer says no time of a message; the harness has it: Pi in the session's file, OpenCode in \`opencode export\`.`,
    mark: `Eidnara Memory: Not Applied\n\n${SENTENCE}\n${LISTED}\n\nNothing was written. To mark the newest version, run:\n/eidnara-memory-mark mark_stale ${NEWEST}`,
    search: `${SENTENCE}\n${RANKING_OFF}\n\nFound 1 result for "${EARLIER}":\n\n[1] [memory] score=1.00 id=${NEWEST} category=PROJECT_RULES source=eidnara_memory match=exact\n  Run clippy with --locked.`,
    get: `{"action":"get","knownAsOf":3,"memories":[{"objectId":"${NEWEST}","category":"PROJECT_RULES","content":"Run clippy with --locked.","labeled":false,"sensitivity":"normal","knownAsOf":3}],"notes":["${SENTENCE}"],"missingObjectIds":[]}`,
};

const RECORD =
    '{"source":"memory_capture","session":"s1","message":"m1","model":"test/model","quote":"Run clippy with --locked.","lifetime":"lasting","speaker":"user"}';
const BY_CAPTURE = `- ${NEWEST}\n  block: ${STATED}`;

const NO_RECORD =
    "The stored line of this captured memory is not capture's record, so it names no source. An agent that revised the memory can have written a reason of its own there.";

/** The answers for `TYPED`: each door but the mark's says of it what it says of any newest version. */
const TYPED_ANSWERS: Answers = {
    list: `Eidnara Memory\n\n${SENTENCE}\n${BY_CAPTURE}\n${SHOW_IT}`,
    show: `Eidnara Memory\n\n${bothVersions(NO_RECORD)}\n${BY_CAPTURE}\n\nSource, as the stored line names it:\n  who spoke: the user\n  session: s1\n  message: m1\n  quoted sentence: "Run clippy with --locked."\n\nIt can enter the block.\nThis answer says no time of a message; the harness has it: Pi in the session's file, OpenCode in \`opencode export\`.`,
    mark: `Eidnara Memory: Not Applied\n\n${REPLACED}\n${BY_CAPTURE}\n\n${AS_WELL}\n/eidnara-memory-mark mark_stale ${NEWEST}`,
    search: `${SENTENCE}\n${RANKING_OFF}\n\nFound 1 result for "${EARLIER}":\n\n[1] [memory] score=1.00 id=${NEWEST} category=PROJECT_RULES match=exact\n  ${STATED}\n  ${RECORD}`,
    get: `{"action":"get","knownAsOf":3,"memories":[{"objectId":"${NEWEST}","category":"PROJECT_RULES","content":"${STATED}","rationale":${JSON.stringify(RECORD)},"labeled":false,"sensitivity":"normal","knownAsOf":3}],"notes":["${SENTENCE}"],"missingObjectIds":[]}`,
};

const NOT_LISTED = `Eidnara Memory\n\nNo memory of ${PROJECT} has "${EARLIER}". A rejected memory is not listed, and one that a correction replaced can be missing as well.`;

/** What each door answers for an id without a memory. */
const MISS_ANSWERS: Answers = {
    list: NOT_LISTED,
    show: NOT_LISTED,
    mark: "Eidnara Memory: Preview Refused\n\nThe named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)",
    search: `${RANKING_OFF}\n\nNo results found for "${EARLIER}" in the memories of ${PROJECT}.`,
    get: `{"action":"get","knownAsOf":3,"memories":[],"missingObjectIds":["${EARLIER}"]}`,
};

const AWAY = "Memory is unavailable because the daemon is not running.";
const NOT_READ = `Eidnara Memory: Unavailable\n\n${AWAY} (unavailable:daemon_absent)`;
const AWAY_ANSWERS: Answers = {
    list: NOT_READ,
    show: NOT_READ,
    mark: `Eidnara Memory: Preview Refused\n\n${AWAY} (unavailable:daemon_absent)`,
    search: `Error: ${AWAY}`,
    get: `Error: ${AWAY}`,
};

const DIVERGED =
    "Eidnara Memory: Unavailable\n\nMemory is unavailable because the known snapshot is ahead of the store; cached tokens were dropped. (unavailable:snapshot_diverged)";

/** The answers of `NEWEST_ANSWERS` with `to` where `from` stands. */
const renamed = (from: string, to: string): Answers =>
    Object.fromEntries(
        Object.entries(NEWEST_ANSWERS).map(([door, text]) => [door, text.replaceAll(from, to)]),
    ) as Answers;

/** `NEWEST_ANSWERS` for a version that the memory tool wrote: it is labeled and has no line of its own in a block. */
const BY_TOOL = Object.fromEntries(
    Object.entries(NEWEST_ANSWERS).map(([door, text]) => [
        door,
        text
            .replace(
                "  block:",
                "  not in block (written with the memory tool; a search finds it):",
            )
            .replace(
                "It can enter the block.",
                "It cannot enter the block: written with the memory tool; a search finds it.",
            )
            .replace(
                "match=exact",
                "match=exact trust=[labeled] (kept for search; no line of its own in <project-memory>)",
            )
            .replace('"labeled":false', '"labeled":true'),
    ]),
) as Answers;

/** The kind, the store, the five answers, what the doors sent behind their own reads, and the id asked where it is not `EARLIER`. */
export const EARLIER_ID_ROWS: [string, () => FakeKernelTransport, Answers, SentByDoor, string?][] =
    [
        ["a served head", revisedOnce, NEWEST_ANSWERS, READ_BY_EACH],
        [
            "a served head that a person typed",
            () => revisedOnce(TYPED),
            TYPED_ANSWERS,
            READ_BY_EACH,
        ],
        // The list's row of such a memory asks `kernel.chain` once more, whether it is marked stale.
        [
            "a served head that the memory tool wrote",
            () => revisedOnce({ labeled: true }),
            BY_TOOL,
            {
                ...READ_BY_EACH,
                list: { lookups: 2, headReads: 1 },
                show: { lookups: 3, headReads: 1 },
                mark: { lookups: 2, headReads: 1 },
            },
        ],
        [
            "a served head whose id has another form",
            () => revisedOnce({ object_id: ACCEPTED }),
            renamed(NEWEST, ACCEPTED),
            READ_BY_EACH,
        ],
        [
            "a served head of a first id that the memory reviewer's acceptance wrote",
            () => revisedOnce({}, REVIEWED),
            renamed(EARLIER, REVIEWED),
            READ_BY_EACH,
            REVIEWED,
        ],
        [
            "a rejected head",
            () => revisedOnce({ disposition: "rejected" }),
            MISS_ANSWERS,
            READ_BY_EACH,
        ],
        [
            "a rejected head whose id has another form",
            () => revisedOnce({ object_id: ACCEPTED, disposition: "rejected" }),
            MISS_ANSWERS,
            READ_BY_EACH,
        ],
        [
            "a quarantined head",
            () => revisedOnce({ disposition: "quarantined" }),
            MISS_ANSWERS,
            READ_BY_EACH,
        ],
        // The daemon answers `absent` for it, so no door has a head to read.
        [
            "a head of another project",
            () => revisedOnce({ projectRoot: "/repo/b" }),
            MISS_ANSWERS,
            NO_HEAD,
        ],
        ["a head that has expired", () => revisedOnce(EXPIRED), MISS_ANSWERS, READ_BY_EACH],
        ["a head that was retired", headRetired, MISS_ANSWERS, NO_HEAD],
        ["a head whose read fails", headReadFails, MISS_ANSWERS, READ_BY_EACH],
        // The list and `show` read once more behind such a change, and show nothing where that daemon goes as well.
        [
            "a daemon replaced behind the lookup",
            replacedBehindLookup,
            { ...MISS_ANSWERS, list: DIVERGED, show: DIVERGED },
            { ...each({ lookups: 1 }), list: { lookups: 2 }, show: { lookups: 4 } },
        ],
        ["a daemon that is away", awayDaemon, AWAY_ANSWERS, each({ lookups: 0, headReads: 0 })],
        [
            "a chain that is unresolved",
            () =>
                lookupAnswers(() => ({
                    state: { kind: "available" },
                    chains: [{ state: "unresolved" }],
                })),
            MISS_ANSWERS,
            NO_HEAD,
        ],
        [
            "a lookup that fails",
            () =>
                lookupAnswers(() => {
                    throw new HostCallError("terminal", "the lookup went", "internal");
                }),
            MISS_ANSWERS,
            NO_HEAD,
        ],
    ];

/** Each mark and the evidence that it needs. */
export const MARKS: [string, string][] = [
    ["mark_stale", ""],
    ["mark_disputed", " --evidence ev:1"],
    ["explicit_reject", ""],
    ["contradict", " --evidence ev:1"],
    ["quarantine", ""],
];

/** The previews and the commits that a harness sent, by `preview`. */
export function commitsSent(transport: FakeKernelTransport): boolean[] {
    return transport.calls
        .filter(({ method }) => method === "kernel.commit")
        .map(({ body }) => (body as { preview?: boolean }).preview === true);
}
