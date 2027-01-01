/**
 * A per-session index of the entries on Pi's current branch, root first, kept by walking
 * `parentId` links from the leaf back to the last entry already indexed. Growth of the branch
 * visits only the new entries; a navigation away from the indexed leaf visits the entries from
 * the new leaf back to the branch point. With an empty index, the walk follows `parentId` links
 * until it reaches the root or an unavailable entry.
 */

import type { ContextEditEntry, SessionEntry } from "@earendil-works/pi-coding-agent";
import { type PiTyped, piTypedRecord } from "@eidnara/opencode/shared/memory-capture";

type Replacement = ContextEditEntry["replacement"];

/** The type of the custom entry that names a project by its root's path, or a folder that could not be read: the one in which
 * the later entries of the branch were typed, or the one `entry` that it names. */
export const ROOT_RECORD = "eidnara-root";

export interface PiBranchReader {
    getLeafId(): string | null | undefined;
    getEntry(id: string): SessionEntry | undefined;
}

/**
 * What entries on the branch record about other entries: per entry id, a stack of the values in
 * branch order, which a truncation of the branch pops back to the entries it keeps.
 */
class EntryRecords<T> {
    /** The branch index of each value and the entry it names, ascending. */
    private order: { index: number; id: string }[] = [];
    private readonly values = new Map<string, T[]>();

    push(index: number, id: string, value: T): void {
        this.order.push({ index, id });
        const named = this.values.get(id);
        if (named) named.push(value);
        else this.values.set(id, [value]);
    }

    /** The latest value on the branch naming `id`, `undefined` where none names it. */
    latest(id: string): T | undefined {
        return this.values.get(id)?.at(-1);
    }

    /** Every value on the branch naming `id`, in branch order. */
    all(id: string): readonly T[] {
        return this.values.get(id) ?? [];
    }

    truncate(length: number): void {
        while ((this.order.at(-1)?.index ?? -1) >= length) {
            const { id } = this.order.pop() as { id: string };
            const named = this.values.get(id);
            named?.pop();
            if (named?.length === 0) this.values.delete(id);
        }
    }
}

export class PiBranchIndex {
    private ids: string[] = [];
    private readonly positions = new Map<string, number>();
    /** Indexes of compaction entries in `ids`, ascending. */
    private compactions: number[] = [];
    /** Per target entry id, the replacements of the context edits naming it. */
    private readonly replacements = new EntryRecords<Replacement>();
    /** Per user entry id, what the product's records naming it say was typed. */
    private readonly typed = new EntryRecords<PiTyped>();

    /** The projects that the branch's entries name, in branch order. */
    private places: { index: number; root: string; entry?: string }[] = [];

    /** Per project, the last entry of the branch whose messages the daemon has taken, as far as they were typed there. */
    readonly stored = new Map<string, string>();

    private promptRevision = Symbol();

    /** A cached replay survives ordinary appends, but not a different branch, patch, edit or compaction. */
    systemPromptRevision(reader: PiBranchReader): symbol {
        this.sync(reader);
        return this.promptRevision;
    }

    /** Returns the count of entries the walk read. */
    sync(reader: PiBranchReader): number {
        const leaf = reader.getLeafId() ?? undefined;
        if (leaf !== undefined && this.ids.at(-1) === leaf) return 0;
        const fresh: SessionEntry[] = [];
        let cursor = leaf;
        while (cursor !== undefined && !this.positions.has(cursor)) {
            const entry = reader.getEntry(cursor);
            if (!entry) break;
            fresh.push(entry);
            cursor = entry.parentId ?? undefined;
        }
        const meet = cursor === undefined ? -1 : (this.positions.get(cursor) ?? -1);
        let promptChanged = meet + 1 < this.ids.length;
        this.truncate(meet + 1);
        for (let index = fresh.length - 1; index >= 0; index -= 1) {
            const entry = fresh[index] as SessionEntry;
            this.positions.set(entry.id, this.ids.length);
            if (entry.type === "compaction") this.compactions.push(this.ids.length);
            if (entry.type === "context_edit")
                this.replacements.push(this.ids.length, entry.targetId, entry.replacement);
            const typed = piTypedRecord(entry);
            if (typed) this.typed.push(this.ids.length, typed.entry, typed);
            if (entry.type === "custom" && entry.customType === ROOT_RECORD)
                this.places.push({ ...Object(entry.data), index: this.ids.length });
            if (
                entry.type === "compaction" ||
                entry.type === "context_edit" ||
                (entry.type === "message" && entry.message.role === "system")
            )
                promptChanged = true;
            this.ids.push(entry.id);
        }
        if (promptChanged) this.promptRevision = Symbol();
        return fresh.length;
    }

    get length(): number {
        return this.ids.length;
    }

    idAt(index: number): string | undefined {
        return this.ids[index];
    }

    indexOf(id: string): number | undefined {
        return this.positions.get(id);
    }

    /** The project in which entry `id` was typed: the one named for it, else the latest one named by then, and the first one
     * for an entry ahead of that, which an earlier version stored. `undefined` where the branch names none. */
    rootOf(id = this.ids.at(-1)): string | undefined {
        const index = this.positions.get(id ?? "") ?? -1;
        const place = this.places
            .filter((each) => (each.entry ? each.entry === id : each.index <= index))
            .at(-1);
        return (place ?? this.places[0])?.root;
    }

    roots(): string[] {
        return [...new Set(this.places.map(({ root }) => root))];
    }

    latestCompaction(): number | undefined {
        return this.compactions.at(-1);
    }

    /**
     * Whether the latest context edit on the branch naming entry `id` has a `null` replacement,
     * which removes the entry's message from Pi's context.
     */
    omits(id: string): boolean {
        return this.replacements.latest(id) === null;
    }

    /**
     * What the records on the branch naming user entry `id` say was typed, in branch order, as the
     * checkpoint reads the records among its entries.
     */
    recorded(id: string): readonly PiTyped[] {
        return this.typed.all(id);
    }

    /**
     * `entry` as Pi's context projects it: `undefined` when the latest edit naming it omits it,
     * and a custom message entry carries the latest edit's replacement content. Pi applies a
     * replacement to other entries' content too; their rows compare the served message with the
     * stored one instead.
     */
    projected(entry: SessionEntry): SessionEntry | undefined {
        const latest = this.replacements.latest(entry.id);
        if (latest === null) return undefined;
        if (latest === undefined || entry.type !== "custom_message") return entry;
        return { ...entry, content: latest.content as typeof entry.content };
    }

    private truncate(length: number): void {
        for (let index = length; index < this.ids.length; index += 1)
            this.positions.delete(this.ids[index] as string);
        this.ids.length = length;
        while ((this.compactions.at(-1) ?? -1) >= length) this.compactions.pop();
        this.replacements.truncate(length);
        this.typed.truncate(length);
        this.places = this.places.filter(({ index }) => index < length);
    }
}
