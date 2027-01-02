#!/usr/bin/env bun
/**
 * h704 table: the physical count (census) and the kernel's count (ledger) of one day, joined by place.
 *
 *   bun table.ts <runDir> <name> <S>
 *
 * A place is a rule over the path, written as a person's default layout has it. Each entry and each written path falls
 * under the first rule that takes it; one that no rule takes is printed as UNPLACED, so the world is closed.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [RUN, NAME, S] = process.argv.slice(2) as [string, string, string];

import { readdirSync } from "node:fs";

const POINTS = readdirSync(join(RUN, "census"))
    .filter((name) => name.endsWith(".json"))
    .map((name) => name.slice(0, -5))
    .sort();
const LAST = POINTS.at(-1) as string;

const norm = (path: string): string =>
    path
        .replace(`${S}/h/${NAME}`, "~")
        .replace(`${S}/t/${NAME}`, "$TMP")
        .replace(`${S}/runs/${NAME}`, "<RUN>")
        .replace(`${S}/install`, "<INSTALL>")
        .replace(/opencode-e2e-[a-z0-9]+/g, "<E>")
        .replace(/pi-e2e-\d+-[a-z0-9]+/g, "<P>");

/** [rule, place as a person has it, whose it is] */
const RULES: readonly [RegExp, string, string][] = [
    [
        /^<RUN>|^\/dev\/null$|^\/proc\/|^\/sys\/|^~\/\.bun(\/|$)|^\$TMP\/eidnara-tls-front|^~\/\.cache(\/eidnara(\/e2e.*)?)?$|^~\/\.npm\/_logs|^\$TMP\/(<E>|<P>)(\/(cache|config|data|work|\.pi|\.pi\/agent|\.pi\/agent\/extensions))?$|^\$TMP$|^~$/,
        "(the seat's own: runner, census, TLS front, pinned Pi install, the run's directories)",
        "seat",
    ],
    [
        /^\$TMP\/<E>\/data\/search-admission(\/|$)/,
        "DATA/search-admission/{runtime-manifest.json,campaign-evidence.json}: the seat's test-only records that set ranked search up",
        "seat",
    ],
    [/^\$TMP\/<E>\/work(\/|$)/, "the project: its files and its .git", "person"],
    [
        /^\$TMP\/(<E>|<P>)\/config\/eidnara(\/|$)/,
        "~/.config/eidnara/eidnara.jsonc (the user file)",
        "person",
    ],
    [
        /^\$TMP\/<E>\/data\/\.eidnara-coordination\/eidnara\.log(\.1)?$/,
        "DATA/.eidnara-coordination/eidnara.log[.1] (daemon's log; its standard output and error)",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/\.eidnara-coordination(\/|$)/,
        "DATA/.eidnara-coordination/{lifetime,transaction}.lock",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context\/store\.db(-wal|-shm|-journal)?$/,
        "DATA/eidnara/context/store.db (+-wal,-shm,-journal): Memory Store",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context\/\.inspect-/,
        "DATA/eidnara/context/.inspect-*/store.db (+-wal,-shm): a copy of the Memory Store that a start makes and removes",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context\/kernel\/kernel\.sqlite(-wal|-shm|-journal)?$/,
        "DATA/eidnara/context/kernel/kernel.sqlite (+-wal,-shm,-journal): Kernel store (memories)",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context\/kernel\/artifacts(\/|$)/,
        "DATA/eidnara/context/kernel/artifacts/{objects,tmp}: artifact files of the Kernel store",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context\/kernel\/purge-intent\.jsonl$/,
        "DATA/eidnara/context/kernel/purge-intent.jsonl",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context\/kernel(\/|$)/,
        "DATA/eidnara/context/kernel/{acknowledged-commits,leases/*.lease,.dir-*.tmp}",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context\/model-context-limits(\/|$)/,
        "DATA/eidnara/context/model-context-limits/<harness>-<id>.json (plugin)",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context\/rpc(\/|$)/,
        "DATA/eidnara/context/rpc/<id>/port-<pid>-*.json (plugin; while a harness runs)",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context\/opened-pi(\/|$)/,
        "DATA/eidnara/context/opened-pi/<digest>-<digest>.json (Pi plugin: note of an opened session file)",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/context(\/[^/]*\.lease[^/]*)?$/,
        "DATA/eidnara/context/<id>.lease",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/model_execution\/runs\//,
        "DATA/eidnara/model_execution/runs/<run>/: the home of one model run of the daemon (a harness's own stores, made and removed)",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/model_execution(\/|$)/,
        "DATA/eidnara/model_execution/{cwd,runs,<pid>-<id>}",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/run(\/|$)/,
        "DATA/eidnara/run/{connection.json,host-lifecycle.json,setup.sock}",
        "eidnara",
    ],
    [/^\$TMP\/<E>\/data\/eidnara\/sqlite-tmp(\/|$)/, "DATA/eidnara/sqlite-tmp/", "eidnara"],
    [
        /^\$TMP\/<E>\/data\/eidnara\/host-bootstrap(\/|$)/,
        "DATA/eidnara/host-bootstrap/<version>/<digest> (plugin: the launcher's copy)",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/lifecycle(\/|$)/,
        "DATA/eidnara/lifecycle/{current-profile.json,generations/<digest>/payload/...}: the payload's copy",
        "eidnara",
    ],
    [
        /^\$TMP\/<E>\/data\/eidnara\/harness-closures(\/|$)/,
        "DATA/eidnara/harness-closures/<digest>/files/...: a copy of the harness's own program",
        "eidnara",
    ],
    [/^\$TMP\/<E>\/data\/eidnara(\/|$)/, "DATA/eidnara/ (other)", "eidnara"],
    [
        /^\$TMP\/<E>\/data\/search-(families|lifecycle)(\/|$)/,
        "DATA/search-families, DATA/search-lifecycle",
        "eidnara",
    ],
    [
        /^\$TMP\/eidnara-\d+\/(opencode|pi)(\/data-home-[0-9a-f]{16})?\/eidnara\.log(\.1)?$/,
        "TMP/eidnara-<uid>/<harness>[/data-home-<16 hex>]/eidnara.log[.1] (plugin's log)",
        "eidnara",
    ],
    [
        /^\$TMP\/eidnara-capture-/,
        "TMP/eidnara-capture-XXXXXX/{opencode.json,.git/}: the folder of one reading for memory (OpenCode plugin; made and removed)",
        "eidnara",
    ],
    [/^\$TMP\/eidnara-\d+(\/|$)/, "TMP/eidnara-<uid>/ (directories)", "eidnara"],
    [
        /^\$TMP\/jiti(\/|$)/,
        "TMP/jiti/*.mjs: Pi's loader's compiled copy of Eidnara's plugin",
        "harness-for-eidnara",
    ],
    [
        /^\$TMP\/node-compile-cache(\/|$)/,
        "TMP/node-compile-cache/<node>-<uid>/*: Node's code cache (Pi)",
        "harness",
    ],
    [
        /^\$TMP\/\.(bun-\d+-)?[0-9a-f]+(-[0-9A-F]+)?\.(node|so)$/,
        "TMP/.bun-<uid>-<hash>.{node,so} and TMP/.<hash>-<n>.{node,so}: native libraries that OpenCode's runtime unpacks",
        "harness",
    ],
    [/^\$TMP\/opencode(\/|$)/, "TMP/opencode/ (OpenCode's own, empty)", "harness"],
    [
        /^\$TMP\/<E>\/data\/opencode\/opencode\.db(-wal|-shm|-journal)?$/,
        "DATA/opencode/opencode.db (+-wal,-shm,-journal): OpenCode's own store",
        "harness",
    ],
    [
        /^\$TMP\/<E>\/data\/opencode\/snapshot(\/|$)/,
        "DATA/opencode/snapshot/<project>/: OpenCode's own copies of the project's files (a git store)",
        "harness",
    ],
    [
        /^\$TMP\/<E>\/data\/opencode(\/|$)/,
        "DATA/opencode/{log/*.log,repos,...}: OpenCode's own",
        "harness",
    ],
    [
        /^\$TMP\/<E>\/config(\/|$)/,
        "~/.config/opencode/{opencode.json,package.json,node_modules/...}: OpenCode's configuration and the packages it installs there",
        "harness",
    ],
    [/^\$TMP\/<E>\/cache(\/|$)/, "~/.cache/{opencode,bun}/...: OpenCode's own caches", "harness"],
    [
        /^~\/\.local\/state\/opencode(\/|$)|^~\/\.local(\/state)?$/,
        "~/.local/state/opencode/locks/...: OpenCode's own",
        "harness",
    ],
    [
        /^~\/\.npm(\/|$)/,
        "~/.npm/_cacache/...: npm's cache, filled by OpenCode's installs",
        "harness",
    ],
    [
        /^\$TMP\/<P>\/\.pi\/agent\/sessions(\/|$)/,
        "~/.pi/agent/sessions/<project>/<time>_<id>.jsonl: Pi's own transcript",
        "harness",
    ],
    [
        /^\$TMP\/<P>\/\.pi\/agent(\/|$)/,
        "~/.pi/agent/{settings.json,models.json,auth.json,models-store.json,*.lock}: Pi's own",
        "harness",
    ],
    [/^\$TMP\/<P>(\/|$)/, "Pi's home (other)", "harness"],
    [
        /^memfd:|^\/memfd:/,
        "memfd:<name> (memory without a name on disk: the shared-memory ring, a runtime's pipes)",
        "memory",
    ],
];

interface Entry {
    p: string;
    t: string;
    size: number;
    sha256?: string;
    hits?: Record<string, number>;
    sqlite?: { tables: Record<string, number> };
}
interface Census {
    entries: Entry[];
    cells: {
        file: string;
        table: string;
        column: string;
        needle: string;
        rows: number;
        inflated: number;
    }[];
}
interface LedgerPlace {
    path: string;
    ops: Record<string, number>;
    programs: Record<string, number>;
    gone: boolean;
}
interface Row {
    place: string;
    whose: string;
    atEnd: number;
    bytesAtEnd: number;
    newAtEnd: number;
    written: number;
    gone: number;
    writers: Set<string>;
    ops: Set<string>;
    marks: Map<string, Set<string>>;
    samples: string[];
}

const census = Object.fromEntries(
    POINTS.map((point) => [
        point,
        JSON.parse(readFileSync(join(RUN, "census", `${point}.json`), "utf8")) as Census,
    ]),
);
const ledger = JSON.parse(readFileSync(join(RUN, "ledger.json"), "utf8")) as {
    places: LedgerPlace[];
};
const rows = new Map<string, Row>();
const unplaced: string[] = [];
const rowOf = (path: string): Row | undefined => {
    const rule = RULES.find(([shape]) => shape.test(path));
    if (!rule) {
        unplaced.push(path);
        return undefined;
    }
    const [, place, whose] = rule;
    let row = rows.get(place);
    if (!row) {
        row = {
            place,
            whose,
            atEnd: 0,
            bytesAtEnd: 0,
            newAtEnd: 0,
            written: 0,
            gone: 0,
            writers: new Set(),
            ops: new Set(),
            marks: new Map(),
            samples: [],
        };
        rows.set(place, row);
    }
    return row;
};

const before = new Map((census["s0-before"] as Census).entries.map((entry) => [entry.p, entry]));
for (const entry of (census[LAST] as Census).entries) {
    const path = norm(entry.p);
    const row = rowOf(path);
    if (!row) continue;
    if (entry.t === "f") {
        row.atEnd += 1;
        row.bytesAtEnd += entry.size;
    }
    const old = before.get(entry.p);
    if (!old || old.sha256 !== entry.sha256) {
        if (entry.t === "f") row.newAtEnd += 1;
        if (row.samples.length < 3 && entry.t === "f") row.samples.push(path);
    }
}
for (const point of POINTS.slice(1)) {
    for (const entry of (census[point] as Census).entries) {
        if (!entry.hits) continue;
        const row = rowOf(norm(entry.p));
        if (!row) continue;
        for (const key of Object.keys(entry.hits)) {
            const at = row.marks.get(key) ?? new Set<string>();
            at.add(point.slice(0, 2));
            row.marks.set(key, at);
        }
    }
}
for (const place of ledger.places) {
    const programs = Object.keys(place.programs).filter((name) => !name.startsWith("seat: census"));
    if (programs.length === 0) continue;
    const row = rowOf(norm(place.path));
    if (!row) continue;
    row.written += 1;
    if (place.gone) row.gone += 1;
    for (const name of programs) row.writers.add(name);
    for (const op of Object.keys(place.ops)) row.ops.add(op);
}

const lines = [
    "place\twhose\tfiles at end\tbytes at end\tnew or changed files at end\tpaths written (ledger)\tof those gone again\twriters (ledger)\tmarks found, by point",
];
for (const row of [...rows.values()].sort((a, b) =>
    a.whose + a.place < b.whose + b.place ? -1 : 1,
)) {
    const marks = [...row.marks.entries()]
        .map(([key, at]) => `${key}@${[...at].join(",")}`)
        .join("; ");
    lines.push(
        [
            row.place,
            row.whose,
            row.atEnd,
            row.bytesAtEnd,
            row.newAtEnd,
            row.written,
            row.gone,
            [...row.writers].sort().join(", "),
            marks,
        ].join("\t"),
    );
}
writeFileSync(join(RUN, "table.tsv"), `${lines.join("\n")}\n`);
writeFileSync(join(RUN, "unplaced.txt"), `${[...new Set(unplaced)].sort().join("\n")}\n`);

// The stores, table by table: rows at each point, and the cells that hold a mark at the end.
const stores: string[] = [
    "store\ttable\trows at each point behind the first\tmark places at the end (column: mark rows/inflated)",
];
const last = census[LAST] as Census;
for (const entry of last.entries.filter(({ sqlite }) => sqlite)) {
    for (const table of Object.keys(entry.sqlite?.tables ?? {}).sort()) {
        const counts = POINTS.slice(1).map(
            (point) =>
                (census[point] as Census).entries.find(({ p }) => p === entry.p)?.sqlite?.tables[
                    table
                ] ?? "-",
        );
        const cells = last.cells
            .filter((cell) => cell.file === entry.p && cell.table === table)
            .map((cell) => `${cell.column}: ${cell.needle} ${cell.rows}/${cell.inflated}`);
        stores.push([norm(entry.p), table, counts.join(","), cells.join("; ")].join("\t"));
    }
}
writeFileSync(join(RUN, "stores.tsv"), `${stores.join("\n")}\n`);
console.log(
    `table: ${rows.size} places, ${new Set(unplaced).size} unplaced paths, ${stores.length - 1} tables`,
);
