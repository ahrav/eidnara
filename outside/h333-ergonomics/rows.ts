// The outside seat h333's table of the runs, one row a run: what the command said at its end and the figures of the
// report's page for the arm `eidnara` in the fresh and the aged project.
//
//   bun outside/h333-ergonomics/rows.ts <scratch>/r [<the control's name without its harness letter> [<the runs' prefix>]]
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2] as string;
const mask = (line: string) =>
    line
        .replace(/processor_ms \d+/g, "processor_ms N")
        .replace(/store \(file \d+, shm \d+, wal \d+\)/g, "store (N)")
        .replace(/value \d+\)/g, "value N)");
const page = (name: string) => {
    const file = join(root, name, "report/report.md");
    if (!existsSync(file)) return undefined;
    return readFileSync(file, "utf8")
        .split("\n")
        .filter((line) => !line.startsWith("- start:"))
        .map(mask);
};
const differ = (a: string[], b: string[]) => {
    const [was, is] = [new Map<string, number>(), new Map<string, number>()];
    for (const line of a) was.set(line, (was.get(line) ?? 0) + 1);
    for (const line of b) is.set(line, (is.get(line) ?? 0) + 1);
    let count = 0;
    for (const [line, n] of is) count += Math.max(0, n - (was.get(line) ?? 0));
    return count;
};

console.log("| run | status | end lines | lines other than the control's | stored | correct f/a | lost f; a | tokens_in f/a | work-turn tokens f/a | product_calls f/a | upkeep tokens_in f/a | tools |");
console.log("|---|---|---|---|---|---|---|---|---|---|---|---|");
for (const name of readdirSync(root).sort()) {
    if (!/-[op]$/.test(name) || !name.startsWith(process.argv[4] ?? "")) continue;
    const letter = name.slice(-1);
    const logFile = join(root, "../logs", `${name}.log`);
    const log = existsSync(logFile) ? readFileSync(logFile, "utf8").split("\n") : [];
    const status = log.find((line) => line.startsWith("status "))?.split(" ")[1] ?? "?";
    const ends = log
        .filter((line) => /^(eval:compare:|[a-z]+-(fresh|aged)-[a-z_]+: )/.test(line))
        .map((line) => line.replace(/^[a-z]+-(fresh|aged)-eidnara: /, "$1: ").slice(0, 60));
    const lines = page(name);
    const control = page(`${process.argv[3] ?? "control-a________"}-${letter}`);
    if (!lines || !control) {
        console.log(`| ${name} | ${status} | ${ends.join("; ")} | no report | | | | | | | | |`);
        continue;
    }
    const scores = JSON.parse(readFileSync(join(root, name, "scores.json"), "utf8")).scores as Record<string, any>[];
    const arm = (age: string) => scores.find((at) => at.age === age && at.means === "eidnara");
    const each = (of: (at: Record<string, any>) => unknown) => ["fresh", "aged"].map((age) => { const at = arm(age); return at ? of(at) : "-"; }).join(" / ");
    const lost = (at: Record<string, any>) => Object.entries(at.lost).filter(([, n]) => n !== 0).map(([stage, n]) => `${stage} ${n}`).join(",") || "0";
    const report = readFileSync(join(root, name, "report/report.md"), "utf8");
    const stored = report.match(/stored memories: fresh project (count \d+|[^,]+), aged project (count \d+|.+)/);
    const work = [...report.matchAll(/### [a-z]+, (fresh|aged), eidnara\n[^#]*?scripted work turns: \d+ calls, about (\d+)/g)].map((at) => at[2]).join(" / ");
    const tools = report.match(/tools \([a-z]+ \(eidnara ((?:\([a-z_]+\)(?:, )?)+)/)?.[1] ?? "";
    const left = ["eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search", "todowrite"].filter((tool) => !tools.includes(`(${tool})`));
    console.log(
        `| ${name} | ${status} | ${ends.join("; ")} | ${differ(control, lines)} | ${stored ? `${stored[1]?.replace("count ", "")}/${stored[2]?.replace("count ", "")}` : "-"} | ${each((at) => `${at.correctness.numerator}/${at.correctness.denominator}`)} | ${["fresh", "aged"].map((age) => { const at = arm(age); return at ? lost(at) : "-"; }).join("; ")} | ${each((at) => at.tokens.tokens_in)} | ${work} | ${each((at) => at.index_upkeep.index?.product_calls ?? "-")} | ${each((at) => at.upkeep_tokens?.tokens_in ?? "-")} | ${left.length ? `without ${left.join(",")}` : "all"} |`,
    );
}
