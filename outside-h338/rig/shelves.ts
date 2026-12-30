// Six shelves on one data root, one of them (the stuck one) put into a state, and the same Find asked by the line mode and the tool mode.
import { appendFileSync } from "node:fs";
import { Gateway, Tools, WORDS, SCR, Pair, host, median, put, seed, seedMany, startDaemon, stopDaemon } from "./lib";

export const SHELVES = ["personal", "project", "task", "team", "shared", "org"];
export const ALIASES = ["task", "team", "shared", "org"];
export const workspaceOf = (shelf: string) => (shelf === "personal" || shelf === "project" ? "proj" : `ws-${shelf}`);
const NEAR = "quorvane zintrel";

export interface Store { root: string; label: Map<string, string>; pairs: Map<string, Pair> }

export function expiredSummary(text: string): string {
    return `Trigger: ${text}\nRejected strategy: ask twice\nRejection reason: it was slow\nExpires at: 1000`;
}

/** Seeds three rows a shelf, round by round, so that recency interleaves the shelves; `state` and `stuck` change the stuck shelf's rows. */
export async function build(root: string, stuck: string, state: string, big = 10_000): Promise<Store> {
    await startDaemon(root);
    const label = new Map<string, string>();
    const pairs = new Map<string, Pair>();
    const own = (shelf: string) => (shelf === "personal" ? "aun" : undefined);
    for (let i = 1; i <= 3; i++) {
        for (const shelf of SHELVES) {
            if (shelf === stuck && state === "empty") continue;
            const expired = shelf === stuck && state === "expired";
            const text = `${WORDS} ${shelf} note ${i}`;
            const statement = put(workspaceOf(shelf), `${shelf}-${i}`, expired ? expiredSummary(text) : text, own(shelf), expired ? "REJECTED_APPROACH" : "DECISION");
            const pair = await seed(root, statement);
            label.set(pair.object_id, `${shelf}-${i}`);
            pairs.set(`${shelf}-${i}`, pair);
        }
    }
    if (state === "near" || state === "equal") {
        const words = state === "near" ? NEAR : WORDS;
        const statements = Array.from({ length: big }, (_, n) => put(workspaceOf(stuck), `${stuck}-x${n}`, `${words} ${stuck} filler ${n}`, own(stuck)));
        const from = performance.now();
        const written = await seedMany(root, statements);
        written.forEach((pair, n) => label.set(pair.object_id, `${stuck}-x`));
        console.error(`seeded ${big} rows in ${((performance.now() - from) / 1000).toFixed(1)} s`);
    }
    if (state === "retired") {
        for (let i = 1; i <= 3; i++) {
            const pair = pairs.get(`${stuck}-${i}`)!;
            const statement: Record<string, unknown> = { workspace: workspaceOf(stuck), existing_project: false, write: { retire: { memory: pair } } };
            if (own(stuck)) Object.assign(statement, { author: "aun", own: true });
            await seed(root, statement);
        }
    }
    if (state === "deleted") {
        const deleted = await host(root, ["workspace", "delete-memory", "--workspace", workspaceOf(stuck), "--operator", "h338"]);
        console.error(`delete-memory: ${deleted.code} ${deleted.out.trim()} ${deleted.err.trim()}`);
    }
    if (state === "unread-record" || state === "unread-scope" || state.startsWith("us-")) {
        await stopDaemon(root);
        const db = `${SCR}/${root}/eidnara/context/kernel/kernel.sqlite`;
        const id = pairs.get(`${stuck}-2`)!.object_id;
        const scope = `(select scope_id from decisions where object_id = '${id}')`;
        const variants: Record<string, string> = {
            "us-setvalues": `update scope_term set set_values = x'ff' where scope_id = ${scope} and ordinal = (select max(ordinal) from scope_term where scope_id = ${scope})`,
            "us-payload": `update scope_term set payload = x'ff' where scope_id = ${scope} and ordinal = (select max(ordinal) from scope_term where scope_id = ${scope})`,
            "us-dropentity": `delete from scope_term where scope_id = ${scope} and dimension = 'entity'`,
            "us-dimension": `update scope_term set dimension = 'entitx' where scope_id = ${scope} and dimension = 'entity'`,
            "us-operator1": `update scope_term set operator = 'between' where scope_id = ${scope} and dimension = 'entity'`,
            "us-operator0": `update scope_term set operator = 'between' where scope_id = ${scope} and dimension = 'project'`,
        };
        const sql = state === "unread-record"
            ? `update decisions set decision_payload = x'7b2273756d6d617279223a' where object_id = '${id}'; select changes();`
            : state === "unread-scope" ? `update scope_term set operator = 'between' where scope_id = (select scope_id from decisions where object_id = '${id}'); select changes();` : `${variants[state]}; select changes();`;
        const ran = Bun.spawnSync(["sqlite3", db, sql]);
        console.error(`sqlite3: ${ran.exitCode} changes=${ran.stdout.toString().trim()} ${ran.stderr.toString().trim()}`);
        await startDaemon(root, false);
    }
    return { root, label, pairs };
}

export function shown(store: Store, answer: any) {
    return {
        results: (answer.results ?? []).map((r: any) => store.label.get(r.key) ?? `?${r.key}`),
        scopes: (answer.results ?? []).map((r: any) => r.provenance?.scope ?? ""),
        reports: Object.fromEntries((answer.sources ?? []).map((s: any) => [s.source, `${s.outcome}${s.gap ? `/${s.gap}` : ""}${s.freshness ? `/${s.freshness}` : ""}`])),
        refusal: answer.refusal,
    };
}

export const ORDERS: Record<string, string[]> = {
    first: ["team", "memory", "task", "shared", "org"],
    middle: ["memory", "task", "team", "shared", "org"],
    last: ["memory", "task", "shared", "org", "team"],
};
export const REACH = ALIASES.map((source) => ({ source, workspace: `ws-${source}` }));

export function record(file: string, value: unknown) {
    appendFileSync(`${SCR}/out/${file}`, `${JSON.stringify(value)}\n`);
}

/** Asks one Find `times` times behind one that is not counted; the last answer and the times. */
export async function asked(gateway: Gateway, sources: string[], limit: number, deadline: number, times = 9) {
    await gateway.find(WORDS, sources, limit, deadline);
    const ms: number[] = [];
    let last: any;
    for (let i = 0; i < times; i++) {
        const { answer, ms: took } = await gateway.find(WORDS, sources, limit, deadline);
        ms.push(took);
        last = answer;
    }
    return { answer: last, median: median(ms), min: Math.min(...ms), max: Math.max(...ms) };
}

export { Gateway, Tools, WORDS, SCR, host, median, stopDaemon, seed, seedMany, put };
