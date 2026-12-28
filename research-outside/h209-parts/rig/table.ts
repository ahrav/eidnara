// Seat h209: the tables of the result from cells.json and the cells' logs.
//   bun table.ts <cells.json> <runs-dir>
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const [cellsFile, runs] = process.argv.slice(2);
type Json = Record<string, any>;
const cells: Json[] = JSON.parse(readFileSync(cellsFile as string, "utf8"));
const by = (harness: string, kind: string, arm: string) => cells.find((c) => c.harness === harness && c.kind === kind && c.arm === arm);
const n = (value: number | null | undefined) => (value === null || value === undefined ? "-" : value.toLocaleString("en-US"));
const KINDS = ["text", "img50k", "img5m", "toolimg", "pdf", "toolpdf", "text5m", "b64json", "diff", "nonutf8", "surrogate", "nul", "fileref", "fileinline", "paste5m", "parts200", "newkind", "empty"];
const LAID: Record<string, [string, string]> = {
    text: ["typed sentence (control)", "typed sentence (control)"],
    img50k: ["PNG 52,027 B in the user's message", "file part image/png, data URL, 52,027 B"],
    img5m: ["PNG 5,266,361 B in the user's message", "file part image/png, data URL, 5,266,361 B"],
    toolimg: ["`read` of a PNG of 52,027 B", "`read` of a PNG of 52,027 B"],
    pdf: ["`read` of a PDF of 300,743 B (Pi has no PDF part)", "file part application/pdf, data URL, 300,743 B"],
    toolpdf: ["`read` of a PDF of 300,743 B", "`read` of a PDF of 300,743 B"],
    text5m: ["a tool's text of 5,242,889 B", "a tool's text of 5,242,889 B"],
    b64json: ["a tool's JSON, 5,243,045 B, 5 MB of base64 in one member", "the same"],
    diff: ["a tool's diff of 10,000 lines, 563,670 B", "the same"],
    nonutf8: ["a tool's text of ISO-8859-1 bytes read as UTF-8 and as Latin-1, 5,001 B", "the same"],
    surrogate: ["a tool's text cut inside an emoji (a lone surrogate), 115 B", "the same, 118 B"],
    nul: ["a tool's text with 2,007 NUL bytes, 2,139 B", "the same"],
    fileref: ["`read` of a text file of 23,124 B (Pi has no file part)", "file part text/plain by `file://` reference, 23,124 B"],
    fileinline: ["the file's text in the typed message inside `<file name=…>`", "file part text/plain, data URL"],
    paste5m: ["5,242,889 B of text behind the typed sentence", "a second text part of 5,242,889 B"],
    parts200: ["the text and 199 pictures of 69 B", "200 text parts"],
    newkind: ["an extension's custom message (`customType`)", "an `agent` part"],
    empty: ["a tool's result of one empty text", "an empty text part and a tool's empty result"],
};
const delta = (cell: Json | undefined, control: Json | undefined, turn: string) =>
    cell?.req?.[turn] && control?.req?.[turn] ? n(cell.req[turn].requestBytes - control.req[turn].requestBytes) : "-";

console.log("## Table 1: what the request to the provider holds more than the control's, in bytes of the request body\n");
console.log("| kind | harness | laid at turn 4 as | harness alone: turn 4 | turn 20 | with the product: turn 4 | turn 5 | turn 16 | turn 20 | pictures / documents in the request of turn 20, alone and with the product |");
console.log("|---|---|---|---|---|---|---|---|---|---|");
for (const kind of KINDS)
    for (const harness of ["pi", "opencode"]) {
        const [none, on] = [by(harness, kind, "none"), by(harness, kind, "on")];
        const [cn, co] = [by(harness, "text", "none"), by(harness, "text", "on")];
        const media = (c: Json | undefined) => (c?.req?.t20 ? `${c.req.t20.image}/${c.req.t20.document}` : "-");
        console.log(`| ${kind} | ${harness} | ${LAID[kind]?.[harness === "pi" ? 0 : 1]} | ${delta(none, cn, "t4")} | ${delta(none, cn, "t20")} | ${delta(on, co, "t4")} | ${delta(on, co, "t5")} | ${delta(on, co, "t16")} | ${delta(on, co, "t20")} | ${media(none)}, ${media(on)} |`);
    }

/** The passes of turn 4 from the plugin's log: the lines between the end of turn 3 and the end of turn 4. */
function turnFourPasses(dir: string) {
    try {
        const driver = readFileSync(join(dir, "driver.log"), "utf8");
        const end = (turn: number) => Date.parse(new RegExp(`\\] (\\S+) turn ${turn} \\d+ ms`).exec(driver)?.[1] ?? "");
        const [from, to] = [end(3), end(4)];
        const rows = readFileSync(join(dir, "plugin.log"), "utf8").split("\n").filter((l) => l.includes("rust pass: decision="));
        const at = rows.filter((l) => {
            const t = Date.parse(/^\[([^\]]+)\]/.exec(l)?.[1] ?? "");
            return t > from && t <= to + 5;
        });
        const num = (l: string, key: string) => Number(new RegExp(`${key}[=:]([0-9.]+)`).exec(l)?.[1] ?? "0");
        if (at.length === 0) return undefined;
        const big = at.reduce((a, b) => (num(b, "invocation_bytes") > num(a, "invocation_bytes") ? b : a));
        return { passes: at.length, elapsed: num(big, "elapsed"), transport: num(big, "transport"), transportBytes: num(big, "transport_bytes"), invocation: num(big, "invocation_bytes"), charged: num(big, "invocation_charged"), decision: /decision=(\S+)/.exec(big)?.[1] };
    } catch {
        return undefined;
    }
}
const searchLine = (c: Json | undefined) => {
    const text: string = c?.search ?? "";
    const found = /Found (\d+) results? for "[^"]*"/.exec(text);
    const none = /No results found for "[^"]*"/.exec(text);
    const first = /\n(User stated|Relayed text|Assistant)[^\n]*/.exec(text)?.[0]?.trim().slice(0, 90);
    return found ? `${found[0]}${first ? `: ${first}` : ""}` : none ? none[0] : text ? text.slice(0, 60) : "-";
};

console.log("\n## Table 2: the fold, capture, memory, source capture and the store\n");
console.log("| kind | harness | fold calls (turn) and messages covered | extraction calls, bytes of batch text | memories at the end (those not of the three typed rules) | source capture on: units, bytes, largest; counters | `store.db` / `kernel.sqlite` file bytes more than the control's (capture on; source capture on) |");
console.log("|---|---|---|---|---|---|---|");
for (const kind of KINDS)
    for (const harness of ["pi", "opencode"]) {
        const [on, src] = [by(harness, kind, "on"), by(harness, kind, "src")];
        const [co, cs] = [by(harness, "text", "on"), by(harness, "text", "src")];
        const dir = join(runs as string, `${harness}-${kind}-on`, "dumps");
        const ranges = existsSync(dir)
            ? readdirSync(dir).filter((f) => f.endsWith("-history_summarizer_fold.json")).sort().map((f) => {
                  const text = JSON.parse(readFileSync(join(dir, f), "utf8")).messages?.[0]?.content?.[0]?.text ?? "";
                  const open = text.indexOf("<new_messages>");
                  const ords = [...text.slice(open, text.indexOf("</new_messages>", open)).matchAll(/^\[(\d+)(?:-(\d+))?\]/gm)];
                  return ords.length ? `${ords[0]?.[1]}-${ords.at(-1)?.[2] ?? ords.at(-1)?.[1]}` : "?";
              })
            : [];
        const extra = (on?.memories ?? []).filter((m: Json) => !/Standing rule [123]:/.test(m.summary ?? "")).map((m: Json) => String(m.summary).slice(0, 80));
        const ev = src?.evidence?.[0];
        const counters = Object.entries(src?.sourceCapture ?? {}).filter(([k]) => /too_large|adapter_refused|refused_queue|deferred|not_utf8/.test(k)).map(([k, v]) => `${k}=${v}`).join(", ");
        const file = (c: Json | undefined, pattern: RegExp) => (JSON.parse(readFileSync(join(runs as string, c?.cell ?? "x", "store-files.json"), "utf8")) as Json[]).find((f) => pattern.test(f.file))?.bytes ?? 0;
        const grow = (c: Json | undefined, control: Json | undefined) => {
            try {
                return `${n(file(c, /context\/store\.db$/) - file(control, /context\/store\.db$/))} / ${n(file(c, /kernel\.sqlite$/) - file(control, /kernel\.sqlite$/))}`;
            } catch {
                return "-";
            }
        };
        console.log(`| ${kind} | ${harness} | ${on?.folds?.count ?? "-"} (${(on?.folds?.turns ?? []).join(",")}): ${ranges.join(", ") || "none"} | ${on?.capture?.calls}, ${n(on?.capture?.batchTextBytes)} | ${extra.join("; ") || "none"} | ${ev ? `${ev.n}, ${n(ev.bytes)}, ${n(ev.max)}` : "-"}${counters ? `; ${counters}` : ""} | ${grow(on, co)}; ${grow(src, cs)} |`);
    }

console.log("\n## Table 3: the pass that first carries the part, the turn's time, the search, and what the person is told\n");
console.log("| kind | harness | passes of turn 4; the largest: decision, elapsed ms, transport ms, bytes moved to the daemon, `invocation_bytes` | turn 4 wall ms: alone, with the product | search of turn 18 | told to the person, or an error |");
console.log("|---|---|---|---|---|---|");
for (const kind of KINDS)
    for (const harness of ["pi", "opencode"]) {
        const [none, on] = [by(harness, kind, "none"), by(harness, kind, "on")];
        const p = turnFourPasses(join(runs as string, `${harness}-${kind}-on`));
        let told = "";
        try {
            const ui = readFileSync(join(runs as string, `${harness}-${kind}-on`, "ui.jsonl"), "utf8");
            const notice = /Eidnara can take in nothing more[^"\\]*/.exec(ui)?.[0];
            if (notice) told = `${notice.slice(0, 150)}…`;
        } catch {}
        const errors = [...(on?.errors ?? []), ...(none?.errors ?? []).map((e: string) => `alone ${e}`)].join("; ").slice(0, 160);
        console.log(`| ${kind} | ${harness} | ${p ? `${p.passes}; ${p.decision}, ${p.elapsed}, ${p.transport}, ${n(p.transportBytes)}, ${n(p.invocation)}` : "-"} | ${none?.ms?.t4 ?? "-"}, ${on?.ms?.t4 ?? "-"} | ${searchLine(on)} | ${told || errors || "nothing"} |`);
    }
