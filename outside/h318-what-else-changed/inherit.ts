// What an arm takes from outside its own directories, and what it leaves there for the arm behind it.
//   bun outside/h318-what-else-changed/inherit.ts <out dir of a run that was lived under strace>
// The run was started as
//   strace -f -tt -s 200 -o <out>.strace -e trace=execve,openat,open,rename,renameat,renameat2,unlink,unlinkat,mkdir,mkdirat,connect,bind,chdir,symlinkat,linkat bun run.ts <out>
// Each line of the trace is given to the arm whose start and end (<out>.arms.jsonl) hold its time of day.
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

const out = resolve(process.argv[2] ?? "");
const arms = readFileSync(`${out}.arms.jsonl`, "utf8")
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line));
const windows = arms
    .filter(({ event }) => event === "start")
    .map(({ arm, epoch_ms, context }) => ({
        arm: arm as string,
        from: epoch_ms as number,
        to: (arms.find((one) => one.event === "end" && one.arm === arm)?.epoch_ms ?? Number.MAX_SAFE_INTEGER) as number,
        root: context.root as string,
        results: context.resultsDir as string,
    }));
const day = new Date(windows[0]?.from ?? 0).toISOString().slice(0, 10);
const armAt = (time: string) => {
    const at = Date.parse(`${day}T${time.slice(0, 12)}Z`);
    return windows.find(({ from, to }) => at >= from && at <= to);
};

/** Places that every process of the host reads and none of the run writes. */
const SYSTEM = /^\/(proc|sys|usr|lib|lib64|bin|sbin|etc|opt|run|var\/lib\/(rpm|sss)|dev\/(null|urandom|random|tty|pts|ptmx|zero|full|fd|stdin|stdout|stderr))(\/|$)/;
const short = (path: string) =>
    path
        .replace(/\/node_modules\/.*/, "/node_modules/…")
        .replace(/\/target\/(debug|release)\/.*/, "/target/$1/…")
        .replace(/\/\.git\/.*/, "/.git/…")
        .replace(/[0-9a-f]{16,}/g, "<hex>")
        .replace(/\d{5,}/g, "<n>");

type Use = { wrote: Map<string, number>; read: Map<string, number>; missed: Map<string, number>; ran: Map<string, number>; reached: Map<string, number> };
const uses = new Map<string, Use>();
const useOf = (arm: string): Use => {
    if (!uses.has(arm)) uses.set(arm, { wrote: new Map(), read: new Map(), missed: new Map(), ran: new Map(), reached: new Map() });
    return uses.get(arm) as Use;
};
const count = (map: Map<string, number>, key: string) => map.set(key, (map.get(key) ?? 0) + 1);
/** The first arm that wrote each path outside every arm's own directories. */
const writer = new Map<string, string>();
const inherited = new Map<string, Map<string, string>>();

const LINE = /^(\d+)\s+(\d\d:\d\d:\d\d\.\d+)\s+(\w+)\((.*)\)\s+=\s+(-?\d+|\?)(?:\s+(\w+))?/;
const text = readFileSync(`${out}.strace`, "utf8");
let at = 0;
while (at < text.length) {
    const end = text.indexOf("\n", at);
    const line = text.slice(at, end === -1 ? text.length : end);
    at = end === -1 ? text.length : end + 1;
    const parsed = LINE.exec(line);
    if (!parsed) continue;
    const [, , time, call, args, result, errno] = parsed as unknown as [string, string, string, string, string, string, string?];
    const window = armAt(time);
    if (!window) continue;
    const use = useOf(window.arm);
    const paths = [...args.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map(([, path]) => path as string);
    const path = paths[0] ?? "";
    if (call === "connect" || call === "bind") {
        const peer = /sun_path=@?"([^"]*)"/.exec(args)?.[1] ?? /sin6?_port=htons\((\d+)\).*?inet_(?:addr|pton)\((?:AF_INET6?, )?"([^"]*)"/.exec(args)?.slice(1, 3).reverse().join(":");
        if (peer && Number(result) >= -1 && !/^127\.0\.0\.1:|^::1:/.test(peer)) count(use.reached, `${call} ${short(peer)}${errno ? ` (${errno})` : ""}`);
        continue;
    }
    if (call === "execve") {
        if (result === "0") count(use.ran, path);
        continue;
    }
    if (!path.startsWith("/") || SYSTEM.test(path)) continue;
    const own = path.startsWith(window.root) || path.startsWith(window.results);
    const writes = /^(mkdir|mkdirat|rename|renameat|renameat2|unlink|unlinkat|symlinkat|linkat)$/.test(call) || /O_(WRONLY|RDWR|CREAT|TRUNC|APPEND)/.test(args);
    if (own) continue;
    const target = call.startsWith("rename") || call === "symlinkat" || call === "linkat" ? (paths.at(-1) ?? path) : path;
    if (result === "-1") {
        // A place where a file would have been read had one stood there.
        if (errno === "ENOENT" && !writes && /(AGENTS|CLAUDE|CONTEXT)\.md$|opencode\.jsonc?$|\.opencode$|eidnara\.jsonc?$|\.netrc$|\.npmrc$|\.gitconfig$|\/config$|settings\.json$|models\.json$|auth\.json$/.test(path)) {
            count(use.missed, short(path));
        }
        continue;
    }
    if (writes) {
        count(use.wrote, short(target));
        if (!writer.has(target)) writer.set(target, window.arm);
    } else {
        count(use.read, short(path));
        const by = writer.get(path);
        if (by && by !== window.arm) {
            if (!inherited.has(window.arm)) inherited.set(window.arm, new Map());
            inherited.get(window.arm)?.set(short(path), by);
        }
    }
}

const top = (map: Map<string, number>, limit = 40) =>
    [...map.entries()]
        .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
        .slice(0, limit)
        .map(([key, times]) => `  ${times}\t${key}`)
        .join("\n");
/** Paths folded to their first `depth` parts. */
const folded = (map: Map<string, number>, depth: number) => {
    const sums = new Map<string, number>();
    for (const [path, times] of map) {
        const key = path.split("/").slice(0, depth + 1).join("/");
        sums.set(key, (sums.get(key) ?? 0) + times);
    }
    return sums;
};
for (const { arm } of windows) {
    const use = uses.get(arm);
    if (!use) continue;
    console.log(`\n## ${arm}\n`);
    console.log(`### wrote outside its own directories (${use.wrote.size} paths)\n${top(use.wrote, 60)}`);
    console.log(`\n### read outside its own directories, folded to five parts of the path (${use.read.size} paths)\n${top(folded(use.read, 5), 60)}`);
    console.log(`\n### read what an earlier arm of this run wrote\n${[...(inherited.get(arm) ?? new Map()).entries()].slice(0, 60).map(([path, by]) => `  ${path}\t(first written under ${by})`).join("\n") || "  nothing"}`);
    console.log(`\n### looked for and did not find, outside its own directories\n${top(use.missed, 60) || "  nothing"}`);
    console.log(`\n### programs started\n${top(use.ran, 40)}`);
    console.log(`\n### sockets beside the loopback\n${top(use.reached, 30) || "  none"}`);
}
if (!existsSync(`${out}.strace`)) process.exit(1);
