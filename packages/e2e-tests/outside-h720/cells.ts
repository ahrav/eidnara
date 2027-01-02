/**
 * Outside seat h720: the cells. A cell is one conversation: eighty stored messages whose answers say that the window is
 * nearly full, Eidnara's fold of messages 1 to 56 (chosen by the pass of prompt 81, written by the summarizer, put into
 * the request of prompt 83, written into Pi's file as a compaction row at that turn's end, named as the boundary by the
 * pass of prompt 85), and the person's act at one of four moments.
 */
import type { Step } from "./child-pi";

export interface Cell {
    name: string;
    /** What the stored answers say of the window; 172,000 of 200,000 where unset. */
    stored?: number;
    otherWindow?: number;
    /** Eidnara's edit is the cut of a tool's output that the agent asked for, in a session with the tools `read` and `eidnara_reduce`. */
    cut?: boolean;
    /** The cut under the shipped settings: the twenty newest tagged texts are kept, and a rewrite comes with a summary. */
    shipped?: boolean;
    steps: Step[];
}

const FULL = 172_000;
const T = (n: number, input = 20_000, answer?: Step["answer"]): Step => ({
    op: "turn",
    n,
    input,
    ...(answer ? { answer } : {}),
});
const settle: Step = { op: "settle" };
const reopen: Step = { op: "reopen" };

/** The person's acts. `last` is the number of her newest prompt at the act's moment. */
const ACTS: Record<string, (last: number) => { steps: Step[]; moves: boolean }> = {
    // `/tree` back to a prompt inside the messages that the fold takes, and a new prompt in its place.
    "tree-deep": () => ({ steps: [{ op: "tree", n: 41 }], moves: true }),
    // `/tree` back to her newest prompt.
    "tree-last": (last) => ({ steps: [{ op: "tree", n: last }], moves: true }),
    // `/fork` at her newest prompt: a new session with what stood ahead of it.
    fork: (last) => ({ steps: [{ op: "fork", n: last }], moves: true }),
    compact: () => ({ steps: [{ op: "compact" }], moves: false }),
    "compact-words": () => ({ steps: [{ op: "compact", words: "Keep the file names." }], moves: false }),
    // A prompt whose answer she stops with Escape.
    abort: () => ({ steps: [T(301, FULL, "abort")], moves: false }),
    // A prompt whose first answer is the provider's error, which Pi sends again.
    retry: () => ({ steps: [T(301, FULL, "error")], moves: false }),
    model: () => ({ steps: [{ op: "model" }], moves: false }),
    // The same session file in a second terminal: one turn there, while the first Pi stays open.
    second: () => ({ steps: [{ op: "second", steps: [T(401, FULL)] }], moves: false }),
};

/** The turns behind the act: her numbers go on from 201 where the act took messages back, so that no number is told twice. */
function rest(from: number, moves: boolean, inputs: number[]): { steps: Step[]; next: number } {
    let n = moves ? 201 : from;
    const steps = inputs.map((input) => {
        const step = T(n, input);
        n += 2;
        return step;
    });
    return { steps, next: n };
}

function cell(moment: "M1" | "M2" | "M3" | "M4", act: string): Cell {
    const name = `${moment}-${act}`;
    if (moment === "M1") {
        const isTurn = act === "abort" || act === "retry";
        const a = ACTS[act]?.(79) as { steps: Step[]; moves: boolean };
        // A turn of hers ahead of the choice must not be the pass that chooses: the stored answers then say that the window is empty.
        const lead: Step[] = isTurn ? [...a.steps.map((step) => ({ ...step, input: 20_000 })), T(303, FULL)] : a.steps;
        const after = rest(81, a.moves, [FULL, 20_000, 20_000, 20_000]);
        const [t1, t2, t3, t4] = after.steps as [Step, Step, Step, Step];
        return {
            name,
            ...(isTurn ? { stored: 20_000 } : {}),
            steps: [...lead, t1, settle, t2, settle, t3, t4, reopen, T(after.next)],
        };
    }
    if (moment === "M2") {
        const a = ACTS[act]?.(81) as { steps: Step[]; moves: boolean };
        const after = rest(83, a.moves, [FULL, 20_000, 20_000]);
        const [t1, t2, t3] = after.steps as [Step, Step, Step];
        return {
            name,
            steps: [
                { op: "block" },
                T(81, FULL),
                { op: "blocked" },
                ...a.steps,
                t1,
                { op: "release" },
                settle,
                t2,
                settle,
                t3,
                reopen,
                T(after.next),
            ],
        };
    }
    if (moment === "M3") {
        const a = ACTS[act]?.(83) as { steps: Step[]; moves: boolean };
        const after = rest(85, a.moves, [20_000, 20_000]);
        return {
            name,
            steps: [T(81, FULL), settle, T(83), settle, ...a.steps, ...after.steps, reopen, T(after.next)],
        };
    }
    const a = ACTS[act]?.(85) as { steps: Step[]; moves: boolean };
    const after = rest(87, a.moves, [20_000, 20_000]);
    return {
        name,
        steps: [T(81, FULL), settle, T(83), settle, T(85), settle, ...a.steps, ...after.steps, reopen, T(after.next)],
    };
}

const MOMENTS = ["M1", "M2", "M3", "M4"] as const;
const matrix: Cell[] = Object.keys(ACTS).flatMap((act) => MOMENTS.map((moment) => cell(moment, act)));

/** The cells in which a process is killed between the two acts, and those in which her act falls inside the turn that applies the fold. */
const cuts: Cell[] = [
    { name: "base", steps: [T(81, FULL), settle, T(83), settle, T(85), T(87), reopen, T(89)] },
    // Escape in the very turn whose request first shows the fold: applied to the request, no row in the file.
    { name: "M3a-abort-in-applying-turn", steps: [T(81, FULL), settle, T(83, 20_000, "abort"), settle, T(85), T(87), reopen, T(89)] },
    { name: "M3a-retry-in-applying-turn", steps: [T(81, FULL), settle, T(83, 20_000, "error"), settle, T(85), T(87), reopen, T(89)] },
    // Pi is killed while the model answers the request that first shows the fold; she starts Pi again and steps back.
    { name: "K1-kill-pi-in-applying-turn-then-tree-deep", steps: [T(81, FULL), settle, T(83, 20_000, "kill"), { op: "tree", n: 41 }, T(201), T(203), reopen, T(205)] },
    { name: "K1-kill-pi-in-applying-turn-then-tree-last", steps: [T(81, FULL), settle, T(83, 20_000, "kill"), { op: "tree", n: 83 }, T(201), T(203), reopen, T(205)] },
    { name: "K1-kill-pi-in-applying-turn-then-compact", steps: [T(81, FULL), settle, T(83, 20_000, "kill"), { op: "compact" }, T(85), T(87), reopen, T(89)] },
    { name: "K1-kill-pi-in-applying-turn-then-go-on", steps: [T(81, FULL), settle, T(83, 20_000, "kill"), T(85), T(87), reopen, T(89)] },
    // Pi is killed as the compaction row of the eviction is written; she starts Pi again and acts.
    { name: "K2-kill-pi-at-eviction-then-tree-deep", steps: [T(81, FULL), settle, { op: "killAt", at: "session_compact" }, T(83), { op: "tree", n: 41 }, T(201), T(203), reopen, T(205)] },
    { name: "K2-kill-pi-at-eviction-then-tree-last", steps: [T(81, FULL), settle, { op: "killAt", at: "session_compact" }, T(83), { op: "tree", n: 83 }, T(201), T(203), reopen, T(205)] },
    { name: "K2-kill-pi-at-eviction-then-go-on", steps: [T(81, FULL), settle, { op: "killAt", at: "session_compact" }, T(83), T(85), T(87), reopen, T(89)] },
    { name: "K2-kill-pi-before-eviction-row-then-tree-last", steps: [T(81, FULL), settle, { op: "killAt", at: "session_before_compact" }, T(83), { op: "tree", n: 83 }, T(201), T(203), reopen, T(205)] },
    // Pi is killed while the summarizer runs; she starts Pi again, steps back and goes on; then the summary arrives.
    { name: "K3-kill-pi-under-way-then-tree-deep", steps: [{ op: "block" }, T(81, FULL), { op: "blocked" }, { op: "kill" }, { op: "tree", n: 41 }, T(201, FULL), { op: "release" }, settle, T(203), settle, T(205), reopen, T(207)] },
    // The daemon is started anew between the applied fold and her act.
    { name: "K4-restart-daemon-then-tree-deep", steps: [T(81, FULL), settle, T(83), settle, { op: "daemon", act: "restart" }, { op: "tree", n: 41 }, T(201), T(203), reopen, T(205)] },
    { name: "K4-restart-daemon-then-tree-last", steps: [T(81, FULL), settle, T(83), settle, { op: "daemon", act: "restart" }, { op: "tree", n: 83 }, T(201), T(203), reopen, T(205)] },
    { name: "K4-restart-daemon-then-compact", steps: [T(81, FULL), settle, T(83), settle, { op: "daemon", act: "restart" }, { op: "compact" }, T(85), T(87), reopen, T(89)] },
    // The daemon is started anew while the summarizer runs and she steps back.
    { name: "K5-restart-daemon-under-way-then-tree-deep", steps: [{ op: "block" }, T(81, FULL), { op: "blocked" }, { op: "daemon", act: "restart" }, { op: "tree", n: 41 }, T(201, FULL), settle, T(203), settle, T(205), reopen, T(207)] },
    // Her own /compact is under way as Pi is killed.
    { name: "K6-kill-pi-in-her-compact-after-fold", steps: [T(81, FULL), settle, T(83), settle, { op: "killAt", at: "session_before_compact" }, { op: "compact" }, T(85), T(87), reopen, T(89)] },
    // Two steps back in a row, the second while the summary of the first branch is still being written.
    { name: "M2-tree-deep-long", steps: [{ op: "block" }, T(81, FULL), { op: "blocked" }, { op: "tree", n: 41 }, ...Array.from({ length: 9 }, (_, k) => T(201 + 2 * k, FULL)), { op: "release" }, settle, T(219), settle, T(221), reopen, T(223)] },
    // The second terminal is killed in the middle of its turn.
    { name: "K7-second-terminal-killed-mid-turn-after-fold", steps: [T(81, FULL), settle, T(83), settle, { op: "second", steps: [T(401, FULL, "kill")] }, T(85), T(87), reopen, T(89)] },
    // Pi is killed as the daemon's answer to the pass that applies the fold arrives: the daemon has rendered it, no request went out, no row is written.
    { name: "K8-kill-pi-at-applying-pass-then-go-on", steps: [T(81, FULL), settle, { op: "killAt", at: "pass" }, T(83), T(85), T(87), reopen, T(89)] },
    { name: "K8-kill-pi-at-applying-pass-then-tree-deep", steps: [T(81, FULL), settle, { op: "killAt", at: "pass" }, T(83), { op: "tree", n: 41 }, T(201), T(203), reopen, T(205)] },
    { name: "K8-kill-pi-at-applying-pass-then-tree-last", steps: [T(81, FULL), settle, { op: "killAt", at: "pass" }, T(83), { op: "tree", n: 83 }, T(201), T(203), reopen, T(205)] },
    { name: "K8-kill-pi-at-applying-pass-then-compact", steps: [T(81, FULL), settle, { op: "killAt", at: "pass" }, T(83), { op: "compact" }, T(85), T(87), reopen, T(89)] },
    // Escape while the pass is on its way to the daemon, and as its answer arrives.
    { name: "E1-escape-while-applying-pass-is-sent", steps: [T(81, FULL), settle, { op: "abortAt", at: "pass-sent" }, T(83), settle, T(85), T(87), reopen, T(89)] },
    { name: "E2-escape-as-applying-pass-is-answered", steps: [T(81, FULL), settle, { op: "abortAt", at: "pass-answered" }, T(83), settle, T(85), T(87), reopen, T(89)] },
    { name: "E3-escape-while-choosing-pass-is-sent", steps: [{ op: "abortAt", at: "pass-sent" }, T(81, FULL), settle, T(83, FULL), settle, T(85), T(87), reopen, T(89)] },
    { name: "E4-escape-as-choosing-pass-is-answered", steps: [{ op: "abortAt", at: "pass-answered" }, T(81, FULL), settle, T(83, FULL), settle, T(85), T(87), reopen, T(89)] },
    // The second terminal stands at an earlier point of the session and works there.
    { name: "S1-second-at-earlier-point-after-fold", steps: [T(81, FULL), settle, T(83), settle, { op: "second", steps: [{ op: "tree", n: 41 }, T(401, FULL), settle, T(403)] }, T(85), settle, T(87), reopen, T(89)] },
    { name: "S1-second-at-earlier-point-under-way", steps: [{ op: "block" }, T(81, FULL), { op: "blocked" }, { op: "second", steps: [{ op: "tree", n: 41 }, T(401, FULL)] }, T(83, FULL), { op: "release" }, settle, T(85), settle, T(87), reopen, T(89)] },
    // Both terminals send their next prompt in the same moment, as the fold is about to be applied.
    { name: "S2-two-terminals-at-once-as-fold-applies", steps: [T(81, FULL), settle, { op: "second", detach: true, steps: [T(401)] }, T(83), { op: "join" }, settle, T(85), T(87), reopen, T(89)] },
    { name: "S2-two-terminals-at-once-as-fold-is-chosen", steps: [{ op: "second", detach: true, steps: [T(401, FULL)] }, T(81, FULL), { op: "join" }, settle, T(83), settle, T(85), T(87), reopen, T(89)] },
    // The two terminals take turns, each at its own branch: the first at the tip, the second behind prompt 41.
    {
        name: "S3-two-terminals-take-turns",
        steps: [
            T(81, FULL), settle, T(83), settle,
            { op: "second", steps: [{ op: "tree", n: 41 }, T(401, FULL), settle, T(403), settle] },
            T(85, FULL), settle, T(87), settle,
            { op: "second", steps: [{ op: "tree", n: 404 }, T(405, FULL), settle, T(407), settle] },
            T(89, FULL), settle, T(91), settle, reopen, T(93),
        ],
    },
    // She steps back, works there until a summary of that branch stands, and returns to where she was.
    { name: "R1-tree-deep-then-return-to-answer-84", steps: [T(81, FULL), settle, T(83), settle, { op: "tree", n: 41 }, T(201, FULL), settle, T(203), settle, { op: "tree", n: 84 }, T(301), settle, T(303), reopen, T(305)] },
    { name: "R2-tree-deep-then-return-to-row", steps: [T(81, FULL), settle, T(83), settle, { op: "tree", n: 41 }, T(201, FULL), settle, T(203), settle, { op: "tree", row: 0 }, T(301), settle, T(303), reopen, T(305)] },
    { name: "R3-return-to-answer-84-while-summary-of-the-other-branch-under-way", steps: [T(81, FULL), settle, T(83), settle, { op: "tree", n: 41 }, { op: "block" }, T(201, FULL), { op: "blocked" }, { op: "tree", n: 84 }, T(301, FULL), { op: "release" }, settle, T(303), settle, T(305), reopen, T(307)] },
    { name: "R4-return-to-row-while-summary-of-the-other-branch-under-way", steps: [T(81, FULL), settle, T(83), settle, { op: "tree", n: 41 }, { op: "block" }, T(201, FULL), { op: "blocked" }, { op: "tree", row: 0 }, T(301, FULL), { op: "release" }, settle, T(303), settle, T(305), reopen, T(307)] },
    // The same with a long stay on the other branch, so that its places 41 to 56 hold other messages than the first branch's.

    { name: "R5-long-stay-then-return-to-row-while-summary-under-way", steps: [T(81, FULL), settle, T(83), settle, { op: "tree", n: 41 }, ...Array.from({ length: 9 }, (_, k) => T(201 + 2 * k, 20_000)), { op: "block" }, T(219, FULL), T(221, FULL), { op: "blocked" }, { op: "tree", row: 0 }, T(301, FULL), { op: "release" }, settle, T(303), settle, T(305), reopen, T(307)] },
    // Her act falls while Pi writes the row of Eidnara's eviction (between Pi's `session_before_compact` and its commit).
    { name: "D1-prompt-while-the-eviction-compacts", steps: [T(81, FULL), settle, { op: "during", at: "session_before_compact", act: "prompt", n: 85 }, T(83), { op: "pending" }, T(87), T(89), reopen, T(91)] },
    { name: "D2-tree-deep-while-the-eviction-compacts", steps: [T(81, FULL), settle, { op: "during", at: "session_before_compact", act: "tree", n: 41 }, T(83), { op: "pending" }, T(201), T(203), reopen, T(205)] },
    { name: "D3-escape-while-the-eviction-compacts", steps: [T(81, FULL), settle, { op: "during", at: "session_before_compact", act: "escape" }, T(83), { op: "pending" }, T(85), T(87), reopen, T(89)] },
    { name: "D4-model-while-the-eviction-compacts", steps: [T(81, FULL), settle, { op: "during", at: "session_before_compact", act: "model" }, T(83), { op: "pending" }, T(85), T(87), reopen, T(89)] },
    { name: "D5-compact-while-the-eviction-compacts", steps: [T(81, FULL), settle, { op: "during", at: "session_before_compact", act: "compact" }, T(83), { op: "pending" }, T(85), T(87), reopen, T(89)] },
    // A program that drives Pi sends the next prompt the moment the turn has ended, with no pause for the eviction.
    { name: "D6-prompts-with-no-pause-behind-the-applying-turn", steps: [T(81, FULL), settle, { ...T(83), ms: 0 }, { ...T(85), ms: 0 }, { ...T(87), ms: 0 }, T(89), reopen, T(91)] },
    // The same, 20 ms behind the turn's end: inside the eviction's compaction.
    { name: "D7-prompt-20-ms-behind-the-applying-turn", steps: [T(81, FULL), settle, { ...T(83), ms: 20 }, { ...T(85), ms: 20 }, T(87), T(89), reopen, T(91)] },
    // `/tree` with Pi's own summary of the branch that she leaves, at three moments.
    { name: "B1-tree-deep-with-pis-branch-summary-under-way", steps: [{ op: "block" }, T(81, FULL), { op: "blocked" }, { op: "tree", n: 41, summarize: true }, T(201, FULL), { op: "release" }, settle, T(203), settle, T(205), reopen, T(207)] },
    { name: "B2-tree-deep-with-pis-branch-summary-after-fold", steps: [T(81, FULL), settle, T(83), settle, { op: "tree", n: 41, summarize: true }, T(201), T(203), reopen, T(205)] },
    { name: "B3-tree-last-with-pis-branch-summary-behind-confirmation", steps: [T(81, FULL), settle, T(83), settle, T(85), settle, { op: "tree", n: 85, summarize: true }, T(201), T(203), reopen, T(205)] },
    // For the clock alone: twenty quiet turns behind a fold, and the same with a step back and a return between.
    { name: "Z-timing-plain", steps: [T(81, FULL), settle, T(83), settle, ...Array.from({ length: 20 }, (_, k) => T(85 + 2 * k))] },
    { name: "Z-timing-back-and-return", steps: [T(81, FULL), settle, T(83), settle, { op: "tree", n: 41 }, T(201), T(203), { op: "tree", n: 84 }, ...Array.from({ length: 18 }, (_, k) => T(301 + 2 * k))] },
];

/**
 * The cells of the cut. The stored answers say that the window is empty, so no fold stands in the way. In turn 81 the
 * model reads a marked file; in turn 83 it asks for the cut of that output; turn 85 and 87 follow.
 */
const READ: Step = { op: "read-turn", n: 81 };
const ASK: Step = { op: "reduce-turn", n: 83 };
const cutCell = (name: string, steps: Step[]): Cell => ({ name: `C-${name}`, stored: 20_000, cut: true, steps });
const CUT_ACTS: Record<string, { steps: Step[]; moves: boolean }> = {
    // Back to the prompt in which the model read the file: the output and the request for its cut are both taken back.
    "tree-to-the-read": { steps: [{ op: "tree", n: 81 }], moves: true },
    // Back to the prompt in which the model asked for the cut: the request is taken back, the output stays.
    "tree-to-the-ask": { steps: [{ op: "tree", n: 83 }], moves: true },
    "fork-at-the-ask": { steps: [{ op: "fork", n: 83 }], moves: true },
    compact: { steps: [{ op: "compact" }], moves: false },
    abort: { steps: [T(301, 20_000, "abort")], moves: false },
    model: { steps: [{ op: "model" }], moves: false },
    second: { steps: [{ op: "second", steps: [T(401)] }], moves: false },
    "second-at-the-read": { steps: [{ op: "second", steps: [{ op: "tree", n: 81 }, T(401), T(403)] }], moves: false },
};
const cutCells: Cell[] = [
    cutCell("base", [READ, ASK, T(85), T(87), reopen, T(89)]),
    // Escape, and a kill of Pi, behind the tool's answer to the request for the cut and ahead of the model's next word.
    cutCell("escape-behind-the-ask", [READ, { ...ASK, answer: "abort" }, T(85), T(87), reopen, T(89)]),
    cutCell("kill-pi-behind-the-ask", [READ, { ...ASK, answer: "kill" }, T(85), T(87), reopen, T(89)]),
    cutCell("kill-pi-behind-the-ask-then-tree-to-the-ask", [READ, { ...ASK, answer: "kill" }, { op: "tree", n: 83 }, T(201), T(203), reopen, T(205)]),
    cutCell("restart-daemon-behind-the-ask-then-tree-to-the-ask", [READ, ASK, { op: "daemon", act: "restart" }, { op: "tree", n: 83 }, T(201), T(203), reopen, T(205)]),
    // She steps back ahead of the read, works there, and returns to where she was: her branch holds the read and the request again.
    cutCell("tree-to-the-read-then-return", [READ, ASK, T(85), { op: "tree", n: 81 }, T(201), T(203), { op: "tree", n: 86 }, T(301), T(303), reopen, T(305)]),
    // She steps back to a prompt behind the request: her new branch holds the read and the request.
    cutCell("tree-behind-the-ask", [READ, ASK, T(85), T(87), { op: "tree", n: 87 }, T(201), T(203), reopen, T(205)]),
    // Behind the return the model asks for the same cut once more.
    cutCell("tree-to-the-read-then-return-then-ask-again", [READ, ASK, T(85), { op: "tree", n: 81 }, T(201), T(203), { op: "tree", n: 86 }, T(301), { op: "reduce-turn", n: 303 }, T(305), reopen, T(307)]),
    // She goes ahead of the read and back without a prompt in between.
    cutCell("tree-to-the-read-and-back-with-no-prompt", [READ, ASK, T(85), { op: "tree", n: 81 }, { op: "tree", n: 86 }, T(301), T(303), reopen, T(305)]),
    ...Object.entries(CUT_ACTS).flatMap(([act, { steps, moves }]) => {
        const go = (from: number, count: number): Step[] => Array.from({ length: count }, (_, k) => T((moves ? 201 : from) + 2 * k));
        return [
            // Ahead of the request for the cut (for a step back or a fork this is a turn that has no ask to go back to, so it is left out).
            ...(act.includes("the-ask") ? [] : [cutCell(`before-the-ask-${act}`, [READ, ...steps, ...(moves ? [T(201), T(203)] : [ASK, T(85), T(87)]), reopen, T(moves ? 205 : 89)])]),
            // Behind the request and ahead of the first request that shows the cut.
            cutCell(`asked-${act}`, [READ, ASK, ...steps, ...go(85, 2), reopen, T(moves ? 205 : 89)]),
            // Behind the first request that shows the cut.
            cutCell(`applied-${act}`, [READ, ASK, T(85), ...steps, ...go(87, 2), reopen, T(moves ? 205 : 91)]),
            // One turn later.
            cutCell(`confirmed-${act}`, [READ, ASK, T(85), T(87), ...steps, ...go(89, 2), reopen, T(moves ? 205 : 93)]),
        ];
    }),
];

/**
 * The cut under the shipped settings. The model reads the marked file and asks for the cut; twelve quiet turns make
 * the output older than the twenty newest tagged texts; then an answer says that the window is nearly full, a
 * summary is made, and with it the rewrite in which a marked output leaves.
 */
const quietTurns = (from: number, count: number): Step[] => Array.from({ length: count }, (_, k) => T(from + 2 * k));
const shippedLead: Step[] = [READ, ASK, ...quietTurns(85, 12), T(109, FULL), settle, T(111), settle, T(113), settle];
const shippedCells: Cell[] = [
    { name: "CS-base", stored: 20_000, cut: true, shipped: true, steps: [...shippedLead, T(115), T(117), reopen, T(119)] },
    { name: "CS-tree-to-the-read-then-return", stored: 20_000, cut: true, shipped: true, steps: [...shippedLead, { op: "tree", n: 81 }, T(201), T(203), { op: "tree", n: 114 }, T(301, FULL), settle, T(303), settle, T(305), T(307), reopen, T(309)] },
    { name: "CS-second-at-the-read", stored: 20_000, cut: true, shipped: true, steps: [...shippedLead, { op: "second", steps: [{ op: "tree", n: 81 }, T(401), T(403)] }, T(301, FULL), settle, T(303), settle, T(305), T(307), reopen, T(309)] },
    // The same with a step back ahead of the summary's end, so that no summary survives on the other branch.
    { name: "CS-tree-deep-then-return", stored: 20_000, cut: true, shipped: true, steps: [...shippedLead, { op: "tree", n: 41 }, T(201), T(203), { op: "tree", n: 114 }, T(301, FULL), settle, T(303), settle, T(305), T(307), reopen, T(309)] },
    { name: "CS-second-deep", stored: 20_000, cut: true, shipped: true, steps: [...shippedLead, { op: "second", steps: [{ op: "tree", n: 41 }, T(401), T(403)] }, T(301, FULL), settle, T(303), settle, T(305), T(307), reopen, T(309)] },
];

// For the clock alone: twenty quiet turns behind a cut, with the agent's request for it in every window.
const clockCells: Cell[] = [
    { name: "Z-timing-cut", stored: 20_000, cut: true, steps: [READ, ASK, ...quietTurns(85, 20)] },
];

export const CELLS: Cell[] = [...cuts, ...matrix, ...cutCells, ...shippedCells, ...clockCells];
