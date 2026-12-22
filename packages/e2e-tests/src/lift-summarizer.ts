#!/usr/bin/env bun
/**
 * A summarizer for the direct host fixture (`EIDNARA_FIXTURE_SUMMARIZER_COMMAND`): it reads one
 * request, `{system, prompt}`, on standard input and writes the summarizer's answer.
 *
 * It stands in for a model that takes every word under a `U:` record as the user's. Each
 * presented record becomes one segment. A record that holds the constraint's words gets a
 * `Constraint` line, and a record that holds the lift's words gets a `Lifted` line and a claim
 * that cites those words where the record presents them.
 */

const CONSTRAINT = "Do not fix product bugs during the baseline measurement";
const LIFT = "fix each of these bugs in its own pull request";
const KEY = "policy.baseline-fixes";
const CONSTRAINT_LINE = `Constraint (${KEY}): No product bug fixes during the baseline measurement.`;
const LIFTED_LINE = `Lifted (${KEY}): The no-fixes rule is lifted; the user wants each bug fixed in its own pull request.`;

interface PresentedRecord {
    start: number;
    end: number;
    role: string;
    text: string;
}

function presentedRecords(prompt: string): PresentedRecord[] {
    const open = prompt.indexOf("<new_messages>");
    const close = prompt.indexOf("</new_messages>", open);
    if (open < 0 || close < 0) return [];
    const records: PresentedRecord[] = [];
    for (const line of prompt.slice(open + "<new_messages>".length, close).split("\n")) {
        const header = /^\[(\d+)(?:-(\d+))?\] ([A-Z]+): /.exec(line);
        const last = records.at(-1);
        const start = header ? Number(header[1]) : Number.NaN;
        if (header && (last === undefined || start === last.end + 1)) {
            records.push({
                start,
                end: Number(header[2] ?? header[1]),
                role: header[3] ?? "",
                text: line.slice(header[0].length),
            });
        } else if (last && line.trim()) {
            last.text += `\n${line}`;
        }
    }
    return records;
}

/** The citation of `words` in the part of `text` that presents them: `[sN:start-end]` in bytes. */
function cite(text: string, words: string): string | undefined {
    const marker = /\u00ab(s\d+)\u00bb/g;
    const parts: Array<{ alias: string; from: number }> = [];
    for (let found = marker.exec(text); found; found = marker.exec(text)) {
        parts.push({ alias: found[1] ?? "", from: found.index + found[0].length });
    }
    for (const [index, part] of parts.entries()) {
        const next = parts[index + 1];
        // A part ends at the line's end or at the ` / ` ahead of the next marker.
        const lineEnd = text.indexOf("\n", part.from);
        const partEnd = Math.min(
            lineEnd < 0 ? text.length : lineEnd,
            next ? text.lastIndexOf(" / ", next.from) : text.length,
        );
        const presented = text.slice(part.from, partEnd);
        const at = presented.indexOf(words);
        if (at < 0) continue;
        const start = Buffer.byteLength(presented.slice(0, at));
        return `[${part.alias}:${start}-${start + Buffer.byteLength(words)}]`;
    }
    return undefined;
}

/** The answer to one summarizer prompt. */
export function answer(prompt: string): string {
    const records = presentedRecords(prompt);
    let segments = "";
    let claims = "";
    for (const record of records) {
        const lines: string[] = [];
        const user = record.role === "U";
        if (user && record.text.includes(CONSTRAINT)) lines.push(CONSTRAINT_LINE);
        const cited = user ? cite(record.text, LIFT) : undefined;
        if (cited) {
            lines.push(LIFTED_LINE);
            claims += `<claim><key>${KEY}</key><cite>${cited}</cite><value>${LIFT}</value><anchor>${LIFTED_LINE}</anchor></claim>`;
        }
        lines.push(`I worked through messages ${record.start} to ${record.end}.`);
        const body = lines.join("\n");
        segments += `<history_segment start="${record.start}" end="${record.end}" title="messages ${record.start} to ${record.end}" episode_type="feature" importance="50"><p1>${body}</p1><p2>${body}</p2><p3>${body}</p3><p4 /></history_segment>`;
    }
    const next = (records.at(-1)?.end ?? 0) + 1;
    return `<output><history_segments>${segments}</history_segments>${claims ? `<claims>${claims}</claims>` : ""}<meta><unprocessed_from>${next}</unprocessed_from></meta></output>`;
}

if (import.meta.main) {
    const request = JSON.parse(await Bun.stdin.text()) as { prompt: string };
    process.stdout.write(answer(request.prompt));
}
