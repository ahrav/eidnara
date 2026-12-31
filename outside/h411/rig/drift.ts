// drift.ts: seat h411's table "a retried write, by what moved between the first send and the retry".
//
//   bun drift.ts <data root> <plugin source dir> <label of the plugin build> [cell filter]
//
// The daemon runs already on <data root> (env.sh `up`). Each cell is a project of its own. In each cell:
//   setup   the memories that the call under test names (OpenCode, session ses-setup)
//   first   the call under test, once (OpenCode, session ses-a, tool call c1); its answer is taken as lost
//   move    what changes between the two sends (another hand, the user's mark, a restart, a name, a day)
//   retry   the same call again: same session, same tool-call id, same arguments, in a new process
//   repeat  the same arguments under a new tool-call id c2, as a model sends a call again
//   follow  where an answer says "To change it, revise <id>", that revise with the same words (c3)
// Effects are counted in the kernel store: rows of `decisions` whose text holds the cell's made-up word, all|live.
// It prints one JSON line a cell and writes the answers word for word to the log beside it.
import { mkdirSync, appendFileSync } from "node:fs";

const [root, pluginSrc, label, filter] = process.argv.slice(2);
const HOME = process.env.HOME as string;
const RIG = `${HOME}/research/outside/rig`;
const S = (await Bun.file(`${HOME}/research/outside/scratch-path.txt`).text()).trim();
const OUT = `${HOME}/research/outside/results`;
const LOG = `${OUT}/drift-${label}.log`;
const conn = `${root}/eidnara/run/connection.json`;
const DAY_MS = 86_400_000;

type Step = Record<string, unknown>;
function tool(harness: "pi" | "opencode", principal: string, steps: Step[], clockOffsetMs = 0, src = pluginSrc) {
    const env: Record<string, string> = {
        PATH: "/opt/node/line-24/bin:/usr/bin:/bin",
        HOME: `${S}/home`,
        XDG_CONFIG_HOME: `${S}/cfg`,
        XDG_DATA_HOME: root,
        H411_PLUGIN_SRC: src,
    };
    if (clockOffsetMs !== 0) env.H411_CLOCK_OFFSET_MS = String(clockOffsetMs);
    const run = Bun.spawnSync(
        ["bun", `${RIG}/tool.ts`, conn, harness, principal, JSON.stringify(steps)],
        { env, stdout: "pipe", stderr: "pipe" },
    );
    const out = run.stdout.toString().trim().split("\n").filter(Boolean);
    const lines = out.map((text) => {
        try {
            return JSON.parse(text) as { answer?: string; threw?: string; outcome?: string };
        } catch {
            return { threw: `unparsed: ${text}` };
        }
    });
    if (lines.length !== steps.length)
        lines.push({ threw: `driver: ${run.stderr.toString().trim().slice(-400)}` });
    return lines;
}
/** What the harness's wrapper hands the model: the tool's text, or `Error: <message>` for a refusal that it throws. */
function told(line: { answer?: string; threw?: string }): string {
    if (line.answer !== undefined) return line.answer;
    return `Error: ${(line.threw ?? "").replace(/^MemoryInputError: /, "")}`;
}
function sh(script: string): string {
    const run = Bun.spawnSync(["bash", "-c", `source ${RIG}/env.sh; ${script}`], {
        env: { ...process.env, BUILD: process.env.BUILD ?? "tip" },
        stdout: "pipe",
        stderr: "pipe",
    });
    return run.stdout.toString().trim() + run.stderr.toString().trim();
}
const rows = (word: string) => sh(`rows_with ${root} ${word}`);
function log(text: string) {
    appendFileSync(LOG, `${text}\n`);
}

type Action = "create" | "revise" | "merge" | "archive";
type Move =
    | "none"
    | "restart"
    | "pi-revise"
    | "pi-archive"
    | "pi-merge"
    | "user-stale"
    | "user-reject"
    | "named"
    | "unnamed"
    | "day"
    | "day+pi-revise"
    | "gw-correct"
    | "gw-retire";
interface Cell {
    action: Action;
    move: Move;
    /** The call under test states a rejected approach with no expiry, which the plugin generates. */
    anti?: boolean;
    /** A revise that states its category alone. */
    inherit?: boolean;
}
const CELLS: Cell[] = [];
for (const move of ["none", "restart", "pi-revise", "pi-archive", "pi-merge", "user-stale", "user-reject", "named", "unnamed"] as Move[]) {
    CELLS.push({ action: "create", move });
    CELLS.push({ action: "revise", move });
    CELLS.push({ action: "merge", move });
}
for (const move of ["none", "day", "day+pi-revise", "pi-revise"] as Move[]) {
    CELLS.push({ action: "create", move, anti: true });
    CELLS.push({ action: "revise", move, anti: true });
}
for (const move of ["none", "pi-revise", "user-stale"] as Move[]) CELLS.push({ action: "revise", move, inherit: true });
for (const move of ["none", "restart", "named", "unnamed"] as Move[]) CELLS.push({ action: "archive", move });
// H411_GW_HOST: the `eidnara-host` of a build that serves `write`. With it, the other hand of four more cells is a
// tool-only host: a `correct` or a `retire` of the contract, by another principal, of the record that the call wrote.
const gwHost = process.env.H411_GW_HOST;
if (gwHost !== undefined)
    for (const move of ["gw-correct", "gw-retire"] as Move[]) {
        CELLS.push({ action: "create", move });
        CELLS.push({ action: "revise", move });
    }
/** The answers of one gateway process (gw.ts) to `requests`, bound to `project` under `principal`. */
function gw(principal: string, project: string, requests: Step[]): Record<string, unknown>[] {
    const run = Bun.spawnSync(
        ["bun", `${RIG}/gw.ts`, gwHost as string, root, principal, project, JSON.stringify(requests)],
        { env: { PATH: "/opt/node/line-24/bin:/usr/bin:/bin", HOME }, stdout: "pipe", stderr: "pipe" },
    );
    return run.stdout
        .toString()
        .trim()
        .split("\n")
        .filter(Boolean)
        .map((text) => JSON.parse(text) as Record<string, unknown>);
}

const tag = label.replace(/[^a-z0-9]/gi, "");
mkdirSync(OUT, { recursive: true });
log(`# drift.ts ${new Date().toISOString()} root=${root} plugin=${pluginSrc} label=${label}`);

function cls(text: string): string {
    try {
        const parsed = JSON.parse(text) as { outcome?: string };
        return parsed.outcome ?? "json";
    } catch {
        if (/operation key|operation_key_reused/.test(text)) return "refused:key-reused";
        if (/now reads: .*Nothing was written\. To change it, revise/s.test(text)) return "refused:revise-the-newer";
        if (/now reads: .*Nothing was written\./s.test(text)) return "refused:now-reads";
        if (/already reads as this call asks/.test(text)) return "stands";
        if (/has already written/.test(text)) return "refused:already-written-unmatched";
        if (/was taken out/.test(text)) return "refused:taken-out";
        if (/not found or not visible/.test(text)) return "refused:not-found";
        if (/of the whole project/.test(text)) return "refused:whole-project";
        return `refused:other`;
    }
}
function idOf(text: string): string | undefined {
    try {
        return (JSON.parse(text) as { objectId?: string }).objectId;
    } catch {
        return undefined;
    }
}

let n = 0;
for (const cell of CELLS) {
    n += 1;
    const name = `${cell.action}${cell.anti ? "-anti" : ""}${cell.inherit ? "-inherit" : ""}/${cell.move}`;
    if (filter && !name.includes(filter)) continue;
    const [W, B, M] = [`wq${tag}${n}x`, `bq${tag}${n}x`, `mq${tag}${n}x`];
    const project = `${S}/proj/${tag}/${n}`;
    mkdirSync(project, { recursive: true });
    const firstPrincipal = cell.move === "unnamed" ? "alice" : "-";
    const retryPrincipal = cell.move === "named" ? "alice" : "-";
    const memory = (session: string, toolCallId: string, action: string, args: Step): Step => ({
        project,
        session,
        kind: "memory",
        toolCallId,
        action,
        args,
    });
    const anti = (word: string, extra: Step = {}) => ({
        antiMemory: {
            trigger: `${word} deploying on a friday`,
            rejectedStrategy: "push at five",
            rejectionReason: "nobody is on call",
            ...extra,
        },
    });
    // setup
    const base = cell.anti
        ? { category: "REJECTED_APPROACH", ...anti(B, { expiresAt: 4102444800000 }) }
        : { category: "CONSTRAINTS", content: `${B} the gate opens at five` };
    const setup = tool("opencode", "-", [
        memory("ses-setup", "s1", "create", base),
        memory("ses-setup", "s2", "create", { category: "CONSTRAINTS", content: `${B} the gate closes at nine` }),
        memory("ses-setup", "s3", "create", { category: "CONSTRAINTS", content: `${B} the other rule of the gate` }),
    ]);
    const [T, T2, U] = setup.map((line) => idOf(told(line)));
    // the call under test
    const forProject = firstPrincipal === "alice" && cell.action !== "create" ? { forProject: true } : {};
    let args: Step;
    if (cell.action === "create")
        args = cell.anti
            ? { category: "REJECTED_APPROACH", ...anti(W) }
            : { category: "CONSTRAINTS", content: `${W} the gate opens at six` };
    else if (cell.action === "revise")
        args = cell.inherit
            ? { objectId: T, category: "PROJECT_RULES", ...forProject }
            : cell.anti
              ? { objectId: T, ...anti(W), ...forProject }
              : { objectId: T, content: `${W} the gate opens at six`, ...forProject };
    else if (cell.action === "merge")
        args = {
            objectIds: [T, T2],
            category: "CONSTRAINTS",
            content: `${W} the gate opens at six and closes at nine`,
            ...forProject,
        };
    else args = { objectId: T, reason: `${W} superseded by the new gate`, ...forProject };
    // An inherited revise states no word of its own, and an archive writes no text: both are counted by the base word.
    const word = cell.inherit || cell.action === "archive" ? B : W;
    // H411_FIRST_SRC: the plugin source of the first send alone, for a call that one build delivers first and another delivers again.
    const first = told(tool("opencode", firstPrincipal, [memory("ses-a", "c1", cell.action, args)], 0, process.env.H411_FIRST_SRC ?? pluginSrc)[0]);
    const rowsFirst = rows(word);
    const written = idOf(first);
    // what moves
    const moved: string[] = [];
    const mover = (steps: Step[], harness: "pi" | "opencode" = "pi") =>
        moved.push(...tool(harness, "-", steps).map(told));
    const moves = cell.move.split("+");
    if (moves.includes("restart")) moved.push(sh(`down ${root}; up ${root}; echo restarted`));
    if (moves.includes("pi-revise"))
        mover([
            memory(
                "ses-b",
                "m1",
                "revise",
                cell.anti
                    ? { objectId: written, ...anti(M, { expiresAt: 4102444800000 }) }
                    : { objectId: written, content: `${M} the gate opens at seven` },
            ),
        ]);
    if (moves.includes("pi-archive"))
        mover([memory("ses-b", "m1", "archive", { objectId: written, reason: "no longer true" })]);
    if (moves.includes("pi-merge"))
        mover([
            memory("ses-b", "m1", "merge", {
                objectIds: [written, U],
                category: "CONSTRAINTS",
                content: `${M} one rule for the gate`,
            }),
        ]);
    if (moves.includes("user-stale"))
        mover([{ project, session: "ses-u", kind: "mark", line: `mark_stale ${written}` }]);
    if (moves.includes("user-reject"))
        mover([{ project, session: "ses-u", kind: "mark", line: `explicit_reject ${written}` }]);
    if (moves.includes("gw-correct") || moves.includes("gw-retire")) {
        // The record's key and revision as a Find of the contract names them, then the other principal's write.
        const found = gw("p-2", project, [
            { find: { request_id: "f", query: W, sources: ["memory"], limit: 5, deadline_ms: 2000 } },
        ])[0] as { results?: { key: string; revision: number }[] };
        const pair = { key: found.results?.[0]?.key, revision: found.results?.[0]?.revision };
        const form = moves.includes("gw-retire")
            ? { retire: pair }
            : { correct: { ...pair, content: { category: "CONSTRAINTS", summary: `${M} the gate opens at seven`, rationale: "" } } };
        moved.push(`find: ${JSON.stringify(found)}`);
        moved.push(
            JSON.stringify(
                gw("p-2", project, [
                    { write: { request_id: "m", source: "memory", write_id: `m-${tag}-${n}`, deadline_ms: 5000, ...form } },
                ])[0],
            ),
        );
    }
    const clock = moves.includes("day") ? DAY_MS : 0;
    // the retry: the same call, in a new process
    const retry = told(
        tool("opencode", retryPrincipal, [memory("ses-a", "c1", cell.action, args)], clock)[0],
    );
    const rowsRetry = rows(word);
    // the repeat: the same arguments under a new tool-call id
    const repeat = told(
        tool("opencode", retryPrincipal, [memory("ses-a", "c2", cell.action, args)], clock)[0],
    );
    const rowsRepeat = rows(word);
    // the advice followed
    const advised = /To change it, revise (mem_[0-9a-f]{32})/.exec(`${retry} ${repeat}`)?.[1];
    let follow: string | undefined;
    if (advised !== undefined && cell.action !== "archive") {
        const { objectId: _one, objectIds: _many, ...stated } = args as Record<string, unknown>;
        follow = told(
            tool("opencode", retryPrincipal, [
                memory("ses-a", "c3", "revise", { ...stated, objectId: advised }),
            ])[0],
        );
    }
    const rowsFollow = follow === undefined ? "" : rows(word);
    const moverLive = follow === undefined ? "" : rows(M);
    const line = {
        build: label,
        cell: name,
        first: cls(first),
        rowsFirst,
        retry: cls(retry),
        rowsRetry,
        repeat: cls(repeat),
        rowsRepeat,
        follow: follow === undefined ? "" : cls(follow),
        rowsFollow,
        moverRows: moverLive,
    };
    console.log(JSON.stringify(line));
    log(`## ${name} (project ${project}; words ${W} ${B} ${M})`);
    log(`setup ids: T=${T} T2=${T2} U=${U}`);
    log(`call under test: ${cell.action} ${JSON.stringify(args)} (first under principal ${firstPrincipal}, retry under ${retryPrincipal}${clock ? ", the plugin's clock one day on" : ""})`);
    log(`first [${rowsFirst}]: ${first}`);
    for (const text of moved) log(`moved: ${text}`);
    log(`retry (same tool-call id) [${rowsRetry}]: ${retry}`);
    log(`repeat (new tool-call id) [${rowsRepeat}]: ${repeat}`);
    if (follow !== undefined) log(`follow (revise ${advised}) [${rowsFollow}; mover's word ${moverLive}]: ${follow}`);
    log("");
}
