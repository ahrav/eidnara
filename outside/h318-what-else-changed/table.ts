// Lays the arms of one run of `run.ts` side by side, a cell at a time: what went into each arm beside its means.
//   bun outside/h318-what-else-changed/table.ts <out dir of a run>  > side-by-side.md
// It reads the recorder's files (<out>.requests.jsonl, <out>.procs.jsonl, <out>.arms.jsonl), the run's records and the
// self-checks that the workflow's shell steps left in each arm's workspace. It prints values that the PLAIN list of
// the recorder holds and digests of every other value.
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const out = resolve(process.argv[2] ?? "");
const sha = (text: string) => createHash("sha256").update(text).digest("hex").slice(0, 10);
const lines = (path: string): any[] =>
    existsSync(path)
        ? readFileSync(path, "utf8")
              .split("\n")
              .filter(Boolean)
              .map((line) => JSON.parse(line))
        : [];
const requests = lines(`${out}.requests.jsonl`);
const procs = lines(`${out}.procs.jsonl`);
const arms = lines(`${out}.arms.jsonl`);
const starts = arms.filter(({ event }) => event === "start");
const ends = new Map(arms.filter(({ event }) => event === "end").map((arm) => [arm.arm, arm]));
const names: string[] = starts.map(({ arm }) => arm);
const placeOf = new Map(starts.map(({ arm, context }) => [arm, context.root as string]));
const say = (text = "") => console.log(text);
const iso = (ms: number) => new Date(ms).toISOString().slice(11, 23);

/** `text` with what names the arm, the run and a port taken out. */
function plain(text: string, arm: string): string {
    const root = placeOf.get(arm) ?? "";
    return text
        .replaceAll(root, "<ARM>")
        .replaceAll(join(out, "results", arm), "<RESULTS>")
        .replaceAll(out, "<OUT>")
        .replace(/127\.0\.0\.1:\d+/g, "127.0.0.1:PORT")
        .replace(/--port \d+/g, "--port PORT");
}

/** The cells: the arms of one harness and age, in the order in which they were lived. */
const cells = new Map<string, string[]>();
for (const name of names) {
    const cell = name.replace(/-(none|keyed|eidnara|eidnara_off)$/, "");
    cells.set(cell, [...(cells.get(cell) ?? []), name]);
}
const meansOf = (name: string) => /-(none|keyed|eidnara|eidnara_off)$/.exec(name)?.[1] ?? name;

/** A table of one row a `key`, one column an arm; a row whose cells are all equal is marked `=`. */
function table(title: string, cell: string[], rows: Map<string, Map<string, string>>, only: "all" | "differing" = "all") {
    say(`\n**${title}**\n`);
    say(`| | ${cell.map(meansOf).join(" | ")} | |`);
    say(`| --- | ${cell.map(() => "---").join(" | ")} | --- |`);
    let equal = 0;
    for (const [key, values] of rows) {
        const shown = cell.map((arm) => values.get(arm) ?? "(absent)");
        const same = new Set(shown).size === 1;
        if (same) equal++;
        if (only === "differing" && same) continue;
        say(`| ${key} | ${shown.map((value) => value.replaceAll("|", "\\|")).join(" | ")} | ${same ? "=" : "differs"} |`);
    }
    if (only === "differing") say(`\n${equal} of ${rows.size} rows are equal in every arm and are left out.`);
}
const row = (rows: Map<string, Map<string, string>>, key: string, arm: string, value: unknown) => {
    if (!rows.has(key)) rows.set(key, new Map());
    rows.get(key)?.set(arm, typeof value === "string" ? value : JSON.stringify(value));
};

for (const [cellName, cell] of cells) {
    say(`\n## ${cellName}\n`);

    // ---- the heads ---------------------------------------------------------------------------------------------
    const heads = new Map<string, Map<string, string>>();
    const budgets = new Map<string, Map<string, string>>();
    for (const arm of cell) {
        const path = join(out, "records", `${arm}.jsonl`);
        if (!existsSync(path)) continue;
        const [head, ...rows] = lines(path);
        for (const input of ["time", "permissions", "evidence", "model"]) row(heads, `head fixed.${input}.digest`, arm, head.fixed[input].digest.slice(0, 10));
        row(heads, "head fixed.budget", arm, sha(JSON.stringify(head.fixed.budget)));
        row(heads, "head run (without work_turns)", arm, { ...head.run, work_turns: undefined });
        const stated = head.fixed.budget.task_budgets;
        for (const task of rows) {
            const own = task.model_calls.filter(({ owner }: any) => owner === "harness");
            const product = task.model_calls.length - own.length;
            const sum = (of: string) => own.reduce((total: number, call: any) => total + (call[of] ?? 0), 0);
            const tokensIn = sum("tokens_in") + sum("cache_read") + sum("cache_write");
            const over = [
                own.length > stated.max_model_calls && "model calls",
                task.tool_calls.length > stated.max_tool_calls && "tool calls",
                tokensIn > stated.max_tokens_in && "tokens in",
                sum("tokens_out") > stated.max_tokens_out && "tokens out",
            ].filter(Boolean);
            row(budgets, task.task, arm, `calls ${own.length}+${product}p, tools ${task.tool_calls.length}, in ${tokensIn}, out ${sum("tokens_out")}, ${task.elapsed_ms} ms${task.censored ? `, censored ${task.censored}` : ""}${over.length ? `, OVER ${over.join()}` : ""}, answer ${JSON.stringify(task.answer)}`);
        }
    }
    table("The records' heads", cell, heads);
    table("What each task was charged (harness calls + product calls, tool calls, tokens of the harness's calls)", cell, budgets);

    // ---- the clock ---------------------------------------------------------------------------------------------
    const clock = new Map<string, Map<string, string>>();
    for (const arm of cell) {
        const start = starts.find((one) => one.arm === arm);
        const end = ends.get(arm);
        const own = requests.filter((request) => request.arm === arm);
        row(clock, "arm started (UTC)", arm, iso(start.epoch_ms));
        row(clock, "arm ended (UTC)", arm, end ? iso(end.epoch_ms) : "?");
        row(clock, "arm lasted (s)", arm, end ? ((end.epoch_ms - start.epoch_ms) / 1000).toFixed(1) : "?");
        row(clock, "driver's TZ at the arm's start", arm, start.driver_tz ?? "unset");
        const dates = new Set<string>();
        for (const { body } of own) for (const [, date] of body.matchAll(/Today's date: ([^\\"]+)/g)) dates.add(date);
        row(clock, "date lines in the agent's requests", arm, [...dates].join("; ") || "none");
        // The first request of each turn to the main gateway, in order.
        const firsts = new Map<string, number>();
        for (const { gateway, turn, epoch_ms, caller } of own) {
            if (gateway === "main" && turn && caller === "main" && !firsts.has(turn)) firsts.set(turn, epoch_ms);
        }
        const bySession = new Map<string, number[]>();
        for (const [turn, at] of firsts) {
            const session = turn.split(":")[0] as string;
            bySession.set(session, [...(bySession.get(session) ?? []), at]);
        }
        const gaps = [...bySession.values()].flatMap((at) => at.slice(1).map((time, i) => time - (at[i] as number)));
        gaps.sort((a, b) => a - b);
        row(clock, "time from one turn's first request to the next turn's, in a session (ms): median, longest", arm, gaps.length ? `${gaps[gaps.length >> 1]}, ${gaps[gaps.length - 1]}` : "none");
        const sessions = [...bySession.values()];
        const betweenSessions = sessions.slice(1).map((at, i) => (at[0] as number) - (sessions[i]?.at(-1) as number));
        row(clock, "time from a session's last turn to the next session's first (ms)", arm, betweenSessions.join(", ") || "none");
        const last = sessions.at(-1) ?? [];
        row(clock, "span of the last session, first turn to last task (ms)", arm, last.length ? String((last.at(-1) as number) - (last[0] as number)) : "none");
    }
    table("The clock", cell, clock);

    // ---- the requests ------------------------------------------------------------------------------------------
    const sent = new Map<string, Map<string, string>>();
    for (const arm of cell) {
        const own = requests.filter((request) => request.arm === arm);
        const callers = new Map<string, any[]>();
        for (const request of own) {
            const key = `${request.gateway}/${request.caller}`;
            callers.set(key, [...(callers.get(key) ?? []), request]);
        }
        for (const [key, of] of callers) {
            row(sent, `${key}: requests, bytes`, arm, `${of.length}, ${of.reduce((total, { bytes }) => total + bytes, 0)}`);
            row(sent, `${key}: inferenceConfig`, arm, [...new Set(of.map(({ inference }) => JSON.stringify(inference)))].join(" "));
            row(sent, `${key}: additionalModelRequestFields, other members`, arm, [...new Set(of.map(({ additional, other_members }) => JSON.stringify([additional, other_members])))].join(" "));
            row(sent, `${key}: path`, arm, [...new Set(of.map(({ path }) => path))].join(" "));
            row(sent, `${key}: system as sent (distinct digests)`, arm, [...new Set(of.map(({ system_sha256 }) => system_sha256.slice(0, 10)))].join(" "));
            const systems = new Set(of.map(({ body }) => sha(plain(JSON.stringify(JSON.parse(body).system ?? null), arm).replace(/Today's date: [^\\"]+/g, "Today's date: DATE"))));
            row(sent, `${key}: system without the arm's path, the port and the date`, arm, [...systems].join(" "));
            row(sent, `${key}: tools`, arm, [...new Set(of.map(({ tools }) => tools.join()))].join(" / ") || "none");
        }
    }
    table("The requests at the arm's gateways, by gateway and caller", cell, sent);

    // ---- the processes -----------------------------------------------------------------------------------------
    const lived = new Map<string, Map<string, string>>();
    const envs = new Map<string, Map<string, string>>();
    for (const arm of cell) {
        const own = procs.filter((proc) => proc.arm === arm && proc.cmdline.length > 0 && !/^(bash|sleep|jq|cat|tail|ls|wc)$/.test(proc.comm));
        const kinds = new Map<string, any[]>();
        for (const proc of own) {
            const exe = String(proc.exe).split("/").at(-1);
            const kind = exe === "opencode.exe" || exe === "node" || exe === "bun" ? `${exe} ${proc.cmdline.slice(1, 2).join(" ").split("/").at(-1)}` : exe;
            kinds.set(kind as string, [...(kinds.get(kind as string) ?? []), proc]);
        }
        for (const [kind, of] of kinds) {
            const all = (member: (proc: any) => string) => [...new Set(of.map(member))].join(" / ");
            row(lived, `${kind}: processes seen`, arm, String(of.length));
            row(lived, `${kind}: exe`, arm, all((proc) => proc.exe));
            row(lived, `${kind}: cwd`, arm, all((proc) => plain(proc.cwd, arm)));
            row(lived, `${kind}: uid, gid, groups, umask, NoNewPrivs, Seccomp`, arm, all((proc) => [proc.uid, proc.gid, proc.groups, proc.umask, proc.no_new_privs, proc.seccomp].join("; ")));
            row(lived, `${kind}: open files, processes (soft/hard)`, arm, all((proc) => `${proc.nofile}; ${proc.nproc}`));
            if (!/^(opencode\.exe serve|direct_host_fixture|node .*)$/.test(kind)) continue;
            for (const proc of of) {
                for (const [name, digest] of Object.entries(proc.env as Record<string, string>)) {
                    const value = name in proc.plain ? plain(proc.plain[name], arm) : `#${digest}`;
                    const key = `${kind}: ${name}`;
                    const before = envs.get(key)?.get(arm);
                    row(envs, key, arm, before && before !== value ? `${before} / ${value}` : value);
                }
            }
        }
    }
    table("The processes below the driver while the arm lived", cell, lived);
    table("Their environment, where an arm differs (a value of the plain list, else #digest)", cell, envs, "differing");

    // ---- the self-checks of the harness's shell ----------------------------------------------------------------
    for (const n of [1, 2]) {
        const checks = new Map<string, Map<string, string>>();
        for (const arm of cell) {
            const path = join(placeOf.get(arm) ?? "", "work/.probe", `self-check-${n}.txt`);
            if (!existsSync(path)) continue;
            for (const line of readFileSync(path, "utf8").split("\n").filter(Boolean)) {
                const env = /^env (\S+) (\S+)$/.exec(line);
                const at = line.indexOf("=");
                if (env) row(checks, `env ${env[1]}`, arm, `#${env[2]}`);
                else row(checks, line.slice(0, at), arm, plain(line.slice(at + 1), arm));
            }
        }
        table(`What the harness's shell saw in the workflow's self-check ${n}`, cell, checks, "differing");
    }

    // ---- the directories ---------------------------------------------------------------------------------------
    const trees = new Map<string, Map<string, string>>();
    for (const arm of cell) {
        const start = starts.find((one) => one.arm === arm);
        const end = ends.get(arm);
        row(trees, "workspace at the arm's start: entries, digest of the listing", arm, `${Object.keys(start.work).length}, ${sha(JSON.stringify(start.work))}`);
        row(trees, "arm's root at its start", arm, Object.keys(start.root).join(" ") || "empty");
        if (!end) continue;
        const kept = Object.entries(end.work as Record<string, string>).filter(([path]) => !path.startsWith(".probe/"));
        row(trees, "workspace at the arm's end without .probe/: entries, digest of the listing", arm, `${kept.length}, ${sha(JSON.stringify(kept))}`);
        row(trees, "arm's root at its end: top entries", arm, [...new Set(Object.keys(end.root).map((path) => path.split("/")[0]))].join(" "));
        row(trees, "arm's root at its end: entries", arm, String(Object.keys(end.root).length));
        const home = Object.keys(end.root).filter((path) => path.startsWith("home/") && path.split("/").length <= 3 && path.endsWith("/"));
        row(trees, "home at its end, two levels", arm, home.map((path) => path.slice(5)).join(" "));
    }
    table("The directories", cell, trees);
}
