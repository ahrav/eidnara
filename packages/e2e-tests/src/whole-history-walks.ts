/**
 * Writes down in which state a conversation stood and which move the user made next, so that a list of walks can say
 * which pairs of the two nobody has taken. A fault that needs a summary between two moves hides in a walk without one.
 * It does not see sizes, counts of failed runs, or a move while a run is under way: the walks wait for each run.
 */
import { type Held, headings, messageId, type Request, type Segment } from "./whole-history";

/**
 * What a request shows of its history, by the newest summary in it. `here` ends on a message of this branch, `mixed` does
 * too and has an older one of another branch below it, and `away` ends on no message of this branch.
 */
const SHOWN = ["none", "here", "mixed", "away"] as const;
/** The newest summary that is stored behind those shown, and whose branch it is of. */
const BEHIND = ["none", "here", "away"] as const;

/** What the daemon and the harness hold behind a request, once no run is under way. */
export interface State {
    shown: (typeof SHOWN)[number];
    behind: (typeof BEHIND)[number];
    /** Whether a row of the harness stands for messages that it took away. */
    compacted: boolean;
}

/** The moves that the conversation itself shows, from one request to the next. */
export const MOVES = [
    /** The conversation grows. */
    "turn",
    /** It is cut and goes on in other words. The newest summary that was shown still ends in it, or none was shown. */
    "late edit",
    /** The same, and that summary ends in it no more. */
    "early edit",
    /** It goes on with messages of a branch from before. The newest summary that was shown still ends in it. */
    "late return",
    /** The same, and that summary is of the branch that was left. */
    "early return",
    /** A row of the harness takes the place of messages. */
    "compaction",
    /** The messages stand there again that such a row stood for. */
    "undone compaction",
] as const;
/** Those that it does not show, by the words with which a walk tells of them. */
export const SILENT = ["harness anew", "daemon anew", "recomp", "settings", "model"] as const;
type Move = (typeof MOVES)[number] | (typeof SILENT)[number];

const endsHere = (ids: ReadonlySet<string>, { end }: Segment): boolean => ids.has(messageId(end));

/** The summaries that `request` shows, oldest first. */
function shownOf(request: Request, stored: readonly Segment[]): Segment[] {
    const shown = new Set(headings(request));
    return stored.filter(({ range, archive }) => !archive && shown.has(range));
}

export function stateOf(
    talk: readonly Held[],
    request: Request,
    stored: readonly Segment[],
): State {
    const ids = new Set(talk.map(({ id }) => id));
    const shown = shownOf(request, stored);
    const newest = shown.at(-1);
    const last = stored.at(-1);
    const belongs = (segment: Segment) =>
        endsHere(ids, segment) && ids.has(messageId(segment.start));
    return {
        shown:
            newest === undefined
                ? "none"
                : !endsHere(ids, newest)
                  ? "away"
                  : shown.every(belongs)
                    ? "here"
                    : "mixed",
        behind:
            last === undefined || last === newest ? "none" : endsHere(ids, last) ? "here" : "away",
        compacted: talk.some(({ tells }) => tells),
    };
}

/**
 * What became of `before` until `now`. `known` has the ids of every message that any request has seen. A cut can take a row
 * of the harness along, as an undo of `/compact` does with each message behind it. That is two moves in one.
 */
export function movesBetween(
    before: readonly Held[],
    now: readonly Held[],
    known: ReadonlySet<string>,
    end: string | undefined,
): Move[] {
    const rows = (talk: readonly Held[]) => talk.filter(({ tells }) => tells).length;
    const ids = (talk: readonly Held[]) => talk.flatMap(({ id, tells }) => (tells ? [] : [id]));
    const [from, to] = [ids(before), ids(now)];
    const moves: Move[] = [];
    const parts = from.findIndex((id, index) => to[index] !== id);
    if (parts >= 0) {
        const isLate = end === undefined || to.includes(end);
        if (to.slice(parts).some((id) => known.has(id)))
            moves.push(isLate ? "late return" : "early return");
        else moves.push(isLate ? "late edit" : "early edit");
    }
    if (rows(now) > rows(before)) moves.push("compaction");
    if (rows(now) < rows(before)) moves.push("undone compaction");
    return moves.length > 0 ? moves : ["turn"];
}

const nameOf = ({ shown, behind, compacted }: State): string =>
    `shown ${shown}, behind it ${behind}, ${compacted ? "compacted" : "whole"}`;

/** The pairs of all walks, and what is missing among them. */
export class Pairs {
    readonly #taken = new Map<string, Map<Move, number>>();

    add(state: State, move: Move): void {
        const name = nameOf(state);
        const moves = this.#taken.get(name) ?? new Map<Move, number>();
        moves.set(move, (moves.get(move) ?? 0) + 1);
        this.#taken.set(name, moves);
    }

    /** How often each move was made in each state that a walk came to, and in which states none came at all. */
    table(): string {
        const columns: Move[] = [...MOVES, ...SILENT];
        const lines = [...this.#taken.entries()]
            .sort(([a], [b]) => a.localeCompare(b))
            .map(([name, moves]) => {
                const counts = columns.map((move) =>
                    String(moves.get(move) ?? "-").padStart(move.length),
                );
                return `${name.padEnd(46)} | ${counts.join(" | ")}`;
            });
        const all = SHOWN.flatMap((shown) =>
            BEHIND.flatMap((behind) =>
                [false, true].map((compacted) => nameOf({ shown, behind, compacted })),
            ),
        );
        const unseen = all.filter((name) => !this.#taken.has(name));
        return [
            `${"state behind a request".padEnd(46)} | ${columns.join(" | ")}`,
            ...lines,
            `never stood in: ${unseen.join("; ") || "none"}`,
        ].join("\n");
    }
}

/** One conversation on its way through the states. */
export class Walk {
    readonly #pairs: Pairs;
    readonly #known = new Set<string>();
    readonly #silent = new Set<Move>();
    #before: { talk: readonly Held[]; state: State; end: string | undefined } | undefined;

    constructor(pairs: Pairs) {
        this.#pairs = pairs;
    }

    /** A move ahead of the next request that the conversation does not show. */
    told(move: (typeof SILENT)[number]): void {
        this.#silent.add(move);
    }

    request(talk: readonly Held[], request: Request, stored: readonly Segment[]): void {
        const before = this.#before;
        if (before) {
            const seen = movesBetween(before.talk, talk, this.#known, before.end);
            // Behind a move that the conversation does not show it goes on by a turn as well.
            const isTurn = seen.includes("turn") && this.#silent.size > 0;
            for (const move of [...(isTurn ? [] : seen), ...this.#silent])
                this.#pairs.add(before.state, move);
        }
        this.#silent.clear();
        for (const { id } of talk) this.#known.add(id);
        const newest = shownOf(request, stored).at(-1);
        this.#before = {
            talk: [...talk],
            state: stateOf(talk, request, stored),
            end: newest && messageId(newest.end),
        };
    }
}
