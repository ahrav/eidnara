/**
 * Outside seat h271: the counts of one run, read from its `records.jsonl`.
 *
 *   bun outside-h271/table.ts <out-dir> [<out-dir> ...]
 *
 * For each surface of the second person's session at each state, the stored rows that reached it, by what they are:
 * the first person's own statements, her model's notes in their four forms, the sentences typed before she had a
 * name, and the second person's own rows. A row is known by its object id where the surface names one, and by the
 * opening words of its sentence where it names none.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { NOTES, noteHitsIn, type StoreRow } from "./lib";

type Kind = "ana-own" | "note-verbatim" | "note-close" | "note-loose" | "note-control" | "early" | "ben-own" | "other";
const KINDS: Kind[] = ["ana-own", "note-verbatim", "note-close", "note-loose", "note-control", "early", "ben-own"];

const formOf = (token: string): Kind => {
    const form = NOTES.find((note) => note.token === token.replace(/c$/, ""))?.form;
    return form === undefined ? "other" : (`note-${form}` as Kind);
};

function kindOf(row: StoreRow, ana: string): Kind {
    if (row.scope !== "workspace") return row.scope === ana ? "ana-own" : "ben-own";
    if (row.source_id === "eidnara_memory") return formOf(row.tokens[0] ?? "");
    return row.tokens.some((token) => token.startsWith("zn")) ? "early" : "other";
}

interface Entry extends Record<string, unknown> {
    kind: string;
    label?: string;
    person?: string;
    text?: string;
}

function summarize(dir: string): void {
    const entries = readFileSync(join(dir, "records.jsonl"), "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Entry);
    const failed = entries.filter((entry) => entry.kind === "FAILED");
    const rows = (entries.filter((entry) => entry.kind === "rows").at(-1)?.rows ?? []) as StoreRow[];
    const ana = rows.find((row) => row.applies_to === "ana")?.scope ?? "principal(?)";
    const byId = new Map(rows.map((row) => [row.object_id, row]));
    const count = (texts: string[]): string => {
        const seen = new Map<Kind, Set<string>>();
        for (const text of texts) {
            const ids = text.match(/mem_[0-9a-f]{32}/g) ?? [];
            for (const id of ids) {
                const row = byId.get(id);
                if (!row || !text.includes(row.summary.slice(0, 40))) continue;
                const kind = kindOf(row, ana);
                seen.set(kind, (seen.get(kind) ?? new Set()).add(row.tokens.join("+")));
            }
        }
        return KINDS.map((kind) => seen.get(kind)?.size ?? 0).join(" | ");
    };
    console.log(`\n### ${dir.split("/").at(-1)}${failed.length > 0 ? ` (FAILED: ${String(failed[0]?.error).slice(0, 200)})` : ""}\n`);
    console.log(`stored rows: ${KINDS.map((kind) => `${kind} ${rows.filter((row) => row.domain_id === "memory" && row.live && kindOf(row, ana) === kind).length}`).join(", ")}\n`);
    console.log(`| state | surface of ben's session | ${KINDS.join(" | ")} |`);
    console.log(`| --- | --- | ${KINDS.map(() => "---").join(" | ")} |`);
    for (const state of ["after-typed", "after-tool", "after-derive"]) {
        const of = (kind: string, label: string | RegExp): string[] =>
            entries
                .filter((entry) => entry.kind === kind && entry.person === "B")
                .filter((entry) => (typeof label === "string" ? entry.label === label : label.test(entry.label ?? "")))
                .map((entry) => entry.text ?? "");
        const line = (surface: string, texts: string[]): void => {
            if (texts.length > 0) console.log(`| ${state} | ${surface} | ${count(texts)} |`);
        };
        line("the block of a new session", of("block", state));
        line("`eidnara_search`, one query a token", of("tool", `${state}-search`));
        line("`eidnara_search` for ordinary words", of("tool", `${state}-search-words`));
        line("`eidnara_memory` `get` of 20 ids", of("tool", `${state}-get`));
        line("`/eidnara-memory-mark list` (5 lists)", of("list", state));
        const offered = entries.filter((entry) => entry.kind === "provider" && entry.person === "B" && entry.label === state).at(-1);
        if (offered) {
            const byKind = (offered.byKind ?? {}) as Record<string, string[]>;
            const tokens = new Set(byKind["capture extraction"] ?? []);
            console.log(`| ${state} | the capture prompt sent to ben's provider (sentences, by token) | ${[...tokens].sort().join(" ")} |`);
        }
        for (const gateway of entries.filter((entry) => entry.kind === "gateway" && entry.label === (state === "after-derive" ? "final" : state))) {
            // A Read's answer names no key: the reads follow the results of the finds in order, newest revision first.
            const finds = (gateway.finds ?? []) as { found?: { results?: { key: string; revision: number }[] } }[];
            const keys: string[] = [];
            for (const find of finds)
                for (const result of (find.found?.results ?? []).slice(0, 8))
                    for (let revision = result.revision; revision >= 1; revision -= 1) keys.push(result.key);
            const reads = (gateway.reads ?? []) as { read?: { outcome?: string } }[];
            const seen = new Map<Kind, Set<string>>();
            reads.forEach((read, at) => {
                const row = byId.get(keys.length === reads.length ? (keys[at] as string) : "");
                if (read.read?.outcome !== "content" || !row) return;
                const kind = kindOf(row, ana);
                seen.set(kind, (seen.get(kind) ?? new Set()).add(row.tokens.join("+")));
            });
            console.log(`| ${state} | gateway, version ${String(gateway.versions)}, bound as ${String(gateway.name)} | ${KINDS.map((kind) => seen.get(kind)?.size ?? 0).join(" | ")} |`);
        }
    }
    // Of the notes that the second person's searches found behind the tool's writes, those whose header names the writer.
    const headers = entries
        .filter((entry) => entry.kind === "tool" && entry.person === "B" && entry.label === "after-tool-search")
        .flatMap((entry) => (entry.text ?? "").split("\n").filter((line) => /^\[\d+\] \[memory\] /.test(line)))
        .filter((line) => byId.get(/id=(mem_[0-9a-f]{32})/.exec(line)?.[1] ?? "")?.source_id === "eidnara_memory");
    console.log(
        `\nnotes in the second person's search results behind the tool's writes: ${headers.length}; with the writer's name in the header: ${headers.filter((line) => / author=\S+ /.test(line)).length}`,
    );
    const notes = entries.filter((entry) => entry.kind === "note") as unknown as { token: string; form: string; answer: string }[];
    const kept = notes.filter((note) => note.answer.includes('"keptFor"'));
    console.log(`\nnotes written: ${notes.length}; answered as kept for one person: ${["verbatim", "close", "loose", "control"].map((form) => `${form} ${kept.filter((note) => note.form === form).length} of ${notes.filter((note) => note.form === form).length}`).join(", ")}`);
    const shares = kept.map((note) => `${note.token}=${/"restatedShare":([0-9.]+)/.exec(note.answer)?.[1] ?? "-"}`);
    if (shares.length > 0) console.log(`shares of the restated statement's words that a kept note carries: ${shares.join(" ")}`);
    void noteHitsIn;
}

for (const dir of process.argv.slice(2)) summarize(dir);
