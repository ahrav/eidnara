// Seat h301: reads the cells that cell.ts wrote and prints the table of window by capability.
//   bun outside/h301/rig/table.ts <runs dir> [--json <file>] [--harness pi|opencode]
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";

// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Row = Record<string, any>;
const text = (path: string): string =>
    existsSync(path) ? readFileSync(path, "utf8") : existsSync(`${path}.gz`) ? gunzipSync(readFileSync(`${path}.gz`)).toString("utf8") : "";
const lines = (path: string): Row[] => text(path).split("\n").filter((line) => line.length > 0).map((line) => JSON.parse(line) as Row);
const args = process.argv.slice(2);
const flag = (name: string) => {
    const at = args.indexOf(`--${name}`);
    return at < 0 ? undefined : args[at + 1];
};
const root = args[0] as string;
const only = flag("harness");
const ARMS = ["bare", "none", "T", "W", "C", "H", "all"];
const ARM_WORDS: Record<string, string> = {
    bare: "harness alone", none: "product, none of the four", T: "tool access alone", W: "memory writes alone",
    C: "automatic capture alone", H: "history editing alone", all: "all four",
};
interface Cell { name: string; harness: string; arm: string; window: number; requests: Row[]; turns: Row[]; ui: Row[]; summary: Row; log: string; counts: Row }
const cells: Cell[] = [];
for (const name of readdirSync(root)) {
    const match = /^(pi|opencode)-(bare|none|T|W|C|H|all)-w(\d+)$/.exec(name);
    const dir = join(root, name);
    if (!match || text(join(dir, "summary.json")) === "") continue;
    if (only && match[1] !== only) continue;
    cells.push({
        name, harness: match[1] as string, arm: match[2] as string, window: Number(match[3]),
        requests: lines(join(dir, "requests.jsonl")), turns: lines(join(dir, "turns.jsonl")), ui: lines(join(dir, "ui.jsonl")),
        summary: JSON.parse(text(join(dir, "summary.json"))) as Row,
        log: text(join(dir, "plugin.log")),
        counts: JSON.parse(text(join(dir, "plugin-counts.json")) || "{}") as Row,
    });
}
cells.sort((a, b) => a.harness.localeCompare(b.harness) || a.window - b.window || ARMS.indexOf(a.arm) - ARMS.indexOf(b.arm));
const main = (cell: Cell) => cell.requests.filter((r) => r.phase === "session" && r.kind === "main");
const okMain = (cell: Cell) => main(cell).filter((r) => r.status === 200);
const sum = (o: Record<string, number> | undefined) => Object.values(o ?? {}).reduce((s, n) => s + n, 0);
const tag = (r: Row, name: string): number => (r.messageTags?.[name] ?? 0) + (r.systemTags?.[name] ?? 0);
const bareOf = (cell: Cell): Row | undefined => {
    const bare = cells.find((c) => c.harness === cell.harness && c.arm === "bare" && c.window === cell.window) ?? cells.find((c) => c.harness === cell.harness && c.arm === "bare");
    return bare ? (okMain(bare)[0] ?? main(bare)[0]) : undefined;
};

// One request by whose text each part is.
export interface Parts {
    tokens: number; harness: number; person: number; eidnara: number;
    tools: number; guidance: number; memory: number; summaries: number; notes: number; hints: number; marks: number; own: number; placeholder: number;
    harnessSummary: number;
}
function parts(cell: Cell, r: Row): Parts {
    const base = bareOf(cell);
    const baseNames = new Set<string>((base?.toolRows ?? []).map((t: Row) => t.name));
    const product = cell.arm !== "bare";
    const toolRows = (r.toolRows ?? []) as Row[];
    const tools = product ? toolRows.filter((t) => !baseNames.has(t.name)).reduce((s, t) => s + t.tokens, 0) : 0;
    const harnessTools = toolRows.reduce((s, t) => s + t.tokens, 0) - tools;
    const guidance = product ? Math.max(0, r.systemPlain - (base?.systemPlain ?? r.systemPlain)) : 0;
    const memory = tag(r, "project-memory") + tag(r, "memory-updates");
    const summaries = tag(r, "session-history");
    const notes = tag(r, "notes") + tag(r, "session-notes");
    const hints = tag(r, "eidnara-search-hint") + tag(r, "eidnara-search-auto") + tag(r, "system-reminder") + tag(r, "instruction") + tag(r, "project-docs");
    const marks = r.tagMarkTokens ?? 0;
    const own = (r.eidnaraCalls ?? 0) + (r.eidnaraResults ?? 0);
    // Untyped text in a user message: the product's placeholder of some ten tokens, else the harness's own summary.
    const placeholder = product && r.untyped <= 16 ? r.untyped : 0;
    const harnessSummary = r.untyped - placeholder;
    const eidnara = tools + guidance + memory + summaries + notes + hints + marks + own + placeholder;
    const person = r.typed + r.answers + r.calls + r.results - marks;
    const harness = r.systemPlain - guidance + harnessTools + harnessSummary;
    return { tokens: r.tokens, harness, person, eidnara, tools, guidance, memory, summaries, notes, hints, marks, own, placeholder, harnessSummary };
}
/** The request of `turn` on which the model gave its answer: the last answered one that held the turn's typed message. */
const at = (cell: Cell, turn: number): Row | undefined => {
    const rows = okMain(cell).filter((r) => r.turn === turn);
    return rows.filter((r) => r.latest).at(-1) ?? rows.at(-1);
};
const pct = (n: number, of: number) => (of > 0 ? `${Math.round((100 * n) / of)}%` : "-");
const k = (n: number) => (n >= 10_000 ? `${(n / 1000).toFixed(1)}k` : String(n));

// The first turn at which earlier text of the person's left the request, and the first at which a part of the
// product's own got smaller.
interface Cuts { personTurn?: number; personWhat?: string; personCause?: string; eidnaraTurn?: number; eidnaraWhat?: string; refusedTurn?: number; refused: number }
function cuts(cell: Cell): Cuts {
    const base = bareOf(cell);
    const baseNames = new Set<string>((base?.toolRows ?? []).map((t: Row) => t.name));
    const own = (r: Row): string[] => ((r.toolRows ?? []) as Row[]).map((t) => t.name as string).filter((name) => !baseNames.has(name));
    const rows = okMain(cell);
    const out: Cuts = { refused: cell.requests.filter((r) => r.phase === "session" && r.status === 400).length, refusedTurn: cell.requests.find((r) => r.phase === "session" && r.status === 400)?.turn };
    const first = rows[0];
    let maxRules = 0;
    let maxSegments = 0;
    let maxNotes = 0;
    let before: Row | undefined;
    for (const r of rows) {
        const typed = new Set<number>(r.typedKept);
        const files = new Set<number>([...r.filesKept, ...r.filesHalf]);
        let typedGone = 0;
        let filesGone = 0;
        for (let t = 1; t < r.turn; t += 1) {
            if (!typed.has(t)) typedGone += 1;
            if (!files.has(t)) filesGone += 1;
        }
        if (out.personTurn === undefined && (typedGone > 0 || filesGone > 0 || r.filesHalf.length > 0)) {
            out.personTurn = r.turn;
            const folded = tag(r, "session-history") > (before ? tag(before, "session-history") : 0) + 20;
            const harnessOwn = r.untyped > 16 && r.untyped > (before?.untyped ?? 0);
            out.personCause = folded ? "the product's fold" : harnessOwn ? "the harness's own compaction" : r.filesHalf.length > 0 ? "a result shortened" : "results dropped";
            out.personWhat = `${typedGone} typed, ${filesGone} results of ${r.turn - 1} earlier turns${r.filesHalf.length > 0 ? `, ${r.filesHalf.length} shortened` : ""}`;
        }
        if (out.eidnaraTurn === undefined && cell.arm !== "bare" && first) {
            const missing = own(first).filter((name) => !own(r).includes(name));
            const segments = r.historySegments ?? 0;
            if (missing.length > 0) out.eidnaraWhat = `tool ${missing.join(", ")} left the list`;
            else if (r.systemPlain < first.systemPlain - 20) out.eidnaraWhat = `guidance shorter by ${first.systemPlain - r.systemPlain} tokens`;
            else if (r.rulesInBlock < maxRules) out.eidnaraWhat = `the block went from ${maxRules} rules to ${r.rulesInBlock}`;
            else if (r.notesShown < maxNotes) out.eidnaraWhat = `notes went from ${maxNotes} to ${r.notesShown}`;
            else if (segments < maxSegments) out.eidnaraWhat = `a summary was shortened or left (${maxSegments} typed messages named, then ${segments})`;
            if (out.eidnaraWhat) out.eidnaraTurn = r.turn;
        }
        maxRules = Math.max(maxRules, r.rulesInBlock);
        maxSegments = Math.max(maxSegments, r.historySegments ?? 0);
        maxNotes = Math.max(maxNotes, r.notesShown);
        before = r;
    }
    return out;
}
/** What the person was shown in `turn`. */
function told(cell: Cell, turn: number | undefined): string {
    if (turn === undefined) return "-";
    const rows = cell.ui.filter((u) => u.turn === turn);
    const words = (u: Row): string => String(u.message ?? u.text ?? u.properties ?? u.errorMessage ?? "").replace(/\s+/g, " ");
    const notices = rows.filter((u) => u.method === "notify" || /toast|session\.error/.test(String(u.event ?? "")));
    const events = rows.filter((u) => /compaction_start|compacted|compaction_end/.test(String(u.event ?? "")));
    if (notices.length > 0) return `a notice: "${words(notices[0] as Row).slice(0, 110)}"`;
    if (events.length > 0) return "the harness's compaction mark, no words of what left";
    if (rows.some((u) => u.method === "setStatus" && /\d/.test(String(u.text ?? "")))) return "the footer's fill figure alone";
    return "nothing";
}
function goesOn(cell: Cell): string {
    const answered = cell.turns.filter((t) => t.answered).length;
    const total = cell.summary.turns as number;
    const last = cell.turns.at(-1);
    const firstLost = cell.turns.find((t) => !t.answered)?.turn;
    if (answered === total) return `yes, ${answered} of ${total}`;
    const loop = cell.turns.find((t) => t.runaway)?.turn;
    const why = loop === undefined ? "" : `; from turn ${loop} the harness compacts and asks again without end (stopped at 60 requests a turn)`;
    if (answered === 0) return `no: no turn answered${why}`;
    if (cell.turns.length < total) {
        const lastAnswered = cell.turns.filter((t) => t.answered).at(-1)?.turn ?? 0;
        return `no: ${answered} answered, none after turn ${lastAnswered}${why}`;
    }
    return `${last?.answered ? "yes" : "in part"}: ${answered} of ${total} answered, first lost turn ${firstLost}`;
}

// One record a cell, then the tables.
const short = (n: number | undefined) => (n === undefined ? "-" : k(n));
function toldWord(text: string): string {
    if (text.startsWith("a notice")) return /do not fit/.test(text) ? "notice (memory does not fit)" : /ContextOverflow|prompt is too long|too long/.test(text) ? "error (prompt too long)" : "notice";
    if (text.startsWith("the harness")) return "mark";
    if (text.startsWith("the footer")) return "figure";
    return text === "-" ? "-" : "nothing";
}
interface Rec {
    cell: string; harness: string; arm: string; window: number; answered: number; done: number; total: number; lastAnswered: number; loopTurn?: number;
    cuts: Cuts; toldPerson: string; toldEidnara: string; blockless: number; blockNotices: number; fixedShrank: boolean;
    t: Record<number, Parts | null>; requests: number; refused: number; minMax: number | null; cutTurns: number;
    /** Means over the answering requests of the answered turns, and counts over the day. */
    day: { turns: number; request: number; eidnara: number; person: number; harness: number; typedWhole: number; resultsWhole: number; rules: number; summariesBegun: number; harnessCompactions: number; largest: number; modelRequests: number };
}
const records: Rec[] = cells.map((cell) => {
    const c = cuts(cell);
    const firstRow = main(cell).find((r) => r.turn === 1) ?? main(cell)[0];
    const t: Record<number, Parts | null> = { 1: firstRow ? parts(cell, firstRow) : null };
    for (const turn of [10, 50, 100]) {
        const r = at(cell, turn);
        t[turn] = r ? parts(cell, r) : null;
    }
    const hasBlock = cell.arm === "C" || cell.arm === "all";
    const lastOfTurn = new Map<number, Row>();
    for (const r of okMain(cell)) lastOfTurn.set(r.turn, r);
    const answeredTurns = new Set(cell.turns.filter((x) => x.answered).map((x) => x.turn as number));
    const blockless = hasBlock ? [...lastOfTurn.entries()].filter(([turn, r]) => answeredTurns.has(turn) && r.rulesInBlock === 0).length : 0;
    const rows = okMain(cell);
    const first = rows[0];
    const fixedShrank = first !== undefined && rows.some((r) => r.systemPlain < first.systemPlain - 20 || (first.toolRows as Row[]).some((tool) => !(r.toolRows as Row[]).some((x) => x.name === tool.name)));
    const answering = [...answeredTurns].map((turn) => at(cell, turn)).filter((r): r is Row => r !== undefined);
    const mean = (f: (r: Row) => number) => (answering.length > 0 ? Math.round(answering.reduce((s, r) => s + f(r), 0) / answering.length) : 0);
    const mean1 = (f: (r: Row) => number) => (answering.length > 0 ? Number((answering.reduce((s, r) => s + f(r), 0) / answering.length).toFixed(1)) : 0);
    const day = {
        turns: answering.length,
        request: mean((r) => r.tokens), eidnara: mean((r) => parts(cell, r).eidnara), person: mean((r) => parts(cell, r).person), harness: mean((r) => parts(cell, r).harness),
        typedWhole: mean1((r) => new Set<number>(r.typedKept).size), resultsWhole: mean1((r) => new Set<number>(r.filesKept).size), rules: mean1((r) => r.rulesInBlock),
        // From the plugin's log, or from the count kept of it where the branch holds no log.
        summariesBegun: cell.log ? (cell.log.match(/"summary_begun":true/g) ?? []).length : (cell.counts.summariesBegun ?? 0),
        harnessCompactions: cell.ui.filter((u) => u.phase === "session" && u.turn < 9999 && (u.event === "session.compacted" || (u.event === "compaction_end" && u.aborted !== true && u.reason !== "manual"))).length,
        largest: Math.max(0, ...main(cell).map((r) => r.tokens as number)),
        modelRequests: cell.requests.filter((r) => r.phase === "session" && r.turn < 9999).length,
    };
    return {
        day,
        cell: cell.name, harness: cell.harness, arm: cell.arm, window: cell.window,
        answered: answeredTurns.size, done: cell.turns.length, total: cell.summary.turns as number,
        lastAnswered: Math.max(0, ...answeredTurns), loopTurn: cell.turns.find((x) => x.runaway)?.turn,
        cuts: c, toldPerson: told(cell, c.personTurn), toldEidnara: told(cell, c.eidnaraTurn), blockless,
        blockNotices: cell.ui.filter((u) => /do not fit this model/.test(JSON.stringify(u))).length, fixedShrank,
        t, requests: main(cell).length, refused: c.refused,
        minMax: rows.length > 0 ? Math.min(...rows.map((r) => (typeof r.maxTokens === "number" ? r.maxTokens : Number.POSITIVE_INFINITY))) : null,
        cutTurns: cell.turns.filter((x) => x.cut).length,
    };
});
const goes = (r: Rec): string => {
    if (r.answered === r.total) return `${r.answered}`;
    const loop = r.loopTurn === undefined ? "" : `, loop@${r.loopTurn}`;
    if (r.done < r.total) return `dead: ${r.answered} answered, last ${r.lastAnswered}${loop}`;
    return `${r.answered} (${r.total - r.answered} lost)${loop}`;
};
const share = (p: Parts | null | undefined) => (p ? `${Math.round((100 * p.eidnara) / p.tokens)}/${Math.round((100 * p.person) / p.tokens)}` : "-");
for (const harness of ["pi", "opencode"]) {
    const mine = records.filter((r) => r.harness === harness);
    if (mine.length === 0) continue;
    console.log(`\n## ${harness === "pi" ? "Pi" : "OpenCode"}: window by capability\n`);
    console.log("window | arm | E in request 1: tokens (% of window) | E/P % at turn 10 | at 50 | at 100 | E tokens at 10, 50, 100 | person's text first cut: turn, by what (typed, results gone) | told then | Eidnara's own first cut: turn, what | told then | turns without the block (notices) | refused | smallest answer limit (turns with a cut answer) | turns answered of 100");
    console.log("---|---|---|---|---|---|---|---|---|---|---|---|---|---|---");
    for (const r of mine) {
        const c = r.cuts;
        const p1 = r.t[1];
        const by = c.personCause === "the product's fold" ? "fold" : c.personCause === "the harness's own compaction" ? "harness" : c.personCause === "results dropped" ? "drop" : (c.personCause ?? "");
        const what = (c.eidnaraWhat ?? "").startsWith("the block") ? "block 29 to 0" : (c.eidnaraWhat ?? "").startsWith("a summary") ? "summary" : (c.eidnaraWhat ?? "");
        console.log(
            [
                r.window, r.arm,
                p1 ? `${k(p1.eidnara)} (${pct(p1.eidnara, r.window)})` : "-",
                share(r.t[10]), share(r.t[50]), share(r.t[100]),
                `${short(r.t[10]?.eidnara)}, ${short(r.t[50]?.eidnara)}, ${short(r.t[100]?.eidnara)}`,
                c.personTurn === undefined ? "none" : `${c.personTurn}, ${by} (${(c.personWhat ?? "").replace(/ of \d+ earlier turns/, "").replace(" typed", "t").replace(" results", "r")})`,
                toldWord(r.toldPerson),
                c.eidnaraTurn === undefined ? "none" : `${c.eidnaraTurn}, ${what}`,
                toldWord(r.toldEidnara),
                r.arm === "C" || r.arm === "all" ? `${r.blockless} (${r.blockNotices})` : r.blockNotices > 0 ? `no block (${r.blockNotices})` : "-",
                r.refused,
                `${r.minMax ?? "-"} (${r.cutTurns})`,
                goes(r),
            ].join(" | "),
        );
    }
}

// The day as a whole.
for (const harness of ["pi", "opencode"]) {
    const mine = records.filter((r) => r.harness === harness);
    if (mine.length === 0) continue;
    console.log(`\n## ${harness === "pi" ? "Pi" : "OpenCode"}: the day as a whole (means over the requests on which a turn was answered)\n`);
    console.log("window | arm | turns answered | request | harness | Eidnara | person | E % | P % | typed messages whole | file results whole | rules in the block | summaries begun | harness's own compactions | model requests | largest request (% of window)");
    console.log("---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---");
    for (const r of mine) {
        const d = r.day;
        console.log([r.window, r.arm, d.turns, d.request, d.harness, d.eidnara, d.person, pct(d.eidnara, d.request), pct(d.person, d.request), d.typedWhole, d.resultsWhole, r.arm === "C" || r.arm === "all" ? d.rules : "-", d.summariesBegun, d.harnessCompactions, d.modelRequests, `${d.largest} (${pct(d.largest, r.window)})`].join(" | "));
    }
}

// What Eidnara added by kind: every arm in request 1, the arm `all` at turns 10, 50 and 100.
for (const harness of ["pi", "opencode"]) {
    const mine = records.filter((r) => r.harness === harness && r.arm !== "bare");
    if (mine.length === 0) continue;
    console.log(`\n## ${harness === "pi" ? "Pi" : "OpenCode"}: what Eidnara added, by kind (tokens)\n`);
    console.log("window | arm | turn | request | harness | person | Eidnara | tools | guidance | memory block | summaries | marks | its tools' calls and results | other");
    console.log("---|---|---|---|---|---|---|---|---|---|---|---|---|---");
    const line = (r: Rec, turn: number) => {
        const p = r.t[turn];
        if (!p) return;
        console.log([r.window, r.arm, turn, p.tokens, p.harness, p.person, p.eidnara, p.tools, p.guidance, p.memory, p.summaries, p.marks, p.own, p.notes + p.hints + p.placeholder].join(" | "));
    };
    for (const r of mine.filter((x) => x.window === 32_000)) line(r, 1);
    for (const r of mine.filter((x) => x.arm === "all")) for (const turn of [1, 10, 50, 100]) line(r, turn);
}

// The three counts.
console.log("\n## Counts\n");
for (const harness of ["pi", "opencode"]) {
    const mine = records.filter((r) => r.harness === harness);
    if (mine.length === 0) continue;
    const product = mine.filter((r) => r.arm !== "bare");
    const name = harness === "pi" ? "Pi" : "OpenCode";
    const list = (rows: Rec[]) => rows.map((r) => `${r.arm}@${r.window / 1000}k`).join(", ") || "none";
    const noStart = product.filter((r) => r.answered === 0);
    const dead = product.filter((r) => r.answered > 0 && r.done < r.total);
    const bareOf = (r: Rec) => mine.find((b) => b.arm === "bare" && b.window === r.window);
    console.log(`- ${name}, cells in which no turn was answered: ${noStart.length} of ${product.length} (${list(noStart)}); the harness alone at those windows answered ${[...new Set(noStart.map((r) => r.window))].map((w) => `${mine.find((b) => b.arm === "bare" && b.window === w)?.answered ?? "?"} of 100 at ${w / 1000}k`).join(", ") || "-"}.`);
    console.log(`- ${name}, cells that began and ended before turn 100: ${dead.length} (${dead.map((r) => `${r.arm}@${r.window / 1000}k after ${r.lastAnswered}, harness alone ${bareOf(r)?.answered}`).join("; ") || "none"}).`);
    const worse = product.filter((r) => r.answered < (bareOf(r)?.answered ?? 0));
    console.log(`- ${name}, cells that answered fewer turns than the harness alone at the same window: ${worse.length} of ${product.length} (${worse.map((r) => `${r.arm}@${r.window / 1000}k ${r.answered} against ${bareOf(r)?.answered}`).join("; ") || "none"}).`);
    const cut = product.filter((r) => r.cuts.personTurn !== undefined);
    const toldCount: Record<string, number> = {};
    for (const r of cut) toldCount[toldWord(r.toldPerson)] = (toldCount[toldWord(r.toldPerson)] ?? 0) + 1;
    console.log(`- ${name}, cells in which earlier text of the person's left a request: ${cut.length} of ${product.length}; what the person was shown at that turn: ${Object.entries(toldCount).map(([word, n]) => `${word} ${n}`).join(", ")}.`);
    const byFold = cut.filter((r) => r.cuts.personCause === "the product's fold");
    console.log(`- ${name}, of those, by the product's fold: ${byFold.length} (shown: ${Object.entries(byFold.reduce((o: Record<string, number>, r) => ({ ...o, [toldWord(r.toldPerson)]: (o[toldWord(r.toldPerson)] ?? 0) + 1 }), {})).map(([word, n]) => `${word} ${n}`).join(", ") || "-"}).`);
    const personFirst = cut.filter((r) => r.cuts.eidnaraTurn === undefined || (r.cuts.personTurn as number) <= r.cuts.eidnaraTurn);
    const eidnaraFirst = product.filter((r) => r.cuts.eidnaraTurn !== undefined && (r.cuts.personTurn === undefined || r.cuts.eidnaraTurn < r.cuts.personTurn));
    console.log(`- ${name}, cells in which the person's text gave way before any part of Eidnara's: ${personFirst.length} of ${cut.length}; cells in which a part of Eidnara's gave way first: ${eidnaraFirst.length} (${list(eidnaraFirst)}).`);
    console.log(`- ${name}, cells in which Eidnara's tool list or guidance got smaller at any turn: ${product.filter((r) => r.fixedShrank).length} of ${product.length}.`);
    const blockArms = product.filter((r) => r.arm === "C" || r.arm === "all");
    console.log(`- ${name}, answered turns whose request went out without the memory block, in the ${blockArms.length} cells with the block on: ${blockArms.map((r) => `${r.arm}@${r.window / 1000}k ${r.blockless} of ${r.answered} (${r.blockNotices} notice)`).join("; ")}.`);
    const falseNotice = product.filter((r) => r.arm !== "C" && r.arm !== "all" && r.blockNotices > 0);
    console.log(`- ${name}, cells with the block off in which the person was told that memory does not fit: ${falseNotice.length} (${list(falseNotice)}).`);
}
const jsonOut = flag("json");
if (jsonOut) writeFileSync(jsonOut, JSON.stringify(records, null, 1));
const other = flag("compare");
if (other && existsSync(other)) {
    const theirs = JSON.parse(readFileSync(other, "utf8")) as Rec[];
    let cellsBoth = 0;
    let answeredSame = 0;
    let personCutSame = 0;
    let eidnaraCutSame = 0;
    let refusedSame = 0;
    let maxPoints = 0;
    let maxCell = "";
    let overFive = 0;
    const differ: string[] = [];
    const points = (p: Parts | null | undefined, field: "eidnara" | "person") => (p ? (100 * p[field]) / p.tokens : undefined);
    for (const r of records) {
        const o = theirs.find((x) => x.cell === r.cell);
        if (!o) continue;
        cellsBoth += 1;
        if (r.answered === o.answered && r.done === o.done) answeredSame += 1;
        else differ.push(`${r.cell}: ${r.answered} answered of ${r.done} against ${o.answered} of ${o.done}`);
        if (r.cuts.personTurn === o.cuts.personTurn) personCutSame += 1;
        else differ.push(`${r.cell}: the person's first cut at turn ${r.cuts.personTurn} against ${o.cuts.personTurn}`);
        if (r.cuts.eidnaraTurn === o.cuts.eidnaraTurn) eidnaraCutSame += 1;
        else differ.push(`${r.cell}: Eidnara's first cut at turn ${r.cuts.eidnaraTurn} against ${o.cuts.eidnaraTurn}`);
        if (r.refused === o.refused) refusedSame += 1;
        let worst = 0;
        for (const turn of [1, 10, 50, 100])
            for (const field of ["eidnara", "person"] as const) {
                const a = points(r.t[turn], field);
                const b = points(o.t[turn], field);
                if (a === undefined || b === undefined) continue;
                worst = Math.max(worst, Math.abs(a - b));
            }
        if (worst > 5) {
            overFive += 1;
            differ.push(`${r.cell}: a share differs by ${worst.toFixed(1)} points`);
        }
        if (worst > maxPoints) {
            maxPoints = worst;
            maxCell = r.cell;
        }
    }
    console.log(`\n## Two runs of one build\n\nOf ${cellsBoth} cells run twice: ${answeredSame} alike in the turns answered, ${personCutSame} in the turn of the person's first cut, ${eidnaraCutSame} in the turn of Eidnara's first cut, ${refusedSame} in refused requests; the shares of Eidnara and of the person at turns 1, 10, 50 and 100 differ by at most ${maxPoints.toFixed(1)} points (${maxCell}), by more than 5 points in ${overFive} cells.\n`);
    for (const d of differ) console.log(`- ${d}`);
}
