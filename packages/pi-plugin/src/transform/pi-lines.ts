/**
 * Prototype of the outside seat h720 (no ticket): a line of a Pi session's tree keeps its own summaries.
 *
 * Pi's `/tree` makes a branch, and the daemon keeps one chain of summaries for a session: a pass from another branch
 * removes every summary that ends behind the branch point, and a return makes them anew. Version control keeps a ref
 * for each branch and the objects behind it; a database keeps a version for each reader. Here the plugin names the
 * daemon a key of its own for a line whose summaries would otherwise be removed: the session's id for the first line,
 * and `<id>~<entry>` for a line that begins at `entry`, the deepest entry of the path that is not its parent's first
 * child. A line shares the key of the line it left as long as every summary of that key ends on its own path, so a
 * step back to a point behind the summaries costs nothing. The key is chosen ahead of a request, from the anchors that
 * the daemon lists for each candidate, and the choice is remembered for the line.
 *
 * What the prototype leaves as it is: notes, the to-do list and the agent's drops go by the session's own id, and so
 * does `/eidnara-forget`, which then does not reach the other lines' summaries.
 */
const RESERVED = "eidnara:";

interface Entry {
    id: string;
    parentId?: string | null;
}
export interface PiLineReader {
    getLeafId(): string | null | undefined;
    getBranch(): readonly Entry[];
    getEntries(): readonly Entry[];
}
export interface PiAnchor {
    mid: string;
}

/** The entry that a message id of a pass names. */
function entryOf(mid: string): string {
    if (!mid.startsWith(RESERVED)) return mid;
    const rest = mid.slice(RESERVED.length);
    const at = rest.indexOf(":");
    return at < 0 ? rest : rest.slice(at + 1);
}

/**
 * `eager`: a line takes a key of its own as soon as one summary of the key it would share ends off its path, so the
 * line it left keeps every summary, and the new line begins with none. Without it a line shares the key while at
 * least one of its summaries ends on the line's path: the daemon then removes the others, as it does today, and
 * the new line keeps the ones that survive. It takes a key of its own only where none would survive, and where the
 * daemon holds no summary for any candidate the line goes by the session's id, as without the prototype.
 */
export function createPiLines(eager = false) {
    /** Per reader, the marks of the path to the leaf they were read at: each entry that is not its parent's first child. */
    const marksAt = new WeakMap<
        object,
        { leaf: string | null | undefined; marks: string[]; path: Set<string> }
    >();
    /** Per session and deepest mark, the key that the line goes by. */
    const chosen = new Map<string, string>();

    function read(reader: PiLineReader): { marks: string[]; path: Set<string> } {
        const leaf = reader.getLeafId();
        const known = marksAt.get(reader);
        if (known && known.leaf === leaf) return known;
        const first = new Map<string | null, string>();
        for (const entry of reader.getEntries()) {
            const parent = entry.parentId ?? null;
            if (!first.has(parent)) first.set(parent, entry.id);
        }
        const branch = reader.getBranch();
        const line = {
            leaf,
            marks: branch
                .filter((entry) => first.get(entry.parentId ?? null) !== entry.id)
                .map((entry) => entry.id),
            path: new Set(branch.map((entry) => entry.id)),
        };
        marksAt.set(reader, line);
        return line;
    }
    const slot = (sessionId: string, marks: readonly string[]) =>
        `${sessionId}\n${marks.at(-1) ?? ""}`;

    return {
        /** The key of the reader's line: what was chosen for it, and the session's id until then. */
        keyOf(sessionId: string, reader: PiLineReader): string {
            try {
                return chosen.get(slot(sessionId, read(reader).marks)) ?? sessionId;
            } catch {
                // Pi throws on a session manager that it has replaced.
                return sessionId;
            }
        },
        /**
         * Chooses the key of the reader's line where none is chosen: the deepest candidate whose summaries all end on
         * the path, else the deepest one that holds none, else the line's own.
         */
        async choose(
            sessionId: string,
            reader: PiLineReader,
            anchors: (key: string) => Promise<readonly PiAnchor[] | undefined>,
        ): Promise<string> {
            const { marks, path } = read(reader);
            const at = slot(sessionId, marks);
            const known = chosen.get(at);
            if (known !== undefined) return known;
            const candidates = [
                ...marks.map((mark) => `${sessionId}~${mark}`).reverse(),
                sessionId,
            ];
            let empty: string | undefined;
            let key: string | undefined;
            let holdsAny = false;
            for (const candidate of candidates) {
                const listed = (await anchors(candidate)) ?? [];
                if (listed.length === 0) {
                    empty ??= candidate;
                    continue;
                }
                holdsAny = true;
                if (
                    eager
                        ? listed.every(({ mid }) => path.has(entryOf(mid)))
                        : listed.some(({ mid }) => path.has(entryOf(mid)))
                ) {
                    key = candidate;
                    break;
                }
            }
            // Where no candidate holds a summary there is nothing to keep apart, and the line goes by the session's id.
            key ??= eager || holdsAny ? (empty ?? (candidates[0] as string)) : sessionId;
            chosen.set(at, key);
            return key;
        },
        /** Forgets the choice for the reader's line, so that the next request asks anew: she has just come to it. */
        forget(sessionId: string, reader: PiLineReader): void {
            try {
                chosen.delete(slot(sessionId, read(reader).marks));
            } catch {
                // Pi throws on a session manager that it has replaced.
            }
        },
        /** How many lines have a key, for a test. */
        size: () => chosen.size,
    };
}
