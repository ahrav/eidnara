/**
 * Seat h332: reads the kept cases and prints, for each family, one line a turn of each case: where the three things
 * part from the run without a fault, and what each held.
 *
 * Run from packages/e2e-tests: bun outside-h332/report.ts <out-dir> [family-prefix] [--all]
 */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { accounts, type DaemonView, type Json, readEvents, sha, spans } from "./lib";

const OUT = process.argv[2] as string;
const FAMILY = process.argv[3];
const ALL = process.argv.includes("--all");
type View = { sha: string; ranges: string[]; raw: number[]; head: string; bytes: number; count: number; marks: number };
interface Turn {
    turn: number;
    shas: string[];
    request: string;
    bytes: number;
    marks: string;
    lost: string;
    twice: string;
    file: string;
    daemon: string;
    tool: string;
}

function turnsOf(events: Json[]): Turn[] {
    return events
        .filter((event) => event.ev === "turn")
        .map((turn) => {
            const views = events
                .filter((event) => event.ev === "request" && event.turn === turn.turn)
                .map((request) => request.view as View);
            const view = views[0];
            const file = turn.file as { sha: string; messages: number; compactions: { firstKept: unknown; sequence: unknown; ranges: string[] }[] };
            const daemon = turn.daemon as DaemonView;
            const held = ((turn.branch ?? []) as number[]).filter((n) => n <= (turn.prompt as number));
            const { lost, twice } = view ? accounts(view as never, held) : { lost: [], twice: [] };
            const last = file.compactions.at(-1);
            const said = String(turn.reduced ?? "");
            return {
                turn: turn.turn as number,
                shas: [sha(views.map((each) => each.sha)), file.sha, daemon.sha],
                request: view ? `${view.head}[${view.ranges.join(" ")}]+raw ${spans(view.raw)}` : "none",
                bytes: views.reduce((sum, each) => sum + each.bytes, 0),
                marks: views.map((each) => each.marks).join(","),
                lost: spans(lost) || "-",
                twice: spans(twice) || "-",
                file: `${file.messages}m/${file.compactions.length}ev${last ? `(keeps ${last.firstKept}, seq ${last.sequence}, tells ${last.ranges.join(" ")})` : ""}`,
                daemon: daemon.error
                    ? String(daemon.error)
                    : `rendered ${daemon.rendered}, stored ${daemon.segments.join(" ") || "none"}, drops ${daemon.pendingDrops}`,
                tool: said.includes("Error")
                    ? `tool: ${/Error: [^"]*/.exec(said)?.[0].slice(0, 90)}`
                    : said
                      ? `tool: ${/"text":"([^"]{0,60})/.exec(said)?.[1] ?? said.slice(0, 90)}`
                      : "",
            };
        });
}

const names = readdirSync(join(OUT, "cases")).sort();
const families = [...new Set(names.map((name) => name.split(".")[0] as string))].filter(
    (family) => !FAMILY || family === FAMILY,
);
for (const family of families) {
    const control = turnsOf(readEvents(join(OUT, "cases", `${family}.control`, "events.jsonl")));
    const again = turnsOf(readEvents(join(OUT, "cases", `${family}.control-again`, "events.jsonl")));
    const equal = control.filter((turn, at) => turn.shas.every((value, k) => value === again[at]?.shas[k])).length;
    console.log(`\n# ${family}: the run without a fault, twice: ${equal} of ${control.length} turns equal in all three`);
    for (const turn of control)
        console.log(`  control t${turn.turn} | ${turn.request} | ${turn.bytes} B | marks ${turn.marks} | lost ${turn.lost} | twice ${turn.twice} | file ${turn.file} | daemon ${turn.daemon} ${turn.tool}`);
    for (const name of names.filter((each) => each.startsWith(`${family}.`) && !each.includes("control"))) {
        const events = readEvents(join(OUT, "cases", name, "events.jsonl"));
        const turns = turnsOf(events);
        const failed = events.filter((event) => event.ev === "failed").map((event) => String(event.error).slice(0, 120));
        const pids = new Set(events.map((event) => event.pid)).size;
        const flags = turns.map((turn) => {
            const base = control.find((each) => each.turn === turn.turn);
            return `t${turn.turn}:${turn.shas.map((value, k) => (value === base?.shas[k] ? "=" : "≠")).join("")}`;
        });
        const anyLost = turns.filter((turn) => turn.lost !== "-").map((turn) => `t${turn.turn}:${turn.lost}`);
        console.log(`${name.slice(family.length + 1)} | processes ${pids} | ${flags.join(" ")} | lost ${anyLost.join(" ") || "none"}${failed.length ? ` | FAILED ${failed.join(";")}` : ""}`);
        for (const turn of turns) {
            const base = control.find((each) => each.turn === turn.turn);
            const parts = turn.shas.some((value, k) => value !== base?.shas[k]);
            if (!ALL && !parts) continue;
            console.log(`    t${turn.turn} | ${turn.request} | ${turn.bytes} B${base ? ` (control ${base.bytes})` : ""} | marks ${turn.marks}${base && base.marks !== turn.marks ? ` (control ${base.marks})` : ""} | lost ${turn.lost} | twice ${turn.twice} | file ${turn.file} | daemon ${turn.daemon} ${turn.tool}`);
        }
    }
}
