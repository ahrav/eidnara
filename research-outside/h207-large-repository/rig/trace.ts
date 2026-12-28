// Seat h207: reads the strace files of one cell (out/strace, written by cell.ts with H207_STRACE=1) and counts the
// path-taking system calls under the project's root, by tracer (d = the daemon, h = the harness's process tree),
// by phase and by call.   bun trace.ts <cell root> [--paths]
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const W = process.argv[2] as string;
const showPaths = process.argv.includes("--paths");
/** `--only d-` reads the daemon's files alone (the harness's can run to gigabytes under OpenCode, which snapshots the tree). */
const only = process.argv.includes("--only") ? (process.argv[process.argv.indexOf("--only") + 1] as string) : "";
const WORK = join(W, "p");
const OUTSIDE = join(W, "outside");
const dir = join(W, "out/strace");
const phases: { phase: string; at_ms: number }[] = readFileSync(join(W, "out/phases.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
const phaseAt = (seconds: number): string => {
    let name = "before";
    for (const row of phases) if (row.at_ms <= seconds * 1000) name = row.phase;
    return name;
};
interface Row { calls: number; errors: number; paths: Set<string> }
const table = new Map<string, Row>();
const tops = new Map<string, Row>();
const execs = new Map<string, number>();
const bump = (map: Map<string, Row>, key: string, path: string, failed: boolean): void => {
    const row = map.get(key) ?? { calls: 0, errors: 0, paths: new Set<string>() };
    row.calls += 1;
    if (failed) row.errors += 1;
    row.paths.add(path);
    map.set(key, row);
};
const LINE = /^(\d+\.\d+) (\w+)\((.*)\) = (-?\d+|\?)(.*)$/;
const QUOTED = /"((?:[^"\\]|\\.)*)"/;
const FD_PATH = /<(\/[^>]*)>/;
let lines = 0;
for (const name of readdirSync(dir)) {
    if (only && !name.startsWith(only)) continue;
    const tracer = name.startsWith("d-") ? "daemon" : "harness";
    const label = name.slice(0, name.indexOf("."));
    let program = "";
    for (const line of readFileSync(join(dir, name), "utf8").split("\n")) {
        const m = LINE.exec(line);
        if (!m) continue;
        lines += 1;
        const [, at, call, args, ret] = m as unknown as [string, string, string, string, string];
        const quoted = QUOTED.exec(args)?.[1];
        const fdPath = FD_PATH.exec(args)?.[1];
        if (call === "execve" && ret === "0" && quoted) {
            program = quoted.split("/").at(-1) ?? quoted;
            const argv = /\[(.*?)\]/.exec(args)?.[1] ?? "";
            if (program === "git") {
                const words = [...argv.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((w) => w[1] as string);
                const key = `${label} ${phaseAt(Number(at))} git ${words.slice(1, 6).join(" ")}`.replace(W, "<cell>").replace(/[0-9a-f]{40}/g, "<sha>");
                execs.set(key, (execs.get(key) ?? 0) + 1);
            }
        }
        let path: string | undefined;
        if (quoted?.startsWith("/")) path = quoted;
        else if (quoted !== undefined && fdPath) path = resolve(fdPath, quoted);
        else if (quoted === undefined && fdPath) path = fdPath;
        if (!path) continue;
        path = resolve(path);
        const inside = path === WORK || path.startsWith(`${WORK}/`);
        const outside = path === OUTSIDE || path.startsWith(`${OUTSIDE}/`);
        if (!inside && !outside) continue;
        const rel = inside ? path.slice(WORK.length + 1) : `(outside the root)/${path.slice(OUTSIDE.length + 1)}`;
        const top = rel === "" ? "(the root itself)" : rel.startsWith("(outside") ? "(outside the root)" : (rel.split("/")[0] as string);
        const failed = ret.startsWith("-");
        const who = `${label} ${program || "(thread)"}`;
        bump(table, `${who} | ${phaseAt(Number(at))} | ${call}`, rel, failed);
        bump(tops, `${tracer} | ${top}`, rel, failed);
    }
}
console.log(`cell ${W}: ${lines} traced calls read`);
console.log("\ntracer process | phase | call | calls | failed | distinct paths under the project's root");
for (const [key, row] of [...table].sort()) console.log(`${key} | ${row.calls} | ${row.errors} | ${row.paths.size}`);
console.log("\ntracer | first part of the path | calls | failed | distinct paths");
for (const [key, row] of [...tops].sort()) console.log(`${key} | ${row.calls} | ${row.errors} | ${row.paths.size}${showPaths ? ` | ${[...row.paths].slice(0, 12).join(", ")}` : ""}`);
console.log("\nGit commands started (tracer, phase, command): count");
for (const [key, count] of [...execs].sort()) console.log(`${key}: ${count}`);
