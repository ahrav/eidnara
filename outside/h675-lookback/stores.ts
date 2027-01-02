// Read-only views of what stands under a data root and in an exported file. A store's files are copied first
// (the file and its write-ahead log), and the copy is opened, so nothing under the data root is written.
import { Database } from "bun:sqlite";
import { copyFileSync, existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { inflateRawSync, inflateSync } from "node:zlib";

export interface Row {
    object_id: string;
    decision_id: string;
    scope_id: string;
    domain_id: string;
    source_kind: string;
    source_id: string;
    created: number;
    invalidated: number | null;
    superseded_by: string | null;
    summary: string;
    rationale: string;
    /** The words a reader is given: the summary, and the rationale, or the quote and the lead of a captured one. */
    text: string;
    /** The object id that a statement record names as the memory it stands behind. */
    backs: string | null;
    /** The name of the place, where the row is a line of an exported file. */
    place?: string;
}

export interface Artifact { digest: string; text: string }
/** What the Memory Store holds of one session in one table, every text column and every inflated column joined. */
export interface SessionText { place: string; session: string; table: string; text: string }
export interface Store { label: string; rows: Row[]; artifacts: Artifact[]; /** The artifact digests that the store's own records tie to an object id. */ links: Map<string, string[]>; sessions?: SessionText[] }

function cell(column: string, value: unknown): string {
    if (typeof value === "string") return value;
    if (value instanceof Uint8Array) {
        if (column.endsWith("_deflate")) {
            for (const inflate of [inflateSync, inflateRawSync]) {
                try { return inflate(value).toString("utf8"); } catch { /* the other framing is tried next */ }
            }
        }
        return Buffer.from(value).toString("utf8");
    }
    return "";
}

/** The Memory Store of a data root, by session and table. A table with no `session_id` column is not read. */
export function readMemoryStore(label: string, dataRoot: string): SessionText[] {
    const file = join(dataRoot, "eidnara/context/store.db");
    if (!existsSync(file)) return [];
    const scratch = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "h675-lookback-"));
    try {
        copyFileSync(file, join(scratch, "s.db"));
        if (existsSync(`${file}-wal`)) copyFileSync(`${file}-wal`, join(scratch, "s.db-wal"));
        const db = new Database(join(scratch, "s.db"));
        const texts = new Map<string, SessionText>();
        const tables = db.query("select name from sqlite_master where type = 'table' and name not like 'sqlite_%'").all() as { name: string }[];
        for (const { name } of tables) {
            const columns = (db.query(`select name from pragma_table_info('${name}')`).all() as { name: string }[]).map((column) => column.name);
            if (!columns.includes("session_id")) continue;
            for (const row of db.query(`select * from "${name}"`).all() as Record<string, unknown>[]) {
                const session = String(row.session_id);
                const place = `${label}:session:${session}:${name}`;
                const joined = columns.filter((column) => column !== "session_id").map((column) => cell(column, row[column])).filter((text) => text !== "").join("\n");
                const entry = texts.get(place) ?? { place, session, table: name, text: "" };
                entry.text += `${joined}\n`;
                texts.set(place, entry);
            }
        }
        db.close();
        return [...texts.values()];
    } finally {
        rmSync(scratch, { recursive: true, force: true });
    }
}
export interface ExportLine { object_id: string; revision: number; text: string; summary: string }

function payloadText(payload: string): { summary: string; rationale: string; text: string; backs: string | null } {
    let summary = "";
    let rationale = "";
    let backs: string | null = null;
    try {
        const parsed = JSON.parse(payload);
        summary = typeof parsed.summary === "string" ? parsed.summary : "";
        rationale = typeof parsed.rationale === "string" ? parsed.rationale : "";
    } catch {
        return { summary: "", rationale: "", text: payload, backs };
    }
    let said = rationale;
    try {
        const inner = JSON.parse(rationale);
        if (inner && typeof inner === "object" && !Array.isArray(inner)) {
            said = [inner.lead, inner.quote].filter((part) => typeof part === "string").join(" ");
            if (typeof inner.memory === "string") backs = inner.memory;
        }
    } catch {
        // A rationale that is no JSON document is the writer's own text.
    }
    return { summary, rationale, text: `${summary}\n${said}`, backs };
}

export function readStore(label: string, dataRoot: string): Store {
    const kernel = join(dataRoot, "eidnara/context/kernel");
    const scratch = mkdtempSync(join(process.env.TMPDIR ?? "/tmp", "h675-lookback-"));
    try {
        copyFileSync(join(kernel, "kernel.sqlite"), join(scratch, "k.db"));
        if (existsSync(join(kernel, "kernel.sqlite-wal"))) copyFileSync(join(kernel, "kernel.sqlite-wal"), join(scratch, "k.db-wal"));
        const db = new Database(join(scratch, "k.db"));
        const rows = (db.query(
            "select d.object_id, d.decision_id, d.scope_id, o.domain_id, o.source_kind, o.source_id, d.created_commit_seq as created, d.invalidated_commit_seq as invalidated, d.superseded_by, cast(d.decision_payload as text) as payload from decisions d join object_registry o using(object_id) order by d.created_commit_seq",
        ).all() as any[]).map((row) => ({ ...row, ...payloadText(row.payload), payload: undefined }));
        const links = new Map<string, string[]>();
        const occurrences = db.query("select cast(o.observation_payload as text) as payload, e.artifact_digest as digest from observations o join evidence_meta e on e.evidence_id = o.evidence_id where o.observation_kind = 'source_descriptor'").all() as any[];
        for (const occurrence of occurrences) {
            try {
                const detail = JSON.parse(JSON.parse(occurrence.payload).detail);
                for (const pair of detail.identity ?? []) {
                    const id = pair[1];
                    if (typeof id !== "string") continue;
                    if (!links.has(id)) links.set(id, []);
                    if (!links.get(id)!.includes(occurrence.digest)) links.get(id)!.push(occurrence.digest);
                }
            } catch {
                // An occurrence whose payload is no such document ties nothing.
            }
        }
        db.close();
        const artifacts: Artifact[] = [];
        const objects = join(kernel, "artifacts/objects");
        if (existsSync(objects)) {
            for (const shard of readdirSync(objects)) {
                for (const name of readdirSync(join(objects, shard))) {
                    const path = join(objects, shard, name);
                    if (statSync(path).isFile()) artifacts.push({ digest: `${shard}${name}`, text: readFileSync(path, "utf8") });
                }
            }
        }
        return { label, rows, artifacts, links, sessions: readMemoryStore(label, dataRoot) };
    } finally {
        rmSync(scratch, { recursive: true, force: true });
    }
}

/** An exported file read as a store of its own: one row a line, a correction tied to the line it replaces. */
export function storeFromExport(label: string, path: string): Store {
    const rows: Row[] = [];
    for (const [at, line] of readFileSync(path, "utf8").split("\n").entries()) {
        if (line.trim() === "") continue;
        const parsed = JSON.parse(line);
        if (typeof parsed.object_id !== "string") continue;
        const text = payloadText(JSON.stringify({ summary: parsed.summary, rationale: parsed.rationale }));
        rows.push({ object_id: parsed.object_id, decision_id: parsed.decision_id, scope_id: "", domain_id: "memory", source_kind: parsed.source_kind, source_id: parsed.lineage, created: at, invalidated: parsed.state === "live" ? null : at, superseded_by: null, ...text, place: `${label}:line:${parsed.object_id}@${parsed.revision}`, replaces: parsed.replaces } as Row & { replaces?: string });
    }
    for (const row of rows as (Row & { replaces?: string })[]) {
        const before = row.replaces ? rows.find((other) => other.object_id === row.replaces) : undefined;
        if (before) before.superseded_by = row.object_id;
    }
    return { label, rows, artifacts: [], links: new Map() };
}

export function readExport(path: string): ExportLine[] {
    const lines: ExportLine[] = [];
    for (const line of readFileSync(path, "utf8").split("\n")) {
        if (line.trim() === "") continue;
        const parsed = JSON.parse(line);
        if (typeof parsed.object_id !== "string") continue;
        const text = payloadText(JSON.stringify({ summary: parsed.summary, rationale: parsed.rationale }));
        lines.push({ object_id: parsed.object_id, revision: parsed.revision, text: text.text, summary: text.summary });
    }
    return lines;
}

/** Letters and digits in lower case, every run of anything else one space: the words of a text in their order. */
export function words(text: string): string[] {
    return text.normalize("NFKC").toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim().split(" ").filter((word) => word !== "");
}

export function grams(text: string, k: number): Set<string> {
    const list = words(text);
    const set = new Set<string>();
    for (let at = 0; at + k <= list.length; at++) set.add(list.slice(at, at + k).join(" "));
    return set;
}
