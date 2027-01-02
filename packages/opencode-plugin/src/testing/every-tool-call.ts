/**
 * Calls that reach each action of each tool that a plugin registers, for the test in each of the two that no tool of an
 * agent sends what only a person's own command may: `kernel.user.list` and `kernel.user.mark`.
 */

import { EIDNARA_MEMORY_ACTIONS } from "../tools/eidnara-memory/types";

const objectId = `mem_${"a".repeat(32)}`;
const other = `mem_${"b".repeat(32)}`;
const cited = { path: "src/a.ts", gitObjectId: "c".repeat(40) };
const MARKS = ["mark_stale", "explicit_reject", "quarantine"];

/** The memories that the calls name. */
export const NAMED_MEMORIES = [objectId, other];

const OF_MEMORY: Record<(typeof EIDNARA_MEMORY_ACTIONS)[number], readonly object[]> = {
    create: [{ category: "PROJECT_RULES", content: "A pier." }],
    get: [{ objectIds: [objectId] }],
    revise: [{ objectId, content: "A longer pier." }],
    archive: [{ objectId: other }, { objectIds: [other], reason: "It went." }],
    merge: [{ objectIds: [objectId, other], content: "One pier." }],
    // What an agent can write in the place of an event that the action takes, the person's marks among them.
    dispute: ["mark_disputed", "contradict", ...MARKS].map((event) => ({
        objectId,
        event,
        ...cited,
    })),
    candidates: [{ objectId }],
};

/** By the tool's name. A tool that is missing here fails the tests that go through it. */
export const EVERY_TOOL_CALL: Readonly<Record<string, readonly object[]>> = {
    eidnara_reduce: [{ drop: "1" }],
    eidnara_search: [{}, { sources: ["memory"] }, { sources: ["session"] }].map((of) => ({
        query: "pier",
        ...of,
    })),
    eidnara_note: [
        { action: "write", content: "Ask again." },
        { action: "read" },
        { action: "update", note_id: 1, content: "Ask twice." },
        { action: "dismiss", note_id: 1 },
    ],
    eidnara_memory: [
        ...EIDNARA_MEMORY_ACTIONS.flatMap((action) =>
            OF_MEMORY[action].map((args) => ({ action, ...args })),
        ),
        ...MARKS.map((action) => ({ action, objectId })),
    ],
    todowrite: [{ todos: [{ content: "Build it", status: "pending" }] }],
};
