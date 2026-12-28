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
export const SENTENCE = `${EARLIER} is an earlier version of ${NEWEST}; this answer is for the newest.`;

/** The four doors of one harness. `command` takes the words behind `/eidnara-memory-mark`. */
export interface Doors {
    command: (words: string) => Promise<string>;
    search: (query: string) => Promise<string>;
    get: (...objectIds: string[]) => Promise<string>;
}

type Answers = Record<"list" | "mark" | "search" | "get", string>;

export async function answersFor(doors: Doors, objectId: string): Promise<Answers> {
    return {
        list: await doors.command(`list ${objectId}`),
        mark: await doors.command(`mark_stale ${objectId}`),
        search: await doors.search(objectId),
        get: await doors.get(objectId),
    };
}

type Head = Partial<Parameters<FakeKernel["seedDecision"]>[0]>;

/** A project with one rule, and with another one that was revised once. `head` is what sets the revision apart. */
export function revisedOnce(head: Head = {}): FakeKernelTransport {
    const kernel = new FakeKernel();
    const rule = { decision_kind: "PROJECT_RULES", labeled: false, projectRoot: PROJECT };
    kernel.seedDecision({ ...rule, object_id: OTHER, summary: "Use tabs." });
    kernel.seedDecision({ ...rule, object_id: EARLIER, summary: "Run clippy." });
    const summary = "Run clippy with --locked.";
    kernel.seedCorrection(EARLIER, { ...rule, object_id: NEWEST, summary, ...head });
    return new FakeKernelTransport(kernel);
}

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

const NEWEST_ANSWERS: Answers = {
    list: `Eidnara Memory\n\n${SENTENCE}\n${LISTED}`,
    mark: `Eidnara Memory: Not Applied\n\n${SENTENCE}\n${LISTED}\n\nNothing was written. To mark the newest version, run:\n/eidnara-memory-mark mark_stale ${NEWEST}`,
    search: `${SENTENCE}\n${RANKING_OFF}\n\nFound 1 result for "${EARLIER}":\n\n[1] [memory] score=1.00 id=${NEWEST} category=PROJECT_RULES match=exact\nRun clippy with --locked.`,
    get: `{"action":"get","knownAsOf":3,"memories":[{"objectId":"${NEWEST}","category":"PROJECT_RULES","content":"Run clippy with --locked.","labeled":false,"sensitivity":"normal","knownAsOf":3}],"notes":["${SENTENCE}"],"missingObjectIds":[]}`,
};

/** What the four doors answered for each id without a memory before they looked for a newest version. */
const MISS_ANSWERS: Answers = {
    list: `Eidnara Memory\n\nNo memory of ${PROJECT} has "${EARLIER}". A rejected memory is not listed, and one that a correction replaced can be missing as well.`,
    mark: "Eidnara Memory: Preview Refused\n\nThe named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)",
    search: `${RANKING_OFF}\n\nNo results found for "${EARLIER}" in the memories of ${PROJECT}.`,
    get: `{"action":"get","knownAsOf":3,"memories":[],"missingObjectIds":["${EARLIER}"]}`,
};

const AWAY = "Memory is unavailable because the daemon is not running.";
const AWAY_ANSWERS: Answers = {
    list: `Eidnara Memory: Unavailable\n\n${AWAY} (unavailable:daemon_absent)`,
    mark: `Eidnara Memory: Preview Refused\n\n${AWAY} (unavailable:daemon_absent)`,
    search: `Error: ${AWAY}`,
    get: `Error: ${AWAY}`,
};

export const EARLIER_ID_ROWS: [string, () => FakeKernelTransport, Answers][] = [
    ["a served head", revisedOnce, NEWEST_ANSWERS],
    [
        "a served head whose id has another form",
        () => revisedOnce({ object_id: ACCEPTED }),
        Object.fromEntries(
            Object.entries(NEWEST_ANSWERS).map(([door, text]) => [
                door,
                text.replaceAll(NEWEST, ACCEPTED),
            ]),
        ) as Answers,
    ],
    ["a rejected head", () => revisedOnce({ disposition: "rejected" }), MISS_ANSWERS],
    [
        "a rejected head whose id has another form",
        () => revisedOnce({ object_id: ACCEPTED, disposition: "rejected" }),
        MISS_ANSWERS,
    ],
    ["a quarantined head", () => revisedOnce({ disposition: "quarantined" }), MISS_ANSWERS],
    ["a head of another project", () => revisedOnce({ projectRoot: "/repo/b" }), MISS_ANSWERS],
    ["a head that has expired", () => revisedOnce(EXPIRED), MISS_ANSWERS],
    ["a head whose read fails", headReadFails, MISS_ANSWERS],
    ["a daemon replaced behind the lookup", replacedBehindLookup, MISS_ANSWERS],
    ["a daemon that is away", awayDaemon, AWAY_ANSWERS],
    [
        "a chain that is unresolved",
        () =>
            lookupAnswers(() => ({
                state: { kind: "available" },
                chains: [{ state: "unresolved" }],
            })),
        MISS_ANSWERS,
    ],
    [
        "a lookup that fails",
        () =>
            lookupAnswers(() => {
                throw new HostCallError("terminal", "the lookup went", "internal");
            }),
        MISS_ANSWERS,
    ],
];

/** The previews and the commits that a harness sent, by `preview`. */
export function commitsSent(transport: FakeKernelTransport): boolean[] {
    return transport.calls
        .filter(({ method }) => method === "kernel.commit")
        .map(({ body }) => (body as { preview?: boolean }).preview === true);
}
