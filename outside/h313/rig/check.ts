// check.ts: asks of each recorded history whether one order of its calls explains every answer. An order counts when
// it keeps real time (a call that began after another had ended stands behind it) and when a small model of the
// memory, played in that order, gives each call the answer that was recorded. A call with no answer may have taken
// effect or not, and, where the daemon was killed, only before the kill.
//   bun check.ts [--quiet] [--cut] <history.json>...
// The search is Wing and Gong's, with Lowe's memory of the pairs (calls placed, model state) already tried.
import { readFileSync } from "node:fs";

type Json = Record<string, unknown>;
type Answer = Json & { k: string };
export type Event = {
    i: number;
    caller: string;
    road: string;
    op: string;
    args: Json;
    key?: string;
    makes?: string;
    t0: number;
    t1: number | null;
    ans: Answer;
    raw: string;
    life: number;
    again?: true;
};
export type Recorded = { kind: string; seed: number; word: string; callers: string[]; tKill0?: number | null; tKill: number | null; events: Event[]; build?: string };

/** What kind of answer a history without an order broke on, by the answer behind which no order is left. */
export function classOf(recorded: Recorded, bad: Event, kept: Event[] = []): string {
    const lost = recorded.tKill0 !== undefined && recorded.tKill0 !== null && bad.life === 0 && (bad.t1 as number) >= recorded.tKill0;
    if (JSON.stringify(bad.ans).includes("[redacted:operator]")) return `${bad.op}: an erased memory answered as live, with the marker of the erase as its text`;
    if (bad.op === "get" && bad.ans.k === "got" && Object.values(bad.ans.map as Json).some((got) => got === null))
        return lost ? "get: a live memory answered as missing under an earlier id, the daemon lost during the call" : "get: a live memory answered as missing under an earlier id";
    // A get that named a live memory missing while the daemon was killed can pass at first, where a write that the kill left unanswered could explain it, and fall with the later answer that shows the memory live.
    const earlier = kept.find((event) => event.i !== bad.i && event.op === "get" && event.ans.k === "got" && event.t1 !== null && Object.values(event.ans.map as Json).some((got) => got === null));
    if (earlier !== undefined) return `${classOf(recorded, earlier)}, shown by the later answer of a ${bad.op}`;
    return `${bad.op}: ${bad.ans.k}`;
}

// The model: a memory is a chain of versions under the id of its first; it is live, retired or erased.
type Version = { id: string; text: string; stale: boolean };
type Rec = { key: string; vers: Version[]; live: boolean; erased: boolean };
type Entry = { rec: string; digest: string; id?: string; rev?: number };
type State = { recs: Record<string, Rec>; table: Record<string, Entry>; marks: Record<string, true> };
const EMPTY: State = { recs: {}, table: {}, marks: {} };

const canonical = (state: State): string => {
    const recs = Object.keys(state.recs)
        .sort()
        .map((key) => {
            const rec = state.recs[key] as Rec;
            return `${key}:${rec.live ? "L" : rec.erased ? "E" : "R"}:${rec.vers.map((v) => `${v.id}${v.stale ? "!" : ""}`).join(",")}`;
        });
    return `${recs.join(";")}|${Object.keys(state.table).sort().join(",")}|${Object.keys(state.marks).sort().join(",")}`;
};
const recOf = (state: State, id: string): Rec | undefined => {
    for (const rec of Object.values(state.recs)) if (rec.vers.some((version) => version.id === id)) return rec;
    return undefined;
};
const head = (rec: Rec): Version => rec.vers[rec.vers.length - 1] as Version;
const liveHead = (state: State, id: string): Rec | undefined => {
    const rec = recOf(state, id);
    return rec?.live && head(rec).id === id ? rec : undefined;
};
const withRec = (state: State, rec: Rec, table?: [string, Entry], mark?: string): State => ({
    recs: { ...state.recs, [rec.key]: rec },
    table: table === undefined ? state.table : { ...state.table, [table[0]]: table[1] },
    marks: mark === undefined ? state.marks : { ...state.marks, [mark]: true },
});
const label = (version: Version): string => (version.stale ? "outdated" : "inferred");

/** What the model answers to a call in a state, and the state behind it. `id` values that begin with `?` are ids that no answer of the history told. */
type Step = { ans: Answer; next: State; either?: Answer };
export function step(state: State, event: Event, ids: Map<string, string>): Step {
    const a = event.args;
    const key = event.key ?? "";
    const same = (ans: Answer): Step => ({ ans, next: state });
    const entry = key === "" ? undefined : state.table[key];
    switch (event.op) {
        case "create":
        case "put": {
            const text = (a.content ?? a.text) as string;
            const refusedWord = event.op === "create" ? "key_reused" : "refused";
            if (entry !== undefined) {
                const rec = state.recs[entry.rec] as Rec;
                if (rec.erased || entry.digest !== text) return same({ k: refusedWord });
                return same(event.op === "create" ? { k: "replayed", id: rec.key } : { k: "printed", id: rec.key, rev: 1 });
            }
            const told = typeof event.ans.id === "string" ? event.ans.id : undefined;
            const id = told ?? event.makes ?? ids.get(`${key}|${text}`) ?? `?${key}`;
            if (state.recs[id] !== undefined || recOf(state, id) !== undefined) return same({ k: "impossible" });
            const rec: Rec = { key: id, vers: [{ id, text, stale: false }], live: true, erased: false };
            return { ans: event.op === "create" ? { k: "applied", id } : { k: "printed", id, rev: 1 }, next: withRec(state, rec, [key, { rec: id, digest: text }]) };
        }
        case "revise": {
            const made = typeof event.ans.id === "string" ? event.ans.id : (event.makes as string);
            if (entry !== undefined) {
                const rec = state.recs[entry.rec] as Rec;
                return same(rec.live && head(rec).id === made ? { k: "replayed", id: made } : { k: "refused" });
            }
            const rec = liveHead(state, a.objectId as string);
            if (rec === undefined) return same({ k: "refused" });
            const next: Rec = { ...rec, vers: [...rec.vers, { id: made, text: a.content as string, stale: false }] };
            return { ans: { k: "applied", id: made }, next: withRec(state, next, [key, { rec: rec.key, digest: a.content as string }]) };
        }
        case "archive": {
            if (entry !== undefined) return same({ k: "replayed" });
            const rec = liveHead(state, a.objectId as string);
            if (rec === undefined) return same({ k: "refused" });
            return { ans: { k: "applied" }, next: withRec(state, { ...rec, live: false }, [key, { rec: rec.key, digest: "" }]) };
        }
        case "mark": {
            const rec = liveHead(state, a.objectId as string);
            if (rec === undefined) return same({ k: "refused" });
            const mark = `${event.caller}|${a.objectId as string}`;
            if (state.marks[mark]) return same({ k: "unchanged" });
            const was = head(rec).stale;
            const next: Rec = { ...rec, vers: [...rec.vers.slice(0, -1), { ...head(rec), stale: true }] };
            return { ans: { k: "applied", prev: was ? "stale" : "active" }, next: withRec(state, next, undefined, mark) };
        }
        default:
            return stepRest(state, event, ids);
    }
}
function stepRest(state: State, event: Event, ids: Map<string, string>): Step {
    const a = event.args;
    const key = event.key ?? "";
    const same = (ans: Answer, either?: Answer): Step => (either === undefined ? { ans, next: state } : { ans, next: state, either });
    const entry = key === "" ? undefined : state.table[key];
    switch (event.op) {
        case "correct": {
            const text = a.text as string;
            if (entry !== undefined) {
                const rec = state.recs[entry.rec] as Rec;
                if (entry.digest !== text || rec.erased) return same({ k: "refused" });
                return same({ k: "printed", id: entry.id as string, rev: entry.rev as number });
            }
            const rec = liveHead(state, a.id as string);
            if (rec === undefined || rec.vers.length !== a.rev) return same({ k: "refused" });
            const id = ids.get(`${key}|${text}`) ?? `?${key}|${text}`;
            const next: Rec = { ...rec, vers: [...rec.vers, { id, text, stale: false }] };
            return { ans: { k: "printed", id, rev: next.vers.length }, next: withRec(state, next, [key, { rec: rec.key, digest: text, id, rev: next.vers.length }]) };
        }
        case "retire": {
            // A retire sent again prints what it printed; behind an erase the README leaves its answer open.
            if (entry !== undefined) {
                const rec = state.recs[entry.rec] as Rec;
                return rec.erased ? same({ k: "printed", id: a.id as string, rev: a.rev as number }, { k: "refused" }) : same({ k: "printed", id: a.id as string, rev: a.rev as number });
            }
            const rec = liveHead(state, a.id as string);
            if (rec === undefined) return same({ k: "refused" });
            return { ans: { k: "printed", id: a.id as string, rev: a.rev as number }, next: withRec(state, { ...rec, live: false }, [key, { rec: rec.key, digest: "" }]) };
        }
        case "erase": {
            const rec = recOf(state, a.key as string);
            if (rec === undefined) return same({ k: "refused" });
            return { ans: { k: "erased" }, next: withRec(state, { ...rec, live: false, erased: true }) };
        }
        case "find": {
            const results = Object.values(state.recs)
                .filter((rec) => rec.live)
                .map((rec) => [rec.key, rec.vers.length, label(head(rec))]);
            return same({ k: "found", results });
        }
        case "read": {
            const rec = recOf(state, a.key as string);
            if (rec === undefined || !rec.live) return same({ k: "missing" });
            if (rec.key === a.key && rec.vers.length === a.rev) return same({ k: "content", text: head(rec).text, label: label(head(rec)), rev: rec.vers.length });
            return same({ k: "changed", key: rec.key, rev: rec.vers.length });
        }
        case "get": {
            const map: Record<string, { head: string; text: string } | null> = {};
            for (const id of a.objectIds as string[]) {
                const rec = recOf(state, id);
                map[id] = rec?.live ? { head: head(rec).id, text: head(rec).text } : null;
            }
            return same({ k: "got", map });
        }
        default:
            throw new Error(`no model for ${event.op}`);
    }
}

const sameId = (model: unknown, seen: unknown): boolean => model === seen || (typeof model === "string" && model.startsWith("?"));

/** Whether the answer that was recorded is the one the model gives. A Find that does not vouch for its results (`partial`, `stale`) is held to nothing. */
export function agrees(model: Answer, seen: Answer): boolean {
    if (model.k !== seen.k) return false;
    switch (model.k) {
        case "applied":
            return (model.id === undefined || seen.id === null || sameId(model.id, seen.id)) && (model.prev === undefined || model.prev === seen.prev);
        case "replayed":
            return model.id === undefined || seen.id === null || sameId(model.id, seen.id);
        case "printed":
            return sameId(model.id, seen.id) && model.rev === seen.rev;
        case "content":
            return model.text === seen.text && model.label === seen.label && model.rev === seen.rev;
        case "changed":
            return model.key === seen.key && model.rev === seen.rev;
        case "found": {
            if (seen.outcome !== "complete" || seen.freshness !== "current") return true;
            const mine = (model.results as [string, number, string][]).map((r) => r.join("@")).sort();
            const theirs = (seen.results as [string, number, string][]).map((r) => r.join("@")).sort();
            return mine.length === theirs.length && mine.every((r, at) => r === theirs[at] || (r.startsWith("?") && r.split("@").slice(1).join("@") === (theirs[at] as string).split("@").slice(1).join("@")));
        }
        case "got": {
            const mine = model.map as Record<string, { head: string; text: string } | null>;
            const theirs = seen.map as Record<string, { head: string; text: string } | null>;
            return Object.keys(mine).every((id) => {
                const m = mine[id];
                const t = theirs[id];
                if (m === null || m === undefined) return t === null;
                return t !== null && t !== undefined && sameId(m.head, t.head) && m.text === t.text;
            });
        }
        default:
            return true;
    }
}

/** The ids that the seeding statements' answers told: a put's by its name and text, a correct's by its predecessor and text. */
export function toldIds(events: Event[]): Map<string, string> {
    const ids = new Map<string, string>();
    for (const event of events) {
        if ((event.op === "put" || event.op === "correct") && event.ans.k === "printed") ids.set(`${event.key}|${event.args.text as string}`, event.ans.id as string);
    }
    return ids;
}
type Op = { event: Event; t0: number; t1: number; must: boolean; deadline: number };
const READS = new Set(["find", "read", "get"]);
const STRICT = process.argv.includes("--strict");

/** The calls of a history as the search takes them. `until` cuts the history at an instant: a call that had not ended by then is one with no answer. */
export function opsOf(recorded: Recorded, until = Number.POSITIVE_INFINITY, drop: Set<number> = new Set()): Op[] {
    const ops: Op[] = [];
    for (const event of recorded.events) {
        if (event.t0 > until || drop.has(event.i)) continue;
        // With --strict, a command that said "nothing was written" is held to its word: the call is taken out, so no order may let it take effect.
        if (STRICT && event.ans.k === "unknown" && typeof event.ans.err === "string" && event.ans.err.includes("nothing was written")) continue;
        const answered = event.t1 !== null && event.t1 <= until && event.ans.k !== "unknown";
        if (!answered && READS.has(event.op)) continue;
        const killed = !answered && event.t1 === null && event.life === 0 && recorded.tKill !== null;
        ops.push({ event, t0: event.t0, t1: answered ? (event.t1 as number) : Number.POSITIVE_INFINITY, must: answered, deadline: killed ? (recorded.tKill as number) : Number.POSITIVE_INFINITY });
    }
    return ops.sort((x, y) => x.t0 - y.t0);
}

/** Whether some order explains the answers; `tried` counts the pairs of placed calls and state that the search visited. */
export function hasOrder(ops: Op[], ids: Map<string, string>, limit = 4_000_000): { ok: boolean; tried: number; gaveUp: boolean } {
    const n = ops.length;
    const seen = new Set<string>();
    const interned = new Map<string, number>();
    let tried = 0;
    let gaveUp = false;
    const placed = new Uint8Array(n);
    const musts = ops.filter((op) => op.must).length;
    const search = (state: State, mask: bigint, done: number, latest: number): boolean => {
        if (done === musts) return true;
        const text = canonical(state);
        let name = interned.get(text);
        if (name === undefined) {
            name = interned.size;
            interned.set(text, name);
        }
        const memo = `${mask}|${name}`;
        if (seen.has(memo)) return false;
        seen.add(memo);
        tried += 1;
        if (tried > limit) {
            gaveUp = true;
            return false;
        }
        let first = Number.POSITIVE_INFINITY;
        for (let at = 0; at < n; at += 1) if (!placed[at] && (ops[at] as Op).must) first = Math.min(first, (ops[at] as Op).t1);
        let soonest = Number.POSITIVE_INFINITY;
        for (let at = 0; at < n; at += 1) if (!placed[at] && !(ops[at] as Op).must) soonest = Math.min(soonest, (ops[at] as Op).deadline);
        const open: { at: number; next: State; moved: boolean }[] = [];
        for (let at = 0; at < n; at += 1) {
            const op = ops[at] as Op;
            if (placed[at]) continue;
            if (op.t0 > first) break;
            if (!op.must && latest > op.deadline) continue;
            const stepped = step(state, op.event, ids);
            if (op.must && !agrees(stepped.ans, op.event.ans) && !(stepped.either !== undefined && agrees(stepped.either, op.event.ans))) continue;
            const moved = stepped.next !== state;
            if (!moved && !op.must) continue;
            if (!moved && op.t0 <= soonest) {
                // A call that changes nothing and is answered as this state answers it stands here as well as anywhere later.
                placed[at] = 1;
                const found = search(state, mask | (1n << BigInt(at)), done + 1, Math.max(latest, op.t0));
                placed[at] = 0;
                return found;
            }
            open.push({ at, next: stepped.next, moved });
        }
        for (const choice of open) {
            const op = ops[choice.at] as Op;
            placed[choice.at] = 1;
            const found = search(choice.next, mask | (1n << BigInt(choice.at)), done + (op.must ? 1 : 0), Math.max(latest, op.t0));
            placed[choice.at] = 0;
            if (found) return true;
            if (gaveUp) return false;
        }
        return false;
    };
    const ok = search(EMPTY, 0n, 0, 0);
    return { ok, tried, gaveUp };
}

/** The first answer, in the order of the answers' arrival, behind which no order explains what had been answered until then. */
export function firstBad(recorded: Recorded, ids: Map<string, string>, drop: Set<number> = new Set()): Event | undefined {
    const ends = recorded.events.filter((event) => event.t1 !== null && event.ans.k !== "unknown" && !drop.has(event.i)).sort((x, y) => (x.t1 as number) - (y.t1 as number));
    let low = 0;
    let high = ends.length - 1;
    if (hasOrder(opsOf(recorded, (ends[high] as Event).t1 as number, drop), ids).ok) return undefined;
    while (low < high) {
        const mid = (low + high) >> 1;
        if (hasOrder(opsOf(recorded, (ends[mid] as Event).t1 as number, drop), ids).ok) low = mid + 1;
        else high = mid;
    }
    return ends[low];
}
const EFFECTS = new Set(["applied", "printed", "erased"]);
const line = (event: Event, origin: number): string => {
    const ms = (t: number): string => ((t - origin) / 1e6).toFixed(2);
    const args = JSON.stringify(event.args).replace(/mem_([0-9a-f]{6})[0-9a-f]{26}/g, "mem_$1");
    const ans = JSON.stringify(event.ans).replace(/mem_([0-9a-f]{6})[0-9a-f]{26}/g, "mem_$1");
    return `  #${event.i} ${event.caller} ${event.op}${event.again ? " (sent again)" : ""} ${args} from ${ms(event.t0)} ms to ${event.t1 === null ? "no answer" : `${ms(event.t1)} ms`} -> ${ans}`;
};

/** The shortest cut that this greedy walk finds: the calls up to the first bad answer, less every call without which the rest still has no order. A call that changed the store is kept, so that the cut does not fail for want of a memory's own history. */
export function cut(given: Recorded, ids: Map<string, string>): { bad: Event; kept: Event[] } | undefined {
    const first = firstBad(given, ids);
    if (first === undefined) return undefined;
    const until = first.t1 as number;
    const recorded = JSON.parse(JSON.stringify(given)) as Recorded;
    const bad = recorded.events.find((event) => event.i === first.i) as Event;
    let drop = new Set<number>();
    const fails = (): boolean => !hasOrder(opsOf(recorded, until, drop), ids).ok;
    const inCut = (): Event[] => recorded.events.filter((event) => event.t0 <= until);
    // Which ids name one memory, from what the answers told.
    const family = new Map<string, string>();
    const root = (id: string): string => {
        let at = id;
        while (family.get(at) !== undefined && family.get(at) !== at) at = family.get(at) as string;
        return at;
    };
    const join = (x: string, y: string): void => {
        if (root(x) !== root(y)) family.set(root(x), root(y));
    };
    for (const event of recorded.events) {
        const a = event.args;
        if (event.op === "revise" && event.makes !== undefined) join(typeof event.ans.id === "string" ? event.ans.id : event.makes, a.objectId as string);
        if (event.op === "correct" && event.ans.k === "printed") join(event.ans.id as string, a.id as string);
        if (event.op === "read" && event.ans.k === "changed") join(a.key as string, event.ans.key as string);
        if (event.op === "get" && event.ans.k === "got") for (const [id, got] of Object.entries(event.ans.map as Record<string, { head: string } | null>)) if (got !== null) join(id, got.head);
    }
    const wide = (event: Event): boolean => event.op === "find" || event.op === "get";
    const names = (event: Event): string[] => {
        const a = event.args;
        const made = event.op === "create" ? [typeof event.ans.id === "string" ? event.ans.id : (event.makes as string)] : event.op === "put" ? [event.ans.k === "printed" ? (event.ans.id as string) : ids.get(`${event.key}|${event.args.text as string}`)].filter((id): id is string => id !== undefined) : [];
        const named = [a.objectId, a.id, a.key].filter((id): id is string => typeof id === "string");
        return [...made, ...named].map(root);
    };
    /** Takes one memory out of the cut: every call on it alone, and its place in each Find's results and each get. */
    const without = (memory: string): void => {
        for (const event of inCut()) {
            if (drop.has(event.i)) continue;
            if (!wide(event)) {
                if (event.i !== bad.i && names(event).includes(memory)) drop.add(event.i);
            } else if (event.op === "find" && event.ans.k === "found") {
                event.ans.results = (event.ans.results as [string, number, string][]).filter((result) => root(result[0]) !== memory);
            } else if (event.op === "get") {
                const keep = (event.args.objectIds as string[]).filter((id) => root(id) !== memory);
                event.args.objectIds = keep;
                if (event.ans.k === "got") event.ans.map = Object.fromEntries(Object.entries(event.ans.map as Json).filter(([id]) => keep.includes(id)));
                if (keep.length === 0 && event.i !== bad.i) drop.add(event.i);
            }
        }
    };
    const memories = [...new Set(inCut().filter((event) => !wide(event)).flatMap(names))];
    const held = new Set(wide(bad) ? [] : names(bad));
    for (const memory of memories) {
        if (held.has(memory)) continue;
        const before = JSON.stringify(recorded.events);
        const dropped = new Set(drop);
        without(memory);
        if (!fails()) {
            recorded.events = JSON.parse(before) as Event[];
            drop = dropped;
        }
    }
    // Then single calls: one that only read, or that was answered and changed nothing, goes where the rest still has no
    // order. A call that changed the store, or that may have (no answer), stays, so that the cut does not fail for want
    // of a memory's own history.
    for (const event of inCut()) {
        if (event.i === bad.i || drop.has(event.i)) continue;
        const idle = event.t1 !== null && ["refused", "key_reused", "unchanged", "replayed"].includes(event.ans.k);
        // A put or a create that was never answered and whose memory no other call or answer of the cut names stands alone.
        const named = (id: string): boolean => inCut().some((other) => other.i !== event.i && !drop.has(other.i) && JSON.stringify([other.args, other.ans]).includes(id));
        const alone =
            event.t1 === null &&
            ((event.op === "put" && !ids.has(`${event.key}|${event.args.text as string}`)) || (event.op === "create" && !named(event.makes as string)));
        if (!READS.has(event.op) && !idle && !alone) continue;
        drop.add(event.i);
        if (!fails()) drop.delete(event.i);
    }
    return { bad: recorded.events.find((event) => event.i === first.i) as Event, kept: inCut().filter((event) => !drop.has(event.i)) };
}

const short = (id: unknown): string => (typeof id === "string" ? id.replace(/^(\??mem_[0-9a-f]{6})[0-9a-f]*$/, "$1") : String(id));
/** One call of a cut in a few words, for the list of cuts. */
function brief(event: Event, origin: number): string {
    const a = event.args;
    const ans = event.ans;
    const ms = (t: number): string => ((t - origin) / 1e6).toFixed(1);
    const when = `[${ms(event.t0)}-${event.t1 === null ? "no answer" : ms(event.t1)}]`;
    const word = ans.k === "unknown" ? "no answer" : ans.k;
    let what: string;
    switch (event.op) {
        case "create":
            what = `create -> ${short(ans.id ?? event.makes)} ${word}`;
            break;
        case "revise":
            what = `revise ${short(a.objectId)} -> ${short(ans.id ?? event.makes)} ${word}`;
            break;
        case "archive":
        case "mark":
            what = `${event.op} ${short(a.objectId)} ${word}${ans.prev === undefined ? "" : ` (was ${String(ans.prev)})`}`;
            break;
        case "put":
            what = `put -> ${ans.k === "printed" ? `${short(ans.id)}@${String(ans.rev)}` : word}`;
            break;
        case "correct":
            what = `correct ${short(a.id)}@${String(a.rev)} -> ${ans.k === "printed" ? `${short(ans.id)}@${String(ans.rev)}` : word}`;
            break;
        case "retire":
            what = `retire ${short(a.id)}@${String(a.rev)} ${word}`;
            break;
        case "erase":
            what = `erase ${short(a.key)} ${word}`;
            break;
        case "read":
            what = `read ${short(a.key)}@${String(a.rev)} -> ${ans.k === "content" ? `content "${String(ans.text)}"` : ans.k === "changed" ? `changed ${short(ans.key)}@${String(ans.rev)}` : word}`;
            break;
        case "find":
            what = `find -> ${ans.k === "found" ? `[${(ans.results as [string, number, string][]).map((r) => `${short(r[0])}@${r[1]}`).join(",")}] ${String(ans.outcome)}/${String(ans.freshness)}` : word}`;
            break;
        default:
            what = `get -> ${ans.k === "got" ? Object.entries(ans.map as Record<string, { head: string; text: string } | null>).map(([id, got]) => `${short(id)}: ${got === null ? "missing" : `${short(got.head)} "${got.text}"`}`).join(", ") : word}`;
    }
    return `#${event.i} ${event.caller}${event.again ? " again" : ""} ${what} ${when}`;
}
const CODES: [string, string][] = [
    ["with the marker of the erase", "M"],
    ["the daemon lost during the call, shown by the later answer", "GK*"],
    ["the daemon lost during the call", "GK"],
    ["answered as missing under an earlier id", "G"],
];
const codeOf = (named: string): string => CODES.find(([part]) => named.includes(part))?.[1] ?? "?";

if (import.meta.main) {
    const quiet = process.argv.includes("--quiet");
    const lines = process.argv.includes("--lines");
    const files = process.argv.slice(2).filter((arg) => !arg.startsWith("--"));
    const table = new Map<string, { ordered: number; none: number; gaveUp: number; calls: number; weak: number }>();
    const classes = new Map<string, number>();
    for (const file of files) {
        const recorded = JSON.parse(readFileSync(file, "utf8")) as Recorded;
        const ids = toldIds(recorded.events);
        const result = hasOrder(opsOf(recorded), ids);
        const row = table.get(recorded.kind) ?? { ordered: 0, none: 0, gaveUp: 0, calls: 0, weak: 0 };
        row.calls += recorded.events.length;
        row.weak += recorded.events.filter((event) => event.op === "find" && event.ans.k === "found" && (event.ans.outcome !== "complete" || event.ans.freshness !== "current")).length;
        if (result.gaveUp) row.gaveUp += 1;
        else if (result.ok) row.ordered += 1;
        else row.none += 1;
        table.set(recorded.kind, row);
        if (result.ok && quiet) continue;
        if (!lines) console.log(`${recorded.kind} seed=${recorded.seed} calls=${recorded.events.length} tried=${result.tried} -> ${result.gaveUp ? "GAVE UP" : result.ok ? "one order" : "NO ORDER"}`);
        if (!result.ok && !result.gaveUp) {
            const found = cut(recorded, ids);
            if (found !== undefined) {
                const origin = Math.min(...found.kept.map((event) => event.t0));
                const named = classOf(recorded, found.bad, found.kept);
                classes.set(`${recorded.kind}\t${named}`, (classes.get(`${recorded.kind}\t${named}`) ?? 0) + 1);
                if (lines) {
                    const answered = found.kept.filter((event) => event.i !== found.bad.i && event.t1 !== null && event.t1 <= (found.bad.t1 as number) && ((EFFECTS.has(event.ans.k) && event.op !== "mark" && event.op !== "erase") || event.op === "get"));
                    const other = answered.filter((event) => event.op === "get").pop() ?? answered.pop();
                    console.log(`CUT\t${recorded.kind} ${recorded.seed}\t${codeOf(named)}\t${found.kept.map((event) => brief(event, origin)).join("; ")}\tno order behind #${found.bad.i}; the two answers: #${other?.i ?? "?"} and #${found.bad.i}`);
                    continue;
                }
                console.log(` shortest cut found (${found.kept.length} calls); the answer behind which no order is left is #${found.bad.i} (${named}):`);
                for (const event of found.kept) console.log(line(event, origin));
            }
        }
    }
    console.log("kind\thistories\tone order\tno order\tgave up\tcalls\tfinds that vouch for less");
    for (const [kind, row] of table) console.log(`${kind}\t${row.ordered + row.none + row.gaveUp}\t${row.ordered}\t${row.none}\t${row.gaveUp}\t${row.calls}\t${row.weak}`);
    if (classes.size > 0) console.log("kind\twhat the first answer without an order was\thistories");
    for (const [named, count] of [...classes].sort()) console.log(`${named}\t${count}`);
}
