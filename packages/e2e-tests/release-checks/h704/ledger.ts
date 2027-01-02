#!/usr/bin/env bun
/**
 * h704 ledger, the kernel's count: every path that a process of the day opened for writing, created, renamed, removed,
 * truncated or bound, read from the `strace -f -ttt -y` record of the day, with the program that did it.
 *
 *   bun ledger.ts <ledger.strace> <out.json>
 *
 * A thread's program is that of the process that made it, and a process's is the last program that it ran. What a
 * process does through `io_uring`, or to a file that it already held open when the record begins, is not in the record.
 */
import { createReadStream, writeFileSync } from "node:fs";
import { basename, isAbsolute, join, normalize } from "node:path";
import { createInterface } from "node:readline";

interface Place {
    path: string;
    ops: Record<string, number>;
    programs: Record<string, number>;
    /** The process and the time of each call, resolved to programs at the end. */
    by?: [string, number][];
    first: number;
    last: number;
    /** The last thing that happened to the name: it stands, or it was removed or renamed away. */
    gone: boolean;
}

const places = new Map<string, Place>();
const program = new Map<string, string>();
/** The long-lived program that a process descends from: a harness, the daemon, a model run of the daemon, or the seat's own. */
const execs = new Map<string, { at: number; name: string }[]>();
const parent = new Map<string, string>();
const CLASSES: readonly [RegExp, string][] = [
    [/^bun release-checks\/h704-day/, "seat: runner"],
    [/census\.ts/, "seat: census"],
    [/^openssl /, "seat: TLS front"],
    [/npm install --global/, "seat: pinned Pi install"],
    [/^opencode serve/, "OpenCode+plugin"],
    [/pi-coding-agent\/dist\/bundle\/cli\.js --mode rpc/, "Pi+plugin"],
    [/^\d+ start --payload-dir/, "eidnara-host start"],
    [/^(eidnara-host|\d+) serve$/, "eidnara-host serve (daemon)"],
    [/^\d+ stop$/, "eidnara-host stop"],
    [/^eidnara-host workspace erase-record/, "eidnara-host erase-record"],
    [/^eidnara-host gateway/, "eidnara-host gateway (the host)"],
    [/^\d+ run --model/, "daemon model run (OpenCode closure)"],
    [/^\d+ \/proc\/self\/fd\/\d+ --print/, "daemon model run (Pi closure)"],
    [/cli\/dist\/index\.js daemon stop/, "eidnara CLI daemon stop"],
];
const classOf = (name: string): string | undefined =>
    CLASSES.find(([shape]) => shape.test(name))?.[1];
const pending = new Map<string, string>();
/** The thread group of each thread, and the paths behind the open descriptors of each group, as far as the record shows them. */
const group = new Map<string, string>();
const fds = new Map<string, Map<string, string>>();
const groupOf = (pid: string): string => group.get(pid) ?? pid;
/** A name that goes through a descriptor of the process itself, as the path behind that descriptor. */
function throughFd(pid: string, path: string): string {
    const named = /^\/proc\/(?:self|thread-self|\d+)\/fd\/(\d+)(\/.*)?$/.exec(path);
    if (!named) return path;
    const base = fds.get(groupOf(pid))?.get(named[1] as string);
    return base === undefined ? path : `${base}${named[2] ?? ""}`;
}
/** Every directory above a recorded path, so that a renamed directory is known as one. */
const above = new Set<string>();
let lines = 0;
let calls = 0;

const unquote = (text: string): string =>
    text.replace(/\\(x[0-9a-f]{2}|[0-7]{1,3}|.)/g, (_, code: string) => {
        if (code.startsWith("x")) return String.fromCharCode(Number.parseInt(code.slice(1), 16));
        if (/^[0-7]+$/.test(code)) return String.fromCharCode(Number.parseInt(code, 8));
        return ({ n: "\n", t: "\t", r: "\r" } as Record<string, string>)[code] ?? code;
    });

function note(pid: string, at: number, named: string, op: string): void {
    const path = throughFd(pid, named);
    const key = path.startsWith("memfd:") || path.startsWith("@") ? path : normalize(path);
    for (let slash = key.lastIndexOf("/"); slash > 0; slash = key.lastIndexOf("/", slash - 1)) {
        const dir = key.slice(0, slash);
        if (above.has(dir)) break;
        above.add(dir);
    }
    let place = places.get(key);
    if (!place) {
        place = { path: key, ops: {}, programs: {}, first: at, last: at, gone: false };
        places.set(key, place);
    }
    place.ops[op] = (place.ops[op] ?? 0) + 1;
    (place.by ??= []).push([pid, at]);
    place.last = at;
    if (op === "unlink" || op === "rmdir" || op === "rename-from") place.gone = true;
    else if (op !== "truncate") place.gone = false;
}

/** What was recorded below a directory that is renamed goes by its new name from then on. */
function moved(from: string, to: string): void {
    if (!above.has(from)) return;
    const prefix = `${from}/`;
    for (const [key, place] of [...places.entries()]) {
        if (!key.startsWith(prefix)) continue;
        const now = `${to}/${key.slice(prefix.length)}`;
        places.delete(key);
        const held = places.get(now);
        if (!held) {
            place.path = now;
            places.set(now, place);
        } else {
            for (const [op, n] of Object.entries(place.ops)) held.ops[op] = (held.ops[op] ?? 0) + n;
            held.by = [...(held.by ?? []), ...(place.by ?? [])];
            held.last = Math.max(held.last, place.last);
            held.gone = place.gone;
        }
        for (let slash = now.lastIndexOf("/"); slash > 0; slash = now.lastIndexOf("/", slash - 1))
            above.add(now.slice(0, slash));
    }
}

/** The path of argument `text` at a directory: `"name"` beside `AT_FDCWD</dir>` or `7</dir>`. */
function resolved(dir: string | undefined, name: string): string {
    if (isAbsolute(name) || dir === undefined) return name;
    return join(dir, name);
}

const STRING = /"((?:[^"\\]|\\.)*)"/g;
const DIRFD = /(?:AT_FDCWD|\d+)<([^>]*)>/g;

function handle(pid: string, at: number, call: string, rest: string): void {
    calls += 1;
    const result = /\) = (-?\d+)(?:<([^>]*)>)?/.exec(rest.slice(rest.lastIndexOf(") = ")));
    const ok = result !== null && Number(result[1]) >= 0;
    if (call === "execve" || call === "execveat") {
        if (!ok) return;
        const strings = [...rest.matchAll(STRING)].map(([, text]) => unquote(text as string));
        const exe = strings[0] ?? "?";
        const args = strings
            .slice(2, 6)
            .map((arg) => (arg.length > 60 ? `…${arg.slice(-50)}` : arg));
        const name = `${basename(exe)} ${args.join(" ")}`.trim();
        program.set(pid, name);
        (execs.get(pid) ?? execs.set(pid, []).get(pid))?.push({ at, name });
        return;
    }
    if (call === "clone" || call === "clone3" || call === "fork" || call === "vfork") {
        if (!ok || !result) return;
        const child = result[1] as string;
        if (!parent.has(child)) parent.set(child, pid);
        if (rest.includes("CLONE_THREAD")) group.set(child, groupOf(pid));
        else {
            const held = fds.get(groupOf(pid));
            if (held && !fds.has(child)) fds.set(child, new Map(held));
        }
        return;
    }
    if (!ok || !result) return;
    const strings = [...rest.matchAll(STRING)].map(([, text]) => unquote(text as string));
    const dirs = [...rest.slice(0, rest.lastIndexOf(") = ")).matchAll(DIRFD)].map(
        ([, dir]) => dir as string,
    );
    switch (call) {
        case "open":
        case "openat":
        case "openat2":
        case "creat": {
            if (result[2] !== undefined) {
                const own = groupOf(pid);
                (fds.get(own) ?? fds.set(own, new Map()).get(own))?.set(
                    result[1] as string,
                    result[2].replace(/ \(deleted\)$/, ""),
                );
            }
            const flags =
                /, ([A-Z_]+(?:\|[A-Z_0-9x]+)*)/.exec(rest)?.[1] ??
                (call === "creat" ? "O_CREAT|O_WRONLY|O_TRUNC" : "");
            if (!/O_WRONLY|O_RDWR|O_CREAT|O_TRUNC|O_APPEND|O_TMPFILE/.test(flags)) return;
            const path = result[2] ?? resolved(dirs[0], strings[0] ?? "?");
            note(pid, at, path, /O_CREAT|O_TMPFILE/.test(flags) ? "open-create" : "open-write");
            if (flags.includes("O_TRUNC")) note(pid, at, path, "truncate");
            return;
        }
        case "rename":
        case "renameat":
        case "renameat2": {
            const isAt = call !== "rename";
            const from = throughFd(
                pid,
                isAt ? resolved(dirs[0], strings[0] ?? "?") : (strings[0] ?? "?"),
            );
            const to = throughFd(
                pid,
                isAt ? resolved(dirs[1] ?? dirs[0], strings[1] ?? "?") : (strings[1] ?? "?"),
            );
            note(pid, at, from, "rename-from");
            note(pid, at, to, "rename-to");
            moved(normalize(from), normalize(to));
            return;
        }
        case "unlink":
        case "rmdir":
            note(pid, at, strings[0] ?? "?", call);
            return;
        case "unlinkat":
            note(
                pid,
                at,
                resolved(dirs[0], strings[0] ?? "?"),
                rest.includes("AT_REMOVEDIR") ? "rmdir" : "unlink",
            );
            return;
        case "mkdir":
            note(pid, at, strings[0] ?? "?", "mkdir");
            return;
        case "mkdirat":
            note(pid, at, resolved(dirs[0], strings[0] ?? "?"), "mkdir");
            return;
        case "link":
        case "symlink":
            note(pid, at, strings[1] ?? "?", call);
            return;
        case "linkat":
            note(pid, at, resolved(dirs[1] ?? dirs[0], strings[1] ?? "?"), "link");
            return;
        case "symlinkat":
            note(pid, at, resolved(dirs[0], strings[1] ?? "?"), "symlink");
            return;
        case "mknod":
        case "mknodat":
            note(pid, at, resolved(dirs[0], strings[0] ?? "?"), "mknod");
            return;
        case "truncate":
            note(pid, at, strings[0] ?? "?", "truncate");
            return;
        case "ftruncate":
        case "fallocate":
            if (dirs[0]?.startsWith("/"))
                note(pid, at, dirs[0], call === "ftruncate" ? "truncate" : "fallocate");
            return;
        case "memfd_create":
            note(pid, at, `memfd:${strings[0] ?? "?"}`, "memfd");
            return;
        case "bind": {
            const unix = /sun_path=(@?)"((?:[^"\\]|\\.)*)"/.exec(rest);
            if (unix)
                note(pid, at, `${unix[1] ? "@" : ""}${unquote(unix[2] as string)}`, "bind-unix");
            return;
        }
    }
}

const [input, output] = process.argv.slice(2);
if (!input || !output) {
    console.error("usage: bun ledger.ts <ledger.strace> <out.json>");
    process.exit(2);
}
const reader = createInterface({
    input: createReadStream(input, { encoding: "latin1" }),
    crlfDelay: Number.POSITIVE_INFINITY,
});
for await (const line of reader) {
    lines += 1;
    const head = /^(\d+) (\d+\.\d+) (.*)$/.exec(line);
    if (!head) continue;
    const [, pid, time, body] = head as unknown as [string, string, string, string];
    const at = Number(time);
    if (body.endsWith("<unfinished ...>")) {
        pending.set(pid, body.slice(0, -"<unfinished ...>".length));
        continue;
    }
    let whole = body;
    const resumed = /^<\.\.\. (\w+) resumed>(.*)$/.exec(body);
    if (resumed) {
        const begun = pending.get(pid);
        pending.delete(pid);
        if (begun === undefined) continue;
        whole = begun + (resumed[2] as string);
    }
    const call = /^(\w+)\(/.exec(whole);
    if (!call) continue;
    handle(pid, at, call[1] as string, whole);
}
/** The program that process `pid` ran at `at`: its own last one, or the one of the process that made it. */
function ran(pid: string, at: number, depth = 0): string {
    const own = (execs.get(pid) ?? []).filter((exec) => exec.at <= at).at(-1);
    if (own) return own.name;
    const from = parent.get(pid);
    return from === undefined || depth > 64 ? "?" : ran(from, at, depth + 1);
}
/** The long-lived program that it descends from. */
function cameFrom(pid: string, at: number, depth = 0): string | undefined {
    for (const exec of (execs.get(pid) ?? []).filter((exec) => exec.at <= at).reverse()) {
        const known = classOf(exec.name);
        if (known !== undefined) return known;
    }
    const from = parent.get(pid);
    return from === undefined || depth > 64 ? undefined : cameFrom(from, at, depth + 1);
}
for (const place of places.values()) {
    for (const [pid, at] of place.by ?? []) {
        const own = ran(pid, at);
        const from = cameFrom(pid, at);
        const who =
            from === undefined
                ? own
                : classOf(own) === from
                  ? from
                  : `${from} > ${own.split(" ")[0]}`;
        place.programs[who] = (place.programs[who] ?? 0) + 1;
    }
    delete place.by;
}
const written = [...places.values()].sort((a, b) => (a.path < b.path ? -1 : 1));
writeFileSync(
    output,
    JSON.stringify({
        input,
        lines,
        calls,
        programs: [...new Set(program.values())].sort(),
        places: written,
    }),
);
console.log(
    `ledger: ${lines} lines, ${calls} calls, ${written.length} paths written, ${new Set(program.values()).size} programs`,
);
