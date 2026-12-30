// A store as the laws see it: a list of statements, realized in one workspace through the seeding mode, with the
// names of the generator kept beside the ids that the store gave.
import { type Host, seed, type Written, type Ws } from "./host";

export interface Rec {
    name: string;
    cat: string;
    summary: string;
    rationale: string;
    /** The principal in whose name the record is written. */
    author?: string;
    /** Kept for that principal alone. */
    own?: boolean;
}

export type Op = { t: "put"; rec: Rec } | { t: "correct"; name: string; summary: string; rationale: string } | { t: "retire"; name: string };

export interface Live extends Rec {
    /** The first id: the contract's key. */
    key: string;
    /** The id of the newest version, which the plugins list. */
    head: string;
    revision: number;
    retired: boolean;
    /** The place of the record's last write among the store's statements. */
    touched: number;
    /** Every id that the store gave the record, the first one first; the place in the list plus one is that version's revision. */
    ids: string[];
    born: number;
}

const memory = (rec: { cat: string; summary: string; rationale: string }) => ({ category: rec.cat, summary: rec.summary, rationale: rec.rationale, source_kind: "assistant", lineage: "eidnara_memory" });

export class Store {
    readonly recs = new Map<string, Live>();
    private readonly names = new Map<string, string>();
    private n = 0;
    constructor(
        readonly host: Host,
        readonly ws: Ws,
    ) {}

    /** Drops the statements that name a record no earlier statement put, or one already retired. */
    static valid(ops: readonly Op[]): Op[] {
        const live = new Set<string>();
        const out: Op[] = [];
        for (const op of ops) {
            if (op.t === "put") {
                if (live.has(op.rec.name)) continue;
                live.add(op.rec.name);
            } else {
                if (!live.has(op.name)) continue;
                if (op.t === "retire") live.delete(op.name);
            }
            out.push(op);
        }
        return out;
    }

    apply(ops: readonly Op[]): this {
        for (const op of ops) {
            if (op.t === "put" && this.recs.has(op.rec.name)) continue;
            const at = this.n++;
            if (op.t === "put") {
                const who = op.rec.author ? { author: op.rec.author, own: op.rec.own } : undefined;
                const written = seed(this.host, this.ws, { put: { name: op.rec.name, memory: memory(op.rec) } }, who);
                this.recs.set(op.rec.name, { ...op.rec, key: written.object_id, head: written.object_id, revision: written.revision, retired: false, touched: at, born: at, ids: [written.object_id] });
                this.names.set(written.object_id, op.rec.name);
                continue;
            }
            const rec = this.recs.get(op.name);
            if (!rec || rec.retired) continue;
            const who = rec.author ? { author: rec.author, own: rec.own } : undefined;
            const predecessor: Written = { object_id: rec.head, revision: rec.revision };
            if (op.t === "correct") {
                const written = seed(this.host, this.ws, { correct: { predecessor, memory: memory({ cat: rec.cat, summary: op.summary, rationale: op.rationale }) } }, who);
                Object.assign(rec, { summary: op.summary, rationale: op.rationale, head: written.object_id, revision: written.revision, touched: at });
                rec.ids.push(written.object_id);
                this.names.set(written.object_id, op.name);
            } else {
                seed(this.host, this.ws, { retire: { memory: predecessor } }, who);
                rec.retired = true;
            }
        }
        return this;
    }

    /** The generator's name for an id of the store, a first id or a newest one. */
    nameOf(id: string): string {
        return this.names.get(id) ?? `?${id}`;
    }

    live(): Live[] {
        return [...this.recs.values()].filter((rec) => !rec.retired);
    }
}

/** The build's terms of a question as the contract states them for ASCII words: lowered, each once, the omitted words left out beside another. */
export function asciiTerms(query: string, stop: readonly string[]): string[] {
    const all = [...new Set(query.toLowerCase().split(/[^a-z0-9_]+/).filter((piece) => piece.length >= 2))];
    const kept = all.filter((term) => !stop.includes(term));
    return kept.length > 0 ? kept : all;
}

/** How many of `terms` the record's lowered summary or rationale holds. */
export function held(rec: { summary: string; rationale: string }, terms: readonly string[]): number {
    const summary = rec.summary.toLowerCase();
    const rationale = rec.rationale.toLowerCase();
    return terms.filter((term) => summary.includes(term) || rationale.includes(term)).length;
}
