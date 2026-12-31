// said-again.ts: seat h463's table "the same explicit create, said again, by road".
//
//   bun said-again.ts <data root> <arm: tip|proto> [cell filter]
//
// The daemon runs already on <data root> (env.sh `up`). Each cell is a project of its own and a made-up word of its
// own in the text. A cell is a list of acts; the model's and the person's place is taken by the acts. Effects are
// counted in the kernel store: rows of `decisions` whose text holds the cell's word, all|live, and the plugins' own
// `eidnara_search` for the word (limit 5) says what a later session's search is given.
// One JSON line a cell on standard output; every answer word for word in results/said-again-<arm>.log.
import { appendFileSync, mkdirSync } from "node:fs";

const [root, arm, filter] = process.argv.slice(2);
const HOME = process.env.HOME as string;
const RIG = `${HOME}/research/outside/rig`;
const S = (await Bun.file(`${HOME}/research/outside/scratch-path.txt`).text()).trim();
const OUT = `${HOME}/research/outside/results`;
const LOG = `${OUT}/said-again-${arm}.log`;
const conn = `${root}/eidnara/run/connection.json`;
const SRC =
    arm === "tip"
        ? `${S}/tip/packages/opencode-plugin/src`
        : arm === "store"
          ? `${S}/store/packages/opencode-plugin/src`
          : "/data/tsw/checkout/packages/opencode-plugin/src";

type Step = Record<string, unknown>;
type Line = { answer?: string; threw?: string; outcome?: string; delivered?: number; ids?: string[] };
function tool(harness: "pi" | "opencode", principal: string, steps: Step[]): Line[] {
    const run = Bun.spawnSync(
        ["bun", `${RIG}/tool.ts`, conn, harness, principal, JSON.stringify(steps)],
        {
            env: {
                PATH: "/opt/node/line-24/bin:/usr/bin:/bin",
                HOME: `${S}/home`,
                XDG_CONFIG_HOME: `${S}/cfg`,
                XDG_DATA_HOME: root,
                H463_PLUGIN_SRC: SRC,
            },
            stdout: "pipe",
            stderr: "pipe",
        },
    );
    const lines = run.stdout
        .toString()
        .trim()
        .split("\n")
        .filter(Boolean)
        .map((text) => {
            try {
                return JSON.parse(text) as Line;
            } catch {
                return { threw: `unparsed: ${text}` };
            }
        });
    if (lines.length !== steps.length)
        lines.push({ threw: `driver: ${run.stderr.toString().trim().slice(-400)}` });
    return lines;
}
/** What the harness's wrapper hands the model: the tool's text, or `Error: <message>` for a refusal that it throws. */
function told(line: Line): string {
    if (line.answer !== undefined) return line.answer;
    return `Error: ${(line.threw ?? "").replace(/^MemoryInputError: /, "")}`;
}
function sh(script: string): string {
    const run = Bun.spawnSync(["bash", "-c", `source ${RIG}/env.sh; ${script}`], {
        env: { ...process.env, ARM: arm },
        stdout: "pipe",
        stderr: "pipe",
    });
    return run.stdout.toString().trim() + run.stderr.toString().trim();
}
const rows = (word: string) => sh(`rows_with ${root} ${word}`);
function log(text: string) {
    appendFileSync(LOG, `${text}\n`);
}
/** The id that an answer names as written or as standing. */
function idOf(answer: string): string | undefined {
    return /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1];
}
/** The outcome word of a tool answer, or the first words of a refusal. */
function word(answer: string): string {
    const outcome = /"outcome":"([^"]+)"/.exec(answer)?.[1];
    return outcome ?? answer.slice(0, 60);
}

// An act of a cell. `create` is the explicit write under test; every create of a cell states the cell's text unless
// the act names another (`text`, `category`, `reason`).
type Act =
    | {
          do: "create";
          by: "pi" | "opencode";
          person?: string;
          session: string;
          call: string;
          text?: string;
          category?: string;
          reason?: string;
          forProject?: boolean;
          anti?: boolean;
          project?: string;
      }
    | { do: "archive" | "revise"; by: "pi" | "opencode"; session: string; call: string; of: number; text?: string }
    | { do: "mark"; line: "mark_stale" | "explicit_reject"; of: number }
    | { do: "erase"; of: number }
    | { do: "seed"; name: string }
    | { do: "restart" };

const oc = (session: string, call: string, extra: object = {}) =>
    ({ do: "create", by: "opencode", session, call, ...extra }) as Act;
const pi = (session: string, call: string, extra: object = {}) =>
    ({ do: "create", by: "pi", session, call, ...extra }) as Act;
const OTHER = "OTHER";
// `meant` is the number of live memories that the acts ask for.
const CELLS: { name: string; group: string; meant: number; acts: Act[] }[] = [
    // The same words said again: one memory is meant.
    { name: "same-call", group: "said-again", meant: 1, acts: [oc("ses-a", "c1"), oc("ses-a", "c1")] },
    { name: "new-call", group: "said-again", meant: 1, acts: [oc("ses-a", "c1"), oc("ses-a", "c2")] },
    { name: "new-session", group: "said-again", meant: 1, acts: [oc("ses-a", "c1"), oc("ses-b", "c1")] },
    { name: "other-harness", group: "said-again", meant: 1, acts: [oc("ses-a", "c1"), pi("ses-p", "c1")] },
    { name: "pi-new-call", group: "said-again", meant: 1, acts: [pi("ses-a", "c1"), pi("ses-a", "c2")] },
    { name: "behind-a-restart", group: "said-again", meant: 1, acts: [oc("ses-a", "c1"), { do: "restart" }, oc("ses-a", "c2")] },
    { name: "five-times", group: "said-again", meant: 1, acts: ["c1", "c2", "c3", "c4", "c5"].map((c) => oc("ses-a", c)) },
    { name: "white-space", group: "said-again", meant: 1, acts: [oc("ses-a", "c1"), oc("ses-a", "c2", { text: "PAD" })] },
    { name: "named-new-call", group: "said-again", meant: 1, acts: [oc("ses-a", "c1", { person: "ana" }), oc("ses-a", "c2", { person: "ana" })] },
    { name: "named-other-harness", group: "said-again", meant: 1, acts: [oc("ses-a", "c1", { person: "ana" }), pi("ses-p", "c1", { person: "ana" })] },
    { name: "rejected-approach", group: "said-again", meant: 1, acts: [oc("ses-a", "c1", { anti: true }), oc("ses-a", "c2", { anti: true })] },
    // The words reach a second memory by a correction: a memory of other words is revised to the words that the first holds.
    { name: "revise-into-equal", group: "said-again", meant: 1, acts: [oc("ses-a", "c1"), oc("ses-a", "c2", { text: OTHER }), { do: "revise", by: "pi", session: "ses-p", call: "c3", of: 1, text: "SAME" }] },
    { name: "seed-new-name", group: "said-again", meant: 1, acts: [{ do: "seed", name: "n1" }, { do: "seed", name: "n2" }] },
    { name: "tool-then-seed", group: "said-again", meant: 1, acts: [oc("ses-a", "c1"), { do: "seed", name: "n1" }] },
    // Another write: two memories are meant.
    { name: "other-text", group: "another-write", meant: 2, acts: [oc("ses-a", "c1"), oc("ses-a", "c2", { text: OTHER })] },
    { name: "other-category", group: "another-write", meant: 2, acts: [oc("ses-a", "c1"), oc("ses-a", "c2", { category: "CONSTRAINTS" })] },
    { name: "other-reason", group: "another-write", meant: 2, acts: [oc("ses-a", "c1"), oc("ses-a", "c2", { reason: "another reason" })] },
    { name: "other-project", group: "another-write", meant: 2, acts: [oc("ses-a", "c1"), oc("ses-a", "c2", { project: "2" })] },
    { name: "other-person", group: "another-write", meant: 2, acts: [oc("ses-a", "c1", { person: "ana" }), oc("ses-b", "c1", { person: "ben" })] },
    { name: "person-and-project", group: "another-write", meant: 2, acts: [oc("ses-a", "c1", { person: "ana" }), oc("ses-a", "c2", { person: "ana", forProject: true })] },
    { name: "unnamed-and-named", group: "another-write", meant: 2, acts: [oc("ses-a", "c1"), oc("ses-b", "c1", { person: "ana" })] },
    // Behind a correction: the words are meant to stand once more, as the tip stores them.
    { name: "behind-archive", group: "behind-a-correction", meant: 1, acts: [oc("ses-a", "c1"), { do: "archive", by: "opencode", session: "ses-a", call: "c2", of: 0 }, oc("ses-a", "c3")] },
    {
        name: "behind-archive-twice",
        group: "behind-a-correction",
        meant: 1,
        acts: [
            oc("ses-a", "c1"),
            { do: "archive", by: "opencode", session: "ses-a", call: "c2", of: 0 },
            oc("ses-a", "c3"),
            { do: "archive", by: "pi", session: "ses-p", call: "c4", of: 2 },
            oc("ses-a", "c5"),
            pi("ses-p", "c6"),
        ],
    },
    { name: "behind-revise", group: "behind-a-correction", meant: 2, acts: [oc("ses-a", "c1"), { do: "revise", by: "pi", session: "ses-p", call: "c2", of: 0, text: OTHER }, oc("ses-a", "c3")] },
    { name: "behind-stale", group: "behind-a-correction", meant: 1, acts: [oc("ses-a", "c1"), { do: "mark", line: "mark_stale", of: 0 }, oc("ses-a", "c2")] },
    { name: "behind-reject", group: "behind-a-correction", meant: 1, acts: [oc("ses-a", "c1"), { do: "mark", line: "explicit_reject", of: 0 }, oc("ses-a", "c2")] },
    { name: "behind-erase", group: "behind-a-correction", meant: 1, acts: [oc("ses-a", "c1"), { do: "erase", of: 0 }, oc("ses-a", "c2")] },
];

mkdirSync(OUT, { recursive: true });
log(`# said-again, arm ${arm}, root ${root}, ${new Date().toISOString()}`);
for (const cell of CELLS) {
    if (filter && !cell.name.includes(filter)) continue;
    // A word of the cell's own, of letters alone, that no other text of the store holds.
    const mark = `zq${cell.name.replace(/[^a-z]/g, "")}${arm}x`;
    const text = `Use the ${mark} runner for installs.`;
    const other = `Never use the ${mark} runner for releases.`;
    const reason = "the lockfile names it";
    const project = `${S}/p/${arm}-${cell.name}`;
    mkdirSync(project, { recursive: true });
    mkdirSync(`${project}-2`, { recursive: true });
    const ids: (string | undefined)[] = [];
    const words: string[] = [];
    log(`\n## ${cell.name} (${cell.group}; ${cell.meant} meant)`);
    for (const [at, act] of cell.acts.entries()) {
        let answer = "";
        if (act.do === "create") {
            const stated = act.text === OTHER ? other : act.text === "PAD" ? `  ${text}\n\n` : text;
            const [line] = tool(act.by, act.person ?? "-", [
                {
                    project: act.project ? `${project}-2` : project,
                    session: act.session,
                    kind: "memory",
                    toolCallId: act.call,
                    action: "create",
                    args: act.anti
                        ? {
                              category: "REJECTED_APPROACH",
                              antiMemory: {
                                  trigger: `an install with the ${mark} runner`,
                                  rejectedStrategy: stated,
                                  rejectionReason: reason,
                              },
                          }
                        : {
                              category: act.category ?? "PROJECT_RULES",
                              content: stated,
                              reason: act.reason ?? reason,
                              ...(act.forProject ? { forProject: true } : {}),
                          },
                },
            ]);
            answer = told(line as Line);
        } else if (act.do === "archive" || act.do === "revise") {
            const [line] = tool(act.by, "-", [
                {
                    project,
                    session: act.session,
                    kind: "memory",
                    toolCallId: act.call,
                    action: act.do,
                    args: { objectId: ids[act.of], ...(act.do === "revise" ? { content: act.text === "SAME" ? text : other } : {}) },
                },
            ]);
            answer = told(line as Line);
        } else if (act.do === "mark") {
            const [line] = tool("opencode", "-", [
                { project, session: "ses-user", kind: "mark", line: `${act.line} ${ids[act.of]}` },
            ]);
            answer = `${(line as Line).outcome ?? ""}: ${(line as Line).answer ?? (line as Line).threw ?? ""}`;
        } else if (act.do === "erase") {
            answer = sh(
                `host ${root} workspace erase-record --workspace any --directory ${project} --key ${ids[act.of]} --operator h463`,
            );
        } else if (act.do === "seed") {
            const statement = {
                workspace: `ws-${mark}`,
                directory: project,
                existing_project: true,
                write: {
                    put: {
                        name: act.name,
                        memory: { category: "PROJECT_RULES", summary: text, rationale: reason, source_kind: "assistant", lineage: "eidnara_memory" },
                    },
                },
            };
            answer = sh(`host ${root} gateway --seed '${JSON.stringify(statement)}'`);
        } else if (act.do === "restart") {
            answer = sh(`down ${root}; up ${root} && echo restarted`);
        }
        ids.push(idOf(answer) ?? /"object_id":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1]);
        words.push(act.do === "create" ? word(answer) : `${act.do}:${word(answer).slice(0, 40)}`);
        log(`[${at}] ${JSON.stringify(act)}\n    -> ${answer}`);
    }
    // The search of a later session, under the name of the cell's first create where it has one.
    const first = cell.acts.find((act) => act.do === "create") as { person?: string } | undefined;
    const [found] = tool("opencode", first?.person ?? "-", [{ project, session: "ses-later", kind: "search", query: mark, limit: 5 }]);
    log(`[search ${mark}] delivered ${(found as Line).delivered}\n    -> ${(found as Line).answer ?? (found as Line).threw}`);
    const counted = rows(mark);
    const live = Number(counted.split("|")[1]);
    const line = {
        cell: cell.name,
        group: cell.group,
        arm,
        meant: cell.meant,
        rows: counted,
        met: live === cell.meant,
        found: (found as Line).delivered,
        answers: words,
        distinctIds: new Set(ids.filter(Boolean)).size,
    };
    console.log(JSON.stringify(line));
    log(`=> ${JSON.stringify(line)}`);
}
