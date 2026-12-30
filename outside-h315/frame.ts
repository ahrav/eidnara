// The frame of the laws: what a case is, how a road is asked, and the store generator.
import { type Json, openLines, openTools, type Session } from "./gateway";
import { COMMON, FILLER, RARE, type Rng, SCRIPTS, text } from "./gen";
import { type Host, projectDir, restartHost, type Ws } from "./host";
import type { PluginRoad, pluginSearch } from "./plugin";
import { type Op, Store } from "./world";

export type Road = "gw1" | "gw2" | "tool" | "oc" | "pi";
export const ROADS: readonly Road[] = ["gw1", "gw2", "tool", "oc", "pi"];
const isPlugin = (road: Road): road is PluginRoad => road === "oc" || road === "pi";

/** One generated case: the statements of the first store, a question, a limit, and what the law adds. */
export interface Case {
    ops: Op[];
    q: string;
    k: number;
    /** Records that a cut of the case must keep. */
    keep?: string[];
    x?: Record<string, any>;
}

export interface Ans {
    /** The generator's names of the results, in the answer's order. */
    names: string[];
    revs: number[];
    /** The caution of each result: the contract's label, or the plugins' policy label; empty where there is none. */
    labels: string[];
    sources: string[];
    /** Every searched source reported `complete` and `current`; for a plugin, the search answered. */
    complete: boolean;
    reports: string;
    raw: unknown;
}

export interface AskOpts {
    principal?: string;
    road?: Road;
    sources?: string[];
    candidates?: { source: string; key: string; revision: number; fields: string[] }[];
    /** Further stores, each reached under an alias (version 2). */
    also?: { alias: string; store: Store }[];
}

export class Ctx {
    private sessions = new Map<string, Session>();
    private n = 0;
    asks = 0;
    /** What a check saw beside its verdict. */
    notes: string[] = [];
    note(text: string): void {
        this.notes.push(text);
    }
    constructor(
        readonly host: Host,
        readonly plugins: ReturnType<typeof pluginSearch>,
        readonly road: Road,
        readonly tag: string,
        readonly mapped: boolean,
    ) {}

    ws(): Ws {
        const id = `w-${this.tag}-${++this.n}`;
        return this.mapped || isPlugin(this.road) ? { id, directory: projectDir(this.host, id) } : { id };
    }

    store(ops: readonly Op[]): Store {
        return new Store(this.host, this.ws()).apply(ops);
    }

    private async session(store: Store, road: Road, o: AskOpts): Promise<Session> {
        const principal = o.principal ?? "p-main";
        const aliases = (o.also ?? []).map((entry) => entry.alias);
        const key = [road, store.ws.id, principal, ...aliases].join("|");
        const open = this.sessions.get(key);
        if (open) return open;
        const versions = road === "gw1" ? [1] : road === "gw2" ? [1, 2] : [1];
        const spec = { ws: store.ws, versions, principal, sources: road === "tool" ? ["memory"] : ["memory", "host_records", ...aliases], operations: aliases.length > 0 ? ["find", "read", "reach"] : ["find", "read"] };
        const session = road === "tool" ? await openTools(this.host, spec) : await openLines(this.host, spec);
        this.sessions.set(key, session);
        if (aliases.length > 0) {
            const reached = await session.reach((o.also ?? []).map((entry) => ({ source: entry.alias, ws: entry.store.ws })));
            if (reached.outcome !== "reached") throw new Error(`reach answered ${JSON.stringify(reached)}`);
        }
        return session;
    }

    async ask(store: Store, q: string, k: number, o: AskOpts = {}): Promise<Ans> {
        const road = o.road ?? this.road;
        this.asks++;
        if (isPlugin(road)) {
            const answer = await this.plugins.ask(road, store.ws.directory as string, q, k);
            return { names: answer.ranked.map((id) => store.nameOf(id)), revs: [], labels: answer.labels, sources: answer.ranked.map(() => "memory"), complete: answer.status === "complete", reports: `${answer.status}/${answer.matchTypes.join(",")}/omitted=${answer.omitted}/delivered=${answer.delivered.length}`, raw: answer };
        }
        const session = await this.session(store, road, o);
        const sources = o.sources ?? ["memory", ...(o.also ?? []).map((entry) => entry.alias)];
        const raw = await session.find(q, sources, k, o.candidates);
        if (raw.refusal !== undefined) throw new Error(`Find refused: ${JSON.stringify(raw)}`);
        const stores = new Map<string, Store>([["memory", store], ...(o.also ?? []).map((entry) => [entry.alias, entry.store] as [string, Store])]);
        const results = raw.results as { source: string; key: string; revision: number; label?: string }[];
        const reports = raw.sources as { source: string; outcome: string; gap?: string; freshness?: string }[];
        return {
            names: results.map((result) => stores.get(result.source)?.nameOf(result.key) ?? `${result.source}:${result.key}`),
            revs: results.map((result) => result.revision),
            labels: results.map((result) => result.label ?? ""),
            sources: results.map((result) => result.source),
            complete: reports.every((report) => report.outcome === "complete" && report.freshness === "current"),
            reports: reports.map((report) => `${report.source}:${report.outcome}${report.gap ? `(${report.gap})` : ""}/${report.freshness ?? "-"}`).join(" "),
            raw,
        };
    }

    async read(store: Store, key: string, revision: number, o: AskOpts = {}): Promise<Json> {
        return (await this.session(store, o.road ?? this.road, o)).read("memory", key, revision);
    }

    /** Files a mark on the newest version of `name`, as the user's command does; the store must be a mapped project. */
    async mark(store: Store, name: string, event: "mark_stale" | "mark_disputed" | "explicit_reject" | "contradict" | "quarantine"): Promise<void> {
        const rec = store.recs.get(name);
        if (!rec || !store.ws.directory) throw new Error(`no record ${name} of a mapped project to mark`);
        const outcome = await this.plugins.mark(store.ws.directory, rec.head, event);
        if (outcome !== "applied") throw new Error(`the mark ${event} was not applied: ${outcome}`);
    }
    /** Ends the daemon and starts it on the same data root; every session of the case is closed first. */
    async restart(): Promise<void> {
        await this.close();
        restartHost(this.host);
    }
    async close(): Promise<void> {
        for (const session of this.sessions.values()) await session.close().catch(() => undefined);
        this.sessions.clear();
    }
}

export interface Law {
    id: string;
    title: string;
    /** The sentence of a document that the law follows from, or "expected" where none says it. */
    doc: string;
    roads: readonly Road[];
    /** The law needs a workspace mapped to a project directory, where the plugins' commands reach it. */
    mapped?: boolean;
    gen(rng: Rng, size: number): Case;
    /** `null` where the law holds for the case, and else what broke. */
    check(ctx: Ctx, c: Case): Promise<string | null>;
}

export interface StoreGen {
    ops: Op[];
    /** The words a question of this store asks for. */
    asked: string[];
}

/** A store of `size` records with shared and rare words, long and short texts, other scripts, corrections and retirements. */
export function genStore(rng: Rng, size: number, o: { scripts?: boolean; churn?: boolean; anti?: boolean } = {}): StoreGen {
    const asked = [...rng.sample(COMMON, rng.int(2, 4)), ...rng.sample(RARE, rng.int(1, 2))];
    const opts = { asked, scripts: o.scripts ?? true, long: true };
    const p = rng.pick([0.08, 0.2, 0.45]);
    const ops: Op[] = [];
    const live: string[] = [];
    for (let i = 0; i < size; i++) {
        const name = `r${i}`;
        let summary = text(rng, opts, p);
        if (o.anti && rng.chance(0.08)) {
            const expires = rng.chance(0.5) ? 1 : 4102444800000;
            summary = `Trigger: ${text(rng, opts, p)}\nRejected strategy: ${text(rng, opts, p)}\nRejection reason: ${text(rng, opts, p)}\nExpires at: ${expires}`;
            ops.push({ t: "put", rec: { name, cat: "REJECTED_APPROACH", summary, rationale: "" } });
        } else {
            ops.push({ t: "put", rec: { name, cat: rng.pick(["PROJECT_RULES", "ARCHITECTURE", "CONSTRAINTS", "FACT"]), summary, rationale: rng.chance(0.3) ? text(rng, opts, p) : "" } });
        }
        live.push(name);
        if ((o.churn ?? true) && live.length > 1 && rng.chance(0.12)) {
            const name2 = rng.pick(live);
            if (rng.chance(0.7)) ops.push({ t: "correct", name: name2, summary: text(rng, opts, p), rationale: rng.chance(0.3) ? text(rng, opts, p) : "" });
            else {
                ops.push({ t: "retire", name: name2 });
                live.splice(live.indexOf(name2), 1);
            }
        }
    }
    return { ops, asked };
}

/** A question of one to three asked words, sometimes beside a word that no record holds. */
export function genQuery(rng: Rng, asked: readonly string[]): string {
    const words = rng.sample(asked, rng.int(1, 3));
    if (rng.chance(0.2)) words.push("wyvern");
    return rng.shuffle(words).join(" ");
}

export const eq = (a: readonly unknown[], b: readonly unknown[]): boolean => a.length === b.length && a.every((value, at) => value === b[at]);
export const sorted = (a: readonly string[]): string[] => [...a].sort();
export const show = (a: Ans): string => `[${a.names.join(",")}] ${a.reports}`;
export { FILLER, SCRIPTS };
