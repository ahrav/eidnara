// Seat h244's plans beside the day: short sessions that end in one fold, with a fault of the meter laid at the fold
// or a cut, a close or a restart laid by the driver. `bun outside-h244/plans.ts <dir>` writes one JSON file a plan.
// A fold starts at the first request behind the turn that filled the window, so each plan types a `trigger` turn.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const dir = process.argv[2];
if (!dir) throw new Error("a directory for the plans is needed");
mkdirSync(dir, { recursive: true });
const BALLAST = "ballast words ".repeat(400);
type Step = Record<string, unknown>;
/** Seven turns and the turn that fills the window. */
const upToFold = (session = "A1"): Step[] => [
    { op: "open", session, project: "A" },
    { op: "turn", session, text: "Standing rule 1: Keep every temporary file out of the repository.", stated: 3_000 },
    ...[2, 3, 4, 5, 6, 7].map((n) => ({ op: "turn", session, text: `filler turn ${n}: ${BALLAST}`, stated: 3_000 })),
    { op: "turn", session, text: `the turn that fills the window: ${BALLAST}`, stated: 27_000 },
];
const trigger = (noWait = false, stated = 500, session = "A1"): Step => ({
    op: "turn",
    session,
    text: "behind the full window: go on.",
    stated,
    ...(noWait ? { noWait: true } : {}),
});
const FOLD = "history_summarizer_fold";
const end: Step[] = [{ op: "sleep", ms: 3_000 }, { op: "read", label: "end" }];
const plans: Record<string, Step[]> = {
    // The control: one fold, nothing laid.
    probe: [...upToFold(), trigger(), { op: "waitFold", session: "A1", count: 1 }, ...end],
    // One refusal: the supplier answers the first fold request with 429, once.
    "refuse-1": [
        ...upToFold(),
        { op: "control", extra: { fail: { [FOLD]: { times: 1, status: 429 } } } },
        trigger(true),
        { op: "waitFold", session: "A1", count: 1, ms: 240_000 },
        ...end,
    ],
    // A refusal that lasts: every fold request is answered with 429 for 100 s, then the supplier is back.
    "refuse-storm": [
        ...upToFold(),
        { op: "control", extra: { fail: { [FOLD]: { times: 100_000, status: 429 } } } },
        trigger(true),
        { op: "sleep", ms: 100_000 },
        { op: "read", label: "storm" },
        { op: "control", extra: { fail: {} } },
        trigger(true, 27_000),
        { op: "sleep", ms: 20_000 },
        trigger(true, 27_000),
        { op: "waitFold", session: "A1", count: 1, ms: 240_000 },
        ...end,
    ],
    // Server faults in place of the refusal, three of them.
    "fault-500": [
        ...upToFold(),
        {
            op: "control",
            extra: { fail: { [FOLD]: { times: 3, status: 500, type: "InternalServerException", message: "The system encountered an unexpected error." } } },
        },
        trigger(true),
        { op: "waitFold", session: "A1", count: 1, ms: 240_000 },
        ...end,
    ],
    // The supplier's side fails behind half an answer, once: input read, half the output written, no usage stated.
    "reset-1": [
        ...upToFold(),
        { op: "control", extra: { resetMidStream: { [FOLD]: { times: 1 } } } },
        trigger(true),
        { op: "waitFold", session: "A1", count: 1, ms: 240_000 },
        ...end,
    ],
    // The fold's answer states no usage.
    nousage: [
        ...upToFold(),
        { op: "control", extra: { omitUsage: [FOLD] } },
        trigger(true),
        { op: "waitFold", session: "A1", count: 1, ms: 240_000 },
        ...end,
    ],
    // The typed turn is cancelled while the daemon's fold stands at the supplier (held 60 s before its first byte).
    "abort-mid-fold": [
        ...upToFold(),
        { op: "control", extra: { hold: { [FOLD]: { ms: 60_000, times: 1 } } } },
        trigger(true),
        { op: "waitMeter", purpose: FOLD, outcome: "arrived", count: 1, ms: 60_000 },
        { op: "sleep", ms: 5_000 },
        { op: "abort", session: "A1" },
        { op: "sleep", ms: 5_000 },
        { op: "read", label: "aborted" },
        { op: "sleep", ms: 65_000 },
        { op: "read", label: "end" },
    ],
    // The harness is closed while the daemon's fold stands at the supplier.
    "close-mid-fold": [
        ...upToFold(),
        { op: "control", extra: { hold: { [FOLD]: { ms: 60_000, times: 1 } } } },
        trigger(true),
        { op: "waitMeter", purpose: FOLD, outcome: "arrived", count: 1, ms: 60_000 },
        { op: "sleep", ms: 5_000 },
        { op: "read", label: "held" },
        { op: "close", session: "A1", how: "shutdown" },
        { op: "sleep", ms: 5_000 },
        { op: "read", label: "closed" },
        { op: "sleep", ms: 65_000 },
        { op: "open", session: "A2", project: "A" },
        { op: "read", label: "end" },
    ],
    // The session is deleted while the fold stands at the supplier (OpenCode alone has the call).
    "delete-mid-fold": [
        ...upToFold(),
        { op: "control", extra: { hold: { [FOLD]: { ms: 60_000, times: 1 } } } },
        trigger(true),
        { op: "waitMeter", purpose: FOLD, outcome: "arrived", count: 1, ms: 60_000 },
        { op: "sleep", ms: 5_000 },
        { op: "read", label: "held" },
        { op: "deleteSession", session: "A1" },
        { op: "sleep", ms: 5_000 },
        { op: "read", label: "deleted" },
        { op: "sleep", ms: 65_000 },
        { op: "open", session: "A2", project: "A" },
        { op: "read", label: "end" },
    ],
    // The daemon is ended and started again while the fold stands at the supplier, half its answer written.
    "restart-mid-fold": [
        ...upToFold(),
        { op: "control", extra: { stallMidStream: { [FOLD]: { ms: 60_000, times: 1 } } } },
        trigger(true),
        { op: "waitMeter", purpose: FOLD, outcome: "arrived", count: 1, ms: 60_000 },
        { op: "sleep", ms: 5_000 },
        { op: "read", label: "held" },
        { op: "restartHost" },
        { op: "sleep", ms: 70_000 },
        { op: "read", label: "restarted" },
        trigger(true, 27_000),
        { op: "sleep", ms: 10_000 },
        trigger(true, 27_000),
        { op: "waitFold", session: "A1", count: 1, ms: 120_000 },
        ...end,
    ],
    // The harness's process is ended while the daemon's fold stands at the supplier.
    "kill-mid-fold": [
        ...upToFold(),
        { op: "control", extra: { hold: { [FOLD]: { ms: 60_000, times: 1 } } } },
        trigger(true),
        { op: "waitMeter", purpose: FOLD, outcome: "arrived", count: 1, ms: 60_000 },
        { op: "sleep", ms: 5_000 },
        { op: "close", session: "A1", how: "kill" },
        { op: "sleep", ms: 5_000 },
        { op: "read", label: "closed" },
        { op: "sleep", ms: 65_000 },
        { op: "read", label: "end" },
    ],
    // The daemon is asked to end (SIGTERM) while the fold stands at the supplier, and is started again a minute on.
    "stop-mid-fold": [
        ...upToFold(),
        { op: "control", extra: { stallMidStream: { [FOLD]: { ms: 60_000, times: 1 } } } },
        trigger(true),
        { op: "waitMeter", purpose: FOLD, outcome: "arrived", count: 1, ms: 60_000 },
        { op: "sleep", ms: 5_000 },
        { op: "terminateHost" },
        { op: "sleep", ms: 70_000 },
        { op: "restartHost" },
        { op: "sleep", ms: 3_000 },
        { op: "read", label: "restarted" },
    ],
    // Every fold answer is whole, states its usage and is of no use to the parser; a turn is typed every 20 s for 8 min.
    "garbled-answer": [
        ...upToFold(),
        { op: "control", extra: { garble: { [FOLD]: { times: 100_000 } } } },
        ...Array.from({ length: 24 }, () => [trigger(true, 27_000), { op: "sleep", ms: 20_000 }]).flat(),
        { op: "read", label: "end" },
    ],
    // `/eidnara-aug` is typed and its call is held at the supplier for 120 s: what ends it, and when.
    "aug-hold": [
        { op: "open", session: "A1", project: "A" },
        { op: "turn", session: "A1", text: "Standing rule 1: Keep every temporary file out of the repository.", stated: 3_000 },
        { op: "control", extra: { hold: { context_researcher: { ms: 120_000, times: 5 } } } },
        { op: "turn", session: "A1", text: "/eidnara-aug Which prefix do temporary files take here?", stated: 500, noWait: true },
        { op: "waitMeter", purpose: "context_researcher", outcome: "cut_by_caller_before_answer", count: 1, ms: 150_000 },
        { op: "sleep", ms: 30_000 },
        { op: "read", label: "end" },
    ],
    // The harness's own extraction is held at the supplier for ten minutes each time: what ends it, and how often it is sent again.
    "extraction-hold": [
        { op: "control", extra: { hold: { capture_extraction: { ms: 600_000, times: 1_000 } } } },
        { op: "open", session: "A1", project: "A" },
        { op: "turn", session: "A1", text: "Standing rule 1: Keep every temporary file out of the repository.", stated: 3_000 },
        { op: "sleep", ms: 420_000 },
        { op: "read", label: "end" },
    ],
    // Every fold request goes silent behind half its answer: how often one run of the daemon sends it.
    "stall-always": [
        ...upToFold(),
        { op: "control", extra: { stallMidStream: { [FOLD]: { ms: 1_500_000, times: 100 } } } },
        trigger(true),
        { op: "waitMeter", purpose: FOLD, outcome: "cut_by_caller_mid_stream", count: 3, ms: 720_000 },
        { op: "sleep", ms: 20_000 },
        { op: "read", label: "end" },
    ],
    // The fold stalls in its middle for longer than any deadline the daemon may hold: what ends it, and what follows.
    "stall-long": [
        ...upToFold(),
        { op: "control", extra: { stallMidStream: { [FOLD]: { ms: 1_500_000, times: 1 } } } },
        trigger(true),
        { op: "waitMeter", purpose: FOLD, outcome: "cut_by_caller_mid_stream", count: 1, ms: 1_200_000 },
        { op: "sleep", ms: 30_000 },
        { op: "read", label: "cut" },
        { op: "waitFold", session: "A1", count: 1, ms: 240_000 },
        ...end,
    ],
};
for (const [name, steps] of Object.entries(plans)) writeFileSync(join(dir, `${name}.json`), JSON.stringify(steps));
console.log(Object.keys(plans).join(" "));
