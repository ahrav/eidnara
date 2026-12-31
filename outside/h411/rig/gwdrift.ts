// gwdrift.ts: the table of drift.ts on the contract's road: a `write` of `memory` through a real
// `eidnara-host gateway` of the open branch eid/eid-1/2079-gateway-serves-write, sent again under its `write_id`
// after something moved.
//
//   bun gwdrift.ts <data root> <eidnara-host> <plugin source dir> <label> [cell filter]
//
// Each cell is a project of its own, which the Bind maps (`directory`, `existing_project`), so the plugins' tool body
// reads and changes the same memory. In each cell:
//   setup   a `put` of the record that a `correct` or a `retire` names (principal p-1, write_id base)
//   first   the write under test, once (principal p-1, write_id w); its answer is taken as lost
//   move    what changes between the two sends
//   retry   the same write again, same `write_id` and members, on a new gateway process
//   repeat  the same members under a new `write_id`
// Effects are counted in the kernel store: rows of `decisions` whose text holds the cell's made-up word, all|live.
import { appendFileSync, mkdirSync } from "node:fs";

const [root, hostBin, pluginSrc, label, filter] = process.argv.slice(2);
const HOME = process.env.HOME as string;
const RIG = `${HOME}/research/outside/rig`;
const S = (await Bun.file(`${HOME}/research/outside/scratch-path.txt`).text()).trim();
const OUT = `${HOME}/research/outside/results`;
const LOG = `${OUT}/gwdrift-${label}.log`;
const conn = `${root}/eidnara/run/connection.json`;
const ENV = { PATH: "/opt/node/line-24/bin:/usr/bin:/bin", HOME: `${S}/home`, XDG_CONFIG_HOME: `${S}/cfg`, XDG_DATA_HOME: root };

type Json = Record<string, unknown>;
function gw(principal: string, project: string, requests: Json[]): Json[] {
    const run = Bun.spawnSync(
        ["bun", `${RIG}/gw.ts`, hostBin, root, principal, project, JSON.stringify(requests)],
        { env: { ...ENV, HOME }, stdout: "pipe", stderr: "pipe" },
    );
    const lines = run.stdout.toString().trim().split("\n").filter(Boolean);
    return lines.map((text) => {
        try {
            return JSON.parse(text) as Json;
        } catch {
            return { unparsed: text };
        }
    });
}
function tool(harness: "pi" | "opencode", steps: Json[]): string[] {
    const run = Bun.spawnSync(["bun", `${RIG}/tool.ts`, conn, harness, "-", JSON.stringify(steps)], {
        env: { ...ENV, H411_PLUGIN_SRC: pluginSrc },
        stdout: "pipe",
        stderr: "pipe",
    });
    return run.stdout
        .toString()
        .trim()
        .split("\n")
        .filter(Boolean)
        .map((text) => {
            const line = JSON.parse(text) as { answer?: string; threw?: string };
            return line.answer ?? `Error: ${line.threw}`;
        });
}
function sh(script: string): string {
    const run = Bun.spawnSync(["bash", "-c", `source ${RIG}/env.sh; ${script}`], {
        env: { ...process.env, BUILD: process.env.BUILD ?? "w2079" },
        stdout: "pipe",
        stderr: "pipe",
    });
    return run.stdout.toString().trim() + run.stderr.toString().trim();
}
const rows = (word: string) => sh(`rows_with ${root} ${word}`);
const liveId = (word: string) =>
    sh(`q ${root} "select object_id from decisions where cast(decision_payload as text) like '%${word}%' and invalidated_commit_seq is null limit 1;"`);
const log = (text: string) => appendFileSync(LOG, `${text}\n`);

type Form = "put" | "correct" | "retire";
type Move =
    | "none"
    | "restart"
    | "gw-correct"
    | "gw-retire"
    | "pi-revise"
    | "pi-archive"
    | "user-stale"
    | "user-reject"
    | "other-principal";
const CELLS: { form: Form; move: Move }[] = [];
for (const move of ["none", "restart", "gw-correct", "gw-retire", "pi-revise", "pi-archive", "user-stale", "user-reject", "other-principal"] as Move[]) {
    CELLS.push({ form: "put", move });
    CELLS.push({ form: "correct", move });
}
for (const move of ["none", "restart", "other-principal"] as Move[]) CELLS.push({ form: "retire", move });

const tag = label.replace(/[^a-z0-9]/gi, "");
mkdirSync(OUT, { recursive: true });
log(`# gwdrift.ts ${new Date().toISOString()} root=${root} host=${hostBin} plugin=${pluginSrc} label=${label}`);
const content = (summary: string) => ({ category: "CONSTRAINTS", summary, rationale: "" });
const short = (answer: Json | undefined) =>
    answer === undefined
        ? "no answer"
        : answer.outcome !== undefined
          ? `${answer.outcome}${answer.key ? ` ${String(answer.key).slice(0, 12)}.. r${answer.revision}` : ""}`
          : answer.refusal !== undefined
            ? `refusal:${answer.refusal}`
            : JSON.stringify(answer).slice(0, 80);
let n = 0;
for (const cell of CELLS) {
    n += 1;
    const name = `${cell.form}/${cell.move}`;
    if (filter && !name.includes(filter)) continue;
    const [W, B, M] = [`wg${tag}${n}x`, `bg${tag}${n}x`, `mg${tag}${n}x`];
    const project = `${S}/proj/${tag}/${n}`;
    mkdirSync(project, { recursive: true });
    const write = (id: string, writeId: string, form: Json): Json => ({
        write: { request_id: id, source: "memory", write_id: writeId, deadline_ms: 5000, ...form },
    });
    const base = gw("p-1", project, [write("base", `base-${tag}-${n}`, { put: { content: content(`${B} the gate opens at five`) } })])[0];
    const pair = { key: base?.key, revision: base?.revision };
    const form: Json =
        cell.form === "put"
            ? { put: { content: content(`${W} the gate opens at six`) } }
            : cell.form === "correct"
              ? { correct: { ...pair, content: content(`${W} the gate opens at six`) } }
              : { retire: pair };
    const word = cell.form === "retire" ? B : W;
    const first = gw("p-1", project, [write("first", `w-${tag}-${n}`, form)])[0];
    const rowsFirst = rows(word);
    const written = { key: first?.key, revision: first?.revision };
    const moved: string[] = [];
    if (cell.move === "restart") moved.push(sh(`down ${root}; up ${root}; echo restarted`));
    if (cell.move === "gw-correct")
        moved.push(JSON.stringify(gw("p-2", project, [write("m", `m-${tag}-${n}`, { correct: { ...written, content: content(`${M} the gate opens at seven`) } })])[0]));
    if (cell.move === "gw-retire")
        moved.push(JSON.stringify(gw("p-2", project, [write("m", `m-${tag}-${n}`, { retire: written })])[0]));
    const head = cell.form === "retire" ? "" : liveId(W);
    const session = { project, session: "ses-b" };
    if (cell.move === "pi-revise")
        moved.push(...tool("pi", [{ ...session, kind: "memory", toolCallId: "m1", action: "revise", args: { objectId: head, content: `${M} the gate opens at seven` } }]));
    if (cell.move === "pi-archive")
        moved.push(...tool("pi", [{ ...session, kind: "memory", toolCallId: "m1", action: "archive", args: { objectId: head, reason: "no longer true" } }]));
    if (cell.move === "user-stale") moved.push(...tool("pi", [{ ...session, kind: "mark", line: `mark_stale ${head}` }]));
    if (cell.move === "user-reject") moved.push(...tool("pi", [{ ...session, kind: "mark", line: `explicit_reject ${head}` }]));
    const retryPrincipal = cell.move === "other-principal" ? "p-9" : "p-1";
    const retry = gw(retryPrincipal, project, [write("retry", `w-${tag}-${n}`, form)])[0];
    const rowsRetry = rows(word);
    const repeat = gw(retryPrincipal, project, [write("repeat", `w2-${tag}-${n}`, form)])[0];
    const rowsRepeat = rows(word);
    console.log(
        JSON.stringify({ build: label, cell: name, first: short(first), rowsFirst, retry: short(retry), rowsRetry, repeat: short(repeat), rowsRepeat }),
    );
    log(`## ${name} (project ${project}; words ${W} ${B} ${M})`);
    log(`setup: ${JSON.stringify(base)}`);
    log(`write under test: ${JSON.stringify(form)} (write_id w-${tag}-${n}; first under principal p-1, retry under ${retryPrincipal})`);
    log(`first [${rowsFirst}]: ${JSON.stringify(first)}`);
    for (const text of moved) log(`moved: ${text}`);
    log(`retry (same write_id) [${rowsRetry}]: ${JSON.stringify(retry)}`);
    log(`repeat (new write_id) [${rowsRepeat}]: ${JSON.stringify(repeat)}`);
    log("");
}
