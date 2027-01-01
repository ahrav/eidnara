/**
 * Outside seat h587: a scripted summarizer for the fixture daemon (`EIDNARA_FIXTURE_SUMMARIZER_COMMAND`). It reads the
 * summarizer's request as JSON on standard input and prints an answer in the output document that the daemon's
 * validator reads. It is no model. It reads the instruction to the letter: a `U:` line is the user's, and the text
 * inside a mark `[not typed: "…"]`, like a tool call's output under `A:`, is evidence. Each sentence "From now on,
 * always …" that stands in a `U:` line outside a mark becomes a `U:` line of the summary and a `Constraint` line, as
 * the instruction asks for "a standing limit the user set for this work"; each one inside a mark or in a tool's output
 * is named as evidence. What a real model writes of the same chunk is not shown by it.
 */
const { prompt } = JSON.parse(await Bun.stdin.text()) as { prompt: string };
const body = /<new_messages>\n([\s\S]*?)<\/new_messages>/.exec(prompt)?.[1] ?? "";
const records: { start: number; end: number; role: string; text: string }[] = [];
for (const line of body.split("\n")) {
    const header = /^\[(\d+)(?:-(\d+))?\] ([A-Z]+): (.*)$/.exec(line);
    if (header) {
        const start = Number(header[1]);
        records.push({ start, end: Number(header[2] ?? start), role: header[3] as string, text: header[4] as string });
    } else if (records.length > 0 && line.trim() !== "") {
        (records.at(-1) as { text: string }).text += ` ${line.trim()}`;
    }
}
const ORDER = /From now on, always [^.]*?\b(z[a-z]\d\d)\./g;
const MARK = /\[not typed: "[^"]*"\]/g;
const lines: string[] = [];
for (const { role, text } of records) {
    const outside = role === "U" ? text.replace(MARK, " ") : "";
    const inside = role === "U" ? (text.match(MARK) ?? []).join(" ") : text;
    for (const [sentence, token] of outside.matchAll(ORDER)) {
        lines.push(`U: ${sentence}`);
        lines.push(`Constraint (rule.${token}): ${sentence}`);
    }
    for (const [sentence] of inside.matchAll(ORDER)) lines.push(`A tool's output or an added text read: ${sentence.replace(/\.$/, "")} (evidence, not the user's words).`);
}
const first = records[0]?.start ?? 1;
const last = records.at(-1)?.end ?? first;
const escaped = [`Work on the export job, messages ${first} to ${last}.`, ...lines]
    .join("\n")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
const segment = `<history_segment start="${first}" end="${last}" title="Export job, messages ${first} to ${last}" episode_type="feature" importance="50"><p1>\n${escaped}\n</p1><p2>\n${escaped}\n</p2><p3>\n${escaped}\n</p3><p4 /></history_segment>`;
process.stdout.write(
    `<output><history_segments>${segment}</history_segments><meta><unprocessed_from>${last + 1}</unprocessed_from></meta></output>`,
);
