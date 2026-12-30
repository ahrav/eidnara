// The outside seat h333's reading of the runs: each turned default's report laid beside the control's of the same
// harness. It prints, for each run, the lines of `report.md` that differ from the control's once the figures that two
// runs of one arm differ in (the start, the daemon's processor time, the store's bytes, the latency) are masked, and
// beside them what the report does not print: the product's calls behind the turns of history, from `work.json`.
//
//   bun outside/h333-ergonomics/lay.ts <scratch>/r [<control's name without its harness letter>] [--short]
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2] as string;
const controlName = process.argv[3] && !process.argv[3].startsWith("--") ? process.argv[3] : "control-a________";

const mask = (line: string) =>
    line
        .replace(/processor_ms \d+/g, "processor_ms N")
        .replace(/store \(file \d+, shm \d+, wal \d+\)/g, "store (N)")
        .replace(/value \d+\)/g, "value N)");

interface Read {
    lines: string[];
    masked: string[];
    work: { calls: number; tokens: number; requests: number; bytes: number }[];
    status: string;
    ends: string[];
}

function read(name: string): Read | undefined {
    const dir = join(root, name);
    const report = join(dir, "report/report.md");
    const logFile = join(root, "../logs", `${name}.log`);
    const log = existsSync(logFile) ? readFileSync(logFile, "utf8").split("\n") : [];
    const status = log.find((line) => line.startsWith("status "))?.split(" ")[1] ?? "?";
    const ends = log.filter((line) => /^(eval:compare:|[a-z]+-(fresh|aged)-[a-z_]+: )/.test(line));
    if (!existsSync(report)) return { lines: [], masked: [], work: [], status, ends };
    const lines = readFileSync(report, "utf8")
        .split("\n")
        .filter((line) => !line.startsWith("- start:"));
    const arms = JSON.parse(readFileSync(join(dir, "work.json"), "utf8")) as {
        age: string;
        workTurns: { requests: number; requestBytes: number; productCalls: number; productTokens: { tokens_in: number } }[];
    }[];
    const work = ["fresh", "aged"].map((age) => {
        const turns = arms.find((arm) => arm.age === age)?.workTurns ?? [];
        const sum = (of: (turn: (typeof turns)[number]) => number) => turns.reduce((all, turn) => all + of(turn), 0);
        return {
            calls: sum((turn) => turn.productCalls),
            tokens: sum((turn) => turn.productTokens?.tokens_in ?? 0),
            requests: sum((turn) => turn.requests),
            bytes: sum((turn) => turn.requestBytes),
        };
    });
    return { lines, masked: lines.map(mask), work, status, ends };
}

/** Each line under the name of its section and its row, so that a changed line can be named whatever stands above it. */
function keyed(lines: string[]): Map<string, string> {
    let section = "";
    const out = new Map<string, string>();
    for (const line of lines) {
        if (line.startsWith("#")) section = line.replace(/^#+ /, "");
        if (line === "" || line.startsWith("#")) continue;
        const row = line.startsWith("| ") ? line.split(" | ")[0]?.slice(2) : line.match(/^- ([a-z A-Z_]+?)[:,]/)?.[1];
        let key = `${section} / ${row ?? line.slice(0, 48)}`;
        while (out.has(key)) key += "+";
        out.set(key, line.replace(/^\| [a-z_]+ \| /, "").replace(/ \|$/, ""));
    }
    return out;
}

const cut = (text: string | undefined) => (text === undefined ? "(no such line)" : text.length > 240 ? `${text.slice(0, 240)}...` : text);
const runs = readdirSync(root).sort();
for (const letter of ["o", "p"]) {
    const control = read(`${controlName}-${letter}`);
    if (!control || control.lines.length === 0) continue;
    const [was, wasMasked] = [keyed(control.lines), keyed(control.masked)];
    console.log(`\n## ${letter === "o" ? "OpenCode" : "Pi"}: against ${controlName}-${letter}\n`);
    for (const name of runs.filter((run) => run.endsWith(`-${letter}`))) {
        const run = read(name);
        if (!run) continue;
        const work = run.work.map(({ calls, tokens, requests, bytes }) => `${calls} product calls (${tokens} tokens in), ${requests} requests (${bytes} bytes)`);
        console.log(`### ${name}: status ${run.status}${run.ends.length ? `; ${run.ends.join("; ")}` : ""}`);
        if (run.lines.length === 0) {
            console.log("- no report\n");
            continue;
        }
        console.log(`- behind the turns of history, not in the report: fresh ${work[0]}; aged ${work[1]}`);
        const [is, isMasked] = [keyed(run.lines), keyed(run.masked)];
        const keys = [...new Set([...was.keys(), ...is.keys()])];
        const raw = keys.filter((key) => was.get(key) !== is.get(key));
        const changed = keys.filter((key) => wasMasked.get(key) !== isMasked.get(key));
        console.log(`- lines of the report that differ: ${raw.length} of ${was.size} as written, ${changed.length} with the varying figures masked`);
        if (process.argv.includes("--short")) {
            console.log(`  - ${changed.map((key) => key.replace(/^[a-z]+, /, "").replace(", eidnara / ", " arm / ")).join("; ")}\n`);
            continue;
        }
        for (const key of changed) console.log(`  - ${key}: \`${cut(is.get(key))}\` (control: \`${cut(was.get(key))}\`)`);
        console.log("");
    }
}
