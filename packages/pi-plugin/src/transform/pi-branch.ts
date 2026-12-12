/**
 * A per-session index of the entries on Pi's current branch, root first, kept by walking
 * `parentId` links from the leaf back to the last entry already indexed. Growth of the branch
 * visits only the new entries; a navigation away from the indexed leaf visits the entries from
 * the new leaf back to the branch point. With an empty index, the walk follows `parentId` links
 * until it reaches the root or an unavailable entry.
 */

import type { ContextEditEntry, SessionEntry } from "@earendil-works/pi-coding-agent";

type Replacement = ContextEditEntry["replacement"];

export interface PiBranchReader {
    getLeafId(): string | null | undefined;
    getEntry(id: string): SessionEntry | undefined;
}

export class PiBranchIndex {
    private ids: string[] = [];
    private readonly positions = new Map<string, number>();
    /** Indexes of compaction entries in `ids`, ascending. */
    private compactions: number[] = [];
    /** Context edits on the branch, ascending by index in `ids`. */
    private edits: { index: number; targetId: string }[] = [];
    /** Per target entry id, the replacements of the edits naming it, in branch order. */
    private readonly replacements = new Map<string, Replacement[]>();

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
            if (entry.type === "context_edit") this.recordEdit(entry);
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

    latestCompaction(): number | undefined {
        return this.compactions.at(-1);
    }

    /**
     * Whether the latest context edit on the branch naming entry `id` has a `null` replacement,
     * which removes the entry's message from Pi's context.
     */
    omits(id: string): boolean {
        return this.replacements.get(id)?.at(-1) === null;
    }

    /**
     * `entry` as Pi's context projects it: `undefined` when the latest edit naming it omits it,
     * and a custom message entry carries the latest edit's replacement content. Pi applies a
     * replacement to other entries' content too; their rows compare the served message with the
     * stored one instead.
     */
    projected(entry: SessionEntry): SessionEntry | undefined {
        const latest = this.replacements.get(entry.id)?.at(-1);
        if (latest === null) return undefined;
        if (latest === undefined || entry.type !== "custom_message") return entry;
        return { ...entry, content: latest.content as typeof entry.content };
    }

    private recordEdit(entry: SessionEntry & { type: "context_edit" }): void {
        this.edits.push({ index: this.ids.length, targetId: entry.targetId });
        const named = this.replacements.get(entry.targetId);
        if (named) named.push(entry.replacement);
        else this.replacements.set(entry.targetId, [entry.replacement]);
    }

    private truncate(length: number): void {
        for (let index = length; index < this.ids.length; index += 1)
            this.positions.delete(this.ids[index] as string);
        this.ids.length = length;
        while ((this.compactions.at(-1) ?? -1) >= length) this.compactions.pop();
        while ((this.edits.at(-1)?.index ?? -1) >= length) {
            const edit = this.edits.pop() as { targetId: string };
            const named = this.replacements.get(edit.targetId);
            named?.pop();
            if (named?.length === 0) this.replacements.delete(edit.targetId);
        }
    }
}
