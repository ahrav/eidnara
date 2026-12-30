#!/usr/bin/env bun
// Seat h301: a summarizer that shortens, for the fixture daemon's `EIDNARA_FIXTURE_SUMMARIZER_COMMAND`.
// The fixture's own summarizer repeats every record whole, so a summary is as long as its budget lets it be. This
// one keeps the first 120 characters of each record for the first tier and the first 40 for the second, five
// records a segment, in the fixture's own answer form. It reads `{"system","prompt","max_output_tokens"}` on
// standard input and prints the answer.
const request = JSON.parse(await Bun.stdin.text()) as { prompt: string };
const prompt = request.prompt;
const open = prompt.indexOf("<new_messages>");
const close = prompt.indexOf("</new_messages>", open);
const body = open < 0 || close < 0 ? "" : prompt.slice(open + "<new_messages>".length, close);
const records: { start: number; end: number; text: string }[] = [];
for (const line of body.split("\n")) {
    const header = /^\[(\d+)(?:-(\d+))?\] [^\n]*?: (.*)$/.exec(line);
    const last = records.at(-1);
    if (header && (last === undefined || Number(header[1]) === last.end + 1))
        records.push({ start: Number(header[1]), end: Number(header[2] ?? header[1]), text: header[3] ?? "" });
    else if (last !== undefined && line.trim().length > 0) last.text += ` ${line.trim()}`;
}
const escape = (text: string) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const short = (text: string, chars: number) => escape(text.replace(/\s+/g, " ").trim().slice(0, chars));
let segments = "";
for (let at = 0; at < records.length; at += 5) {
    const group = records.slice(at, at + 5);
    const start = (group[0] as { start: number }).start;
    const end = (group.at(-1) as { end: number }).end;
    const p1 = group.map((r) => short(r.text, 120)).join("; ");
    const p2 = group.map((r) => short(r.text, 40)).join("; ");
    segments += `<history_segment start="${start}" end="${end}" title="messages ${start} to ${end}" episode_type="feature" importance="50"><p1>${p1}</p1><p2>${p2}</p2><p3>messages ${start} to ${end}</p3><p4 /></history_segment>`;
}
const next = (records.at(-1)?.end ?? 0) + 1;
process.stdout.write(`<output><history_segments>${segments}</history_segments><meta><unprocessed_from>${next}</unprocessed_from></meta></output>`);
