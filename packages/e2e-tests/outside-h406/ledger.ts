/**
 * Outside seat h406: readers of the two logs that a run leaves. The daemon of this branch writes one line
 * `eidnara-edit-confirmation` for each transformed answer; the shipped plugins write one line `rust pass:` for each
 * pass. No part of a tree that lands.
 */

export interface LedgerLine {
    answer: number;
    action: string;
    issued: string;
    boundary: string;
    moved: boolean;
    before: string;
    before_moved: boolean;
    applied_named: string;
    previous_named: string;
    verdict: string;
    /** Microseconds that the daemon's count of this answer took. */
    observe_us: number;
}

const field = (line: string, name: string): string => new RegExp(`(?:^| )${name}=(\\S*)`).exec(line)?.[1] ?? "";

/** The ledger's lines of `session`, in the order the daemon answered. */
export function ledgerLines(log: string, session: string): LedgerLine[] {
    const out: LedgerLine[] = [];
    for (const raw of log.split("\n")) {
        const at = raw.indexOf("eidnara-edit-confirmation ");
        if (at < 0) continue;
        const line = raw.slice(at);
        if (field(line, "session") !== session) continue;
        out.push({
            answer: Number(field(line, "answer")),
            action: field(line, "action"),
            issued: field(line, "issued"),
            boundary: field(line, "boundary"),
            moved: field(line, "moved") === "true",
            before: field(line, "before"),
            before_moved: field(line, "before_moved") === "true",
            applied_named: field(line, "applied_named"),
            previous_named: field(line, "previous_named"),
            verdict: field(line, "verdict"),
            observe_us: Number(field(line, "observe_us") || "0"),
        });
    }
    // One log can be read twice (the process's output and its file); an answer's number tells.
    const seen = new Set<number>();
    return out.filter((line) => (seen.has(line.answer) ? false : (seen.add(line.answer), true)));
}

export interface PassLine {
    decision: string;
    served_from: string;
    applied: boolean;
    row_version: string;
    in: string;
    out: string;
}

/** The daemon's own lines of `session`, word for word, without the stamp ahead of them. */
export function ledgerRaw(log: string, session: string): string[] {
    const seen = new Set<string>();
    const out: string[] = [];
    for (const raw of log.split("\n")) {
        const at = raw.indexOf("eidnara-edit-confirmation ");
        if (at < 0) continue;
        const line = raw.slice(at).trimEnd();
        if (field(line, "session") !== session || seen.has(field(line, "answer"))) continue;
        seen.add(field(line, "answer"));
        out.push(line);
    }
    return out;
}

/** The plugin's pass lines, in the order of the passes. */
export function passLines(log: string): PassLine[] {
    const out: PassLine[] = [];
    for (const raw of log.split("\n")) {
        const at = raw.indexOf("rust pass: ");
        if (at < 0) continue;
        const line = raw.slice(at);
        out.push({
            decision: field(line, "decision"),
            served_from: field(line, "served_from"),
            applied: field(line, "applied") === "true",
            row_version: field(line, "row_version"),
            in: field(line, "in"),
            out: field(line, "out"),
        });
    }
    return out;
}

export interface Summary {
    /** Transformed answers of the daemon. */
    answers: number;
    /** Of them, those that named another rendered boundary than the answer before. */
    moves: number;
    /** Answers that a later served request followed. */
    followed: number;
    /** Of the followed: named in `previous_output_revision` (the tip's member). */
    named_by_previous: number;
    /** Of the followed: named in `applied_output_revision` (this branch's member). */
    named_by_applied: number;
    /** Of the followed: a request that named an answer in `previous_output_revision` which `applied_output_revision` did not name. */
    previous_without_applied: number;
    moves_followed: number;
    moves_named_by_previous: number;
    moves_named_by_applied: number;
    /** The plugin's own pass lines: all, and those it calls applied. */
    passes: number;
    passes_applied: number;
}

export function summarize(ledger: LedgerLine[], passes: PassLine[]): Summary {
    const followed = ledger.filter((line) => line.before !== "-" && line.before !== "");
    const byPrevious = (line: LedgerLine) => line.previous_named === line.before;
    const byApplied = (line: LedgerLine) => line.applied_named === line.before;
    const moves = followed.filter((line) => line.before_moved);
    return {
        answers: ledger.length,
        moves: ledger.filter((line) => line.moved).length,
        followed: followed.length,
        named_by_previous: followed.filter(byPrevious).length,
        named_by_applied: followed.filter(byApplied).length,
        previous_without_applied: followed.filter((line) => byPrevious(line) && !byApplied(line)).length,
        moves_followed: moves.length,
        moves_named_by_previous: moves.filter(byPrevious).length,
        moves_named_by_applied: moves.filter(byApplied).length,
        passes: passes.length,
        passes_applied: passes.filter((pass) => pass.applied).length,
    };
}
