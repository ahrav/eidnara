import { describe, expect, it } from "bun:test";
import { EXCLUDE_SESSION_RECORDS } from "./log-records";
import { logContent, logSection } from "./report-log";

const LOG = { exists: true, sizeKb: 3 };
const fact = (time: string, kind: string, fields: object, session?: string) =>
    `[2026-12-25T${time}:00.000Z] ${session === undefined ? "" : `[eidnara][${session}] `}fact ${kind} ${JSON.stringify(fields)}`;
const free = (time: string, session: string) =>
    `[2026-12-25T${time}:30.000Z] [eidnara][${session}] a line about /home/acme`;

const LINES = [
    fact("13:58", "start_refused", { reason: "harness_unavailable" }),
    fact("14:02", "pass", { decision: "HARD", applied: true, elapsed_ms: 812 }, "one"),
    free("14:02", "one"),
    fact("14:03", "pass", { decision: "SOFT+", applied: true, elapsed_ms: 30 }, "two"),
    free("14:03", "two"),
    fact("14:05", "pass", { decision: "SOFT+", applied: true, elapsed_ms: 41 }, "one"),
    fact("14:09", "error", { class: "HostCallError", code: "deadline_expired" }, "one"),
    fact("14:11", "pass", { decision: "SOFT+", applied: true, elapsed_ms: 22 }, "one"),
];

const told = (session: string | null): string[] => {
    const isOfReport = session === null ? null : (tag: string) => tag === session;
    const ofReport = LINES.filter((line) => {
        const tag = /\[eidnara\]\[([^\]]+)\]/.exec(line)?.[1];
        return session === null || tag === session;
    });
    return [...logSection(LOG, logContent(LINES, ofReport, isOfReport)).lines];
};

describe("logSection", () => {
    it("says that it read no further where the log is longer, and that it found no line of its one session", () => {
        // A report that says neither reads as one of a session that wrote nothing.
        const absent = (tag: string) => tag === "three";
        const short = [...logSection(LOG, logContent(LINES, [], absent, true)).lines];
        expect(short.slice(0, 5)).toEqual([
            "- a file of 3 KB",
            "- lines read from its end: 8",
            "- older lines stand ahead of these in the log and were not read",
            "- 0 lines of free text, as each line of an earlier version is, are not in this report",
            "- no line of the session of this report stands among those that were read",
        ]);
        // Neither line where the whole log was read and the session has a line in it, nor in a report on all sessions.
        for (const lines of [told("two"), told(null)]) {
            expect(lines).not.toContain(short[2]);
            expect(lines).not.toContain(short[4]);
        }
        // A report that leaves every session out has no session of its own to miss.
        const none = (tag: string) => tag === EXCLUDE_SESSION_RECORDS;
        expect([...logSection(LOG, logContent(LINES, [], none)).lines]).not.toContain(short[4]);
    });

    it("tells the facts by kind, and the newest in their order with a number for each session", () => {
        expect(told(null)).toEqual([
            "- a file of 3 KB",
            "- lines read from its end: 8",
            "- 2 lines of free text, as each line of an earlier version is, are not in this report",
            "",
            "What stands in it, by kind, in UTC:",
            "- start_refused, reason harness_unavailable: once, 2026-12-25 13:58",
            "- pass, decision HARD, applied true: once, 2026-12-25 14:02, elapsed_ms 812 at most",
            "- error, class HostCallError, code deadline_expired: once, 2026-12-25 14:09",
            "- pass, decision SOFT+, applied true: 3 times, 2026-12-25 14:03 to 2026-12-25 14:11, elapsed_ms 41 at most",
            "",
            "The last 6 of these in their order:",
            "- 2026-12-25 13:58: start_refused, reason harness_unavailable",
            "- 2026-12-25 14:02, session 1: pass, decision HARD, applied true, elapsed_ms 812",
            "- 2026-12-25 14:03, session 2: pass, decision SOFT+, applied true, elapsed_ms 30",
            "- 2026-12-25 14:05, session 1: pass, decision SOFT+, applied true, elapsed_ms 41",
            "- 2026-12-25 14:09, session 1: error, class HostCallError, code deadline_expired",
            "- 2026-12-25 14:11, session 1: pass, decision SOFT+, applied true, elapsed_ms 22",
        ]);
    });

    it("tells of one session, and of the whole process, and of no other session", () => {
        const lines = told("two");
        expect(lines.slice(-2)).toEqual([
            "- 2026-12-25 13:58: start_refused, reason harness_unavailable",
            "- 2026-12-25 14:03, session 1: pass, decision SOFT+, applied true, elapsed_ms 30",
        ]);
        expect(lines).toContain(
            "- 1 lines of free text, as each line of an earlier version is, are not in this report",
        );
        expect(lines.join("\n")).not.toContain("812");
    });

    it("holds a bounded number of kinds and of facts, the newest", () => {
        const many = Array.from({ length: 200 }, (_, index) =>
            fact("14:02", "pass", {
                decision: ["HARD", "SOFT", "SOFT+", "error"][index % 4],
                served_from: ["transform", "raw", "last_applied", "unknown"][(index >> 2) % 4],
                applied: ((index >> 4) & 1) === 1,
                summary_begun: ((index >> 5) & 1) === 1,
                elapsed_ms: index,
            }),
        );
        const { lines }: { lines: readonly string[] } = logSection(
            LOG,
            logContent(many, many, null),
        );
        expect(lines).toContain("- kinds that are left out here, all of them older: 4");
        expect(lines.filter((line) => line.includes("at most"))).toHaveLength(60);
        const last = lines.slice(lines.indexOf("The last 40 of these in their order:") + 1);
        expect(last).toHaveLength(40);
        expect(last.at(-1)).toEndWith("elapsed_ms 199");

        // The newest one of all stands first in the file: another process flushed it early.
        const first = fact("14:09", "error", { class: "TypeError" });
        const { lines: late }: { lines: readonly string[] } = logSection(
            LOG,
            logContent([first, ...many], [], null),
        );
        expect(late).toContain("- error, class TypeError: once, 2026-12-25 14:09");
        expect(late.at(-1)).toBe("- 2026-12-25 14:09: error, class TypeError");
    });

    it("goes by the time of a fact and not by its place in the file", () => {
        const turn = (time: string, elapsed_ms: number) =>
            fact(time, "pass", { decision: "HARD", elapsed_ms }, "one");
        const lines = [turn("14:03", 3), turn("14:01", 1), turn("14:02", 2), turn("14:02", 4)];
        expect(logSection(LOG, logContent(lines, [], null)).lines.slice(5) as string[]).toEqual([
            "- pass, decision HARD: 4 times, 2026-12-25 14:01 to 2026-12-25 14:03, elapsed_ms 4 at most",
            "",
            "The last 4 of these in their order:",
            "- 2026-12-25 14:01, session 1: pass, decision HARD, elapsed_ms 1",
            "- 2026-12-25 14:02, session 1: pass, decision HARD, elapsed_ms 2",
            "- 2026-12-25 14:02, session 1: pass, decision HARD, elapsed_ms 4",
            "- 2026-12-25 14:03, session 1: pass, decision HARD, elapsed_ms 3",
        ]);
    });

    it("leaves a fact of a session whose line names none out of a report on one session", () => {
        const ofProcess = [
            fact("14:01", "configuration", { state: "admitted" }),
            fact("14:01", "fold_authority", { kind: "native" }),
            fact("14:01", "start_refused", { reason: "harness_unavailable" }),
            fact("14:01", "connection_let_go", { how: "retire" }),
        ];
        const ofSomebody = [
            fact("14:02", "error", { class: "TypeError" }),
            fact("14:02", "capture", { event: "lost" }),
            fact("14:02", "overflow", {}),
            fact("14:02", "pass", { decision: "HARD" }),
            fact("14:02", "summary_wait", { event: "begins" }),
        ];
        const lines = [...ofProcess, ...ofSomebody];
        const kinds = (isOfReport: ((session: string) => boolean) | null) =>
            logContent(lines, [], isOfReport).facts.map(({ kind }) => kind);
        const process = ["configuration", "fold_authority", "start_refused", "connection_let_go"];
        for (const session of ["one", EXCLUDE_SESSION_RECORDS])
            expect(kinds((tag) => tag === session) as string[]).toEqual(process);
        expect(kinds(null)).toHaveLength(lines.length);
    });
});
