// cells.ts LAB [STATE_DIR]: the cells of seat h232's table for one state: for each place on the list, how many rows or
// files hold the rule's own sentence (either revision), how many hold the word in other text, and how many hold the
// SHA-256 of one of the ten (Pi) or nine (OpenCode) texts that held the sentence at the day's end. Works on a copy of
// the state. Writes <S>/cells/LAB.json.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const S = "/data/tsw/tmp/h232.s3sLaR";
const lab = process.argv[2] as string;
const source = process.argv[3] ?? (lab === "state0" ? join(S, "state0") : join(S, `state-${lab}`));
const work = join(S, "scan-work", `cells-${lab}`);
spawnSync("rm", ["-rf", work]);
mkdirSync(work, { recursive: true });
spawnSync("rsync", ["-a", `${source}/`, `${work}/`]);

const H = {
    P: { word: "vorpaquin", rule: "ledger export through the vorpaquin relay", new1: "kestrimol", new2: "tamberlux" },
    O: { word: "selmbrudak", rule: "invoice archive on the selmbrudak volume", new1: "dravenquil", new2: "ospreywick" },
} as const;
const needles = JSON.parse(readFileSync(process.env.H232_NEEDLES ?? join(S, "needles.json"), "utf8")) as Array<{ group: string; text: string }>;
const digests = { P: needles.filter((n) => n.group === "P.ruledigest").map((n) => n.text), O: needles.filter((n) => n.group === "O.ruledigest").map((n) => n.text) };

type Cell = { rule: number; word: number; digest: number; fresh: number };
const out: Record<string, Record<string, Cell>> = {};
const put = (place: string, h: "P" | "O", kind: keyof Cell, n: number) => {
    out[place] ??= { P: { rule: 0, word: 0, digest: 0, fresh: 0 }, O: { rule: 0, word: 0, digest: 0, fresh: 0 } };
    (out[place] as Record<string, Cell>)[h]![kind] += n;
};
const dec = new TextDecoder("latin1");
const text = (value: unknown): string => (typeof value === "string" ? value : value instanceof Uint8Array ? dec.decode(value) : "");
const classify = (place: string, value: string, n = 1) => {
    for (const h of ["P", "O"] as const) {
        if (value.includes(H[h].rule)) put(place, h, "rule", n);
        else if (value.includes(H[h].word)) put(place, h, "word", n);
        if (digests[h].some((digest) => value.includes(digest))) put(place, h, "digest", n);
        if (value.includes(H[h].new1) || value.includes(H[h].new2)) put(place, h, "fresh", n);
    }
};
const rows = (db: Database, sql: string): Record<string, unknown>[] => {
    try {
        return db.query(sql).all() as Record<string, unknown>[];
    } catch (error) {
        return [{ error: String(error).slice(0, 100) }];
    }
};
const one = (pattern: string): string | undefined => {
    const run = spawnSync("bash", ["-c", `ls ${pattern} 2>/dev/null | head -1`], { encoding: "utf8" });
    return run.stdout.trim() || undefined;
};

// The Kernel store
const kernelFile = join(work, "d/eidnara/context/kernel/kernel.sqlite");
if (existsSync(kernelFile)) {
    const kernel = new Database(kernelFile, { readonly: true });
    for (const row of rows(kernel, "select r.domain_id, d.decision_payload p from decisions d join object_registry r on r.object_id = d.object_id")) {
        const place = row.domain_id === "user-statements" ? "K2 kernel.sqlite decisions: statement records (stm_)" : "K1 kernel.sqlite decisions: memory revisions";
        classify(place, text(row.p));
    }
    for (const row of rows(kernel, "select artifact_digest p from evidence_meta")) classify("K6 kernel.sqlite evidence_meta.artifact_digest", text(row.p));
    for (const row of rows(kernel, "select observation_payload p from observations")) classify("K7 kernel.sqlite observations.observation_payload (source descriptors)", text(row.p));
    kernel.close();
    const raw = readFileSync(kernelFile).toString("latin1");
    for (const h of ["P", "O"] as const) put("K8 kernel.sqlite, bytes of the file (free pages too)", h, "rule", raw.split(H[h].rule).length - 1);
}
const objects = join(work, "d/eidnara/context/kernel/artifacts/objects");
if (existsSync(objects)) {
    for (const dir of readdirSync(objects)) {
        for (const file of readdirSync(join(objects, dir))) {
            const value = readFileSync(join(objects, dir, file)).toString("utf8");
            const place =
                value.startsWith("User stated: ") || value.startsWith("Assistant reported: ") || value.startsWith("{")
                    ? "K3 artifact objects: a memory's summary or rationale"
                    : /Found \d+ results|It says:|Memory: the fused/.test(value)
                      ? "K5 artifact objects: a captured tool output or reply that shows the memory"
                      : "K4 artifact objects: a captured message or tool result";
            classify(place, value);
        }
    }
}
// The Memory Store
const storeFile = join(work, "d/eidnara/context/store.db");
if (existsSync(storeFile)) {
    const store = new Database(storeFile, { readonly: true });
    const plan: Array<[string, string]> = [
        ["M1 store.db tags.source_bytes (a session's stored history)", "select source_bytes p from tags"],
        ["M2 store.db history_segments (the fold's summary)", "select content || char(10) || coalesce(p1,'') || char(10) || coalesce(p2,'') p from history_segments"],
        ["M3 store.db cache_state.core_state (the block a session was given)", "select core_state p from cache_state"],
        ["M4 store.db notes.content", "select content p from notes"],
        ["M5 store.db changefeed.full_row_snapshot", "select full_row_snapshot p from changefeed"],
        ["M6 store.db memory_capture_jobs.text (the capture queue)", "select text p from memory_capture_jobs"],
    ];
    for (const [place, sql] of plan) for (const row of rows(store, sql)) classify(place, text(row.p));
    store.close();
    const raw = readFileSync(storeFile).toString("latin1");
    for (const h of ["P", "O"] as const) put("M7 store.db, bytes of the file (free pages too)", h, "rule", raw.split(H[h].rule).length - 1);
}
// The search projection: every family that stands, and the seed
const search = (file: string, tag: string) => {
    const db = new Database(file, { readonly: true });
    for (const row of rows(db, "select bytes p from payloads")) classify(`${tag}1 payloads.bytes`, text(row.p));
    for (const row of rows(db, "select c0 p from lexical_content")) classify(`${tag}2 lexical (full-text index)`, text(row.p));
    for (const row of rows(db, "select p.bytes p from occurrence_vectors v join occurrences o on o.occurrence_id = v.occurrence_id join payloads p on p.payload_id = o.payload_id")) classify(`${tag}3 occurrence_vectors (an embedding of the text)`, text(row.p));
    for (const row of rows(db, "select source_artifact_digest || ' ' || payload_id p from occurrences")) classify(`${tag}4 occurrences (digests)`, text(row.p));
    for (const row of rows(db, "select artifact_digest p from retirement_dispositions")) classify(`${tag}5 retirement_dispositions.artifact_digest`, text(row.p));
    for (const row of rows(db, "select p.bytes p from occurrences o join payloads p on p.payload_id = o.payload_id where o.occurrence_id in (select occurrence_id from occurrence_tombstones)")) classify(`${tag}6 of these, occurrences with a tombstone`, text(row.p));
    db.close();
};
const families = join(work, "d/search-families");
if (existsSync(families)) for (const family of readdirSync(families)) if (existsSync(join(families, family, "search/search.sqlite"))) search(join(families, family, "search/search.sqlite"), "S");
const seeds = join(work, "d/eidnara/lifecycle/generations");
if (existsSync(seeds)) for (const seed of readdirSync(seeds)) if (existsSync(join(seeds, seed, "search.sqlite"))) search(join(seeds, seed, "search.sqlite"), "G");
// OpenCode's own store and Pi's own files
const ocFile = join(work, "d/opencode/opencode.db");
if (existsSync(ocFile)) {
    const oc = new Database(ocFile, { readonly: true });
    for (const row of rows(oc, "select data p from part")) classify("O1 opencode.db part.data (OpenCode's transcript)", text(row.p));
    oc.close();
    for (const name of ["opencode.db", "opencode.db-wal"]) {
        const file = join(work, "d/opencode", name);
        if (!existsSync(file)) continue;
        const raw = readFileSync(file).toString("latin1");
        for (const h of ["P", "O"] as const) put("O2 opencode.db and its log, bytes of the files", h, "rule", raw.split(H[h].rule).length - 1);
    }
}
const walk = (dir: string, visit: (file: string) => void) => {
    if (!existsSync(dir)) return;
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = join(dir, entry.name);
        if (entry.isDirectory()) walk(path, visit);
        else if (entry.isFile() && statSync(path).size < 200_000_000) visit(path);
    }
};
walk(join(work, "pi/.pi/agent/sessions"), (file) => classify("P1 Pi's session files", readFileSync(file).toString("utf8")));
for (const [place, dir] of [
    ["L1 logs: the daemon's, the plugins', OpenCode's", join(work, "d/eidnara/direct-host.log")],
    ["L1 logs: the daemon's, the plugins', OpenCode's", join(work, "d/opencode/log")],
    ["L1 logs: the daemon's, the plugins', OpenCode's", join(work, "pi/eidnara.log")],
    ["L2 the temporary directory", join(work, "tmp")],
    ["L3 the daemon's model runs (eidnara/model_execution)", join(work, "d/eidnara/model_execution")],
] as const) {
    out[place] ??= { P: { rule: 0, word: 0, digest: 0, fresh: 0 }, O: { rule: 0, word: 0, digest: 0, fresh: 0 } };
    if (existsSync(dir) && statSync(dir).isFile()) classify(place, readFileSync(dir).toString("latin1"));
    else walk(dir, (file) => classify(place, readFileSync(file).toString("latin1")));
}
mkdirSync(join(S, "cells"), { recursive: true });
writeFileSync(join(S, "cells", `${lab}.json`), JSON.stringify(out, null, 1));
spawnSync("rm", ["-rf", work]);
console.log(`${lab}: ${Object.keys(out).length} places`);
