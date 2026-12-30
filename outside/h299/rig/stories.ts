// The twelve stories of a name, of seat h299. A is `alice`, B is `bob`; a name of null is no `principal` in the user file.
// Each epoch: the user file is written, the daemon is stopped (so the harness starts it anew) unless `daemon: "keep"`,
// the harness is opened (a new session, the last one again, or the one left open), the acts are done, the harness is closed
// unless `keepOpen`, and the stores are scanned. Acts:
//   c:<mark>   a typed sentence "We always keep the zqwalk rule <mark> in mind." and the wait for its capture
//   w:<mark>   the same sentence typed where it is expected to wait (no wait for a capture)
//   n:<mark>   the agent writes "the zqwalk note <mark> stands" with eidnara_memory
//   say:<mark> a typed line that is no rule and holds the mark (history alone)
//   read       the readers: status, list, search for zqwalk, a direct read of every named row's id, the block
//   status     the status alone
//   mark:<mark> /eidnara-memory-mark mark_stale <id of the row that holds the mark> --yes
//   drop       /eidnara-memory-mark drop-waiting --yes
//   del        the session is deleted as its harness deletes it (OpenCode: the open one; Pi: the one before, then /eidnara-forget)
//   wait:<s>   seconds of nothing
export interface Epoch {
    tag: string;
    harness?: "pi" | "opencode";
    name?: string | null;
    who?: string | null;
    hold?: boolean;
    daemon?: "stop" | "keep" | "restart-under";
    session?: string;
    keepOpen?: boolean;
    copyRootTo?: string;
    root?: string;
    do: string[];
}
export interface Story {
    title: string;
    harnesses: Array<"pi" | "opencode" | "both">;
    epochs: Epoch[];
}
const A = "alice";
const B = "bob";
export const STORIES: Record<string, Story> = {
    s01: {
        title: "no name for a while, then a name",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, do: ["c:zq1c1", "n:zq1n1", "read"] },
            { tag: "e2", name: null, hold: true, do: ["w:zq1w2", "status"] },
            { tag: "e3", name: A, do: ["read", "c:zq1c3", "n:zq1n3", "read"] },
            { tag: "e4", name: A, do: ["read"] },
            { tag: "e5", name: null, do: ["status", "wait:10", "read"] },
        ],
    },
    s02: {
        title: "a name changed",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq2c1", "n:zq2n1", "read"] },
            { tag: "e2", name: A, hold: true, do: ["w:zq2w2", "status"] },
            { tag: "e3", name: B, do: ["read", "c:zq2c3", "read"] },
            { tag: "e4", name: B, do: ["read"] },
        ],
    },
    s03: {
        title: "a name taken out",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq3c1", "n:zq3n1", "read"] },
            { tag: "e2", name: A, hold: true, do: ["w:zq3w2", "status"] },
            { tag: "e3", name: null, do: ["read", "c:zq3c3", "read"] },
            { tag: "e4", name: null, do: ["read"] },
        ],
    },
    s04: {
        title: "a name taken out and set again",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq4c1", "read"] },
            { tag: "e2", name: A, hold: true, do: ["w:zq4w2", "status"] },
            { tag: "e3", name: null, do: ["read", "c:zq4c3", "read"] },
            { tag: "e4", name: A, do: ["read", "wait:8", "read"] },
            { tag: "e5", name: A, do: ["read"] },
        ],
    },
    s05: {
        title: "two harnesses of one person with two names (a token in the file, a value in each shell)",
        harnesses: ["both"],
        epochs: [
            { tag: "e1", harness: "pi", name: "{env:EIDNARA_WHO}", who: A, do: ["c:zq5c1", "n:zq5n1", "read"] },
            { tag: "e2", harness: "opencode", who: B, do: ["read", "c:zq5c2", "n:zq5n2", "read"] },
            { tag: "e3", harness: "pi", who: A, do: ["read"] },
            { tag: "e4", harness: "opencode", who: B, do: ["read"] },
        ],
    },
    s06: {
        title: "one harness has a value for the token, the other has none",
        harnesses: ["both"],
        epochs: [
            { tag: "e1", harness: "pi", name: "{env:EIDNARA_WHO}", who: A, do: ["c:zq6c1", "read"] },
            { tag: "e2", harness: "opencode", who: null, do: ["status", "c:zq6c2", "read"] },
            { tag: "e3", harness: "pi", who: null, do: ["status", "c:zq6c3", "read"] },
            { tag: "e4", harness: "pi", who: A, do: ["read"] },
        ],
    },
};
Object.assign(STORIES, {
    s07: {
        title: "a name set while the harness runs and a session is open (the daemon restarted under it), then the harness restarted",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, keepOpen: true, do: ["c:zq7c1", "read"] },
            { tag: "e2", name: A, daemon: "restart-under", session: "same", do: ["c:zq7c2", "read"] },
            { tag: "e3", name: A, session: "resume", do: ["read", "c:zq7c3", "read"] },
            { tag: "e4", name: A, session: "new", do: ["read", "c:zq7c4", "read"] },
        ],
    },
    s08: {
        title: "a name changed by one byte (alice, then alice with a space behind it)",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq8c1", "read"] },
            { tag: "e2", name: "alice ", do: ["read", "c:zq8c2", "read"] },
            { tag: "e3", name: A, do: ["read"] },
        ],
    },
    s09: {
        title: "a session of one name opened again under another",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq9c1", "n:zq9n1", "say:zq9h1", "read"] },
            { tag: "e2", name: B, session: "resume", do: ["read", "c:zq9c2", "read"] },
            { tag: "e3", name: B, session: "new", do: ["read"] },
            { tag: "e4", name: A, session: "new", do: ["read"] },
        ],
    },
    s10: {
        title: "a mark under another name",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq10c1", "n:zq10n1", "n:zq10n2", "read"] },
            { tag: "e2", name: B, do: ["mark:zq10c1", "mark:zq10n1", "read"] },
            { tag: "e3", name: A, do: ["read", "mark:zq10c1", "read"] },
            { tag: "e4", name: null, do: ["read"] },
            { tag: "e5", name: A, do: ["read"] },
        ],
    },
    s11: {
        title: "a drop of what waits, under another name",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, hold: true, do: ["say:zq11h0", "wait:12", "w:zq11w1", "status"] },
            { tag: "e2", name: B, hold: true, do: ["status", "drop", "status"] },
            { tag: "e3", name: A, hold: true, do: ["status", "drop", "status"] },
            { tag: "e4", name: B, session: "resume:e1", do: ["status", "c:zq11c4", "wait:6", "read"] },
            { tag: "e5", name: A, session: "resume:e1", do: ["status", "c:zq11c5", "wait:6", "read"] },
            { tag: "e6", name: A, session: "new", do: ["read"] },
        ],
    },
    s12: {
        title: "a session deleted under another name than it was written under",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq12c1", "say:zq12h1", "read"] },
            { tag: "e2", name: A, hold: true, session: "resume", do: ["w:zq12w2", "status"] },
            { tag: "e3", name: null, hold: true, session: "new", do: ["status", "del", "status"] },
            { tag: "e4", name: A, session: "new", do: ["status", "wait:8", "read"] },
        ],
    },
    s13: {
        title: "one person, two data roots, one name: a fresh root and a copy of the first",
        harnesses: ["pi"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq13c1", "n:zq13n1", "read"] },
            { tag: "e2", name: A, root: "fresh", do: ["read"] },
            { tag: "e3", name: A, root: "copy", do: ["read", "c:zq13c3", "read"] },
            { tag: "e4", name: A, do: ["read"] },
        ],
    },
    s14: {
        title: "a rule typed as the last thing before the harness closed, then a name",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq14h0", "wait:12", "c:zq14c1", "q:zq14q1"] },
            { tag: "e2", name: A, do: ["status", "wait:10", "read"] },
            { tag: "e3", name: A, do: ["read"] },
            { tag: "e4", name: null, do: ["status", "wait:10", "read"] },
        ],
    },
    s15: {
        title: "a name taken out while the harness runs and a session is open, then the harness restarted",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, keepOpen: true, do: ["c:zq15c1", "read"] },
            { tag: "e2", name: null, daemon: "restart-under", session: "same", do: ["c:zq15c2", "read"] },
            { tag: "e3", name: null, session: "resume", do: ["read", "c:zq15c3", "read"] },
            { tag: "e4", name: null, session: "new", do: ["read"] },
        ],
    },
    s16: {
        title: "a name set while the harness runs, then a new session inside the same process",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, keepOpen: true, do: ["c:zq16c1", "read"] },
            { tag: "e2", name: A, daemon: "keep", session: "same", do: ["newsession", "c:zq16c2", "read"] },
            { tag: "e3", name: A, session: "new", do: ["read"] },
        ],
    },
    s17: {
        title: "a name changed while the harness runs, then a new session inside the same process",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, keepOpen: true, do: ["c:zq17c1", "n:zq17n1", "read"] },
            { tag: "e2", name: B, daemon: "keep", session: "same", do: ["newsession", "read", "c:zq17c2", "read"] },
            { tag: "e3", name: B, session: "new", do: ["read"] },
        ],
    },
    s18: {
        title: "a session that has a block, opened again under another name, under none, and under its own",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq18c1", "n:zq18n1"] },
            { tag: "e2", name: A, do: ["say:zq18h2", "read"] },
            { tag: "e3", name: B, session: "resume:e2", do: ["read", "say:zq18h3", "read"] },
            { tag: "e4", name: null, session: "resume:e2", do: ["say:zq18h4", "read"] },
            { tag: "e5", name: A, session: "resume:e2", do: ["say:zq18h5", "read"] },
        ],
    },
    s19a: {
        title: "a rule typed last, the harness closed 0 s behind the answer, then a name",
        harnesses: ["opencode", "pi"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq19h0", "wait:12", "q:zq19q1"] },
            { tag: "e2", name: A, do: ["status", "wait:10", "read"] },
        ],
    },
    s19b: {
        title: "a rule typed last, the harness closed 1 s behind the answer, then a name",
        harnesses: ["opencode", "pi"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq19h0", "wait:12", "q:zq19q1", "wait:1"] },
            { tag: "e2", name: A, do: ["status", "wait:10", "read"] },
        ],
    },
    s19c: {
        title: "a rule typed last, the harness closed 2 s behind the answer, then a name",
        harnesses: ["opencode", "pi"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq19h0", "wait:12", "q:zq19q1", "wait:2"] },
            { tag: "e2", name: A, do: ["status", "wait:10", "read"] },
        ],
    },
    s19d: {
        title: "a rule typed last, the harness closed 4 s behind the answer, then a name",
        harnesses: ["opencode", "pi"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq19h0", "wait:12", "q:zq19q1", "wait:4"] },
            { tag: "e2", name: A, do: ["status", "wait:10", "read"] },
        ],
    },
    s19e: {
        title: "a rule typed last, the harness closed 8 s behind the answer, then a name",
        harnesses: ["opencode", "pi"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq19h0", "wait:12", "q:zq19q1", "wait:8"] },
            { tag: "e2", name: A, do: ["status", "wait:10", "read"] },
        ],
    },
    s20: {
        title: "the control: a session opened again in another folder, the name as it was",
        harnesses: ["pi"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq20c1", "read"] },
            { tag: "e2", name: A, session: "resume:e1", place: "other", do: ["status", "c:zq20c2", "status"] },
        ],
    },
    s21: {
        title: "a rule of before the name, corrected under the name",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, do: ["d:release:zq21d1", "read"] },
            { tag: "e2", name: A, do: ["read", "d:main:zq21d2", "read"] },
            { tag: "e3", name: A, do: ["read"] },
            { tag: "e4", name: null, do: ["read"] },
        ],
    },
    s22: {
        title: "the control: a rule and its correction, both under no name",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, do: ["d:release:zq22d1", "read"] },
            { tag: "e2", name: null, do: ["read", "d:main:zq22d2", "read"] },
            { tag: "e3", name: null, do: ["read"] },
        ],
    },
    s23: {
        title: "a rule of the name, corrected once the name was taken out",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["d:release:zq23d1", "read"] },
            { tag: "e2", name: null, do: ["read", "d:main:zq23d2", "read"] },
            { tag: "e3", name: A, do: ["read"] },
            { tag: "e4", name: null, do: ["read"] },
        ],
    },
    s24: {
        title: "the control: a rule and its correction, both under the name",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["d:release:zq24d1", "read"] },
            { tag: "e2", name: A, do: ["read", "d:main:zq24d2", "read"] },
            { tag: "e3", name: A, do: ["read"] },
        ],
    },
    s25: {
        title: "a rule of before the name, corrected under the name, and the old rule marked stale by hand",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq25h0", "wait:10", "d:release:zq25d1", "read"] },
            { tag: "e2", name: A, do: ["read", "d:main:zq25d2", "mark:zq25d1", "read"] },
            { tag: "e3", name: A, do: ["read"] },
            { tag: "e4", name: null, do: ["read"] },
        ],
    },
} as unknown as Record<string, Story>);
