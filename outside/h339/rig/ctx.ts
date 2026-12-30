// Seat h339: one playing of the isolation set's rows by people. A World is the data roots of one playing (the one that
// everybody shares, and one each for those rows that say "a data root for each"), the operator who starts each daemon,
// and the record of what the people saw, one line a row.
import { Database } from "bun:sqlite";
import { appendFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { type Env, host, put, seed, Tools, type Written } from "./gw";
import { run } from "./lib";
import { at, person, type Person, rootDir, S } from "./people";

export interface Saw {
    row: string;
    road: string;
    saw: string;
    /** true: the people saw what the row's case asserts; false: they saw something else; null: no person reaches the row as stated. */
    same: boolean | null;
    ms: number;
}

export class World {
    readonly roots: Record<string, string> = {};
    readonly ops: Record<string, Person> = {};
    readonly keep = new Map<string, unknown>();
    /** The launches that were refused with `daemon_busy` and tried again. */
    readonly busy: string[] = [];
    readonly sawFile: string;
    readonly t0 = Date.now();
    constructor(readonly tag: string) {
        mkdirSync(`${S}/out`, { recursive: true });
        this.sawFile = `${S}/out/saw-${tag}.jsonl`;
        writeFileSync(this.sawFile, "");
    }

    private readonly rootsMade = new Map<string, Promise<string>>();
    private readonly castMade = new Map<string, Promise<Person>>();
    /** The data root of a name, with a daemon that its operator started with `eidnara daemon start`. */
    root(name: string, more: Record<string, unknown> = {}): Promise<string> {
        const held = this.rootsMade.get(name);
        if (held) return held;
        const made = (async (): Promise<string> => {
            const dir = rootDir(`${this.tag}${name}`);
            const op = await person(`${this.tag}-op-${name}`, null, dir, more);
            this.ops[name] = op;
            const started = run("eidnara", ["daemon", "start"], op.env, `${S}/i`);
            if (!started.out.includes("running")) throw new Error(`the daemon of ${name} did not start: ${started.out.slice(0, 400)}`);
            writeFileSync(`${dir}/eidnara/portable-seeding.marker`, "");
            this.roots[name] = dir;
            return dir;
        })();
        this.rootsMade.set(name, made);
        return made;
    }
    op(name = "m"): Person {
        return this.ops[name] as Person;
    }
    /** A person of the cast: one home for the whole playing. `id` is `<case>:<name>`; the user file names `principal`. */
    who(id: string, principal: string | null | undefined = undefined, rootName = "m", more: Record<string, unknown> = {}): Promise<Person> {
        const name = id.includes(":") ? (id.split(":")[1] as string) : id;
        const named = principal === undefined ? name : principal;
        const home = `${this.tag}-${id.replace(":", "-")}`;
        const first = this.castMade.get(home) ?? (async (): Promise<Person> => person(home, named, await this.root(rootName), more))();
        if (!this.castMade.has(home)) this.castMade.set(home, first);
        const key = `${home}@${rootName}`;
        const held = this.castMade.get(key);
        if (held) return held;
        const made = (async (): Promise<Person> => {
            const base = await first;
            const root = await this.root(rootName);
            return base.root === root ? base : at(base, root);
        })();
        this.castMade.set(key, made);
        return made;
    }
    /** The operator's seeding statement at a root: a note to the workspace, or (own) for its author alone. */
    note(rootName: string, workspace: string, name: string, text: string, author?: string, own = false, more: Record<string, unknown> = {}): Written {
        for (let attempt = 1; ; attempt += 1) {
            const done = put(this.op(rootName).env, workspace, name, text, { ...(author ? { author } : {}), ...(own ? { own: true } : {}), ...more });
            if (done.ok || !/daemon_busy|connections_full/.test(done.out) || attempt >= 8) return done;
            this.busy.push(`${new Date().toISOString().slice(11, 19)} a seeding statement for ${workspace}`);
            Bun.sleepSync(1500);
        }
    }
    async tools(p: Person, workspace: string, more: Record<string, unknown> = {}, principal?: string): Promise<Tools> {
        for (let attempt = 1; ; attempt += 1) {
            const opened = await Tools.open(p.env, Tools.bindOf(workspace, principal ?? p.principal ?? p.name, more));
            if (opened.tools) return opened.tools;
            if (!String(opened.refused).includes("daemon_busy") || attempt >= 8) throw new Error(`launch refused: ${opened.refused} (status ${opened.status})`);
            this.busy.push(`${new Date().toISOString().slice(11, 19)} ${p.name} ${workspace}`);
            await new Promise((r) => setTimeout(r, 1500));
        }
    }
    see(row: string, road: string, saw: string, same: boolean | null, t = Date.now()): void {
        const line: Saw = { row, road, saw, same, ms: Date.now() - t };
        appendFileSync(this.sawFile, `${JSON.stringify({ ...line, at: new Date().toISOString().slice(11, 19) })}\n`);
        console.log(`[${this.tag} ${((Date.now() - this.t0) / 1000).toFixed(0)}s] ${row} ${same === null ? "n/a " : same ? "same" : "DIFF"} ${road}: ${saw.slice(0, 220)}`);
    }
    /** Runs a row; a row that throws is recorded with what it threw. */
    async row(row: string, road: string, play: () => Promise<{ saw: string; same: boolean | null }>): Promise<void> {
        const t = Date.now();
        try {
            const done = await play();
            this.see(row, road, done.saw, done.same, t);
        } catch (error) {
            this.see(row, road, `the play stopped: ${String(error instanceof Error ? error.message : error).slice(0, 500)}`, false, t);
        }
    }
}

/** The files under a data root that hold `needle` as plain bytes (grep -r -l -a -F), relative to the root. */
export function grepRoot(root: string, needle: string): string[] {
    const done = Bun.spawnSync(["grep", "-r", "-l", "-a", "-F", "--", needle, root]);
    return done.stdout.toString().split("\n").filter(Boolean).map((f) => f.slice(root.length + 1)).sort();
}

/** The rows of both stores that name `needle` in any column, by table. Read-only. */
export function rowsNaming(root: string, needle: string): Record<string, number> {
    const out: Record<string, number> = {};
    for (const [short, file] of [["kernel", `${root}/eidnara/context/kernel/kernel.sqlite`], ["store", `${root}/eidnara/context/store.db`]] as const) {
        if (!existsSync(file)) continue;
        const db = new Database(file, { readonly: true });
        db.run("PRAGMA busy_timeout = 5000");
        const tables = db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").all();
        for (const { name } of tables) {
            const columns = db.query<{ name: string }, []>(`PRAGMA table_info("${name}")`).all().map((c) => c.name);
            if (columns.length === 0) continue;
            const where = columns.map((c) => `CAST("${c}" AS TEXT) LIKE ?1`).join(" OR ");
            try {
                const n = db.query<{ n: number }, [string]>(`SELECT COUNT(*) AS n FROM "${name}" WHERE ${where}`).get(`%${needle}%`)?.n ?? 0;
                if (n > 0) out[`${short}.${name}`] = n;
            } catch {
                /* a table that cannot be read this way is left out */
            }
        }
        db.close();
    }
    return out;
}

export const sameSet = (a: string[], b: string[]): boolean => a.length === b.length && [...a].sort().every((v, i) => v === [...b].sort()[i]);
export { host, seed, Tools, type Env, type Written };
