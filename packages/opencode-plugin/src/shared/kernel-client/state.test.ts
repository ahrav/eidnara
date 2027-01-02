import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
    ALL_STATE_KEYS,
    CONFLICT_REASONS,
    guidanceFor,
    INVALID_REASONS,
    leavesCanonicalRows,
    MEMORY_STATE_GUIDANCE,
    type MemoryState,
    type StateKey,
    stateKey,
    UNAVAILABLE_REASONS,
} from "./state";
import { parseKernelState } from "./wire";

/**
 * `crates/daemon/tests/fixtures/daemon-states.fixture.json` is written by the
 * Rust test `daemon_states_fixture_matches_the_serialized_outcome_vocabulary`
 * from an exhaustive match over `KernelOutcome`, so a vocabulary change on
 * either side fails one of the two suites.
 */
const DAEMON_STATES = JSON.parse(
    readFileSync(
        join(
            import.meta.dir,
            "../../../../../crates/daemon/tests/fixtures/daemon-states.fixture.json",
        ),
        "utf8",
    ),
) as Record<string, unknown>[];

const CLIENT_ONLY_KEYS: StateKey[] = [
    "disabled",
    "cancelled",
    "unavailable:daemon_absent",
    "unavailable:daemon_unconfirmed",
    "unavailable:daemon_silent",
    "unavailable:deadline_passed",
    "unavailable:lane_full",
    "unavailable:outcome_unknown",
    "invalid:unrecognized_state",
];

describe("state vocabulary", () => {
    test("the daemon literal sets match state.rs exactly", () => {
        expect([...UNAVAILABLE_REASONS]).toEqual(
            DAEMON_STATES.filter((s) => s.kind === "unavailable").map((s) => s.reason),
        );
        expect([...CONFLICT_REASONS]).toEqual(
            DAEMON_STATES.filter((s) => s.kind === "conflict").map((s) => s.reason),
        );
        expect([...INVALID_REASONS]).toEqual(
            DAEMON_STATES.filter((s) => s.kind === "invalid").map((s) => s.reason),
        );
    });

    test("every daemon-shaped state round-trips through the parser", () => {
        for (const raw of DAEMON_STATES) {
            const parsed = parseKernelState(raw);
            expect(parsed).toEqual(raw as MemoryState);
            expect(ALL_STATE_KEYS).toContain(stateKey(parsed));
        }
    });

    test("the guidance map covers exactly the daemon states plus the client-only members", () => {
        const expected = new Set<string>([
            ...DAEMON_STATES.map((raw) => stateKey(parseKernelState(raw))),
            ...CLIENT_ONLY_KEYS,
        ]);
        expect(new Set(ALL_STATE_KEYS)).toEqual(expected);
    });

    test("admission_policy names both of its causes, the log and the end of retries", () => {
        expect(MEMORY_STATE_GUIDANCE["invalid:admission_policy"].tool).toBe(
            "Admission policy rejected the request and this delivery wrote nothing: either the policy refuses this content, or the daemon reads memory as off for this session (memory.enabled is false, or it could not read a configuration file whole; its log names the file, or the operator archived it), and then no retry can succeed, or none before the operator's restore.",
        );
    });

    test("a refused write has the words of before, and other ones where the list holds to the session's end", () => {
        const refused = { kind: "invalid", reason: "unsupported_retention" } as const;
        // The first are the words of the release before the scope, each byte: a person who never set it is told no other.
        expect(guidanceFor(refused).tool).toBe(
            "Nothing was written, because this request holds the result of a tool whose results the user's configuration keeps out of Eidnara; answer first, then make the write in a later turn and leave out everything that this result told you.",
        );
        expect(guidanceFor({ ...refused, toTheEnd: true }).tool).toBe(
            "Nothing was written. The user's configuration keeps the result of a tool that this session called out of Eidnara, and a memory or a note could repeat it. Answer first, then try the write once in a later turn, without anything that the result told you. If that is refused as well, do not try again unless the user asks for it: the refusal can hold for the rest of the session.",
        );
    });

    test("a path that this client does not know is no reason to lose the refusal", () => {
        const refused = { kind: "invalid", reason: "unsupported_retention" } as const;
        expect(parseKernelState({ ...refused, path: "another_write" })).toEqual(refused);
        const missing = { kind: "invalid", reason: "not_found" } as const;
        expect(parseKernelState({ ...missing, path: "memory_write" })).toEqual(missing);
    });

    test("unavailable and lag guidance never tells the caller to retry, but where the call found no place to wait", () => {
        for (const key of ALL_STATE_KEYS) {
            if (!key.startsWith("unavailable") && key !== "stale" && key !== "abstained") continue;
            const text = MEMORY_STATE_GUIDANCE[key].tool.toLowerCase();
            expect(text).not.toContain("retry");
            expect([key, text.includes("send this call again")]).toEqual([
                key,
                key === "unavailable:lane_full",
            ]);
        }
    });
});

describe("leavesCanonicalRows", () => {
    test("names a lagging consumer and an unjudged read, as a state and as its key", () => {
        expect(ALL_STATE_KEYS.filter((key) => leavesCanonicalRows(key))).toEqual([
            "stale",
            "unavailable:no_required_consumer",
        ]);
        expect(
            leavesCanonicalRows({ kind: "stale", lag_positions: 1, oldest_unconsumed_age_ms: 2 }),
        ).toBe(true);
        expect(leavesCanonicalRows({ kind: "unavailable", reason: "no_required_consumer" })).toBe(
            true,
        );
        expect(leavesCanonicalRows({ kind: "unavailable", reason: "store_busy" })).toBe(false);
        expect(leavesCanonicalRows({ kind: "available" })).toBe(false);
    });
});
